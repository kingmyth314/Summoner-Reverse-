//! Round 11 of the parallel Rust port (2026-12-19): the bitmap table, the picture files and the JPEG writer:
//! vsdk/bmpman.cpp, vsdk/targautils.cpp, vsdk/unnamed_jpeg_write_0x5565e0.cpp. Notes: src/rust/notes/bitmaps.md; glue:
//! src/decomp/modern/rust_bitmaps.cpp.
//!
//! - The data stays the C++'s (`bm_bitmaps`, the lists, the hash tables, the name pool): plain global names. The entry is
//!   mirrored with size and offset asserts (the glue's header asserts the C++'s).
//! - `bitmaps_f_*`: File's members; `bitmaps_h_*`: the game's operator new / delete; `bitmaps_w_*`: calls that act on the
//!   world. All three are recorded and replayed in --rust-check. `bitmaps_r_*`: calls made live in every mode.
//! - A `File` has a destructor: the C++ frame (`bitmaps_fr_*`, the public names) owns it, the body here takes a pointer.
//! - Every array is reached through raw pointers, so an index out of range reads what the C++ reads.
//!
//! The functions: bitmaps/port.rs. Here: the counters and the pure helpers, which the crate's unit tests can reach.
#![allow(dead_code, clippy::all)]

use core::ptr::copy_nonoverlapping;

#[cfg(not(test))]
#[path = "bitmaps/port.rs"]
mod port;
#[cfg(not(test))]
pub use port::*;

macro_rules! ids {
    ($($n:ident)*) => { ids!(@ 0usize; $($n)*); };
    (@ $i:expr; $n:ident $($r:ident)*) => { pub const $n: usize = $i; ids!(@ $i + 1; $($r)*); };
    (@ $i:expr;) => { pub const C_FUNCTIONS: usize = $i; };
}
// The order of BITMAPS_FUNCTIONS in include/engine/rust/bitmaps_rust.h.
ids! {
    C_CMD_LOAD_MIPMAPS C_CMD_CHANGE_TEXTURE_RES C_CALC_NUM_PIXELS C_READ_VBM_HEADER C_SET_MARK C_RELEASE_FROM_MARK
    C_HASH_INSERT C_CLOSE C_FREE_DATA C_HANDLE_TO_INDEX C_SET_REDUCE_TEXTURES C_SET_REDUCED C_INIT C_FREE_ENTRY
    C_BYTES_PER_PIXEL C_BITS_PER_PIXEL C_GET_NUM_FRAMES C_GET_CURRENT_FRAME C_FIND C_HASH_NAME C_LOAD C_LOAD_INTERNAL
    C_READ_HEADER C_GET_TYPE_FROM_EXT C_ALLOC_ENTRY C_ALLOC_ENTRIES C_PREFER_VBM C_CREATE_MISSING C_RELOAD C_REPLACE_FILE
    C_IS_VALID_SIZE C_GET_DIMENSIONS C_GET_MIPMAP_INFO C_GET_FORMAT C_HAS_ALPHA C_GET_DATA C_LOCK C_LOCK_TGA C_LOCK_VBM
    C_LOCK_PCX C_LOCK_M2V C_UNLOCK C_GET_FILENAME C_RELEASE C_CREATE C_SET_PRELOAD_ON_LOAD C_IMIN
    C_TGA_RLE_ENCODE_ROW C_TGA_CONVERT_PIXELS C_BYTES_EQUAL C_TGA_READ_HEADER C_TGA_RLE_DECODE C_COPY_PIXELS_ADVANCE
    C_TGA_READ_BITMAP C_PCX_READ_HEADER C_PCX_READ_BITMAP C_M2V_READ_HEADER C_M2V_READ_BITMAP C_IMAGE_ERROR_STRING
    C_JPEG_WRITE_FILE
}
/// Events: a name cut to its buffer (the C++ would write past it), a JPEG taller than the original's 1,024-row table.
pub const C_EV_NAME_CUT: usize = C_FUNCTIONS;
pub const C_EV_JPEG_TALL: usize = C_FUNCTIONS + 1;
pub const C_COUNT: usize = C_FUNCTIONS + 2;
rs_counters!(rs_bitmaps_counters, BitmapsCounters, C_COUNT);

