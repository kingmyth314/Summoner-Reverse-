//! Round 11 of the parallel Rust port, module gl_backend (2026-12-19; src/rust/notes/gl_backend.md): the OpenGL back end
//! (vsdk/gr_opengl.cpp, Sum.exe 0x54d5c0-0x550658) in Rust. Not original code.
//!
//! Left in C++: gr_opengl_set_pixel_format (Windows calls only), the window and context part of gr_opengl_init_context
//! (gl_backend_cb_attach_window), the static initialiser of gr_opengl_current_mode. Not ported (no caller in the
//! source): gl_convert_888_to_rgba8888_scaled, gl_convert_1555_to_rgba8888_scaled, gr_opengl_get_texture_scale, the two
//! flag setters, gr_opengl_set_scale_2f13360, gr_opengl_invalidate_mode, gr_opengl_setup_view, gl_set_vertex_arrays.
//!
//! OpenGL is reached through the shims of modern/gl_shims.cpp only (gl_shim_*), as the C++ reaches it: GlTrace logs them
//! and the check build's recorder answers them. The data stays C++'s. C++ bools are u8 (0 / 1); gr::Mode is its 32 bits.
//!
//! Memory: the converters and the mipmap builder walk raw pointers and read and write unaligned. In
//! gr_opengl_create_texture source and destination lie in one scratch buffer and can overlap (the levels after the stored
//! ones, for a format that is not filtered), so the order of the reads and writes is the C++'s and no slice is made.
//!
//! Float semantics (-ffp-eval-method=double): expressions evaluate in f64 and round to f32 at stores, arguments, casts
//! and returns.
//!
//! Counters: gr_opengl_tcache_set, page_in, set_bitmap and set_mode ran 300 to 383 million times in the round 6 survey, so
//! they count only past their early return (a texture bound, a mode changed); page_in and set_bitmap count the textures
//! bound through them.

// The function slots (the order of gl_backend_rust.h's enum), then the events.
pub const C_CONVERT_A8_RGBA8888: usize = 0;
pub const C_CONVERT_565_RGB888: usize = 1;
pub const C_CONVERT_888_RGB888: usize = 2;
pub const C_CONVERT_4444_RGBA8888: usize = 3;
pub const C_CONVERT_1555_RGBA8888: usize = 4;
pub const C_CONVERT_8888_RGBA8888: usize = 5;
pub const C_CONVERT_4444_RGBA4444: usize = 6;
pub const C_CONVERT_1555_RGBA5551: usize = 7;
pub const C_CONVERT_888_RGBA5551: usize = 8;
pub const C_CONVERT_8888_RGBA4444: usize = 9;
pub const C_BUILD_MIPMAPS: usize = 10;
pub const C_TCACHE_CLOSE: usize = 11;
pub const C_TEXTURE_INIT: usize = 12;
pub const C_DELETE_TEXTURE: usize = 13;
pub const C_TCACHE_FLUSH: usize = 14;
pub const C_TCACHE_FRAME: usize = 15;
pub const C_CREATE_TEXTURE: usize = 16;
pub const C_TCACHE_SET: usize = 17;
pub const C_MARK_TEXTURE_DIRTY: usize = 18;
pub const C_TCACHE_FREE: usize = 19;
pub const C_GET_CURRENT_MODE: usize = 20;
pub const C_SET_MODE: usize = 21;
pub const C_PAGE_IN: usize = 22;
pub const C_SET_BITMAP: usize = 23;
pub const C_INIT_MULTITEXTURE: usize = 24;
pub const C_EXTENSION_SUPPORTED: usize = 25;
pub const C_INIT_CONTEXT: usize = 26;
pub const C_INIT: usize = 27;
pub const C_CLOSE: usize = 28;
pub const C_FLIP: usize = 29;
pub const C_CLEAR: usize = 30;
pub const C_ZBUFFER_CLEAR: usize = 31;
pub const C_SET_VIEWPORT: usize = 32;
pub const C_APPLY_TINT: usize = 33;
pub const C_BITMAP: usize = 34;
pub const C_SET_COLOR: usize = 35;
pub const C_LINE: usize = 36;
pub const C_LINE_3D: usize = 37;
pub const C_SETUP_MULTITEXTURE_STATE: usize = 38;
pub const C_TMAPPER: usize = 39;
pub const C_READ_BACKBUFFER: usize = 40;
pub const C_SET_FOG: usize = 41;
pub const C_SET_ANTIALIAS: usize = 42;
pub const C_CLAMP_UBYTE: usize = 43;
pub const E_TMAPPER_OVERFLOW: usize = 44; // more than the C++'s 30 vertices
pub const E_PACKED: usize = 45; // a level converted to packed pixels
pub const E_NO_CONVERTER: usize = 46; // a format no converter handles: the scratch buffer is uploaded as it is
pub const C_COUNT: usize = 47;
rs_counters!(rs_gl_backend_counters, GlBackendCounters, C_COUNT);

pub const FMT_8_ALPHA: i32 = 2;
pub const FMT_565: i32 = 3;
pub const FMT_4444: i32 = 4;
pub const FMT_1555: i32 = 5;
pub const FMT_888: i32 = 6;
pub const FMT_8888: i32 = 7;

// ---- The pure parts (also run by cargo test) -------------------------------------------------------------------------

