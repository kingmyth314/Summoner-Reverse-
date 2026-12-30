//! Round 10 of the parallel Rust port, module gr2d (2026-12-18; src/rust/notes/gr2d.md): the renderer-independent 2D
//! drawing layer (vsdk/gr.cpp, Sum.exe 0x505550-0x5081bf) and the bitmap fonts (vsdk/gr_font.cpp, 0x5081d0-0x50939a)
//! in Rust. Not original code.
//!
//! Left in C++: gr_screenshot and gr_font_read_file (File locals with destructors), Color::Color (a constructor), the
//! 30 gr::Mode objects, gr_screen and the four console_command objects (static initialisers). Not ported (no caller in
//! the source): gr_init_context, gr_set_aspect, gr_circle, gr_finish, gr_flush_pipeline, the four stubs, gr::Mode's
//! value constructor, gr_string_at_text_pos, gr_fit_string_String.
//!
//! The back end: where gr.cpp switches on gr_screen.mode, the Rust handles GR_OPENGL itself (gr2d_cb_gl_*: the
//! gr_opengl_* entry points, behind which modern/vk_dispatch.cpp chooses OpenGL or Vulkan) and hands any other mode to
//! one C++ shim (gr2d_cb_other_*), which holds the Direct3D and Glide branches.
//!
//! The data stays C++'s (gr_screen, the fonts, the fades, the gamma tables), read and written by its plain names. C++
//! bools are u8 (0 / 1). gr::Mode is its 32 bits.
//!
//! Float semantics (-ffp-eval-method=double): expressions evaluate in f64 and round to f32 at stores, arguments, casts
//! and returns (but gr_set_gamma's pow and rgb_to_lightened_grey's average stay f64, as in the binary: D27620). Observed with llvm-nm / llvm-objdump on
//! the unit's object, 2026-12-18: gr_set_gamma calls the double pow; gr_bitmap_float calls sinf / cosf.
//!
//! Index notes: font tables and gr_split_str's output arrays are raw pointers, unchecked as in the C++ (a character
//! outside the font draws with chars[-1], the original's known defect). Two fixed stack arrays of the C++ overflow
//! there; here gr_split_str stops storing past its 512 bytes, and gr_tmapper_multipass has room for 256 vertices and
//! draws no more (both counted as events: E_SPLIT_OVERFLOW, E_MULTIPASS_OVERFLOW).

use core::ffi::c_char;
use core::mem::{offset_of, size_of};

// The function slots (the order of gr2d_rust.h's enum), then the events.
pub const C_CMD_LEVEL_FOG: usize = 0;
pub const C_CMD_ALPHA_FOG: usize = 1;
pub const C_CMD_GR_SHOW_STATS: usize = 2;
pub const C_CMD_ANTIALIASING: usize = 3;
pub const C_INIT: usize = 4;
pub const C_CHECK_DUAL_MONITORS: usize = 5;
pub const C_SET_VSYNC: usize = 6;
pub const C_SCREEN_WIDTH: usize = 7;
pub const C_SCREEN_HEIGHT: usize = 8;
pub const C_DEACTIVATE: usize = 9;
pub const C_FADE_OUT: usize = 10;
pub const C_FADE_IN: usize = 11;
pub const C_GET_FADE_LEVEL: usize = 12;
pub const C_DRAW_FADE: usize = 13;
pub const C_CLOSE: usize = 14;
pub const C_COLOR_SET: usize = 15;
pub const C_SET_CLIP: usize = 16;
pub const C_GET_ASPECT: usize = 17;
pub const C_GET_CLIP: usize = 18;
pub const C_RESET_CLIP: usize = 19;
pub const C_CLEAR: usize = 20;
pub const C_PAGE_IN: usize = 21;
pub const C_FLIP: usize = 22;
pub const C_ZBUFFER_CLEAR: usize = 23;
pub const C_SET_GAMMA: usize = 24;
pub const C_SET_COLOR: usize = 25;
pub const C_SET_COLOR_PTR: usize = 26;
pub const C_SET_ALPHA: usize = 27;
pub const C_SET_TEXTURE: usize = 28;
pub const C_MARK_TEXTURE_DIRTY: usize = 29;
pub const C_BITMAP_EX: usize = 30;
pub const C_BITMAP_STRETCHED: usize = 31;
pub const C_BITMAP: usize = 32;
pub const C_BITMAP_FLOAT: usize = 33;
pub const C_LINE: usize = 34;
pub const C_RECT: usize = 35;
pub const C_IS_MODE_SUPPORTED: usize = 36;
pub const C_GET_VIDEO_MEMORY_MB: usize = 37;
pub const C_TMAPPER: usize = 38;
pub const C_TMAPPER_MULTIPASS: usize = 39;
pub const C_NOOP_507D20: usize = 40;
pub const C_READ_BACKBUFFER: usize = 41;
pub const C_SET_FOG: usize = 42;
pub const C_SET_TINT: usize = 43;
pub const C_TCACHE_FLUSH: usize = 44;
pub const C_TCACHE_FREE: usize = 45;
pub const C_RGB_TO_LIGHTENED_GREY: usize = 46;
pub const C_SET_ANTIALIAS: usize = 47;
pub const C_SET_ALPHA_TEST: usize = 48;
pub const C_CLOSE_FONTS: usize = 49;
pub const C_FONT_IS_WHITESPACE: usize = 50;
pub const C_FONT_IS_SPACE: usize = 51;
pub const C_FONT_FRENCH_PUNCT: usize = 52;
pub const C_GET_FONT_HEIGHT: usize = 53;
pub const C_GET_FONT_HEIGHT2: usize = 54;
pub const C_GET_STRING_SIZE: usize = 55;
pub const C_FONT_GET_CHAR: usize = 56;
pub const C_LOAD_FONT: usize = 57;
pub const C_FONT_CREATE: usize = 58;
pub const C_STRING: usize = 59;
pub const C_FONT_CENTER_X: usize = 60;
pub const C_FONT_FIT_STRING: usize = 61;
pub const C_SPLIT_STR: usize = 62;
pub const E_SPLIT_OVERFLOW: usize = 63;
pub const E_MULTIPASS_OVERFLOW: usize = 64;
pub const C_COUNT: usize = 65;
// Plain (not atomic) adds: one per call, also in the hot functions (about 350 gr_set_color a frame, reach-r6.md).
rs_counters!(rs_gr2d_counters, Gr2dCounters, C_COUNT);

pub const GR_DIRECT3D: i32 = 0x66;
pub const GR_GLIDE: i32 = 0x67;
pub const GR_OPENGL: i32 = 0x68;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// gr__Screen (vsdk/gr/gr.h): 0xa8 bytes.
#[repr(C)]
pub struct Screen {
    pub signature: i32,
    pub max_w: i32,
    pub max_h: i32,
    pub mode: i32,
    pub window_mode: i32,
    pub dual_monitors: u8,
    pub _pad15: [u8; 3],
    pub aspect: f32,
    pub rowsize: i32,
    pub bits_per_pixel: i32,
    pub bytes_per_pixel: i32,
    pub far_zvalue: f32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub clip_width: i32,
    pub clip_height: i32,
    pub max_bitmap_w: i32,
    pub max_bitmap_h: i32,
    pub clip_left: i32,
    pub clip_right: i32,
    pub clip_top: i32,
    pub clip_bottom: i32,
    pub current_color: Color,
    pub current_bitmap: i32,
    pub current_bitmap_2: i32,
    pub fog_enabled: u8,
    pub fog_color: Color,
    pub _pad65: [u8; 3],
    pub fog_near: f32,
    pub fog_far: f32,
    pub fog_z_near: f32,
    pub fog_z_far: f32,
    pub fog_z_inv_range: f32,
    pub fog_alpha_near: f32,
    pub fog_alpha_far: f32,
    pub fog_alpha_inv_range: f32,
    pub fog_vertex_near: f32,
    pub fog_vertex_far: f32,
    pub tint_enabled: u8,
    pub _pad91: [u8; 3],
    pub tint_r: f32,
    pub tint_g: f32,
    pub tint_b: f32,
    pub vsync: u8,
    pub _pad_a1: [u8; 3],
    pub poly_arg_a4: i32,
}
const _: () = assert!(size_of::<Screen>() == 0xa8);
const _: () = assert!(offset_of!(Screen, aspect) == 0x18 && offset_of!(Screen, offset_x) == 0x2c);
const _: () = assert!(offset_of!(Screen, clip_left) == 0x44 && offset_of!(Screen, current_color) == 0x54);
const _: () = assert!(offset_of!(Screen, fog_color) == 0x61 && offset_of!(Screen, fog_near) == 0x68);
const _: () = assert!(offset_of!(Screen, tint_enabled) == 0x90 && offset_of!(Screen, vsync) == 0xa0);

/// gr_vertex (vsdk/gr/gr.h): 0x30 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub has: u8, // +0x1a: what the vertex gives: 1 uv, 4 rgb, 8 alpha
    pub index: u8,
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
const _: () = assert!(size_of::<Vertex>() == 0x30 && offset_of!(Vertex, sx) == 0xc);
const _: () = assert!(offset_of!(Vertex, has) == 0x1a && offset_of!(Vertex, u) == 0x1c && offset_of!(Vertex, r) == 0x2c);

/// gr_tmapper_pass: 0x14 bytes.
#[repr(C)]
pub struct Pass {
    pub mode: u32,
    pub bitmap: i32,
    pub enabled: u8,
    pub vertex_color: u8,
    pub vertex_alpha: u8,
    pub stage: u8,
    pub sectioned: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    pub _pad11: [u8; 3],
}
const _: () = assert!(size_of::<Pass>() == 0x14 && offset_of!(Pass, r) == 0xd && offset_of!(Pass, a) == 0x10);

