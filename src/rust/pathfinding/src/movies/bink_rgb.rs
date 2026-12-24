//! YUV 4:2:0 to the game's two surface types, as the C++ host's swscale calls produce them (round 15, lane "bink",
//! 2026-12-23; notes/bink_decoder.md, "Colour conversion"). Settled by experiment on swscale's output (a black box):
//! - RGB565 (`BINKSURFACE565`, SWS_POINT): chroma of the 2x2 cell; R = (PR[Y] + QR[V] + dR) >> 3, G = (PG[Y] + GU[U] + GV[V] + dG)
//!   >> 2, B = (PB[Y] + QB[U] + dB) >> 3, each clamped, with a 2x2 dither per channel; the tables are in bink_rgb_tables.rs.
//! - BGR24 (`BINKSURFACE24`, bilinear, full horizontal chroma): chroma interpolated with weights 9, 3, 3, 1 (/16) from the cell and
//!   its neighbours toward the pixel (edges repeat), then (9539 (Y-16) 16 + c (C16 - 2048) + 65536) >> 17 with c = 13075 (R from V),
//!   -3209 / -6660 (G from U / V), 16525 (B from U); a value of 512 or more wraps (it reads as negative and becomes 0).
#![allow(clippy::missing_safety_doc)]

use super::bink_rgb_tables::*;

const DR: [i32; 4] = [4, 0, 2, 6]; // classes: (x even, y even), (x odd, y even), (x even, y odd), (x odd, y odd)
const DG: [i32; 4] = [3, 1, 0, 2];
const DB: [i32; 4] = [2, 6, 4, 0];

#[inline]
fn clamp(v: i32, hi: i32) -> i32 {
    if v < 0 {
        0
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// `planes` = Y, U, V with their strides; writes `h` rows of `w` pixels to `dst` (`pitch` bytes apart).
pub unsafe fn to_565(planes: [*const u8; 3], strides: [usize; 3], w: usize, h: usize, dst: *mut u8, pitch: isize, rows: usize) {
    for y in 0..rows.min(h) {
        let yr = planes[0].add(y * strides[0]);
        let ur = planes[1].add((y >> 1) * strides[1]);
        let vr = planes[2].add((y >> 1) * strides[2]);
        let d = dst.offset(y as isize * pitch);
        for x in 0..w {
            let cl = ((y & 1) << 1) | (x & 1);
            let yy = *yr.add(x) as usize;
            let u = *ur.add(x >> 1) as usize;
            let v = *vr.add(x >> 1) as usize;
            let r = clamp((T565_PR[yy] as i32 + T565_QR[v] as i32 + DR[cl]) >> 3, 31);
            let g = clamp((T565_PG[yy] as i32 + T565_GU[u] as i32 + T565_GV[v] as i32 + DG[cl]) >> 2, 63);
            let b = clamp((T565_PB[yy] as i32 + T565_QB[u] as i32 + DB[cl]) >> 3, 31);
            let px = ((r << 11) | (g << 5) | b) as u16;
            let o = d.add(x * 2);
            *o = px as u8;
            *o.add(1) = (px >> 8) as u8;
        }
    }
}

#[inline]
fn wrap8(v: i32) -> u8 {
    let w = ((v + 512) & 1023) - 512;
    clamp(w, 255) as u8
}

pub unsafe fn to_bgr24(planes: [*const u8; 3], strides: [usize; 3], w: usize, h: usize, dst: *mut u8, pitch: isize, rows: usize) {
    let (cw, ch) = ((w + 1) / 2, (h + 1) / 2);
    for y in 0..rows.min(h) {
        let cy = y >> 1;
        let ny = if y & 1 != 0 { if cy + 1 < ch { cy + 1 } else { cy } } else if cy > 0 { cy - 1 } else { 0 };
        let yr = planes[0].add(y * strides[0]);
        let (u0, u1) = (planes[1].add(cy * strides[1]), planes[1].add(ny * strides[1]));
        let (v0, v1) = (planes[2].add(cy * strides[2]), planes[2].add(ny * strides[2]));
        let d = dst.offset(y as isize * pitch);
        for x in 0..w {
            let cx = x >> 1;
            let nx = if x & 1 != 0 { if cx + 1 < cw { cx + 1 } else { cx } } else if cx > 0 { cx - 1 } else { 0 };
            let c16 = |a: *const u8, b: *const u8| -> i32 {
                9 * *a.add(cx) as i32 + 3 * *a.add(nx) as i32 + 3 * *b.add(cx) as i32 + *b.add(nx) as i32 - 2048
            };
            let uu = c16(u0, u1);
            let vv = c16(v0, v1);
            let yy = 9539 * (*yr.add(x) as i32 - 16) * 16;
            let o = d.add(x * 3);
            *o = wrap8((yy + 16525 * uu + 65536) >> 17);
            *o.add(1) = wrap8((yy - 3209 * uu - 6660 * vv + 65536) >> 17);
            *o.add(2) = wrap8((yy + 13075 * vv + 65536) >> 17);
        }
    }
}