pub mod pure {
    use super::{FMT_565, FMT_888, FMT_8888};
    use crate::glue::cvtt;

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    unsafe fn rd16(p: *const u8) -> u32 {
        (p as *const u16).read_unaligned() as u32
    }
    #[inline(always)]
    unsafe fn wr16(p: *mut u8, v: u32) {
        (p as *mut u16).write_unaligned(v as u16)
    }
    #[inline(always)]
    unsafe fn wr32(p: *mut u8, v: u32) {
        (p as *mut u32).write_unaligned(v)
    }
    #[inline(always)]
    fn rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
        (((((a << 8) | b) << 8) | g) << 8) | r
    }

    /// The converters that test each texel: the bitmap's texels in order, zero outside it. `N`: bytes per texel written.
    #[inline(always)]
    unsafe fn walk<const N: usize>(
        tex_h: i32, tex_w: i32, bm_h: i32, bm_w: i32, mut d: *mut u8, mut texel: impl FnMut(*mut u8),
    ) {
        for y in 0..tex_h {
            for x in 0..tex_w {
                if x < bm_w && y < bm_h {
                    texel(d);
                } else {
                    for k in 0..N {
                        *d.add(k) = 0;
                    }
                }
                d = d.add(N);
            }
        }
    }
    /// The converters that copy row by row to RGBA, then pad the row, then the rows below. `texel(i)`: the bitmap's i-th.
    #[inline(always)]
    unsafe fn rows(tex_h: i32, tex_w: i32, bm_h: i32, bm_w: i32, dst: *mut u8, texel: impl Fn(isize) -> u32) {
        for y in 0..bm_h {
            let mut d = dst.offset(y.wrapping_mul(tex_w) as isize * 4);
            for x in 0..bm_w {
                wr32(d, texel(y.wrapping_mul(bm_w).wrapping_add(x) as isize));
                d = d.add(4);
            }
            for _ in bm_w..tex_w {
                wr32(d, 0);
                d = d.add(4);
            }
        }
        for y in bm_h..tex_h {
            let pad = dst.offset(y.wrapping_mul(tex_w) as isize * 4);
            for x in 0..tex_w {
                wr32(pad.offset(x as isize * 4), 0);
            }
        }
    }

    pub unsafe fn a8_to_rgba8888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8, ramp: *const i32) {
        let mut d = dst;
        for y in 0..th {
            for x in 0..tw {
                let v = if x < bw && y < bh {
                    let t = *src.offset(y.wrapping_mul(bw).wrapping_add(x) as isize);
                    ((*ramp.add(t as usize) as u32) << 24) | 0xffffff
                } else {
                    0
                };
                wr32(d, v);
                d = d.add(4);
            }
        }
    }
    // The 565 and 888 converters to bytes write each channel before they read the next (the C++'s order, which an
    // overlap of source and destination would show).
    pub unsafe fn c565_to_rgb888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<3>(th, tw, bh, bw, dst, |d| {
            let p = rd16(s);
            *d = ((p >> 11) * 255 / 31) as u8;
            *d.add(1) = (((p >> 5) & 0x3f) * 255 / 63) as u8;
            *d.add(2) = ((p & 0x1f) * 255 / 31) as u8;
            s = s.add(2);
        });
    }
    pub unsafe fn c888_to_rgb888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<3>(th, tw, bh, bw, dst, |d| {
            *d = *s.add(2);
            *d.add(1) = *s.add(1);
            *d.add(2) = *s;
            s = s.add(3);
        });
    }
    pub unsafe fn c4444_to_rgba8888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        rows(th, tw, bh, bw, dst, |i| {
            let p = rd16(src.offset(i * 2));
            rgba(((p >> 8) & 0xf) * 255 / 15, ((p >> 4) & 0xf) * 255 / 15, (p & 0xf) * 255 / 15, (p >> 12) * 255 / 15)
        });
    }
    /// A set top bit means transparent.
    pub unsafe fn c1555_to_rgba8888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        rows(th, tw, bh, bw, dst, |i| {
            let p = rd16(src.offset(i * 2));
            let a = if p & 0x8000 != 0 { 0 } else { 0xff };
            rgba(((p >> 10) & 0x1f) * 255 / 31, ((p >> 5) & 0x1f) * 255 / 31, (p & 0x1f) * 255 / 31, a)
        });
    }
    pub unsafe fn c8888_to_rgba8888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        rows(th, tw, bh, bw, dst, |i| {
            let s = src.offset(i * 4);
            rgba(*s.add(2) as u32, *s.add(1) as u32, *s as u32, *s.add(3) as u32)
        });
    }
    pub unsafe fn c4444_to_rgba4444(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<2>(th, tw, bh, bw, dst, |d| {
            let p = rd16(s);
            wr16(d, (p >> 12) | (p << 4));
            s = s.add(2);
        });
    }
    /// The colour bits up one, the inverted top bit at bit 0.
    pub unsafe fn c1555_to_rgba5551(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<2>(th, tw, bh, bw, dst, |d| {
            let p = rd16(s);
            wr16(d, ((!p & 0xffff) >> 15) | (p << 1));
            s = s.add(2);
        });
    }
    /// Pure green is transparent.
    pub unsafe fn c888_to_rgba5551(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<2>(th, tw, bh, bw, dst, |d| {
            let (b, g, r) = (*s as u32, *s.add(1) as u32, *s.add(2) as u32);
            let v = if b == 0 && g == 0xff && r == 0 {
                0
            } else {
                ((r >> 3) << 11) | ((g >> 3) << 6) | ((b >> 3) << 1) | 1
            };
            wr16(d, v);
            s = s.add(3);
        });
    }
    pub unsafe fn c8888_to_rgba4444(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        let mut s = src;
        walk::<2>(th, tw, bh, bw, dst, |d| {
            let n = |k: usize| (*s.add(k) >> 4) as u32;
            let v = (n(2) << 12) | (n(1) << 8) | (n(0) << 4) | n(3);
            wr16(d, v);
            s = s.add(4);
        });
    }

    /// gl_build_mipmaps: the stored levels copied, then each further level box-filtered from the one before, down to 1x1
    /// (565, 888 and 8888; the loop runs without writing for the others). Returns the end of what it wrote.
    pub unsafe fn build_mipmaps(
        format: i32, bpp: i32, levels: i32, mut wd: i32, mut h: i32, mut src: *const u8, mut dst: *mut u8,
    ) -> *mut u8 {
        let mut prev = src;
        for _ in 0..levels {
            let size = h.wrapping_mul(wd).wrapping_mul(bpp) as isize;
            prev = src;
            core::ptr::copy_nonoverlapping(src, dst, size as usize);
            dst = dst.offset(size);
            src = src.offset(size);
            wd /= 2;
            h /= 2;
        }
        let mut pw = wd + wd;
        let mut ph = h + h;
        loop {
            let level = dst as *const u8;
            match format {
                FMT_565 => {
                    let row = pw as isize * 2;
                    let mut y = 0;
                    while y < ph {
                        // RUST_FIX: K50 (2026-12-25): each output row starts at its own pair of source rows, as for 888 and 8888. The
                        // original never skips the second row of a pair, so the lower half of the source was not used.
                        let mut s = prev.offset(y as isize * row);
                        let mut x = 0;
                        while x < pw {
                            let p = [rd16(s), rd16(s.add(2)), rd16(s.offset(row)), rd16(s.offset(row + 2))];
                            let avg = |sh: u32, m: u32| {
                                (((p[0] >> sh) & m) + ((p[1] >> sh) & m) + ((p[2] >> sh) & m) + ((p[3] >> sh) & m)) / 4
                            };
                            wr16(dst, (((avg(11, 0x1f) << 6) | avg(5, 0x3f)) << 5) | avg(0, 0x1f));
                            s = s.add(4);
                            dst = dst.add(2);
                            x += 2;
                        }
                        y += 2;
                    }
                }
                FMT_888 | FMT_8888 => {
                    let n = if format == FMT_888 { 3isize } else { 4 };
                    for y in 0..h {
                        for x in 0..wd {
                            let s0 = prev.offset(y as isize * pw as isize * 2 * n + x as isize * 2 * n);
                            let s1 = s0.offset(pw as isize * n);
                            for k in 0..n {
                                let at = |s: *const u8| *s.offset(k) as u32 + *s.offset(k + n) as u32;
                                *dst.offset(k) = ((at(s0) + at(s1)) / 4) as u8;
                            }
                            dst = dst.offset(n);
                        }
                    }
                }
                _ => {}
            }
            pw = wd;
            ph = h;
            wd = (wd / 2).max(1);
            h = (h / 2).max(1);
            prev = level;
            if pw == 1 && ph == 1 {
                break;
            }
        }
        dst
    }

    /// The power of two a side is rounded up to (1 and anything past 65,536 stay), within the limits.
    pub fn texture_side(n: i32, min: i32, max: i32) -> i32 {
        let mut t = n;
        for i in 0..16 {
            if n > (1 << i) && n <= (1 << (i + 1)) {
                t = 1 << (i + 1);
                break;
            }
        }
        if t < min {
            min
        } else if t > max {
            max
        } else {
            t
        }
    }

    /// gr_opengl_apply_tint: the sum of the channels times each factor, cut to a byte (it wraps: the C++'s clamp runs on
    /// the byte and never changes it).
    #[inline]
    pub fn tint(rgb: [u8; 3], tint: [f32; 3]) -> [u8; 3] {
        let sum = (rgb[0] as i32 + rgb[2] as i32 + rgb[1] as i32) as f64;
        let t = |f: f32| cvtt(sum * w(f)) as u8;
        [t(tint[0]), t(tint[1]), t(tint[2])]
    }

    /// gr_calc_depth(1 / z), as gr_vertex_depth.
    #[inline(always)]
    pub fn vertex_depth(z: f32, scale: f32, zmult: f32, zmax: f32) -> f32 {
        let wv = (1.0 / w(z)) as f32;
        let d = (w(scale) * w(zmult) * w(wv)) as f32;
        if zmax < d {
            zmax
        } else {
            d
        }
    }

    /// gr_opengl_read_backbuffer's flip: the rows swapped top to bottom, the alpha of the swapped rows 255.
    pub unsafe fn flip_rows(buf: *mut u8, wd: i32, h: i32) {
        let row = 4 * wd as isize;
        for i in 0..(h / 2) as isize {
            let top = buf.offset(i * row);
            let bottom = buf.offset((h as isize - 1 - i) * row);
            for j in 0..wd as isize {
                let (t, b) = (top.offset(j * 4), bottom.offset(j * 4));
                *b.add(3) = 0xff;
                *t.add(3) = 0xff;
                for k in 0..3 {
                    let v = *b.add(k);
                    *b.add(k) = *t.add(k);
                    *t.add(k) = v;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::pure::*;
    use super::*;

    #[test]
    fn sides() {
        assert_eq!(texture_side(1, 1, 2048), 1);
        assert_eq!(texture_side(2, 1, 2048), 2);
        assert_eq!(texture_side(3, 1, 2048), 4);
        assert_eq!(texture_side(640, 1, 2048), 1024);
        assert_eq!(texture_side(3000, 1, 2048), 2048);
        assert_eq!(texture_side(0, 1, 2048), 1);
        assert_eq!(texture_side(5, 64, 2048), 64);
    }
    #[test]
    fn converters_pad_and_order() {
        unsafe {
            let src = [1u8, 2, 3, 4]; // B G R A
            let mut d = [9u8; 16];
            c8888_to_rgba8888(2, 2, 1, 1, src.as_ptr(), d.as_mut_ptr());
            assert_eq!(d, [3, 2, 1, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            let green = [0u8, 255, 0, 255, 255, 255];
            let mut d = [9u8; 4];
            c888_to_rgba5551(1, 2, 1, 2, green.as_ptr(), d.as_mut_ptr());
            assert_eq!(d, [0, 0, 0xff, 0xff]);
        }
    }
    #[test]
    fn mipmaps_to_one() {
        unsafe {
            // 4x2 of 8888 with one stored level: 4x2, 2x1, 1x1.
            let mut src = [0u8; 32];
            for (i, v) in src.iter_mut().enumerate() {
                *v = i as u8 * 4;
            }
            let mut d = [0u8; 64];
            let base = d.as_mut_ptr();
            let end = build_mipmaps(FMT_8888, 4, 1, 4, 2, src.as_ptr(), base);
            assert_eq!(end.offset_from(base), 32 + 8 + 4);
            assert_eq!(d[..32], src[..]);
            assert_eq!(d[32], ((16 + 64 + 80) / 4) as u8);
        }
    }
    #[test]
    fn mipmaps_565_use_every_row() {
        // RUST_FIX K50: 4x4 with one stored level, row k all blue 4k; the 2x2 level averages rows 0 and 1, then 2 and 3.
        unsafe {
            let src: [u16; 16] = core::array::from_fn(|i| (i as u16 / 4) * 4);
            let mut d = [0u16; 32];
            let base = d.as_mut_ptr() as *mut u8;
            let end = build_mipmaps(FMT_565, 2, 1, 4, 4, src.as_ptr() as *const u8, base);
            assert_eq!(end.offset_from(base), 2 * (16 + 4 + 1));
            assert_eq!(d[..16], src[..]);
            assert_eq!(d[16..20], [2, 2, 10, 10]); // the original: 2, 2, 6, 6
            assert_eq!(d[20], 6);
            // the columns and the other two channels: 4x2, red 8 x column, green 4 x column
            let src: [u16; 8] = core::array::from_fn(|i| ((i as u16 % 4) * 8) << 11 | ((i as u16 % 4) * 4) << 5);
            build_mipmaps(FMT_565, 2, 1, 4, 2, src.as_ptr() as *const u8, base);
            assert_eq!(d[8..10], [4 << 11 | 2 << 5, 20 << 11 | 10 << 5]);
        }
    }
    #[test]
    fn tint_wraps() {
        assert_eq!(tint([100, 100, 100], [1.0, 0.5, 0.0]), [44, 150, 0]);
    }
    #[test]
    fn flip() {
        let mut b = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        unsafe { flip_rows(b.as_mut_ptr(), 1, 3) };
        assert_eq!(b, [9, 10, 11, 255, 5, 6, 7, 8, 1, 2, 3, 255]);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data, the OpenGL shims and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
    use super::pure::*;
    use super::*;
    use crate::glue::cvtt;
    use core::ffi::{c_char, c_void};
    use core::mem::{offset_of, size_of, MaybeUninit};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    pub const MAX_BITMAPS: i32 = 0xaf0;
    const _: () = assert!(MAX_BITMAPS as usize == crate::texture_filter::TEXTURES);
    const MODE_INVALID: u32 = 0xffff_ffff;
    const CACHED_SIZE_MAX: i32 = 2048; // REBUILT_OPENGL: GL_MAX_TEXTURE_SIZE capped (the glue asserts the define)

    const GL_ZERO: u32 = 0;
    const GL_ONE: u32 = 1;
    const GL_LINE_STRIP: u32 = 3;
    const GL_POLYGON: u32 = 9;
    const GL_DEPTH_BUFFER_BIT: u32 = 0x100;
    const GL_EQUAL: u32 = 0x202;
    const GL_LEQUAL: u32 = 0x203;
    const GL_GREATER: u32 = 0x204;
    const GL_ONE_MINUS_SRC_COLOR: u32 = 0x301;
    const GL_SRC_ALPHA: u32 = 0x302;
    const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x303;
    const GL_DST_COLOR: u32 = 0x306;
    const GL_FRONT: u32 = 0x404;
    const GL_BACK: u32 = 0x405;
    const GL_DEPTH_TEST: u32 = 0xb71;
    const GL_FOG: u32 = 0xb60;
    const GL_FOG_START: u32 = 0xb63;
    const GL_FOG_END: u32 = 0xb64;
    const GL_FOG_MODE: u32 = 0xb65;
    const GL_FOG_COLOR: u32 = 0xb66;
    const GL_ALPHA_TEST: u32 = 0xbc0;
    const GL_DITHER: u32 = 0xbd0;
    const GL_BLEND: u32 = 0xbe2;
    const GL_PERSPECTIVE_CORRECTION_HINT: u32 = 0xc50;
    const GL_FOG_HINT: u32 = 0xc54;
    const GL_UNPACK_ALIGNMENT: u32 = 0xcf5;
    const GL_MAX_TEXTURE_SIZE: u32 = 0xd33;
    const GL_TEXTURE_2D: u32 = 0xde1;
    const GL_NICEST: u32 = 0x1102;
    const GL_UNSIGNED_BYTE: u32 = 0x1401;
    const GL_FLOAT: u32 = 0x1406;
    const GL_MODELVIEW: u32 = 0x1700;
    const GL_PROJECTION: u32 = 0x1701;
    const GL_RGB: u32 = 0x1907;
    const GL_RGBA: u32 = 0x1908;
    const GL_VERSION: u32 = 0x1f02;
    const GL_EXTENSIONS: u32 = 0x1f03;
    const GL_TEXTURE_MAX_ANISOTROPY: u32 = 0x84fe;
    const GL_MAX_TEXTURE_MAX_ANISOTROPY: u32 = 0x84ff;
    const GL_MODULATE: i32 = 0x2100;
    const GL_DECAL: i32 = 0x2101;
    const GL_TEXTURE_ENV_MODE: u32 = 0x2200;
    const GL_TEXTURE_ENV: u32 = 0x2300;
    const GL_LINEAR: i32 = 0x2601;
    const GL_LINEAR_MIPMAP_LINEAR: i32 = 0x2703;
    const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
    const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
    const GL_TEXTURE_WRAP_S: u32 = 0x2802;
    const GL_TEXTURE_WRAP_T: u32 = 0x2803;
    const GL_CLAMP: i32 = 0x2900;
    const GL_REPEAT: i32 = 0x2901;
    const GL_UNSIGNED_SHORT_4_4_4_4: u32 = 0x8033;
    const GL_UNSIGNED_SHORT_5_5_5_1: u32 = 0x8034;
    const GL_RGBA4: i32 = 0x8056;
    const GL_RGB5_A1: i32 = 0x8057;
    const GL_VERTEX_ARRAY: u32 = 0x8074;
    const GL_COLOR_ARRAY: u32 = 0x8076;
    const GL_TEXTURE_COORD_ARRAY: u32 = 0x8078;
    const GL_TEXTURE0_ARB: u32 = 0x84c0;
    const GL_TEXTURE1_ARB: u32 = 0x84c1;
    const GL_MAX_TEXTURE_UNITS_ARB: u32 = 0x84e2;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Color {
        pub r: u8,
        pub g: u8,
        pub b: u8,
        pub a: u8,
    }
    /// gr__Screen (vsdk/gr/gr.h), the fields this unit uses.
    #[repr(C)]
    pub struct Screen {
        _pad00: [u8; 8],
        pub max_h: i32,
        _pad0c: i32,
        pub window_mode: i32,
        _pad14: [u8; 0x18],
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
        pub color: Color,
        pub texture: i32,
        _pad5c: i32,
        pub fog_enabled: u8,
        pub fog_color: Color,
        _pad65: [u8; 3],
        pub fog_near: f32,
        pub fog_far: f32,
        _pad70: [u8; 0x20],
        pub tint_enabled: u8,
        _pad91: [u8; 3],
        pub tint: [f32; 3],
        _pada0: [u8; 8],
    }
    const _: () = assert!(size_of::<Screen>() == 0xa8 && offset_of!(Screen, max_h) == 8);
    const _: () = assert!(offset_of!(Screen, window_mode) == 0x10 && offset_of!(Screen, offset_x) == 0x2c);
    const _: () = assert!(offset_of!(Screen, max_bitmap_w) == 0x3c && offset_of!(Screen, clip_bottom) == 0x50);
    const _: () = assert!(offset_of!(Screen, color) == 0x54 && offset_of!(Screen, texture) == 0x58);
    const _: () = assert!(offset_of!(Screen, fog_enabled) == 0x60 && offset_of!(Screen, fog_color) == 0x61);
    const _: () = assert!(offset_of!(Screen, fog_near) == 0x68 && offset_of!(Screen, tint_enabled) == 0x90);
    const _: () = assert!(offset_of!(Screen, tint) == 0x94);

    /// gr_vertex (vsdk/gr/gr.h).
    #[repr(C)]
    pub struct Vertex {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub sx: f32,
        pub sy: f32,
        pub sw: f32,
        _codes: [u8; 2],
        pub has: u8, // +0x1a: 1 texture coordinates, 4 colour, 8 alpha
        _index: u8,
        pub u: f32,
        pub v: f32,
        _uv2: [f32; 2],
        pub r: u8,
        pub g: u8,
        pub b: u8,
        pub a: u8,
    }
    const _: () = assert!(size_of::<Vertex>() == 0x30 && offset_of!(Vertex, has) == 0x1a && offset_of!(Vertex, u) == 0x1c);
    const _: () = assert!(offset_of!(Vertex, sx) == 0xc && offset_of!(Vertex, r) == 0x2c);

    /// gl_tcache_entry (vsdk/gr/opengl/gr_opengl.h).
    #[repr(C)]
    pub struct Entry {
        pub gl_id: i32,
        pub u_scale: f32,
        pub v_scale: f32,
        pub bitmap: i32,
        pub size: i32,
        pub used: i32,
        pub dirty: u8,
        _pad19: [u8; 3],
    }
    const _: () = assert!(size_of::<Entry>() == 0x1c && offset_of!(Entry, dirty) == 0x18);

    extern "C" {
        // The unit's data.
        static mut gr_opengl_bound_texture: [i32; 2];
        static gl_min_texture_w: i32;
        static gl_min_texture_h: i32;
        static gr_opengl_packed_pixels: i32;
        static mut gr_opengl_next_texture_id: i32;
        static mut gl_tcache_entries: *mut Entry;
        static mut gl_frame_count: i32;
        static mut gl_texture_mem_used: i32;
        static mut gl_texture_mem_frame: i32;
        static gl_square_textures: i32;
        static mut gl_convert_buffer: *mut u8;
        static mut gl_context_initialized: u8;
        static mut gl_active_texture_arb: *const c_void;
        static mut gl_client_active_texture_arb: *const c_void;
        static gl_hdc: *const c_void;
        static mut gl_packed_pixels_supported: u8;
        static mut gr_opengl_current_mode: u32;
        static gl_blend_add_one_one: i32;
        static mut gr_opengl_vertex_color: u8;
        static mut gr_opengl_vertex_alpha: u8;
        static mut gr_opengl_texture_u_scale: f32;
        static mut gr_opengl_texture_v_scale: f32;
        // Other units' data.
        static mut gr_screen: Screen;
        static gr_gamma_ramp: [i32; 256];
        static gr_color_gamma_lut: [f32; 256];
        static gr_depth_scale: f32;
        static Gr_3d_zmult: f32;
        static Gr_3d_zmax: f32;

        // The OpenGL shims (modern/gl_shims.h).
        fn gl_shim_glAlphaFunc(func: u32, v: f32);
        fn gl_shim_glBegin(mode: u32);
        fn gl_shim_glBindTexture(target: u32, texture: u32);
        fn gl_shim_glBlendFunc(s: u32, d: u32);
        fn gl_shim_glClear(mask: u32);
        fn gl_shim_glClearDepth(depth: f64);
        fn gl_shim_glColor4ub(r: u8, g: u8, b: u8, a: u8);
        fn gl_shim_glColor4ubv(v: *const u8);
        fn gl_shim_glColorPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_glCullFace(mode: u32);
        fn gl_shim_glDeleteTextures(n: i32, textures: *const u32);
        fn gl_shim_glDepthFunc(func: u32);
        fn gl_shim_glDepthMask(flag: u8);
        fn gl_shim_glDepthRange(n: f64, f: f64);
        fn gl_shim_glDisable(cap: u32);
        fn gl_shim_glDisableClientState(array: u32);
        fn gl_shim_glDrawArrays(mode: u32, first: i32, count: i32);
        fn gl_shim_glEnable(cap: u32);
        fn gl_shim_glEnableClientState(array: u32);
        fn gl_shim_glEnd();
        fn gl_shim_glFinish();
        fn gl_shim_glFogf(pname: u32, v: f32);
        fn gl_shim_glFogfv(pname: u32, v: *const f32);
        fn gl_shim_glFogi(pname: u32, v: i32);
        fn gl_shim_glGetIntegerv(pname: u32, v: *mut i32);
        fn gl_shim_glGetString(name: u32) -> *const c_char;
        fn gl_shim_glHint(target: u32, mode: u32);
        fn gl_shim_glLoadIdentity();
        fn gl_shim_glMatrixMode(mode: u32);
        fn gl_shim_glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64);
        fn gl_shim_glPixelStorei(pname: u32, v: i32);
        fn gl_shim_glReadBuffer(mode: u32);
        fn gl_shim_glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, p: *mut c_void);
        fn gl_shim_glRecti(x1: i32, y1: i32, x2: i32, y2: i32);
        fn gl_shim_glTexCoordPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_glTexEnvi(target: u32, pname: u32, v: i32);
        fn gl_shim_glTexImage2D(
            target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, ty: u32, p: *const c_void,
        );
        fn gl_shim_glTexParameteri(target: u32, pname: u32, v: i32);
        fn gl_shim_glTexSubImage2D(
            target: u32, level: i32, x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, p: *const c_void,
        );
        fn gl_shim_glVertex2i(x: i32, y: i32);
        fn gl_shim_glVertex3f(x: f32, y: f32, z: f32);
        fn gl_shim_glVertexPointer(size: i32, ty: u32, stride: i32, p: *const c_void);
        fn gl_shim_glViewport(x: i32, y: i32, w: i32, h: i32);
        fn gl_shim_gl_active_texture_arb(unit: u32);
        fn gl_shim_gl_client_active_texture_arb(unit: u32);

        // The glue's shims (modern/rust_gl_backend.cpp).
        #[link_name = "rs_bitmaps_get_current_frame"] fn gl_backend_cb_current_frame(bm: i32) -> i32;
        #[link_name = "rs_bitmaps_bytes_per_pixel"] fn gl_backend_cb_bytes_per_pixel(format: i32) -> i32;
        #[link_name = "rs_bitmaps_get_dimensions"] fn gl_backend_cb_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
        #[link_name = "rs_bitmaps_get_mipmap_info"] fn gl_backend_cb_mipmap_info(bm: i32, w: *mut i32, h: *mut i32, pixels: *mut i32, levels: *mut i32);
        #[link_name = "rs_bitmaps_lock"] fn gl_backend_cb_bm_lock(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32;
        #[link_name = "rs_bitmaps_unlock"] fn gl_backend_cb_bm_unlock(bm: i32);
        #[link_name = "rs_allocators_delete"] fn gl_backend_cb_delete(p: *mut c_void);
        fn gl_backend_cb_read_packed_pixels();
        fn gl_backend_cb_exit(code: i32);
        fn gl_backend_cb_message(which: i32, n: i32);
        #[link_name = "rs_gr3d_scale_by_far_clip"] fn gl_backend_cb_scale_by_far_clip(f: f32) -> f32;
        fn gl_backend_cb_swap_buffers();
        fn gl_backend_cb_get_proc(client: i32) -> *const c_void;
        fn gl_backend_cb_no_multitexture();
        fn gl_backend_cb_attach_window(hwnd: *mut c_void);
        fn gl_backend_cb_describe_pixel_format();
        fn gl_backend_cb_close_context();
        fn gl_backend_cb_error(which: i32);
        fn strstr(s: *const c_char, find: *const c_char) -> *const c_char;
    }
    #[inline(always)]
    unsafe fn gl_backend_cb_get_mempool() -> *mut c_void { crate::allocators::rs_allocators_get_current_mempool().cast() }
    #[inline(always)]
    unsafe fn gl_backend_cb_set_mempool(pool: *mut c_void) { crate::allocators::rs_allocators_set_current_mempool(pool.cast()) }
    #[inline(always)]
    unsafe fn gl_backend_cb_new(size: usize) -> *mut c_void { crate::allocators::rs_allocators_new(size as _) }


    #[inline(always)]
    unsafe fn scr() -> *mut Screen {
        addr_of_mut!(gr_screen)
    }
    #[inline(always)]
    unsafe fn entry(i: i32) -> *mut Entry {
        gl_tcache_entries.wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn bound(stage: i32) -> *mut i32 {
        (addr_of_mut!(gr_opengl_bound_texture) as *mut i32).wrapping_offset(stage as isize)
    }
    #[inline(always)]
    unsafe fn stage_active(stage: u32) {
        gl_shim_gl_active_texture_arb(stage);
        gl_shim_gl_client_active_texture_arb(stage);
    }
    #[inline(always)]
    unsafe fn unbind(bm: i32) {
        for s in 0..2 {
            if *bound(s) == bm {
                *bound(s) = -1;
            }
        }
    }
    #[inline(always)]
    unsafe fn unbind_all() {
        *bound(0) = -1;
        *bound(1) = -1;
    }
    #[inline(always)]
    unsafe fn depth(v: *const Vertex) -> f32 {
        vertex_depth((*v).z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax)
    }

    // ---- Texture conversion ------------------------------------------------------------------------------------------

    macro_rules! converter {
        ($name:ident, $slot:expr, $f:ident) => {
            #[no_mangle]
            pub unsafe extern "C" fn $name(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
                count($slot);
                $f(th, tw, bh, bw, src, dst);
            }
        };
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_a8_to_rgba8888(th: i32, tw: i32, bh: i32, bw: i32, src: *const u8, dst: *mut u8) {
        count(C_CONVERT_A8_RGBA8888);
        a8_to_rgba8888(th, tw, bh, bw, src, dst, addr_of!(gr_gamma_ramp) as *const i32);
    }
    converter!(rs_gl_backend_565_to_rgb888, C_CONVERT_565_RGB888, c565_to_rgb888);
    converter!(rs_gl_backend_888_to_rgb888, C_CONVERT_888_RGB888, c888_to_rgb888);
    converter!(rs_gl_backend_4444_to_rgba8888, C_CONVERT_4444_RGBA8888, c4444_to_rgba8888);
    converter!(rs_gl_backend_1555_to_rgba8888, C_CONVERT_1555_RGBA8888, c1555_to_rgba8888);
    converter!(rs_gl_backend_8888_to_rgba8888, C_CONVERT_8888_RGBA8888, c8888_to_rgba8888);
    converter!(rs_gl_backend_4444_to_rgba4444, C_CONVERT_4444_RGBA4444, c4444_to_rgba4444);
    converter!(rs_gl_backend_1555_to_rgba5551, C_CONVERT_1555_RGBA5551, c1555_to_rgba5551);
    converter!(rs_gl_backend_888_to_rgba5551, C_CONVERT_888_RGBA5551, c888_to_rgba5551);
    converter!(rs_gl_backend_8888_to_rgba4444, C_CONVERT_8888_RGBA4444, c8888_to_rgba4444);

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_build_mipmaps(
        format: i32, levels: i32, wd: i32, h: i32, src: *const u8, dst: *mut u8,
    ) -> *mut u8 {
        count(C_BUILD_MIPMAPS);
        build_mipmaps(format, gl_backend_cb_bytes_per_pixel(format), levels, wd, h, src, dst)
    }

    // ---- The texture cache ---------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tcache_close() {
        count(C_TCACHE_CLOSE);
        rs_gl_backend_tcache_flush();
        gl_texture_mem_used = 0;
        gl_texture_mem_frame = 0;
        if !gl_tcache_entries.is_null() {
            gl_backend_cb_delete(gl_tcache_entries as *mut c_void);
            gl_tcache_entries = null_mut();
        }
        if !gl_convert_buffer.is_null() {
            gl_backend_cb_delete(gl_convert_buffer as *mut c_void);
            gl_convert_buffer = null_mut();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_texture_init() {
        count(C_TEXTURE_INIT);
        gl_backend_cb_read_packed_pixels();
        gl_tcache_entries = gl_backend_cb_new(MAX_BITMAPS as usize * size_of::<Entry>()) as *mut Entry;
        if gl_tcache_entries.is_null() {
            gl_backend_cb_exit(1);
        }
        for i in 0..MAX_BITMAPS {
            let t = entry(i);
            (*t).gl_id = -1;
            (*t).bitmap = -1;
            (*t).size = 0;
            (*t).used = 0;
        }
        unbind_all();
        gl_texture_mem_used = 0;
        gl_texture_mem_frame = 0;
        gr_opengl_next_texture_id = 1;
        let mut max_size = 0;
        gl_shim_glGetIntegerv(GL_MAX_TEXTURE_SIZE, &mut max_size);
        if max_size > CACHED_SIZE_MAX {
            max_size = CACHED_SIZE_MAX;
        }
        (*scr()).max_bitmap_w = max_size;
        (*scr()).max_bitmap_h = max_size;
        gl_convert_buffer = gl_backend_cb_new(max_size.wrapping_mul(max_size).wrapping_mul(4) as isize as usize) as *mut u8;
    }

    /// Leaves a slot used this frame alone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_delete_texture(e: *mut Entry) {
        count(C_DELETE_TEXTURE);
        if (*e).bitmap > -1 && (*e).used == 0 {
            let id = (*e).gl_id as u32;
            gl_shim_glDeleteTextures(1, &id);
            crate::texture_filter::gl_deleted(e.offset_from(entry(0)) as usize);
            unbind((*e).bitmap);
            gl_texture_mem_used = gl_texture_mem_used.wrapping_sub((*e).size);
            (*e).bitmap = -1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tcache_flush() {
        count(C_TCACHE_FLUSH);
        gl_shim_glFinish();
        for i in 0..MAX_BITMAPS {
            rs_gl_backend_delete_texture(entry(i));
        }
        if gl_texture_mem_used != 0 {
            gl_backend_cb_message(0, gl_texture_mem_used);
            gl_texture_mem_used = 0;
        }
        unbind_all();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tcache_frame() {
        count(C_TCACHE_FRAME);
        unbind_all();
        gl_texture_mem_frame = 0;
        gl_frame_count = gl_frame_count.wrapping_add(1);
        for i in 0..MAX_BITMAPS {
            (*entry(i)).used = 0;
        }
    }

    /// How a level goes to OpenGL: the pixel type, the format, the internal format.
    type Upload = (u32, u32, i32);
    const RGBA8: Upload = (GL_UNSIGNED_BYTE, GL_RGBA, GL_RGBA as i32);
    const RGB8: Upload = (GL_UNSIGNED_BYTE, GL_RGB, GL_RGB as i32);
    const RGBA4: Upload = (GL_UNSIGNED_SHORT_4_4_4_4, GL_RGBA, GL_RGBA4);
    const RGB5A1: Upload = (GL_UNSIGNED_SHORT_5_5_5_1, GL_RGBA, GL_RGB5_A1);
    type Converter = unsafe extern "C" fn(i32, i32, i32, i32, *const u8, *mut u8);

    /// A picture of the bitmap manager that fills its texture, in bytes R, G, B, A ([Display] Mipmaps).
    unsafe fn level_rgba(format: i32, wd: i32, h: i32, src: *const u8) -> alloc::vec::Vec<u8> {
        let n = wd as usize * h as usize;
        let mut v = alloc::vec![255u8; n * 4];
        let d = v.as_mut_ptr();
        match format {
            FMT_4444 => c4444_to_rgba8888(h, wd, h, wd, src, d),
            FMT_1555 => c1555_to_rgba8888(h, wd, h, wd, src, d),
            FMT_8888 => c8888_to_rgba8888(h, wd, h, wd, src, d),
            _ => {
                let mut rgb = alloc::vec![0u8; n * 3];
                let to = if format == FMT_888 { c888_to_rgb888 } else { c565_to_rgb888 };
                to(h, wd, h, wd, src, rgb.as_mut_ptr());
                for (t, c) in v.chunks_exact_mut(4).zip(rgb.chunks_exact(3)) {
                    t[..3].copy_from_slice(c);
                }
            }
        }
        v
    }

    /// Uploads bitmap bm into the bound texture of slot e.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_create_texture(bm: i32, e: *mut Entry, update: i32, _unused: i32) {
        count(C_CREATE_TEXTURE);
        let old_pool = gl_backend_cb_get_mempool();
        gl_backend_cb_set_mempool(null_mut());
        if (*e).used != 0 {
            gl_shim_glFinish();
        }
        if update == 0 {
            rs_gl_backend_delete_texture(e);
        }
        let (mut wd, mut h, mut num_pixels, mut levels) = (0, 0, 0, 0);
        gl_backend_cb_mipmap_info(bm, &mut wd, &mut h, &mut num_pixels, &mut levels);
        let (mut data, mut palette) = (null_mut(), null_mut());
        let format = gl_backend_cb_bm_lock(bm, &mut data, &mut palette);
        let bpp = gl_backend_cb_bytes_per_pixel(format);
        if format == 0 {
            gl_backend_cb_set_mempool(old_pool);
            gl_backend_cb_message(1, bm);
            return;
        }

        let mut tex_w = texture_side(wd, gl_min_texture_w, (*scr()).max_bitmap_w);
        let mut tex_h = texture_side(h, gl_min_texture_h, (*scr()).max_bitmap_h);
        if gl_square_textures != 0 {
            tex_w = tex_w.max(tex_h);
            tex_h = tex_w;
        }
        if tex_w < 1 || tex_h < 1 {
            gl_backend_cb_bm_unlock(bm); // the memory pool is not restored here
            return;
        }

        (*e).u_scale = (w(wd as f32) / w(tex_w as f32)) as f32;
        (*e).v_scale = (w(h as f32) / w(tex_h as f32)) as f32;
        let mut src: *const u8 = data;
        let mut dst = gl_convert_buffer;
        if levels > 1 {
            src = gl_convert_buffer;
            dst = rs_gl_backend_build_mipmaps(format, levels, wd, h, data, gl_convert_buffer);
        }

        let packed = gl_packed_pixels_supported != 0 && gr_opengl_packed_pixels != 0;
        let (convert, (ty, format_gl, internal)): (Option<Converter>, Upload) = match (format, packed) {
            (FMT_8_ALPHA, _) => (Some(rs_gl_backend_a8_to_rgba8888), RGBA8),
            (FMT_888, true) => (Some(rs_gl_backend_888_to_rgba5551), RGB5A1),
            (FMT_888, false) => (Some(rs_gl_backend_888_to_rgb888), RGB8),
            (FMT_4444, true) => (Some(rs_gl_backend_4444_to_rgba4444), RGBA4),
            (FMT_4444, false) => (Some(rs_gl_backend_4444_to_rgba8888), RGBA8),
            (FMT_1555, true) => (Some(rs_gl_backend_1555_to_rgba5551), RGB5A1),
            (FMT_1555, false) => (Some(rs_gl_backend_1555_to_rgba8888), RGBA8),
            (FMT_565, _) => (Some(rs_gl_backend_565_to_rgb888), RGB8),
            (FMT_8888, true) => (Some(rs_gl_backend_8888_to_rgba4444), RGBA4),
            (FMT_8888, false) => (Some(rs_gl_backend_8888_to_rgba8888), RGBA8),
            _ => (None, RGBA8),
        };
        let pixels = dst as *const c_void;
        // [Display] Mipmaps (round 22): the smaller copies of a texture without any, from its picture in bytes.
        let copies = if crate::mipmaps::wanted(e.offset_from(entry(0)) as usize, format, levels, (wd, h), (tex_w, tex_h)) {
            Some(crate::mipmaps::make(&level_rgba(format, wd, h, data), wd, h))
        } else {
            None
        };
        let mut level = 0;
        loop {
            match convert {
                Some(f) => f(tex_h, tex_w, h, wd, src, dst),
                None => count(E_NO_CONVERTER),
            }
            if ty != GL_UNSIGNED_BYTE {
                count(E_PACKED);
            }
            let last = levels == 1 || (wd == 1 && h == 1);
            if level == 0 {
                if update != 0 {
                    gl_shim_glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, tex_w, tex_h, format_gl, ty, pixels);
                } else {
                    gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                    let min = if levels != 1 || copies.is_some() { GL_LINEAR_MIPMAP_LINEAR } else { GL_LINEAR };
                    gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, min);
                }
            }
            gl_shim_glTexImage2D(GL_TEXTURE_2D, level, internal, tex_w, tex_h, 0, format_gl, ty, pixels);
            if last {
                break;
            }
            src = src.offset(bpp.wrapping_mul(wd).wrapping_mul(h) as isize);
            tex_w = (tex_w / 2).max(1);
            tex_h = (tex_h / 2).max(1);
            wd = (wd / 2).max(1);
            h = (h / 2).max(1);
            level += 1;
        }
        if let Some(c) = copies {
            let (w, h) = (wd as usize, h as usize);
            let mut at = w * h * 4;
            for l in 1..crate::mipmaps::levels(w, h) {
                let (w, h) = ((w >> l).max(1), (h >> l).max(1));
                gl_shim_glTexImage2D(GL_TEXTURE_2D, l as i32, internal, w as i32, h as i32, 0, GL_RGBA, GL_UNSIGNED_BYTE, c[at..].as_ptr().cast());
                at += w * h * 4;
            }
        }

        gl_backend_cb_bm_unlock(bm);
        let size = tex_h.wrapping_mul(tex_w).wrapping_mul(2);
        (*e).bitmap = bm;
        (*e).size = size;
        gl_texture_mem_frame = gl_texture_mem_frame.wrapping_add(size);
        if update == 0 {
            gl_texture_mem_used = gl_texture_mem_used.wrapping_add(size);
        }
        gl_backend_cb_set_mempool(old_pool);
    }

    /// gr_opengl_tcache_set past the handle's test: bm >= 0. `through`: the entry point that asked, counted with it.
    #[inline(always)]
    unsafe fn set_texture(bm: i32, u: *mut f32, v: *mut f32, stage: i32, through: usize) {
        let e = entry(gl_backend_cb_current_frame(bm));
        if *bound(stage) == bm && (*e).bitmap == bm {
            (*e).used = (*e).used.wrapping_add(1);
            *u = (*e).u_scale;
            *v = (*e).v_scale;
            return;
        }
        if through != C_TCACHE_SET {
            count(through);
        }
        bind_texture(bm, e, u, v, stage);
    }
    #[inline(never)]
    unsafe fn bind_texture(bm: i32, e: *mut Entry, u: *mut f32, v: *mut f32, stage: i32) {
        count(C_TCACHE_SET);
        if (*e).gl_id < 0 {
            (*e).gl_id = gr_opengl_next_texture_id;
            gr_opengl_next_texture_id = gr_opengl_next_texture_id.wrapping_add(1);
        }
        stage_active(GL_TEXTURE0_ARB.wrapping_add(stage as u32));
        gl_shim_glBindTexture(GL_TEXTURE_2D, (*e).gl_id as u32);
        let fresh = (*e).bitmap < 0;
        if (*e).bitmap < 0 {
            gl_shim_glPixelStorei(GL_UNPACK_ALIGNMENT, 2);
            rs_gl_backend_create_texture(bm, e, 0, 0);
            (*e).dirty = 0;
        }
        if (*e).dirty != 0 {
            gl_shim_glPixelStorei(GL_UNPACK_ALIGNMENT, 2);
            rs_gl_backend_create_texture(bm, e, 1, 0);
            (*e).dirty = 0;
        }
        if let Some(n) = crate::texture_filter::gl_bind(e.offset_from(entry(0)) as usize, stage == 0, fresh, max_anisotropy) {
            gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_ANISOTROPY, n);
        }
        *u = (*e).u_scale;
        *v = (*e).v_scale;
        *bound(stage) = (*e).bitmap;
        (*e).used = (*e).used.wrapping_add(1);
        gr_opengl_current_mode = MODE_INVALID;
        stage_active(GL_TEXTURE0_ARB);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tcache_set(bm: i32, u: *mut f32, v: *mut f32, stage: i32) -> i32 {
        if bm < 0 {
            *bound(stage) = -1;
            return 0;
        }
        set_texture(bm, u, v, stage, C_TCACHE_SET);
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_mark_texture_dirty(bm: i32) {
        count(C_MARK_TEXTURE_DIRTY);
        (*entry(gl_backend_cb_current_frame(bm))).dirty = 1;
        unbind(bm);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tcache_free(bm: i32) {
        count(C_TCACHE_FREE);
        let frame = gl_backend_cb_current_frame(bm);
        unbind(bm);
        rs_gl_backend_delete_texture(entry(frame));
        (*entry(frame)).bitmap = -1;
    }

    // ---- The state -------------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_get_current_mode() -> *mut u32 {
        count(C_GET_CURRENT_MODE);
        addr_of_mut!(gr_opengl_current_mode)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_mode(mode: u32) {
        if mode != gr_opengl_current_mode {
            change_mode(mode);
        }
    }
    /// [Display] AnisotropicFilter: the driver's largest value, 0 without the extension.
    unsafe fn max_anisotropy() -> i32 {
        let list = gl_shim_glGetString(GL_EXTENSIONS);
        let has = |name: &core::ffi::CStr| !list.is_null() && crate::texture_filter::has_name(core::ffi::CStr::from_ptr(list).to_bytes(), name.to_bytes());
        let mut max = 0;
        if has(c"GL_EXT_texture_filter_anisotropic") || has(c"GL_ARB_texture_filter_anisotropic") {
            gl_shim_glGetIntegerv(GL_MAX_TEXTURE_MAX_ANISOTROPY, &mut max);
        }
        max
    }
    #[inline(never)]
    unsafe fn change_mode(mode: u32) {
        count(C_SET_MODE);
        gr_opengl_current_mode = mode;
        let field = |n: u32| (mode >> (n * 5)) & 0x1f;
        let (texture, color, alpha, blend, zbuffer, fog) = (field(0), field(1), field(2), field(3), field(4), field(5));

        stage_active(GL_TEXTURE1_ARB);
        if texture < 4 {
            gl_shim_glDisable(GL_TEXTURE_2D);
            gl_shim_glDisableClientState(GL_TEXTURE_COORD_ARRAY);
        } else {
            gl_shim_glEnable(GL_TEXTURE_2D);
            gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);
        }
        stage_active(GL_TEXTURE0_ARB);
        gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, if texture < 4 { GL_MODULATE } else { GL_DECAL });
        gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);

        match texture {
            0 => {
                gl_shim_glDisable(GL_TEXTURE_2D);
                *bound(0) = -1; // gr_opengl_tcache_set(-1, NULL, NULL, 0)
            }
            1..=4 => {
                let wrap = if texture == 1 || texture == 4 { GL_REPEAT } else { GL_CLAMP };
                gl_shim_glEnable(GL_TEXTURE_2D);
                gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, wrap);
                gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, wrap);
                if let Some(n) = crate::texture_filter::gl_wrap(wrap == GL_REPEAT) {
                    gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_ANISOTROPY, n);
                }
            }
            _ => {}
        }

        let factors = match blend {
            0 => Some((GL_ONE, GL_ZERO)),
            1 if gl_blend_add_one_one != 0 => Some((GL_ONE, GL_ONE)),
            1 | 2 => Some((GL_SRC_ALPHA, GL_ONE)),
            3 => Some((GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA)),
            4 => Some((GL_SRC_ALPHA, GL_ONE_MINUS_SRC_COLOR)),
            5 => Some((GL_DST_COLOR, GL_ZERO)),
            _ => None,
        };
        if let Some((s, d)) = factors {
            gl_shim_glBlendFunc(s, d);
        }

        match color {
            0 | 2 => gr_opengl_vertex_color = 0,
            1 => gr_opengl_vertex_color = 1,
            _ => {}
        }
        match alpha {
            0 | 3 => gr_opengl_vertex_alpha = 0,
            1 | 2 => gr_opengl_vertex_alpha = 1,
            _ => {}
        }

        if zbuffer <= 4 {
            let func = match zbuffer {
                1 | 4 => Some(GL_LEQUAL),
                2 => Some(GL_EQUAL),
                _ => None,
            };
            if let Some(f) = func {
                gl_shim_glEnable(GL_DEPTH_TEST);
                gl_shim_glDepthFunc(f);
            } else {
                gl_shim_glDisable(GL_DEPTH_TEST);
            }
            gl_shim_glDepthMask((zbuffer >= 3) as u8);
        }

        if fog <= 3 {
            if fog < 3 && (*scr()).fog_enabled != 0 {
                gl_shim_glEnable(GL_FOG);
            } else {
                gl_shim_glDisable(GL_FOG);
            }
        }
    }

    #[inline(always)]
    unsafe fn page_in(bm: i32, stage: i32, through: usize) {
        if bm > -1 {
            set_texture(bm, addr_of_mut!(gr_opengl_texture_u_scale), addr_of_mut!(gr_opengl_texture_v_scale), stage, through);
        }
    }
    #[inline(always)]
    unsafe fn set_bitmap(mode: u32, bm: i32, stage: i32) {
        page_in(bm, stage, C_SET_BITMAP);
        rs_gl_backend_set_mode(mode);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_page_in(bm: i32, stage: i32) {
        page_in(bm, stage, C_PAGE_IN);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_bitmap(mode: u32, bm: i32, stage: i32) {
        set_bitmap(mode, bm, stage);
    }

    /// Without GL_ARB_multitexture the two entry points stay NULL and are called anyway.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_init_multitexture() {
        count(C_INIT_MULTITEXTURE);
        let extensions = gl_shim_glGetString(GL_EXTENSIONS);
        if rs_gl_backend_extension_supported(c"GL_ARB_multitexture".as_ptr(), extensions) {
            let mut num_units = 0;
            gl_shim_glGetIntegerv(GL_MAX_TEXTURE_UNITS_ARB, &mut num_units);
            if num_units < 2 {
                gl_backend_cb_no_multitexture();
                gl_backend_cb_exit(-1);
            }
            gl_active_texture_arb = gl_backend_cb_get_proc(0);
            gl_client_active_texture_arb = gl_backend_cb_get_proc(1);
        } else {
            crate::report::no_opengl("its driver draws only one texture at a time");
        }
        rs_gl_backend_setup_multitexture_state();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_extension_supported(name: *const c_char, extensions: *const c_char) -> bool {
        count(C_EXTENSION_SUPPORTED);
        !extensions.is_null() && !strstr(extensions, name).is_null()
    }

    // ---- Init and the frame --------------------------------------------------------------------------------------------

    /// The pixel-space projection of the clip rectangle, and its viewport.
    unsafe fn clip_projection() {
        let s = scr();
        let x = (*s).offset_x.wrapping_add((*s).clip_left);
        let y = (*s).clip_top.wrapping_add((*s).offset_y);
        gl_shim_glMatrixMode(GL_PROJECTION);
        gl_shim_glLoadIdentity();
        gl_shim_glOrtho(
            x as f64,
            x.wrapping_add((*s).clip_width) as f64,
            y.wrapping_add((*s).clip_height) as f64,
            y as f64,
            -1.0,
            1.0,
        );
        let vy = (*s).max_h.wrapping_sub((*s).clip_height).wrapping_sub(y);
        gl_shim_glViewport(x, vy, (*s).clip_width, (*s).clip_height);
        gl_shim_glMatrixMode(GL_MODELVIEW);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_init_context(hwnd: *mut c_void) {
        count(C_INIT_CONTEXT);
        gr_opengl_current_mode = MODE_INVALID;
        if gl_context_initialized != 0 {
            unbind_all(); // gr_opengl_tcache_set(-1) on both stages
        }
        gl_backend_cb_attach_window(hwnd);
        clip_projection();
        gl_shim_glLoadIdentity();

        gl_shim_glAlphaFunc(GL_GREATER, 0.0);
        gl_shim_glEnable(GL_ALPHA_TEST);
        gl_shim_glEnable(GL_BLEND);
        gl_shim_glDisable(GL_DITHER);
        gl_shim_glEnableClientState(GL_VERTEX_ARRAY);
        gl_shim_glEnableClientState(GL_COLOR_ARRAY);
        gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);
        gl_shim_glCullFace(GL_FRONT);
        gl_shim_glHint(GL_PERSPECTIVE_CORRECTION_HINT, GL_NICEST);
        gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
        if gl_context_initialized == 0 {
            rs_gl_backend_init_multitexture();
            gl_backend_cb_describe_pixel_format();
            gl_context_initialized = 1;
            rs_gl_backend_texture_init();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_init(hwnd: *mut c_void) {
        count(C_INIT);
        match (*scr()).window_mode {
            200 => rs_gl_backend_init_context(hwnd),
            201 => gl_backend_cb_error(0),
            202 => {}
            _ => gl_backend_cb_error(1),
        }
        let version = gl_shim_glGetString(GL_VERSION);
        let extensions = gl_shim_glGetString(GL_EXTENSIONS);
        gl_packed_pixels_supported = (!strstr(version, c"1.2".as_ptr()).is_null()
            || !strstr(extensions, c"GL_APPLE_packed_pixel".as_ptr()).is_null()) as u8;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_close() {
        count(C_CLOSE);
        gl_backend_cb_close_context();
        rs_gl_backend_tcache_close();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_flip() {
        count(C_FLIP);
        if !gl_hdc.is_null() {
            gl_backend_cb_swap_buffers();
        }
        if gl_context_initialized != 0 {
            rs_gl_backend_tcache_frame();
        }
    }

    /// A black rectangle over the clip rectangle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_clear() {
        count(C_CLEAR);
        rs_gl_backend_set_mode(0);
        gl_shim_glColor4ub(0, 0, 0, 255);
        gl_shim_glDisable(GL_BLEND);
        let s = scr();
        gl_shim_glRecti(
            (*s).clip_left.wrapping_add((*s).offset_x),
            (*s).clip_top.wrapping_add((*s).offset_y),
            (*s).clip_right.wrapping_add((*s).offset_x).wrapping_add(1),
            (*s).clip_bottom.wrapping_add((*s).offset_y).wrapping_add(1),
        );
        gl_shim_glEnable(GL_BLEND);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_zbuffer_clear() {
        count(C_ZBUFFER_CLEAR);
        rs_gl_backend_set_mode(4 << 20);
        gl_shim_glClearDepth(1.0);
        gl_shim_glDepthRange(0.0, 1.0);
        gl_shim_glClear(GL_DEPTH_BUFFER_BIT);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_viewport() {
        count(C_SET_VIEWPORT);
        clip_projection();
    }

    // ---- Drawing ----------------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_apply_tint(rgb: *mut u8) {
        count(C_APPLY_TINT);
        let t = tint([*rgb, *rgb.add(1), *rgb.add(2)], (*scr()).tint);
        *rgb = t[0];
        *rgb.add(1) = t[1];
        *rgb.add(2) = t[2];
    }
    #[inline(always)]
    unsafe fn tint_if_on(c: &mut [u8; 4]) {
        if (*scr()).tint_enabled != 0 {
            rs_gl_backend_apply_tint(c.as_mut_ptr());
        }
    }
    /// The arrays of one draw, on stage 0.
    #[inline(always)]
    unsafe fn arrays(tc: *const [f32; 4], pts: *const [f32; 3], colors: *const [u8; 4]) {
        stage_active(GL_TEXTURE0_ARB);
        gl_shim_glTexCoordPointer(4, GL_FLOAT, 0, tc as *const c_void);
        gl_shim_glVertexPointer(3, GL_FLOAT, 0, pts as *const c_void);
        gl_shim_glColorPointer(4, GL_UNSIGNED_BYTE, 0, colors as *const c_void);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_bitmap(
        bm: i32, x: i32, y: i32, wd: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32,
    ) {
        count(C_BITMAP);
        if wd < 1 || h < 1 {
            return;
        }
        set_bitmap(mode, bm, 0);
        let s = scr();
        let gc = (*s).color;
        let mut color = [255, 255, 255, 255];
        if gr_opengl_vertex_color == 0 {
            color = [gc.r, gc.g, gc.b, 255];
        }
        if gr_opengl_vertex_alpha == 0 {
            color[3] = gc.a;
        }
        let (mut bw, mut bh) = (0, 0);
        gl_backend_cb_get_dimensions(bm, &mut bw, &mut bh);
        let coord = |n: i32, scale: f32, size: i32| (w(n as f32) * w(scale) / w(size as f32)) as f32;
        let u0 = coord(sx, gr_opengl_texture_u_scale, bw);
        let v0 = coord(sy, gr_opengl_texture_v_scale, bh);
        let u1 = coord(sx.wrapping_add(sw), gr_opengl_texture_u_scale, bw);
        let v1 = coord(sy.wrapping_add(sh), gr_opengl_texture_v_scale, bh);
        let (left, top) = ((*s).offset_x.wrapping_add(x), y.wrapping_add((*s).offset_y));
        let (x0, y0) = (left as f32, top as f32);
        let (x1, y1) = (left.wrapping_add(wd) as f32, top.wrapping_add(h) as f32);

        let pts = [[x0, y0, -1.0f32], [x1, y0, -1.0], [x1, y1, -1.0], [x0, y1, -1.0]];
        let tc = [[u0, v0, 0.0f32, 1.0], [u1, v0, 0.0, 1.0], [u1, v1, 0.0, 1.0], [u0, v1, 0.0, 1.0]];
        tint_if_on(&mut color); // the four corners have one colour; the C++ tints each
        let colors = [color; 4];
        arrays(tc.as_ptr(), pts.as_ptr(), colors.as_ptr());
        set_bitmap(mode, bm, 0);
        gl_shim_glDrawArrays(GL_POLYGON, 0, 4);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_color() {
        count(C_SET_COLOR);
    }

    /// The current colour, tinted, for a line.
    unsafe fn line_color() {
        let gc = (*scr()).color;
        let mut c = [gc.r, gc.g, gc.b, gc.a];
        tint_if_on(&mut c);
        gl_shim_glColor4ubv(c.as_ptr());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32) {
        count(C_LINE);
        rs_gl_backend_set_mode(mode); // gr_opengl_set_bitmap(mode, -1, 0)
        line_color();
        gl_shim_glBegin(GL_LINE_STRIP);
        for (x, y) in [(x1, y1), (x2, y2)] {
            let (ox, oy) = ((*scr()).offset_x, (*scr()).offset_y);
            gl_shim_glVertex2i(cvtt(ox as f64 + w(x)), cvtt(oy as f64 + w(y)));
        }
        gl_shim_glEnd();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_line_3d(v1: *const Vertex, v2: *const Vertex, mode: u32) {
        count(C_LINE_3D);
        rs_gl_backend_set_mode(mode);
        line_color();
        gl_shim_glBegin(GL_LINE_STRIP);
        for v in [v1, v2] {
            gl_shim_glVertex3f((*v).sx, (*v).sy, depth(v));
        }
        gl_shim_glEnd();
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_setup_multitexture_state() {
        count(C_SETUP_MULTITEXTURE_STATE);
        stage_active(GL_TEXTURE1_ARB);
        gl_shim_glHint(GL_PERSPECTIVE_CORRECTION_HINT, GL_NICEST);
        gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP);
        gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP);
        gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        gl_shim_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
        gl_shim_glEnableClientState(GL_TEXTURE_COORD_ARRAY);
        stage_active(GL_TEXTURE0_ARB);
        gl_shim_glEnable(GL_TEXTURE_2D);
        gl_shim_glHint(GL_PERSPECTIVE_CORRECTION_HINT, GL_NICEST);
        gl_shim_glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
    }

    /// The C++ has room for 30 vertices and writes past its arrays after that; here there is room for 64 and the rest is
    /// left out (counted).
    const MAX_POLY: usize = 64;

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_tmapper(nv: i32, verts: *const *const Vertex, mode: u32) {
        count(C_TMAPPER);
        let mut colors = MaybeUninit::<[[u8; 4]; MAX_POLY]>::uninit();
        let mut pts = MaybeUninit::<[[f32; 3]; MAX_POLY]>::uninit();
        let mut tc = MaybeUninit::<[[f32; 4]; MAX_POLY]>::uninit();
        let colors = colors.as_mut_ptr() as *mut [u8; 4];
        let pts = pts.as_mut_ptr() as *mut [f32; 3];
        let tc = tc.as_mut_ptr() as *mut [f32; 4];
        let s = scr();
        set_bitmap(mode, (*s).texture, 0);
        let mut nv = nv;
        if nv > 30 {
            count(E_TMAPPER_OVERFLOW);
            nv = nv.min(MAX_POLY as i32);
        }
        let gc = (*s).color;
        let lut = addr_of!(gr_color_gamma_lut) as *const f32;
        for i in 0..nv.max(0) as usize {
            let v = *verts.add(i);
            let has = (*v).has;
            let a = if gr_opengl_vertex_alpha != 0 {
                255
            } else if has & 8 != 0 {
                (*v).a
            } else {
                gc.a
            };
            let mut c = if gr_opengl_vertex_color != 0 {
                [255, 255, 255, a]
            } else if has & 4 != 0 {
                let g = |k: u8| cvtt(w(*lut.add(k as usize))) as u8;
                [g((*v).r), g((*v).g), g((*v).b), a]
            } else {
                [gc.r, gc.g, gc.b, a]
            };
            tint_if_on(&mut c);
            *colors.add(i) = c;
            *tc.add(i) = if has & 1 != 0 {
                let q = (*v).sw;
                let u = (w(q) * w((*v).u) * w(gr_opengl_texture_u_scale)) as f32;
                let t = (w(q) * (w(gr_opengl_texture_v_scale) * w((*v).v))) as f32;
                [u, t, 0.0, q]
            } else {
                [0.0, 0.0, 0.0, 1.0] // never written in the original (the settle site in gr_opengl.cpp)
            };
            *pts.add(i) = [(*v).sx, (*v).sy, depth(v)];
        }
        arrays(tc, pts, colors);
        set_bitmap(mode, (*s).texture, 0);
        gl_shim_glDrawArrays(GL_POLYGON, 0, nv);
    }

    /// The back buffer as R, G, B, A bytes, top row first.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_read_backbuffer(x: i32, y: i32, wd: i32, h: i32, buf: *mut u8) -> i32 {
        count(C_READ_BACKBUFFER);
        gl_shim_glReadBuffer(GL_BACK);
        let y0 = (*scr()).max_h.wrapping_sub(y).wrapping_sub(h);
        gl_shim_glReadPixels(x, y0, wd, h, GL_RGBA, GL_UNSIGNED_BYTE, buf as *mut c_void);
        flip_rows(buf, wd, h);
        FMT_8888
    }

    /// Linear fog.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_fog(set_range: i32) {
        count(C_SET_FOG);
        gr_opengl_current_mode = MODE_INVALID;
        let s = scr();
        if (*s).fog_enabled == 0 {
            gl_shim_glDisable(GL_FOG);
            return;
        }
        gl_shim_glEnable(GL_FOG);
        gl_shim_glFogi(GL_FOG_MODE, GL_LINEAR);
        gl_shim_glHint(GL_FOG_HINT, GL_NICEST);
        if set_range != 0 {
            let d = |z: f32| vertex_depth(z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax);
            gl_shim_glFogf(GL_FOG_START, d(gl_backend_cb_scale_by_far_clip((*s).fog_near)));
            let far = gl_backend_cb_scale_by_far_clip((*s).fog_far);
            gl_shim_glFogf(GL_FOG_END, d((w(far) * w(1.01f32)) as f32));
        }
        // 1 / 255 folded in double, as clang folds the C++'s (Sum.exe holds the float: the last bit of 126 of the 256
        // values; left so by the owner's rule, const-fold.md group 3).
        let c = |v: u8| (v as f64 * (1.0f64 / 255.0f64)) as f32;
        let fc = (*s).fog_color;
        let color = [c(fc.r), c(fc.g), c(fc.b), 1.0f32];
        gl_shim_glFogfv(GL_FOG_COLOR, color.as_ptr());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_set_antialias(_on: bool) {
        count(C_SET_ANTIALIAS);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_gl_backend_clamp_ubyte(v: *mut u8, lo: u8, hi: u8) {
        count(C_CLAMP_UBYTE);
        if *v < lo {
            *v = lo;
        } else if *v > hi {
            *v = hi;
        }
    }
}