/// A planted fault of the acceptance runs ([Debug] RustBitmapsFault, read by the glue at bm_init): 1 = the first byte of
/// every .tga image off by 0x40; 2 = bitmap_entry::total_bytes one too large.
#[no_mangle]
pub static mut rs_bitmaps_fault: i32 = 0;

// bitmap_entry::type, ::anim_type, ::format
pub const TYPE_NONE: i32 = 0;
pub const TYPE_PCX: i32 = 1;
pub const TYPE_TGA: i32 = 2;
pub const TYPE_USER: i32 = 3;
pub const TYPE_VBM: i32 = 4;
pub const TYPE_M2V: i32 = 5;
pub const ANIM_NONE: i32 = 0;
pub const ANIM_HEADER: i32 = 1;
pub const ANIM_FRAME: i32 = 2;
pub const FORMAT_NONE: i32 = 0;
pub const FORMAT_8_PALETTED: i32 = 1;
pub const FORMAT_8_ALPHA: i32 = 2;
pub const FORMAT_565: i32 = 3;
pub const FORMAT_4444: i32 = 4;
pub const FORMAT_1555: i32 = 5;
pub const FORMAT_888: i32 = 6;
pub const FORMAT_8888: i32 = 7;
pub const FORMAT_88: i32 = 8;

// ---- Strings ----------------------------------------------------------------------------------------------------------------
pub(crate) unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
/// strchr / strrchr of one character: the index, or None.
pub(crate) unsafe fn find_char(s: *const u8, c: u8) -> Option<usize> {
    let mut i = 0;
    while *s.add(i) != 0 {
        if *s.add(i) == c {
            return Some(i);
        }
        i += 1;
    }
    None
}
pub(crate) unsafe fn rfind_char(s: *const u8, c: u8) -> Option<usize> {
    let mut i = 0;
    let mut at = None;
    while *s.add(i) != 0 {
        if *s.add(i) == c {
            at = Some(i);
        }
        i += 1;
    }
    at
}