#[repr(C)]
pub struct PassVertex {
    pub u: f32,
    pub v: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
/// gr_multipass_vertex: the projected vertex, then one PassVertex per pass.
#[repr(C)]
pub struct MultipassVertex {
    pub v: *mut Vertex,
    pub pass: [PassVertex; 1],
}
const _: () = assert!(size_of::<PassVertex>() == 12 && offset_of!(MultipassVertex, pass) == 8);

#[repr(C)]
pub struct CharInfo {
    pub spacing: i32,
    pub width: i32,
    pub pixel_data_offset: i32,
    pub kerning_entry: i16,
    pub user_data: i16,
}
const _: () = assert!(size_of::<CharInfo>() == 0x10);
#[repr(C)]
pub struct Kern {
    pub ch0: i8,
    pub ch1: i8,
    pub offset: i8,
}
/// Font (vsdk/gr/gr_font.h) in the 64-bit build: 0x90 bytes.
#[repr(C)]
pub struct Font {
    pub filename: [c_char; 32],
    pub signature: i32,
    pub format: i32,
    pub num_chars: i32,
    pub first_ascii: i32,
    pub default_spacing: i32,
    pub height: i32,
    pub height2: i32,
    pub num_kern_pairs: i32,
    pub pixel_data_size: i32,
    pub kern_data: *mut u8,
    pub chars: *mut CharInfo,
    pub pixel_data: *mut u8,
    pub palette: *mut i32,
    pub bm_handle: i32,
    pub bm_width: i32,
    pub bm_height: i32,
    pub char_x_coords: *mut i32,
    pub char_y_coords: *mut i32,
    pub bm_bits: *mut u16,
}
const _: () = assert!(size_of::<Font>() == 0x90 && offset_of!(Font, kern_data) == 0x48);
const _: () = assert!(offset_of!(Font, bm_handle) == 0x68 && offset_of!(Font, char_x_coords) == 0x78);

// ---- The pure parts (also run by cargo test) -------------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// gr::set_clip, one axis: the part of [o, o + size) on the screen [0, max), relative to o. The C++ tests the right
/// edge with >= and the bottom edge with >; at equality both store the value already there, so one form serves both.
fn clip_axis(o: i32, size: i32, max: i32) -> (i32, i32) {
    let (mut lo, mut hi) = (0, size.wrapping_sub(1));
    let last = max.wrapping_sub(1);
    if o < 0 {
        lo = o.wrapping_neg();
    } else if o > last {
        lo = last.wrapping_sub(o);
    }
    let end = o.wrapping_add(hi);
    if end < 0 {
        hi = o.wrapping_neg();
    } else if end > last {
        hi = last.wrapping_sub(o);
    }
    (lo, hi)
}

/// gr_rect, one axis: the pixels from p over n (a negative n extends the other way), in ascending order.
fn rect_span(p: i32, n: i32) -> (i32, i32) {
    let e = if n > 0 { p.wrapping_add(n).wrapping_sub(1) } else { p.wrapping_add(n).wrapping_add(1) };
    if e < p {
        (e, p)
    } else {
        (p, e)
    }
}

/// gr_line's clipping: the line sorted top to bottom and cut to the rectangle, None when nothing is left.
fn clip_line(
    (mut x1, mut y1, mut x2, mut y2): (f32, f32, f32, f32), left: f32, top: f32, right: f32, bottom: f32,
) -> Option<(f32, f32, f32, f32)> {
    // (a0 - a1) * (b0 - b1) / (c0 - c1), in double.
    #[inline(always)]
    fn cut(a0: f32, a1: f32, b0: f32, b1: f32, c0: f32, c1: f32) -> f64 {
        (w(a0) - w(a1)) * (w(b0) - w(b1)) / (w(c0) - w(c1))
    }
    if y1 > y2 {
        core::mem::swap(&mut y1, &mut y2);
        core::mem::swap(&mut x1, &mut x2);
    }
    if y2 < top || y1 > bottom {
        return None;
    }
    if x1 < x2 {
        if x2 < left || x1 > right {
            return None;
        }
        if x1 < left {
            y1 = (cut(left, x1, y2, y1, x2, x1) + w(y1)) as f32;
            if y1 > bottom {
                return None;
            }
            x1 = left;
        }
        if x2 > right {
            y2 = (w(y2) - cut(x2, right, y2, y1, x2, x1)) as f32;
            if y2 < top {
                return None;
            }
            x2 = right;
        }
        if y1 < top {
            x1 = (cut(top, y1, x2, x1, y2, y1) + w(x1)) as f32;
            y1 = top;
        }
        if y2 > bottom {
            x2 = (w(x2) - cut(y2, bottom, x2, x1, y2, y1)) as f32;
            y2 = bottom;
        }
    } else {
        if x1 < left || x2 > right {
            return None;
        }
        if x1 > right {
            y1 = (cut(x1, right, y2, y1, x1, x2) + w(y1)) as f32;
            if y1 > bottom {
                return None;
            }
            x1 = right;
        }
        if x2 < left {
            y2 = (w(y2) - cut(left, x2, y2, y1, x1, x2)) as f32;
            if y2 < top {
                return None;
            }
            x2 = left;
        }
        if y1 < top {
            x1 = (w(x1) - cut(top, y1, x1, x2, y2, y1)) as f32;
            y1 = top;
        }
        if y2 > bottom {
            x2 = (cut(y2, bottom, x1, x2, y2, y1) + w(x2)) as f32;
            y2 = bottom;
        }
    }
    Some((x1, y1, x2, y2))
}

/// The float constant 1/255 of the binary (D27620: not the double quotient clang would fold).
const INV_255: f64 = (1.0f32 / 255.0) as f64;

fn lightened_grey(r: f32, g: f32, b: f32) -> f32 {
    let avg = (w(r) + w(g) + w(b)) * w(1.0f32 / 3.0);
    ((avg + (255.0 - avg) * w(0.6f32)) * INV_255) as f32
}

const SPACE: c_char = b' ' as c_char;
const TAB: c_char = b'\t' as c_char;
const NEWLINE: c_char = b'\n' as c_char;

unsafe fn cstrlen(s: *const c_char) -> i32 {
    let mut n = 0usize;
    while *s.add(n) != 0 {
        n += 1;
    }
    n as i32
}

/// gr_font_get_char: (glyph index or -1, width, spacing with the kern pair's offset). The kern search starts at the
/// character's first pair, stops at the first pair that is not (i, < j), and compares only ch1 after the loop.
#[inline]
unsafe fn get_char(f: *const Font, c: c_char, next: c_char) -> (i32, i32, i32) {
    let i = (c as u8 as i32).wrapping_sub((*f).first_ascii);
    if i < 0 || i >= (*f).num_chars {
        return (-1, 0, (*f).default_spacing);
    }
    let ci = (*f).chars.add(i as usize);
    let mut spacing = (*ci).spacing;
    let mut k = (*ci).kerning_entry as i32;
    if k > -1 && next != 0 && next != NEWLINE {
        let j = (next as u8 as i32).wrapping_sub((*f).first_ascii);
        if j >= 0 && j < (*f).num_chars {
            let mut kp = ((*f).kern_data as *const Kern).add(k as usize);
            let n = (*f).num_kern_pairs;
            while (*kp).ch0 as i32 == i && ((*kp).ch1 as i32) < j && k < n {
                kp = kp.add(1);
                k += 1;
            }
            if (*kp).ch1 as i32 == j {
                spacing = spacing.wrapping_add((*kp).offset as i32);
            }
        }
    }
    (i, (*ci).width, spacing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_rectangle() {
        assert_eq!(clip_axis(0, 640, 640), (0, 639));
        assert_eq!(clip_axis(-10, 100, 640), (10, 99));
        assert_eq!(clip_axis(600, 100, 640), (0, 39));
        assert_eq!(clip_axis(700, 10, 640), (-61, -61));
        assert_eq!(clip_axis(-50, 10, 640), (50, 50));
    }

    #[test]
    fn rect_spans() {
        assert_eq!(rect_span(5, 10), (5, 14));
        assert_eq!(rect_span(5, -10), (-4, 5));
        assert_eq!(rect_span(5, 0), (5, 6)); // the original's w <= 0 form
    }

    #[test]
    fn lines() {
        let c = |l| clip_line(l, 0.0, 0.0, 100.0, 100.0);
        assert_eq!(c((10.0, 20.0, 30.0, 5.0)), Some((30.0, 5.0, 10.0, 20.0)));
        assert_eq!(c((-50.0, 50.0, 50.0, 50.0)), Some((0.0, 50.0, 50.0, 50.0)));
        assert_eq!(c((50.0, -50.0, 50.0, 150.0)), Some((50.0, 0.0, 50.0, 100.0)));
        assert_eq!(c((-5.0, 0.0, -1.0, 9.0)), None);
    }

    #[test]
    fn kerning() {
        let mut chars = [
            CharInfo { spacing: 10, width: 9, pixel_data_offset: 0, kerning_entry: 0, user_data: 0 },
            CharInfo { spacing: 6, width: 5, pixel_data_offset: 0, kerning_entry: -1, user_data: 0 },
        ];
        // Pairs (0, 0, +1), (0, 1, -3) and one the search stops on.
        let mut kern: [u8; 9] = [0, 0, 1, 0, 1, 0xfd, 1, 0, 0];
        let mut f: Font = unsafe { core::mem::zeroed() };
        f.num_chars = 2;
        f.first_ascii = 'A' as i32;
        f.default_spacing = 4;
        f.num_kern_pairs = 2;
        f.chars = chars.as_mut_ptr();
        f.kern_data = kern.as_mut_ptr();
        let g = |c: u8, n: u8| unsafe { get_char(&f, c as c_char, n as c_char) };
        assert_eq!(g(b'A', b'B'), (0, 9, 7));
        assert_eq!(g(b'A', b'A'), (0, 9, 11));
        assert_eq!(g(b'A', 0), (0, 9, 10));
        assert_eq!(g(b'B', b'A'), (1, 5, 6));
        assert_eq!(g(b'z', b'A'), (-1, 0, 4));
    }

    #[test]
    fn grey() {
        assert!((lightened_grey(255.0, 255.0, 255.0) - 1.0).abs() < 1e-6); // the float constants are not exact inverses
        assert!((lightened_grey(0.0, 0.0, 0.0) - 0.6).abs() < 1e-6);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
    use super::*;
    use crate::glue::cvtt;
    use core::ffi::{c_int, c_void};
    use core::mem::MaybeUninit;
    use core::ptr::{addr_of, addr_of_mut, null_mut};


    const GR_CENTER_X: i32 = 0x8000;
    const MAX_FONTS: i32 = 6;
    const FONT_FORMAT_ALPHA4: i32 = 0xf;
    const FONT_FORMAT_RGB16: i32 = 0x0f0f_0f0f;
    const FONT_FORMAT_PAL8: i32 = -0x10;
    const DASH: c_char = b'-' as c_char;
    // The console's argument types (vsdk/os/console.h).
    const ARG_NONE: u32 = 0x01;
    const ARG_FLOAT: u32 = 0x10;
    const ARG_TRUE: u32 = 0x40;
    const ARG_FALSE: u32 = 0x80;
    const VERTEX_0: Vertex = Vertex {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        sx: 0.0,
        sy: 0.0,
        sw: 0.0,
        codes: 0,
        flags: 0,
        has: 0,
        index: 0,
        u: 0.0,
        v: 0.0,
        u2: 0.0,
        v2: 0.0,
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    extern "C" {
        // The units' data.
        static mut gr_screen: Screen;
        static mut Gr_alpha_fog_ratio: f32;
        static mut Gr_level_fog_multiplier: f32;
        static mut gr_fade_level: f32;
        static mut gr_gamma: f32;
        static mut gr_gamma_percent: i32;
        static mut gr_color_gamma_lut: [f32; 256];
        static mut gr_fade_duration: f32;
        static mut gr_fade_time: f32;
        static mut gr_gamma_ramp: [i32; 256];
        static gr_antialias_enabled: u8;
        static mut gr_initialized: u8;
        static mut Gr_show_stats: i32;
        static mut cmd_antialiasing_on: u8;
        static mut gr_fade_state: i32;
        static mut gr_zbuffer_enabled: u8;
        static mut gr_fullscreen_rect: [i32; 4];
        static gr_rect_mode: u32;
        static mut gr_fonts: [Font; MAX_FONTS as usize];
        static mut gr_num_fonts: i32;
        static mut gr_current_font: *mut Font;
        static mut gr_default_font: *mut Font;
        static mut gr_text_pos_x: i32;
        static mut gr_text_pos_y: i32;
        // Other units' data.
        static mut exp_ws_clip_shifted: i32;
        static reported_frametime: f32;
        static d3d_fog_mode: i32;
        static localize_french_punct: i32;
        static calling_a_command_function: i32;
        static doing_help_for_comand: i32;
        static checking_status_for_command: i32;
        static arg_type: u32;
        static command_argument_float: f32;

        // The C runtime.
        fn pow(x: f64, y: f64) -> f64;
        fn sinf(x: f32) -> f32;
        fn cosf(x: f32) -> f32;

        // The OpenGL slot of the back end (modern/rust_gr2d.cpp).
        #[link_name = "_Z14gr_opengl_initP6HWND__"] fn gr2d_cb_gl_init(hwnd: *mut c_void);
        #[link_name = "_Z15gr_opengl_closev"] fn gr2d_cb_gl_close();
        #[link_name = "_Z14gr_opengl_flipv"] fn gr2d_cb_gl_flip();
        #[link_name = "_Z15gr_opengl_clearv"] fn gr2d_cb_gl_clear();
        #[link_name = "_Z23gr_opengl_zbuffer_clearv"] fn gr2d_cb_gl_zbuffer_clear();
        #[link_name = "_Z22gr_opengl_set_viewportv"] fn gr2d_cb_gl_set_viewport();
        #[link_name = "_Z19gr_opengl_set_colorv"] fn gr2d_cb_gl_set_color();
        #[link_name = "_Z17gr_opengl_page_inii"] fn gr2d_cb_gl_page_in(bm: i32, stage: i32);
        #[link_name = "_Z28gr_opengl_mark_texture_dirtyi"] fn gr2d_cb_gl_mark_texture_dirty(bm: i32);
        #[link_name = "_Z22gr_opengl_tcache_flushv"] fn gr2d_cb_gl_tcache_flush();
        #[link_name = "_Z21gr_opengl_tcache_freei"] fn gr2d_cb_gl_tcache_free(bm: i32);
        #[link_name = "_Z17gr_opengl_set_fogi"] fn gr2d_cb_gl_set_fog(set_range: i32);
        fn gr2d_cb_gl_set_antialias(on: u8);
        #[link_name = "_Z16gr_opengl_bitmapiiiiiiiiiN2gr4ModeE"] fn gr2d_cb_gl_bitmap(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
        #[link_name = "_Z14gr_opengl_lineffffN2gr4ModeE"] fn gr2d_cb_gl_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
        #[link_name = "_Z17gr_opengl_tmapperiPP9gr_vertexN2gr4ModeE"] fn gr2d_cb_gl_tmapper(nv: i32, verts: *mut *mut Vertex, mode: u32);
        #[link_name = "_Z25gr_opengl_read_backbufferiiiiPh"] fn gr2d_cb_gl_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32;

        // The Direct3D and Glide branches.
        fn gr2d_cb_other_init(hwnd: *mut c_void);
        fn gr2d_cb_other_deactivate();
        fn gr2d_cb_other_close();
        fn gr2d_cb_other_flip();
        fn gr2d_cb_other_clear();
        fn gr2d_cb_other_zbuffer_clear();
        fn gr2d_cb_other_set_viewport();
        fn gr2d_cb_other_set_color();
        fn gr2d_cb_other_set_gamma();
        fn gr2d_cb_other_page_in(bm: i32, flags: i32);
        fn gr2d_cb_other_mark_texture_dirty(bm: i32);
        fn gr2d_cb_other_tcache_flush();
        fn gr2d_cb_other_tcache_free(bm: i32);
        fn gr2d_cb_other_set_fog(set_range: i32);
        fn gr2d_cb_other_set_antialias(on: u8);
        fn gr2d_cb_other_set_alpha_test(enable: u8);
        fn gr2d_cb_other_bitmap(
            bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32,
        );
        fn gr2d_cb_other_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
        fn gr2d_cb_other_tmapper(nv: i32, verts: *mut *mut Vertex, mode: u32);
        fn gr2d_cb_other_tmapper_multipass(nv: i32, verts: *mut *mut MultipassVertex, npasses: i32, passes: *mut Pass);
        fn gr2d_cb_other_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32;
        fn gr2d_cb_other_is_mode_supported(mode: *mut u32) -> u8;
        fn gr2d_cb_other_get_video_memory_mb() -> i32;

        // Other C++.
        #[link_name = "rs_bitmaps_get_dimensions"] fn gr2d_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
        fn gr2d_cb_bm_create(format: i32, w: i32, h: i32, bits: *mut u16) -> i32;
        #[link_name = "rs_gr3d_buf_flush"] fn gr2d_cb_poly_buffer_flush();
        #[link_name = "rs_gr3d_scale_by_far_clip"] fn gr2d_cb_scale_by_far_clip(f: f32) -> f32;
        fn gr2d_cb_font_read_file(name: *const c_char, f: *mut Font) -> u8;
        #[link_name = "_Z14exp_font_hiresP4Font"] fn gr2d_cb_font_hires(f: *mut Font);
        fn gr2d_cb_new_u16(n: i32) -> *mut u16;
        fn gr2d_cb_new_int(n: i32) -> *mut i32;
        #[link_name = "rs_allocators_delete"] fn gr2d_cb_delete(p: *mut c_void);
        #[link_name = "rs_console_saves_process_command"] fn gr2d_cb_process_command(arg_types: c_int);
        fn gr2d_cb_print_to_console(text: *const c_char);
        fn gr2d_cb_cmd_help_float(cmd: *const c_char, var: *const c_char);
        fn gr2d_cb_cmd_status_float(cmd: *const c_char, v: f32);
        fn gr2d_cb_cmd_help_bool(cmd: *const c_char, var: *const c_char);
        fn gr2d_cb_cmd_status_bool(cmd: *const c_char, v: i32);
        fn gr2d_cb_dualhead_env() -> u8;
        // Fatal errors (VSDK_ERROR: for (;;) DebugError): 0 window mode, 1 too many fonts, 2 font too big.
        fn gr2d_cb_error(which: i32) -> !;

        // gr_init's window calls.
        fn gr2d_cb_modern_window(hwnd: *mut c_void) -> u8;
        fn gr2d_cb_adjust_window_rect(rect: *mut [i32; 4]);
        fn gr2d_cb_work_area(rect: *mut [i32; 4]);
        fn gr2d_cb_show_window(hwnd: *mut c_void);
        fn gr2d_cb_set_window_style(hwnd: *mut c_void, ex: u8, style: u32);
        fn gr2d_cb_set_window_pos(hwnd: *mut c_void, topmost: u8, x: i32, y: i32, w: i32, h: i32, flags: u32);
        fn gr2d_cb_activate_window(hwnd: *mut c_void);
        fn gr2d_cb_screen_metric(height: u8) -> i32;
    }

    #[inline(always)]
    unsafe fn scr() -> *mut Screen {
        addr_of_mut!(gr_screen)
    }
    #[inline(always)]
    unsafe fn gl() -> bool {
        (*scr()).mode == GR_OPENGL
    }
    #[inline(always)]
    unsafe fn count_n(i: usize, n: u64) {
        *(addr_of_mut!(rs_gr2d_counters) as *mut u64).add(i) += n;
    }

    // ---- console commands --------------------------------------------------------------------------------------------

    unsafe fn cmd_float(var: *mut f32, cmd: *const c_char, name: *const c_char) {
        if calling_a_command_function != 0 {
            gr2d_cb_process_command(ARG_FLOAT as c_int); console_stop!();
            *var = command_argument_float;
        }
        if doing_help_for_comand != 0 {
            gr2d_cb_cmd_help_float(cmd, name);
        }
        if checking_status_for_command != 0 {
            gr2d_cb_cmd_status_float(cmd, *var);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_cmd_level_fog() {
        count(C_CMD_LEVEL_FOG);
        cmd_float(addr_of_mut!(Gr_level_fog_multiplier), c"level_fog".as_ptr(), c"Gr_level_fog_multiplier".as_ptr());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_cmd_alpha_fog() {
        count(C_CMD_ALPHA_FOG);
        cmd_float(addr_of_mut!(Gr_alpha_fog_ratio), c"alpha_fog".as_ptr(), c"Gr_alpha_fog_ratio".as_ptr());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_cmd_gr_show_stats() {
        count(C_CMD_GR_SHOW_STATS);
        if calling_a_command_function != 0 {
            gr2d_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as c_int); console_stop!();
            if arg_type & ARG_TRUE != 0 {
                Gr_show_stats = 1;
            } else if arg_type & ARG_FALSE != 0 {
                Gr_show_stats = 0;
            } else if arg_type & ARG_NONE != 0 {
                Gr_show_stats ^= 1;
            }
        }
        if doing_help_for_comand != 0 {
            gr2d_cb_cmd_help_bool(c"gr_show_stats".as_ptr(), c"Gr_show_stats".as_ptr());
        }
        if checking_status_for_command != 0 {
            gr2d_cb_cmd_status_bool(c"gr_show_stats".as_ptr(), Gr_show_stats);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_cmd_antialiasing() {
        count(C_CMD_ANTIALIASING);
        if gr_antialias_enabled != 0 {
            rs_gr2d_set_antialias((cmd_antialiasing_on == 0) as u8);
            cmd_antialiasing_on = (cmd_antialiasing_on == 0) as u8;
            gr2d_cb_print_to_console(c"antialiasing toggled!".as_ptr());
        } else {
            gr2d_cb_print_to_console(c"antialiasing not supported on this card.".as_ptr());
        }
    }

    // ---- init --------------------------------------------------------------------------------------------------------

    const WS_CAPTION: u32 = 0x00c0_0000;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_EX_TRANSPARENT: u32 = 0x20;
    const SWP_SHOWWINDOW: u32 = 0x40;

    unsafe fn desktop_aspect() -> f32 {
        let cx = gr2d_cb_screen_metric(0) as f32;
        let cy = gr2d_cb_screen_metric(1) as f32;
        (w(cx) / w(cy)) as f32
    }
    unsafe fn game_aspect() -> f32 {
        (w((*scr()).max_w as f32) / w((*scr()).max_h as f32)) as f32
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_init(
        width: i32, height: i32, mode: i32, window_mode: i32, hwnd: *mut c_void, far_z: f32, vsync: u8,
    ) -> i32 {
        count(C_INIT);
        let s = scr();
        core::ptr::write_bytes(s, 0, 1);
        (*s).max_w = width;
        (*s).max_h = height;
        (*s).mode = mode;
        (*s).window_mode = window_mode;
        (*s).aspect = 1.0;
        (*s).clip_width = width;
        (*s).clip_height = height;
        (*s).clip_right = width.wrapping_sub(1);
        (*s).clip_bottom = height.wrapping_sub(1);
        (*s).far_zvalue = far_z;
        (*s).current_bitmap = -1;
        (*s).current_bitmap_2 = -1;
        (*s).vsync = vsync;
        rs_gr2d_check_dual_monitors();

        let aspect: f32 = match window_mode {
            200 => {
                if gr2d_cb_modern_window(hwnd) != 0 {
                    // MODERN_BUILD without SummonerFix: the host's output window, and the game's own aspect.
                    game_aspect()
                } else {
                    let mut rect = [0, 0, (*s).max_w, (*s).max_h]; // left, top, right, bottom
                    let mut work = [0i32; 4];
                    gr2d_cb_adjust_window_rect(&mut rect);
                    gr2d_cb_work_area(&mut work);
                    let span = work[2].wrapping_sub(work[0]).wrapping_sub(rect[2]).wrapping_add(rect[0]);
                    let x = (span / 2).wrapping_add(work[0]).max(work[0]);
                    let ww = rect[2].wrapping_sub(rect[0]);
                    let wh = rect[3].wrapping_sub(rect[1]);
                    gr2d_cb_show_window(hwnd);
                    gr2d_cb_set_window_style(hwnd, 0, WS_CAPTION);
                    gr2d_cb_set_window_style(hwnd, 1, 0);
                    gr2d_cb_set_window_pos(hwnd, 0, x, work[1], ww, wh, SWP_SHOWWINDOW);
                    gr2d_cb_activate_window(hwnd);
                    desktop_aspect()
                }
            }
            201 => {
                gr2d_cb_set_window_style(hwnd, 1, if mode == GR_GLIDE { WS_EX_TRANSPARENT } else { 0 });
                gr2d_cb_set_window_style(hwnd, 0, WS_POPUP);
                gr2d_cb_show_window(hwnd);
                let cx = gr2d_cb_screen_metric(0);
                let cy = gr2d_cb_screen_metric(1);
                gr2d_cb_set_window_pos(hwnd, 1, 0, 0, cx, cy, 0);
                gr2d_cb_activate_window(hwnd);
                gr_fullscreen_rect = [0, 0, (*s).max_w.wrapping_sub(1), (*s).max_h.wrapping_sub(1)];
                game_aspect()
            }
            202 => desktop_aspect(),
            _ => gr2d_cb_error(0),
        };
        (*s).aspect = (w(aspect) * 0.75) as f32;

        if gl() {
            gr2d_cb_gl_init(hwnd);
        } else {
            gr2d_cb_other_init(hwnd);
        }
        rs_gr2d_set_fog(0, 0, 0, 0, -1.0, -1.0);
        rs_gr2d_set_gamma(gr_gamma);
        gr_initialized = 1;
        rs_gr2d_reset_clip();
        rs_gr2d_clear();
        if !hwnd.is_null() {
            rs_gr2d_flip();
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_check_dual_monitors() {
        count(C_CHECK_DUAL_MONITORS);
        if (*scr()).window_mode == 201 {
            (*scr()).dual_monitors = gr2d_cb_dualhead_env();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_vsync(on: u8) {
        count(C_SET_VSYNC);
        (*scr()).vsync = on;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_screen_width() -> i32 {
        count(C_SCREEN_WIDTH);
        (*scr()).max_w
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_screen_height() -> i32 {
        count(C_SCREEN_HEIGHT);
        (*scr()).max_h
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_deactivate() {
        count(C_DEACTIVATE);
        if gr_initialized != 0 && (*scr()).mode == GR_GLIDE {
            gr2d_cb_other_deactivate();
        }
    }

    // ---- fades -------------------------------------------------------------------------------------------------------

    unsafe fn start_fade(state: i32, ms: i32, level_now: f32) {
        if ms <= 0 {
            gr_fade_state = 0;
            gr_fade_level = level_now;
            return;
        }
        gr_fade_state = state;
        gr_fade_time = 0.0;
        gr_fade_duration = (ms as f64 * w(0.001f32)) as f32;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_fade_out(ms: i32) {
        count(C_FADE_OUT);
        start_fade(2, ms, 1.0);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_fade_in(ms: i32) {
        count(C_FADE_IN);
        start_fade(1, ms, -1.0);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_fade_level() -> f32 {
        count(C_GET_FADE_LEVEL);
        if gr_fade_level < 0.0 {
            return 0.0;
        }
        gr_fade_level
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_draw_fade() {
        count(C_DRAW_FADE);
        if gr_fade_state != 0 {
            gr_fade_time = (w(gr_fade_time) + w(reported_frametime)) as f32;
            if gr_fade_time <= gr_fade_duration {
                gr_fade_level = (w(gr_fade_time) / w(gr_fade_duration)) as f32;
                if gr_fade_state == 1 {
                    gr_fade_level = (1.0 - w(gr_fade_level)) as f32;
                }
            } else {
                gr_fade_level = if gr_fade_state == 1 { -1.0 } else { 1.0 };
                gr_fade_state = 0;
            }
        }
        if gr_fade_level >= 0.0 {
            // Twice, as the C++: the second changes nothing unless the alpha is outside 0..255 (then the stored byte
            // differs from the argument and the back end hears of it again).
            let alpha = cvtt(w(gr_fade_level) * 255.0);
            set_color(0, 0, 0, alpha);
            set_color(0, 0, 0, alpha);
            set_clip(0, 0, (*scr()).max_w, (*scr()).max_h);
            rect(0, 0, (*scr()).max_w, (*scr()).max_h, gr_rect_mode, 1.0);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_close() {
        count(C_CLOSE);
        if gl() {
            gr2d_cb_gl_close();
        } else {
            gr2d_cb_other_close();
        }
        rs_gr2d_close_fonts();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_color_set(c: *mut Color, r: i32, g: i32, b: i32, a: i32) {
        count(C_COLOR_SET);
        *c = Color { r: r as u8, g: g as u8, b: b as u8, a: a as u8 };
    }

    // ---- clipping ----------------------------------------------------------------------------------------------------

    unsafe fn set_clip(x: i32, y: i32, width: i32, height: i32) {
        count(C_SET_CLIP);
        exp_ws_clip_shifted = 0; // FIXED_BUILD: widescreen; gr::ui_set_clip sets it again
        let s = scr();
        (*s).offset_x = x;
        (*s).offset_y = y;
        let (l, r) = clip_axis(x, width, (*s).max_w);
        let (t, b) = clip_axis(y, height, (*s).max_h);
        (*s).clip_left = l;
        (*s).clip_right = r;
        (*s).clip_top = t;
        (*s).clip_bottom = b;
        (*s).clip_width = r.wrapping_sub(l).wrapping_add(1);
        (*s).clip_height = b.wrapping_sub(t).wrapping_add(1);
        if gl() {
            gr2d_cb_gl_set_viewport();
        } else {
            gr2d_cb_other_set_viewport();
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_clip(x: i32, y: i32, width: i32, height: i32) {
        set_clip(x, y, width, height);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_aspect() -> f32 {
        count(C_GET_ASPECT);
        (*scr()).aspect
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_clip(x: *mut i32, y: *mut i32, width: *mut i32, height: *mut i32) {
        count(C_GET_CLIP);
        let s = scr();
        *x = (*s).offset_x;
        *y = (*s).offset_y;
        *width = (*s).clip_width;
        *height = (*s).clip_height;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_reset_clip() {
        count(C_RESET_CLIP);
        set_clip(0, 0, (*scr()).max_w, (*scr()).max_h);
    }

    // ---- frame -------------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_clear() {
        count(C_CLEAR);
        if gl() {
            gr2d_cb_gl_clear();
        } else {
            gr2d_cb_other_clear();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_page_in(bm: i32, flags: i32) {
        count(C_PAGE_IN);
        if gl() {
            gr2d_cb_gl_page_in(bm, 0);
        } else {
            gr2d_cb_other_page_in(bm, flags);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_flip() {
        count(C_FLIP);
        gr2d_cb_poly_buffer_flush();
        rs_gr2d_reset_clip();
        rs_gr2d_draw_fade();
        if gl() {
            gr2d_cb_gl_flip();
        } else {
            gr2d_cb_other_flip();
        }
        crate::look::frame_done(); // [Display] CompareKey (round 22)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_zbuffer_clear(enable: u8) {
        count(C_ZBUFFER_CLEAR);
        if enable != 0 {
            gr_zbuffer_enabled = 1;
            if gl() {
                gr2d_cb_gl_zbuffer_clear();
            } else {
                gr2d_cb_other_zbuffer_clear();
            }
        } else {
            gr_zbuffer_enabled = 0;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_gamma(gamma: f32) {
        count(C_SET_GAMMA);
        gr_gamma = gamma;
        gr_gamma_percent = cvtt(w(gamma) * 100.0);
        let inv = (1.0 / w(gamma)) as f32;
        let ramp = addr_of_mut!(gr_gamma_ramp) as *mut i32;
        for i in 0..256usize {
            *ramp.add(i) = cvtt(pow(i as f64 * INV_255, w(inv)) * 255.0).clamp(0, 255);
        }
        // The colour table is the identity (the C++ clamps i to 0..255): no gamma is applied to it.
        let lut = addr_of_mut!(gr_color_gamma_lut) as *mut f32;
        for i in 0..256usize {
            *lut.add(i) = i as f32;
        }
        if !gl() {
            gr2d_cb_other_set_gamma(); // OpenGL has none
        }
    }

    // ---- state -------------------------------------------------------------------------------------------------------

    #[inline]
    unsafe fn set_color(r: i32, g: i32, b: i32, a: i32) {
        count(C_SET_COLOR);
        let c = addr_of_mut!((*scr()).current_color);
        if r == (*c).r as i32 && g == (*c).g as i32 && b == (*c).b as i32 && a == (*c).a as i32 {
            return;
        }
        *c = Color { r: r as u8, g: g as u8, b: b as u8, a: a as u8 };
        if gl() {
            gr2d_cb_gl_set_color();
        } else {
            gr2d_cb_other_set_color();
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_color(r: i32, g: i32, b: i32, a: i32) {
        set_color(r, g, b, a);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_color_ptr(c: *const Color) {
        count(C_SET_COLOR_PTR);
        let c = *c;
        set_color(c.r as i32, c.g as i32, c.b as i32, c.a as i32);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_alpha(a: i32) {
        count(C_SET_ALPHA);
        (*scr()).current_color.a = a as u8;
    }

    #[inline]
    unsafe fn set_texture(bm: i32, bm2: i32) {
        count(C_SET_TEXTURE);
        (*scr()).current_bitmap = bm;
        (*scr()).current_bitmap_2 = bm2;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_texture(bm: i32, bm2: i32) {
        set_texture(bm, bm2);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_mark_texture_dirty(bm: i32) {
        count(C_MARK_TEXTURE_DIRTY);
        if gl() {
            gr2d_cb_gl_mark_texture_dirty(bm);
        } else {
            gr2d_cb_other_mark_texture_dirty(bm);
        }
    }

    // ---- 2D drawing --------------------------------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_bitmap(bm: i32, x: i32, y: i32, dw: i32, dh: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32) {
        if gl() {
            gr2d_cb_gl_bitmap(bm, x, y, dw, dh, sx, sy, sw, sh, mode);
        } else {
            gr2d_cb_other_bitmap(bm, x, y, dw, dh, sx, sy, sw, sh, mode);
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn bitmap_ex(bm: i32, x: i32, y: i32, width: i32, height: i32, mut sx: i32, mut sy: i32, mode: u32) {
        count(C_BITMAP_EX);
        let (mut dx1, mut dx2) = (x, x.wrapping_add(width).wrapping_sub(1));
        let (mut dy1, mut dy2) = (y, y.wrapping_add(height).wrapping_sub(1));
        let (mut bw, mut bh) = (0, 0);
        gr2d_cb_bm_get_dimensions(bm, &mut bw, &mut bh);
        let s = scr();
        loop {
            let mut reclip = false;
            if dx1 > (*s).clip_right || dx2 < (*s).clip_left {
                return;
            }
            if dy1 > (*s).clip_bottom || dy2 < (*s).clip_top {
                return;
            }
            if dx1 < (*s).clip_left {
                sx = sx.wrapping_add((*s).clip_left.wrapping_sub(dx1));
                dx1 = (*s).clip_left;
            }
            if dy1 < (*s).clip_top {
                sy = sy.wrapping_add((*s).clip_top.wrapping_sub(dy1));
                dy1 = (*s).clip_top;
            }
            dx2 = dx2.min((*s).clip_right);
            dy2 = dy2.min((*s).clip_bottom);
            if sx < 0 {
                dx1 = dx1.wrapping_sub(sx);
                sx = 0;
                reclip = true;
            }
            if sy < 0 {
                dy1 = dy1.wrapping_sub(sy);
                sy = 0;
                reclip = true;
            }
            let mut pw = dx2.wrapping_sub(dx1).wrapping_add(1);
            let mut ph = dy2.wrapping_sub(dy1).wrapping_add(1);
            if sx.wrapping_add(pw) > bw {
                pw = bw.wrapping_sub(sx);
                dx2 = dx1.wrapping_add(pw).wrapping_sub(1);
            }
            if sy.wrapping_add(ph) > bh {
                ph = bh.wrapping_sub(sy);
                dy2 = dy1.wrapping_add(ph).wrapping_sub(1);
            }
            if pw < 1 || ph < 1 {
                return;
            }
            if !reclip {
                break;
            }
        }
        let (dw, dh) = (dx2.wrapping_sub(dx1).wrapping_add(1), dy2.wrapping_sub(dy1).wrapping_add(1));
        draw_bitmap(bm, dx1, dy1, dw, dh, sx, sy, dw, dh, mode);
    }
    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_gr2d_bitmap_ex(
        bm: i32, x: i32, y: i32, width: i32, height: i32, sx: i32, sy: i32, mode: u32,
    ) {
        bitmap_ex(bm, x, y, width, height, sx, sy, mode);
    }

    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_gr2d_bitmap_stretched(
        bm: i32, x: i32, y: i32, width: i32, height: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32,
    ) {
        count(C_BITMAP_STRETCHED);
        draw_bitmap(bm, x, y, width, height, sx, sy, sw, sh, mode);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_bitmap(bm: i32, x: i32, y: i32, mode: u32) {
        count(C_BITMAP);
        let (mut bw, mut bh) = (0, 0);
        gr2d_cb_bm_get_dimensions(bm, &mut bw, &mut bh);
        if bw == 0 {
            return;
        }
        let s = scr();
        let (mut dx1, mut dx2) = (x, x.wrapping_add(bw).wrapping_sub(1));
        let (mut dy1, mut dy2) = (y, y.wrapping_add(bh).wrapping_sub(1));
        let (mut sx, mut sy) = (0, 0);
        if dx1 > (*s).clip_right || dx2 < (*s).clip_left {
            return;
        }
        if dy1 > (*s).clip_bottom || dy2 < (*s).clip_top {
            return;
        }
        if dx1 < (*s).clip_left {
            sx = (*s).clip_left.wrapping_sub(dx1);
            dx1 = (*s).clip_left;
        }
        if dy1 < (*s).clip_top {
            sy = (*s).clip_top.wrapping_sub(dy1);
            dy1 = (*s).clip_top;
        }
        dx2 = dx2.min((*s).clip_right);
        dy2 = dy2.min((*s).clip_bottom);
        if sx < 0 || sy < 0 || sx >= bw || sy >= bh {
            return;
        }
        let (dw, dh) = (dx2.wrapping_sub(dx1).wrapping_add(1), dy2.wrapping_sub(dy1).wrapping_add(1));
        draw_bitmap(bm, dx1, dy1, dw, dh, sx, sy, dw, dh, mode);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_bitmap_float(bm: i32, x: f32, y: f32, scale: f32, angle: f32, mode: u32) {
        count(C_BITMAP_FLOAT);
        set_texture(bm, -1);
        // z: never written by the original, read by the back end's depth; 1e-30 gives the depth its stale values gave
        // (the settled value: gr.cpp, notes). The other fields not set here are not read (no colour flags, one texture).
        let mut verts = [Vertex { z: 1e-30, ..VERTEX_0 }; 4];
        let sa = w(sinf(angle));
        let ca = w(cosf(angle));
        let (mut bw, mut bh) = (0, 0);
        gr2d_cb_bm_get_dimensions(bm, &mut bw, &mut bh);
        let hw = w((bw as f64 * w(scale) * 0.5) as f32);
        let hh = w((bh as f64 * w(scale) * 0.5) as f32);
        let hs = w((hh * sa) as f32);
        let wc = w((hw * ca) as f32);
        let (x, y) = (w(x), w(y));
        let corner = |sx: f64, sy: f64, u: f32, v: f32, vert: &mut Vertex| {
            vert.sw = 1.0;
            vert.u = u;
            vert.v = v;
            vert.has = 1;
            vert.sx = (sx + x) as f32;
            vert.sy = (sy + y) as f32;
        };
        corner(hs - wc, -(hw * sa) - hh * ca, 0.0, 0.0, &mut verts[0]);
        corner(wc + hs, hw * sa - hh * ca, 1.0, 0.0, &mut verts[1]);
        corner(wc - hs, hh * ca + hw * sa, 1.0, 1.0, &mut verts[2]);
        corner(-wc - hs, hh * ca - hw * sa, 0.0, 1.0, &mut verts[3]);
        let p = verts.as_mut_ptr();
        let mut vlist = [p.add(3), p.add(2), p.add(1), p];
        tmapper(4, vlist.as_mut_ptr(), mode);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) {
        count(C_LINE);
        let s = scr();
        let (left, right) = ((*s).clip_left as f32, (*s).clip_right as f32);
        let (top, bottom) = ((*s).clip_top as f32, (*s).clip_bottom as f32);
        if let Some((x1, y1, x2, y2)) = clip_line((x1, y1, x2, y2), left, top, right, bottom) {
            if gl() {
                gr2d_cb_gl_line(x1, y1, x2, y2, mode);
            } else {
                gr2d_cb_other_line(x1, y1, x2, y2, mode);
            }
        }
    }

    unsafe fn rect(x: i32, y: i32, width: i32, height: i32, mode: u32, z: f32) {
        count(C_RECT);
        let s = scr();
        let (mut x1, mut x2) = rect_span(x, width);
        let (mut y1, mut y2) = rect_span(y, height);
        if x1 > (*s).clip_right || x2 < (*s).clip_left {
            return;
        }
        if y1 > (*s).clip_bottom || y2 < (*s).clip_top {
            return;
        }
        x1 = x1.max((*s).clip_left);
        y1 = y1.max((*s).clip_top);
        x2 = x2.min((*s).clip_right);
        y2 = y2.min((*s).clip_bottom);
        let l = (*s).offset_x.wrapping_add(x1) as f32;
        let t = (*s).offset_y.wrapping_add(y1) as f32;
        let r = (*s).offset_x.wrapping_add(x2).wrapping_add(1) as f32;
        let b = (*s).offset_y.wrapping_add(y2).wrapping_add(1) as f32;
        let v = |sx: f32, sy: f32| Vertex { sx, sy, sw: z, ..VERTEX_0 };
        let mut verts = [v(l, t), v(r, t), v(r, b), v(l, b)];
        let p = verts.as_mut_ptr();
        let mut vlist = [p, p.add(1), p.add(2), p.add(3)];
        tmapper(4, vlist.as_mut_ptr(), mode);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_rect(x: i32, y: i32, width: i32, height: i32, mode: u32, z: f32) {
        rect(x, y, width, height, mode, z);
    }

    // ---- capabilities ------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_is_mode_supported(mode: *mut u32) -> u8 {
        count(C_IS_MODE_SUPPORTED);
        if gl() {
            return 1;
        }
        gr2d_cb_other_is_mode_supported(mode)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_video_memory_mb() -> i32 {
        count(C_GET_VIDEO_MEMORY_MB);
        if gl() {
            return 64; // FIXED_BUILD: K64 OpenGLTextures (the original: 8)
        }
        gr2d_cb_other_get_video_memory_mb()
    }

    // ---- polygons ----------------------------------------------------------------------------------------------------

    #[inline]
    unsafe fn tmapper(nv: i32, verts: *mut *mut Vertex, mode: u32) {
        count(C_TMAPPER);
        if gl() {
            gr2d_cb_gl_tmapper(nv, verts, mode);
        } else {
            gr2d_cb_other_tmapper(nv, verts, mode);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_tmapper(nv: i32, verts: *mut *mut Vertex, mode: u32) {
        tmapper(nv, verts, mode);
    }

    const MULTIPASS_MAX: usize = 256;

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_tmapper_multipass(
        nv: i32, verts: *mut *mut MultipassVertex, npasses: i32, passes: *mut Pass,
    ) {
        count(C_TMAPPER_MULTIPASS);
        let screen_mode = (*scr()).mode;
        if screen_mode == GR_DIRECT3D || screen_mode == GR_GLIDE {
            gr2d_cb_other_tmapper_multipass(nv, verts, npasses, passes);
            return;
        }
        let mut nv = nv;
        if nv > 32 {
            count(E_MULTIPASS_OVERFLOW);
            nv = nv.min(MULTIPASS_MAX as i32);
        }
        let n = nv.max(0) as usize;
        let mut room = MaybeUninit::<[*mut Vertex; MULTIPASS_MAX]>::uninit();
        let vlist = room.as_mut_ptr() as *mut *mut Vertex;
        for i in 0..n {
            *vlist.add(i) = (**verts.add(i)).v;
        }
        for p in 0..npasses.max(0) as usize {
            let pass = &*passes.add(p);
            let given = |i: usize| (addr_of!((**verts.add(i)).pass) as *const PassVertex).add(p);
            for i in 0..n {
                (**vlist.add(i)).has = 0;
            }
            if pass.enabled != 0 {
                for i in 0..n {
                    let (d, s) = (*vlist.add(i), given(i));
                    (*d).u = (*s).u;
                    (*d).v = (*s).v;
                    (*d).has |= 1;
                }
            }
            let alpha = if pass.vertex_alpha != 0 {
                for i in 0..n {
                    let d = *vlist.add(i);
                    (*d).a = (*given(i)).a;
                    (*d).has |= 8;
                }
                0xff
            } else {
                pass.a as i32
            };
            if pass.vertex_color != 0 {
                for i in 0..n {
                    let (d, s) = (*vlist.add(i), given(i));
                    (*d).r = (*s).r;
                    (*d).g = (*s).g;
                    (*d).b = (*s).b;
                    (*d).has |= 4;
                }
                set_color(0xff, 0xff, 0xff, alpha);
            } else {
                set_color(pass.r as i32, pass.g as i32, pass.b as i32, alpha);
            }
            set_texture(pass.bitmap, -1);
            if gl() {
                gr2d_cb_gl_tmapper(nv, vlist, pass.mode);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_noop_507d20(_flags: i32) {
        count(C_NOOP_507D20);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_read_backbuffer(x: i32, y: i32, width: i32, height: i32, buf: *mut c_void) -> i32 {
        count(C_READ_BACKBUFFER);
        if gl() {
            return gr2d_cb_gl_read_backbuffer(x, y, width, height, buf);
        }
        gr2d_cb_other_read_backbuffer(x, y, width, height, buf)
    }

    // ---- fog and tint ------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_fog(enable: u8, r: i32, g: i32, b: i32, near_dist: f32, far_dist: f32) {
        count(C_SET_FOG);
        let s = scr();
        rs_gr2d_color_set(addr_of_mut!((*s).fog_color), r, g, b, 0xff);
        (*s).fog_enabled = enable;
        let mut near_dist = near_dist;
        if enable != 0 {
            let lim = ((if (*s).mode == GR_GLIDE { 0.25 } else { 0.5 }) * w(far_dist)) as f32;
            if lim < near_dist {
                near_dist = lim;
            }
            if near_dist >= 0.0 && far_dist >= near_dist {
                (*s).fog_near = near_dist;
                (*s).fog_far = (w(Gr_level_fog_multiplier) * w(far_dist)) as f32;
                let ratio = w(Gr_alpha_fog_ratio);
                let alpha_near = ((1.0 - ratio) * w(near_dist) + ratio * w(far_dist)) as f32;
                (*s).fog_alpha_near = gr2d_cb_scale_by_far_clip(alpha_near);
                (*s).fog_alpha_far = gr2d_cb_scale_by_far_clip(far_dist);
                let range = (w((*s).fog_alpha_far) - w((*s).fog_alpha_near)) as f32;
                (*s).fog_alpha_inv_range = (1.0 / w(range)) as f32;
                if d3d_fog_mode == 3 {
                    (*s).fog_z_near = gr2d_cb_scale_by_far_clip(near_dist);
                    (*s).fog_z_far = gr2d_cb_scale_by_far_clip((*s).fog_far);
                    (*s).fog_z_inv_range = (1.0 / (w((*s).fog_z_far) - w((*s).fog_z_near))) as f32;
                } else {
                    let z = (w(gr2d_cb_scale_by_far_clip((*s).fog_far)) * 30.0) as f32;
                    (*s).fog_z_inv_range = 1.0;
                    (*s).fog_z_near = z;
                    (*s).fog_z_far = z;
                }
                (*s).fog_vertex_far = gr2d_cb_scale_by_far_clip((w(Gr_level_fog_multiplier) * w(far_dist)) as f32);
                (*s).fog_vertex_near = (w((*s).fog_vertex_far) - w(range)) as f32;
            }
        }
        if gl() {
            gr2d_cb_gl_set_fog(1);
        } else {
            gr2d_cb_other_set_fog(1);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_tint(enable: u8, r: f32, g: f32, b: f32) {
        count(C_SET_TINT);
        let s = scr();
        (*s).tint_enabled = enable;
        if enable != 0 {
            (*s).tint_r = r;
            (*s).tint_g = g;
            (*s).tint_b = b;
        }
    }

    // ---- texture cache and the rest ----------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_tcache_flush() {
        count(C_TCACHE_FLUSH);
        if gl() {
            gr2d_cb_gl_tcache_flush();
        } else {
            gr2d_cb_other_tcache_flush();
        }
        (*scr()).current_bitmap = -1;
        (*scr()).current_bitmap_2 = -1;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_tcache_free(bm: i32) {
        count(C_TCACHE_FREE);
        if gl() {
            gr2d_cb_gl_tcache_free(bm);
        } else {
            gr2d_cb_other_tcache_free(bm);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_rgb_to_lightened_grey(r: f32, g: f32, b: f32) -> f32 {
        count(C_RGB_TO_LIGHTENED_GREY);
        lightened_grey(r, g, b)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_antialias(on: u8) {
        count(C_SET_ANTIALIAS);
        if gr_antialias_enabled != 0 {
            if gl() {
                gr2d_cb_gl_set_antialias(on);
            } else {
                gr2d_cb_other_set_antialias(on);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_set_alpha_test(enable: u8) {
        count(C_SET_ALPHA_TEST);
        if !gl() {
            gr2d_cb_other_set_alpha_test(enable); // OpenGL has none
        }
    }

    // ---- fonts -------------------------------------------------------------------------------------------------------

    #[inline(always)]
    unsafe fn font_at(i: i32) -> *mut Font {
        (addr_of_mut!(gr_fonts) as *mut Font).offset(i as isize)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_close_fonts() {
        count(C_CLOSE_FONTS);
        unsafe fn free<T>(p: *mut *mut T) {
            if !(*p).is_null() {
                gr2d_cb_delete(*p as *mut c_void);
                *p = null_mut();
            }
        }
        for i in 0..gr_num_fonts {
            let f = font_at(i);
            if (*f).signature != 0 {
                (*f).filename[0] = 0;
                free(addr_of_mut!((*f).kern_data));
                free(addr_of_mut!((*f).chars));
                free(addr_of_mut!((*f).pixel_data));
                free(addr_of_mut!((*f).palette));
                free(addr_of_mut!((*f).char_x_coords));
                free(addr_of_mut!((*f).char_y_coords));
                free(addr_of_mut!((*f).bm_bits));
                (*f).signature = 0;
            }
        }
    }

    #[inline(always)]
    unsafe fn is_whitespace(c: c_char) -> bool {
        count(C_FONT_IS_WHITESPACE);
        c == SPACE || c == TAB || c == NEWLINE
    }
    #[inline(always)]
    unsafe fn is_space(c: c_char) -> bool {
        count(C_FONT_IS_SPACE);
        c == SPACE || c == TAB
    }
    #[inline(always)]
    unsafe fn is_french_punct(c: c_char) -> bool {
        count(C_FONT_FRENCH_PUNCT);
        localize_french_punct != 0 && (c == b':' as c_char || c == b'?' as c_char || c == b'!' as c_char)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_is_whitespace(c: c_char) -> i32 {
        is_whitespace(c) as i32
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_is_space(c: c_char) -> i32 {
        is_space(c) as i32
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_french_punct(c: c_char) -> i32 {
        is_french_punct(c) as i32
    }

    /// gr_current_font = the font of that number, or the default one; returned too.
    #[inline]
    unsafe fn select_font(font: i32) -> *mut Font {
        gr_current_font = if font < 0 { gr_default_font } else { font_at(font) };
        gr_current_font
    }

    /// Inside a text_size scope: the font that serves the size (gr_current_font too) and its glyphs' scale; the scale is 1 outside one.
    unsafe fn sized_font(font: i32) -> (*mut Font, f32) {
        let f = select_font(font);
        let k = crate::text_size::scope();
        if k == 1.0 || f.is_null() {
            return (f, 1.0);
        }
        let larger = crate::text_size::larger_font();
        if font < 0 && larger >= 0 {
            let g = font_at(larger);
            let (i, s) = crate::text_size::pick((*f).height as f32 * k, &[(*f).height, (*g).height]);
            return (if i == 1 { select_font(larger) } else { f }, s);
        }
        (f, k)
    }
    unsafe fn line_height(f: *const Font, scale: f32) -> i32 {
        crate::text_size::scaled((*f).height, scale)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_font_height(font: i32) -> i32 {
        count(C_GET_FONT_HEIGHT);
        let (f, scale) = sized_font(font);
        if f.is_null() {
            16
        } else {
            line_height(f, scale)
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_font_height2(font: i32) -> i32 {
        count(C_GET_FONT_HEIGHT2);
        let f = select_font(font);
        if f.is_null() {
            16
        } else {
            (*f).height2
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_get_char(
        c: c_char, next: c_char, width: *mut i32, spacing: *mut i32,
    ) -> i32 {
        count(C_FONT_GET_CHAR);
        let (i, cw, sp) = get_char(gr_current_font, c, next);
        *width = cw;
        *spacing = sp;
        i
    }

    /// gr_get_string_size of a string that is not NULL: (width of the widest line, height of all lines).
    unsafe fn string_size(mut s: *const c_char, mut len: i32, font: i32) -> (i32, i32) {
        count(C_GET_STRING_SIZE);
        let (f, scale) = sized_font(font);
        if len < 0 {
            len = cstrlen(s);
        }
        let line_h = line_height(f, scale);
        let mut h = line_h;
        let (mut x, mut max_w) = (0i32, 0i32);
        let mut glyphs = 0u64; // counted in one add at the end (28 million glyphs in the survey)
        while *s != 0 && len > 0 {
            let c = *s;
            s = s.add(1);
            len -= 1;
            if c == NEWLINE {
                x = 0;
                if *s != 0 {
                    h = h.wrapping_add(line_h);
                }
            } else {
                x = x.wrapping_add(get_char(f, c, *s).2);
                glyphs += 1;
                max_w = max_w.max(x);
            }
        }
        count_n(C_FONT_GET_CHAR, glyphs);
        if scale != 1.0 {
            max_w = crate::text_size::width(max_w, scale);
        }
        (max_w, h)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_get_string_size(
        out_w: *mut i32, out_h: *mut i32, s: *const c_char, len: i32, font: i32,
    ) {
        if s.is_null() {
            count(C_GET_STRING_SIZE);
            *out_w = 0;
            *out_h = 0;
            return;
        }
        let (sw, sh) = string_size(s, len, font);
        *out_h = sh;
        *out_w = sw;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_load_font(name: *const c_char, height2: i32) -> i32 {
        count(C_LOAD_FONT);
        let i = rs_gr2d_font_create(name);
        if i < 0 {
            return -1;
        }
        if gr_default_font.is_null() {
            gr_default_font = font_at(i);
        }
        if height2 > -1 {
            (*font_at(i)).height2 = height2;
        }
        i
    }

    /// Packs the glyphs left to right, row by row, into the bits of a bm_width x bm_height 4444 texture and stores
    /// where each one went (gr_font_create's loop). The check build runs it alone on scratch arrays.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_pack(f: *const Font, bits: *mut u16, xs: *mut i32, ys: *mut i32) {
        let bw = (*f).bm_width;
        let (mut x, mut y) = (0i32, 0i32);
        for c in 0..(*f).num_chars.max(0) as usize {
            let ci = &*(*f).chars.add(c);
            if ci.width.wrapping_add(x) >= bw {
                y = y.wrapping_add((*f).height);
                x = 0;
                if (*f).height.wrapping_add(y) > (*f).bm_height {
                    gr2d_cb_error(2);
                }
            }
            *xs.add(c) = x;
            *ys.add(c) = y;
            let src = (*f).pixel_data.offset(ci.pixel_data_offset as isize);
            let mut at = 0usize; // the glyph's next source pixel
            for row in 0..(*f).height {
                let line = bits.offset(row.wrapping_add(y).wrapping_mul(bw).wrapping_add(x) as isize);
                for col in 0..ci.width {
                    let pixel: u16 = match (*f).format {
                        FONT_FORMAT_PAL8 => {
                            // Palette entry bytes 3, 0, 1, 2 -> nibbles from the top (the low nibble of each byte).
                            let color = *(*f).palette.add(*src.add(at) as usize) as u32;
                            (((color >> 24) & 0xf) << 12
                                | (color & 0xf) << 8
                                | ((color >> 8) & 0xf) << 4
                                | ((color >> 16) & 0xf)) as u16
                        }
                        FONT_FORMAT_RGB16 => (src as *const u16).add(at).read_unaligned(),
                        _ => {
                            // ALPHA4: 0..14 scaled to 0..255, through the gamma ramp, into the top nibble; the colour
                            // bits all set.
                            let alpha = (*src.add(at)).min(14) as usize;
                            let g = *(addr_of!(gr_gamma_ramp) as *const i32).add(alpha * 255 / 14) >> 4;
                            ((g << 12) | 0xfff) as u16
                        }
                    };
                    at += 1;
                    *line.offset(col as isize) = pixel;
                }
            }
            x = x.wrapping_add(ci.width);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_create(name: *const c_char) -> i32 {
        count(C_FONT_CREATE);
        unsafe fn same(a: *const c_char, b: *const c_char) -> bool {
            let mut k = 0;
            while *a.add(k) == *b.add(k) {
                if *a.add(k) == 0 {
                    return true;
                }
                k += 1;
            }
            false
        }
        // An already loaded font of that name, else the slot after the last (a slot freed by gr_close_fonts is not
        // used again, as in the original).
        let mut i = 0;
        while i < gr_num_fonts {
            let f = font_at(i);
            if (*f).signature != 0 && same(addr_of!((*f).filename) as *const c_char, name) {
                return i;
            }
            i += 1;
        }
        if i == MAX_FONTS {
            gr2d_cb_error(1);
        }
        if i == gr_num_fonts {
            gr_num_fonts += 1;
        }
        let f = font_at(i);
        if gr2d_cb_font_read_file(name, f) == 0 {
            return -1;
        }
        let num_pixels = match (*f).format {
            FONT_FORMAT_RGB16 => ((*f).pixel_data_size as u32 / 2) as i32,
            FONT_FORMAT_ALPHA4 | FONT_FORMAT_PAL8 => (*f).pixel_data_size,
            _ => return -1,
        };
        let bytes = num_pixels.wrapping_mul(2);
        let size = if bytes < 0x1000 {
            64
        } else if bytes < 0x4000 {
            128
        } else {
            256
        };
        (*f).bm_width = size;
        (*f).bm_height = size;
        (*f).bm_bits = gr2d_cb_new_u16(size * size);
        // Never-written read (round 10, the helper's finding, 2026-12-18): the original leaves the cells between the
        // glyphs as new[] gave them, and texture filtering mixes them into the glyphs' edges. Settled: cleared (notes).
        core::ptr::write_bytes((*f).bm_bits, 0, (size * size) as usize);
        (*f).char_x_coords = gr2d_cb_new_int((*f).num_chars);
        (*f).char_y_coords = gr2d_cb_new_int((*f).num_chars);
        rs_gr2d_font_pack(f, (*f).bm_bits, (*f).char_x_coords, (*f).char_y_coords);
        // Not in the original: packed edge to edge, a filtered glyph shows thin lines of its neighbours (docs/rust-game-fixes.md).
        let widths: alloc::vec::Vec<i32> = (0..(*f).num_chars.max(0) as usize).map(|i| (*(*f).chars.add(i)).width).collect();
        crate::text_size::move_glyphs_apart(&widths, (*f).height, size, (*f).bm_bits, (*f).char_x_coords, (*f).char_y_coords);
        (*f).bm_handle = gr2d_cb_bm_create(4, (*f).bm_width, (*f).bm_height, (*f).bm_bits);
        gr2d_cb_font_hires(f); // FIXED_BUILD: HiResInterface
        i
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_center_x(s: *const c_char) -> i32 {
        count(C_FONT_CENTER_X);
        let f = gr_current_font;
        let mut s = s;
        let mut sum = 0i32;
        while *s != 0 && *s != NEWLINE {
            count(C_FONT_GET_CHAR);
            sum = sum.wrapping_add(get_char(f, *s, *s.add(1)).2);
            s = s.add(1);
        }
        (*scr()).clip_width.wrapping_sub(sum) / 2
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32) {
        count(C_STRING);
        if s.is_null() {
            gr_text_pos_x = x;
            gr_text_pos_y = y;
            return;
        }
        let mut s = s;
        let (f, scale) = sized_font(font);
        if scale != 1.0 {
            return string_sized(x, y, s, f, scale, mode);
        }
        let line_x = |s: *const c_char| if x == GR_CENTER_X { rs_gr2d_font_center_x(s) } else { x };
        let (mut cx, mut cy) = (line_x(s), y);
        let h = (*f).height;
        while *s != 0 {
            let c = *s;
            s = s.add(1);
            if (c as u8) < b' ' {
                if c == NEWLINE {
                    cx = line_x(s);
                    cy = cy.wrapping_add(h);
                }
            } else {
                count(C_FONT_GET_CHAR);
                let (idx, _, spacing) = get_char(f, c, *s);
                let i = idx as isize; // -1 for a character outside the font: chars[-1], as the original
                let (gx, gy) = (*(*f).char_x_coords.offset(i), *(*f).char_y_coords.offset(i));
                bitmap_ex((*f).bm_handle, cx, cy, (*(*f).chars.offset(i)).width, h, gx, gy, mode);
                cx = cx.wrapping_add(spacing);
            }
        }
        gr_text_pos_x = cx;
        gr_text_pos_y = cy;
    }

    /// gr_string in a text_size scope: the same, the glyphs `scale` times as large and cut at the clip rectangle.
    unsafe fn string_sized(x: i32, y: i32, s: *const c_char, f: *mut Font, scale: f32, mode: u32) {
        use crate::text_size::{clip, scaled, width};
        let line_x = |mut s: *const c_char| {
            let mut sum = 0i32;
            while x == GR_CENTER_X && *s != 0 && *s != NEWLINE {
                sum += get_char(f, *s, *s.add(1)).2;
                s = s.add(1);
            }
            if x == GR_CENTER_X { ((*scr()).clip_width - width(sum, scale)) / 2 } else { x }
        };
        let (mut s, mut left, mut at, mut cy) = (s, line_x(s), 0i32, y);
        let c = scr();
        while *s != 0 {
            let ch = *s;
            s = s.add(1);
            if (ch as u8) < b' ' {
                if ch == NEWLINE {
                    (left, at) = (line_x(s), 0);
                    cy += line_height(f, scale);
                }
                continue;
            }
            let (i, w, spacing) = get_char(f, ch, *s);
            if i >= 0 {
                let i = i as usize;
                let across = clip(left + scaled(at, scale), *(*f).char_x_coords.add(i), w, scale, (*c).clip_left, (*c).clip_right);
                let down = clip(cy, *(*f).char_y_coords.add(i), (*f).height, scale, (*c).clip_top, (*c).clip_bottom);
                if let (Some((dx, dw, sx, sw)), Some((dy, dh, sy, sh))) = (across, down) {
                    draw_bitmap((*f).bm_handle, dx, dy, dw, dh, sx, sy, sw, sh, mode);
                }
            }
            at += spacing;
        }
        gr_text_pos_x = left + scaled(at, scale);
        gr_text_pos_y = cy;
    }

    /// One line of text in the default font, `scale` times as large (the settings pages; not in the original).
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_string_scaled(x: f32, y: f32, s: *const c_char, scale: f32, mode: u32) {
        if scale == 1.0 {
            return rs_gr2d_string(x as i32, y as i32, s, -1, mode);
        }
        let (mut s, mut at) = (s, x);
        let f = select_font(-1);
        let h = (*f).height;
        while *s != 0 {
            let c = *s;
            s = s.add(1);
            let (i, _, spacing) = get_char(f, c, *s);
            if i >= 0 {
                let i = i as usize;
                let w = (*(*f).chars.add(i)).width;
                let (left, right) = ((at + 0.5) as i32, (at + w as f32 * scale + 0.5) as i32);
                draw_bitmap((*f).bm_handle, left, y as i32, right - left, (h as f32 * scale + 0.5) as i32, *(*f).char_x_coords.add(i), *(*f).char_y_coords.add(i), w, h, mode);
            }
            at += spacing as f32 * scale;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_font_fit_string(
        split_at: *mut i32, s: *mut c_char, max_w: i32, font: i32,
    ) -> *mut c_char {
        count(C_FONT_FIT_STRING);
        let at = |i: i32| *s.offset(i as isize);
        let len = cstrlen(s);
        *split_at = -1;
        if string_size(s, -1, font).0 <= max_w {
            *split_at = len;
            return null_mut();
        }
        let mut in_space = false;
        let mut i = 0;
        while i < len {
            if string_size(s, i, font).0 > max_w {
                break;
            }
            if at(i) == NEWLINE {
                return s.offset(i as isize + 1);
            }
            if is_whitespace(at(i)) {
                if !in_space {
                    *split_at = i;
                }
                in_space = true;
            } else {
                in_space = false;
            }
            i += 1;
        }
        if *split_at < 0 {
            *split_at = i;
        }
        i = *split_at;
        while i < len && is_space(at(i)) {
            i += 1;
        }
        if i < len && at(i) == NEWLINE {
            i += 1;
        }
        if i == len {
            return null_mut();
        }
        s.offset(i as isize)
    }

    const SPLIT_BUF: usize = 512;

    #[no_mangle]
    pub unsafe extern "C" fn rs_gr2d_split_str(
        len_array: *mut i32, offset_array: *mut i32, s: *const c_char, max_w: i32, max_lines: i32, ignore_char: c_char,
        font: i32,
    ) -> i32 {
        count(C_SPLIT_STR);
        let at = |i: i32| *s.offset(i as isize);
        let offs = |n: i32| offset_array.offset(n as isize);
        let lens = |n: i32| len_array.offset(n as isize);
        let mut buf = [0 as c_char; SPLIT_BUF]; // the line so far, without the ignored runs
        let mut buf_len = 0usize;
        let mut i = 0i32;
        let mut last_break = -1i32;
        let mut n = 0i32;
        let mut in_space = false;
        let mut skipping = false;
        let mut new_line = true;
        while is_whitespace(at(i)) {
            i += 1;
        }
        *offs(n) = -1;
        let total = cstrlen(s);
        while i < total {
            if n >= max_lines {
                return n;
            }
            let c = at(i);
            if new_line {
                *offs(n) = -1;
                if is_space(c) {
                    i += 1;
                    continue;
                }
                *offs(n) = i;
                last_break = -1;
                new_line = false;
            }
            if skipping {
                if is_whitespace(c) {
                    skipping = false;
                }
                i += 1;
                continue;
            }
            if c == NEWLINE {
                *lens(n) = i - *offs(n);
                n += 1;
                *offs(n) = -1;
                new_line = true;
                buf_len = 0;
                i += 1;
                continue;
            }
            if c == ignore_char {
                skipping = true;
                i += 1;
                continue;
            }
            if i > 0 && at(i - 1) == DASH {
                last_break = i;
            }
            if is_space(c) && !is_french_punct(at(i + 1)) {
                if !in_space {
                    last_break = i;
                }
                in_space = true;
            } else {
                in_space = false;
            }
            if buf_len + 1 < SPLIT_BUF {
                buf[buf_len] = c;
                buf_len += 1;
            } else {
                count(E_SPLIT_OVERFLOW);
            }
            buf[buf_len] = 0;
            if string_size(buf.as_ptr(), -1, font).0 >= max_w {
                let end;
                if last_break >= 0 {
                    end = last_break;
                    i = if last_break > 0 && at(last_break - 1) == DASH { last_break - 1 } else { last_break };
                } else {
                    end = i;
                    i -= 1;
                }
                *lens(n) = end - *offs(n);
                n += 1;
                *offs(n) = -1;
                new_line = true;
                buf_len = 0;
            }
            i += 1;
        }
        if *offs(n) >= 0 {
            *lens(n) = i - *offs(n);
            n += 1;
        }
        n
    }
}