/// A C string in a buffer of the C++'s size. The C++ copies without a test; here a text that does not fit is cut and
/// counted (C_EV_NAME_CUT). No name of the game's data comes near 256 bytes.
pub(crate) struct Text<const N: usize> {
    b: [u8; N],
    n: usize,
}
impl<const N: usize> Text<N> {
    pub fn new() -> Self {
        Text { b: [0; N], n: 0 }
    }
    pub fn clear(&mut self) {
        self.truncate(0);
    }
    pub fn truncate(&mut self, n: usize) {
        if n < self.n {
            self.n = n;
            self.b[n] = 0;
        }
    }
    pub fn push(&mut self, c: u8) {
        if self.n + 1 < N {
            self.b[self.n] = c;
            self.n += 1;
            self.b[self.n] = 0;
        } else {
            unsafe { count(C_EV_NAME_CUT) };
        }
    }
    pub fn lit(&mut self, s: &[u8]) -> &mut Self {
        for &c in s {
            self.push(c);
        }
        self
    }
    /// The first `n` bytes of `s`.
    pub unsafe fn bytes(&mut self, s: *const u8, n: usize) -> &mut Self {
        for i in 0..n {
            self.push(*s.add(i));
        }
        self
    }
    pub unsafe fn str(&mut self, s: *const u8) -> &mut Self {
        self.bytes(s, strlen(s))
    }
    /// "%d"
    pub fn int(&mut self, v: i32) -> &mut Self {
        let mut d = [0u8; 10];
        let mut k = 0;
        let mut u = v.unsigned_abs();
        loop {
            d[k] = b'0' + (u % 10) as u8;
            k += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        if v < 0 {
            self.push(b'-');
        }
        while k > 0 {
            k -= 1;
            self.push(d[k]);
        }
        self
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn ptr(&self) -> *const u8 {
        self.b.as_ptr()
    }
    /// After a C function wrote into the buffer.
    pub unsafe fn written(&mut self) -> *mut u8 {
        self.b.as_mut_ptr()
    }
    pub unsafe fn sync(&mut self) {
        self.b[N - 1] = 0;
        self.n = strlen(self.b.as_ptr());
    }
}

// ---- The table's arithmetic ---------------------------------------------------------------------------------------------------
pub(crate) fn calc_num_pixels(mut w: i32, mut h: i32, num_levels: i32) -> i32 {
    let mut total = 0i32;
    let mut i = 0;
    while i < num_levels {
        total = total.wrapping_add(w.wrapping_mul(h));
        w /= 2;
        h /= 2;
        i += 1;
    }
    total
}
pub(crate) fn bytes_per_pixel(format: i32) -> i32 {
    match format {
        FORMAT_565 | FORMAT_4444 | FORMAT_1555 | FORMAT_88 => 2,
        FORMAT_888 => 3,
        FORMAT_8888 => 4,
        _ => 1,
    }
}
/// bm_hash_name without the NULL test: rol 6, xor the lower-case character as a signed char; abs.
pub(crate) unsafe fn hash_name(name: *const u8, lower: impl Fn(i32) -> i32) -> i32 {
    let mut hash = 0u32;
    let mut p = name;
    while *p != 0 {
        hash = hash.rotate_left(6) ^ (lower(*p as i8 as i32) as i8 as i32 as u32);
        p = p.add(1);
    }
    (hash as i32).wrapping_abs()
}
fn round_texture_size(n: i32) -> i32 {
    match n {
        i32::MIN..=4 => 4,
        5..=8 => 8,
        9..=16 => 16,
        17..=32 => 32,
        33..=64 => 64,
        65..=128 => 128,
        _ => 256,
    }
}
pub(crate) fn is_valid_size(w: i32, h: i32) -> bool {
    round_texture_size(w) == w && round_texture_size(h) == h
}

// ---- The pixel codecs -----------------------------------------------------------------------------------------------------------
pub(crate) unsafe fn bytes_equal(a: *const u8, b: *const u8, n: i32) -> bool {
    count(C_BYTES_EQUAL);
    let mut i = 0usize;
    let mut left = n;
    loop {
        if *a.add(i) != *b.add(i) {
            return false;
        }
        i += 1;
        left = left.wrapping_sub(1);
        if left <= 0 {
            return true;
        }
    }
}

pub(crate) unsafe fn tga_convert_pixels(dst: *mut u8, src: *mut u8, n: i32, src_bpp: i32, dst_bpp: i32) -> i32 {
    count(C_TGA_CONVERT_PIXELS);
    if src_bpp == 2 {
        let p = src as *mut u16;
        if dst_bpp == 2 {
            // the SOURCE is changed and nothing written (the original's)
            for i in 0..n.max(0) as usize {
                p.add(i).write_unaligned(p.add(i).read_unaligned() ^ 0x8000);
            }
            return n.wrapping_mul(2);
        }
        if dst_bpp == 3 {
            let mut d = dst;
            for i in 0..n.max(0) as usize {
                let c = p.add(i).read_unaligned();
                *d = ((c & 0x1f) * 8) as u8;
                *d.add(1) = (((c >> 5) & 0x3f) * 4) as u8;
                *d.add(2) = (((c >> 11) & 0x1f) * 8) as u8;
                d = d.add(3);
            }
            return n.wrapping_mul(3);
        }
    }
    copy_nonoverlapping(src, dst, n.wrapping_mul(src_bpp) as usize);
    n.wrapping_mul(dst_bpp)
}

pub(crate) unsafe fn tga_rle_encode_row(dst: *mut u8, src: *mut u8, dst_bpp: i32, src_bpp: i32, row_bytes: i32) -> i32 {
    count(C_TGA_RLE_ENCODE_ROW);
    let step = src_bpp as isize;
    let mut src = src;
    let mut n = 1i32; // the packet's pixel count plus one
    let mut out = dst;
    let mut start: *mut u8 = core::ptr::null_mut();
    let mut prev: *mut u8 = core::ptr::null_mut();
    let min_run = if dst_bpp == 1 { 2 } else { 1 };
    let end = src.wrapping_offset(row_bytes as isize);
    let mut dup = 0i32;
    loop {
        if n == 0x81 {
            *out = 0x7f;
            if dup >= min_run {
                *out = 0xff;
                n = 2;
            }
            out = out.add(1);
            out = out.offset(tga_convert_pixels(out, start, n - 1, src_bpp, dst_bpp) as isize);
            n = 1;
        } else if n == 1 {
            start = src;
            prev = src;
            dup = 0;
            n = 2;
            src = src.wrapping_offset(step);
        } else {
            let mut advance = true;
            if bytes_equal(src, prev, dst_bpp) {
                dup += 1;
                if dup == min_run && n > dup + 1 {
                    *out = (n - min_run - 2) as u8;
                    out = out.add(1);
                    n = n - dup - 1;
                    out = out.offset(tga_convert_pixels(out, start, n, src_bpp, dst_bpp) as isize);
                    n = dup + 1;
                    start = src;
                }
            } else if dup >= min_run {
                *out = (dup | 0x80) as u8;
                out = out.add(1);
                out = out.offset(tga_convert_pixels(out, start, 1, src_bpp, dst_bpp) as isize);
                n = 1;
                advance = false;
            } else {
                dup = 0;
                prev = src;
            }
            if advance {
                n += 1;
                src = src.wrapping_offset(step);
            }
        }
        if !(src < end) {
            break;
        }
    }
    n -= 1;
    if n >= 1 {
        *out = (n - 1) as u8;
        if dup >= min_run {
            *out = ((n - 1) | 0x80) as u8;
            n = 1;
        }
        out = out.add(1);
        out = out.offset(tga_convert_pixels(out, start, n, src_bpp, dst_bpp) as isize);
    }
    out.offset_from(dst) as i32
}

pub(crate) unsafe fn copy_pixels_advance(n: i32, dst: *mut *mut u8, src: *mut *mut u8, size: i32) {
    count(C_COPY_PIXELS_ADVANCE);
    let bytes = n.wrapping_mul(size);
    copy_nonoverlapping(*src, *dst, bytes as usize);
    let d = *dst;
    let s = *src;
    *dst = d.offset(bytes as isize);
    *src = s.offset(bytes as isize);
}

pub(crate) unsafe fn tga_rle_decode(dst: *mut u8, src: *mut u8, num_pixels: i32, pixel_size: i32) -> i32 {
    count(C_TGA_RLE_DECODE);
    let mut d = dst;
    let mut s = src;
    let mut pixel = [0u8; 4]; // pixel_size is 1 to 4 (tga_read_bitmap's test of the header)
    let mut i = 0i32;
    while i < num_pixels {
        let c = *s as i32;
        s = s.add(1);
        if c & 0x80 != 0 {
            let run = (c & 0x7f) + 1;
            i += run;
            let mut pp = pixel.as_mut_ptr();
            copy_pixels_advance(1, &mut pp, &mut s, pixel_size);
            for _ in 0..run {
                copy_nonoverlapping(pixel.as_ptr(), d, pixel_size as usize);
                d = d.offset(pixel_size as isize);
            }
        } else {
            i += c + 1;
            copy_pixels_advance(c + 1, &mut d, &mut s, pixel_size);
        }
    }
    s.offset_from(src) as i32
}

/// The bytes of one .pcx line after line, read through the original's 1 KB buffer; `refill` reads the next 1 KB into it.
pub(crate) unsafe fn pcx_decode(data: *mut u8, width: i32, height: i32, bytes_per_line: i32, buffer: &mut [u8; 0x400],
                                mut refill: impl FnMut(&mut [u8; 0x400])) {
    let mut data = data;
    let mut n = 0i32;
    let mut c = 0u8;
    let mut pos = 0usize;
    let mut next = |buffer: &mut [u8; 0x400]| {
        let v = buffer[pos];
        pos += 1;
        if pos == 0x400 {
            refill(buffer);
            pos = 0;
        }
        v
    };
    for _ in 0..height.max(0) {
        let mut p = data;
        for x in 0..bytes_per_line.max(0) {
            if n == 0 {
                c = next(buffer);
                if c & 0xc0 == 0xc0 {
                    n = (c & 0x3f) as i32;
                    c = next(buffer);
                } else {
                    n = 1;
                }
            }
            if x < width {
                *p = c;
                p = p.add(1);
            }
            n -= 1;
        }
        data = data.offset(width as isize);
    }
}

// bm_image_error_string's messages, one literal with embedded NULs (the PCX return codes 0 to 6).
pub(crate) static IMAGE_ERRORS: &[u8] = b"No error.\0Error opening file.\0Couldn't read PCX header.\0Unsupported PCX version.\0\
Error reading data.\0Couldn't find palette information.\0Error writing data.\0";
pub(crate) unsafe fn image_error_string(n: i32) -> *const u8 {
    count(C_IMAGE_ERROR_STRING);
    let mut s = IMAGE_ERRORS.as_ptr();
    let mut k = n;
    while k != 0 {
        s = s.add(strlen(s) + 1);
        k = k.wrapping_sub(1);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lower(c: i32) -> i32 {
        if (65..=90).contains(&c) { c + 32 } else { c }
    }

    #[test]
    fn sizes_and_hash() {
        assert_eq!(calc_num_pixels(64, 32, 3), 64 * 32 + 32 * 16 + 16 * 8);
        assert_eq!(calc_num_pixels(64, 32, 0), 0);
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(bytes_per_pixel), [1, 1, 1, 2, 2, 2, 3, 4, 2, 1]);
        assert!(is_valid_size(4, 256) && !is_valid_size(2, 4) && !is_valid_size(512, 4) && !is_valid_size(100, 64));
        unsafe {
            assert_eq!(hash_name(b"AB\0".as_ptr(), lower), ((b'a' as i32) << 6) ^ b'b' as i32);
            assert_eq!(hash_name(b"ab\0".as_ptr(), lower), hash_name(b"AB\0".as_ptr(), lower));
            // a character above 0x7f is sign-extended
            assert_eq!(hash_name(b"\xe9\0".as_ptr(), lower), 0x17);
        }
    }

    #[test]
    fn rle_round_trip() {
        unsafe {
            for seed in 1u32..200 {
                let mut x = seed;
                let mut src = [0u8; 300];
                for k in 0..100 {
                    x = x.wrapping_mul(1103515245).wrapping_add(12345);
                    let v = if (x >> 16) % 3 == 0 { (x >> 20) as u8 } else if k > 0 { src[k * 3 - 3] } else { 7 };
                    src[k * 3] = v;
                    src[k * 3 + 1] = v ^ 1;
                    src[k * 3 + 2] = v.wrapping_mul(3);
                }
                let mut enc = [0u8; 900];
                let n = tga_rle_encode_row(enc.as_mut_ptr(), src.as_mut_ptr(), 3, 3, 300);
                let mut dec = [0u8; 300];
                assert_eq!(tga_rle_decode(dec.as_mut_ptr(), enc.as_mut_ptr(), 100, 3), n);
                assert_eq!(dec, src);
            }
        }
    }

    #[test]
    fn convert_and_text() {
        unsafe {
            let mut s = 0xffffu16.to_le_bytes();
            let mut d = [0u8; 3];
            assert_eq!(tga_convert_pixels(d.as_mut_ptr(), s.as_mut_ptr(), 1, 2, 3), 3);
            assert_eq!(d, [0xf8, 0xfc, 0xf8]);
            assert_eq!(tga_convert_pixels(d.as_mut_ptr(), s.as_mut_ptr(), 1, 2, 2), 2);
            assert_eq!(u16::from_le_bytes(s), 0x7fff);
            let mut t = Text::<16>::new();
            t.lit(b"a-mip").int(-120).lit(b".tga");
            assert_eq!(&t.b[..14], b"a-mip-120.tga\0");
            t.lit(b"123456");
            assert_eq!((t.len(), t.b[15]), (15, 0));
            let p = image_error_string(6);
            assert_eq!(strlen(p), 19);
            assert_eq!(strlen(image_error_string(0)), 9);
        }
    }

    #[test]
    fn pcx_runs() {
        unsafe {
            let mut buf = [0u8; 0x400];
            buf[..5].copy_from_slice(&[0xc3, 9, 5, 0xc2, 0xff]); // 9 9 9 5 ff ff
            let mut out = [0u8; 4];
            pcx_decode(out.as_mut_ptr(), 2, 2, 3, &mut buf, |_| ());
            assert_eq!(out, [9, 9, 5, 0xff]);
        }
    }
}
