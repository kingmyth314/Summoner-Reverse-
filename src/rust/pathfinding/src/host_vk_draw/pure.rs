//! The pure parts of vk_b's units (no Vulkan call, no game global): the arithmetic the difftest compares with the C++
//! (host_vk_draw/difftest.cpp, tools/vk-draw-difftest.mjs). Each follows its C++ statement by statement, with the C++'s float
//! semantics (the 64-bit build compiles with -ffp-eval-method=double: a float expression is evaluated in double and rounded at
//! the store, the cast, the argument or the return).
#![allow(dead_code)]

use crate::glue::cvtt;

/// The difftest's mutants (tools/vk-draw-difftest.mjs builds this file with `--cfg vkb_mutants`; the game never does): each
/// number changes one statement below, and the difftest must catch every one.
#[cfg(vkb_mutants)]
pub static MUTANT: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
#[inline(always)]
fn m(_n: i32) -> bool {
    #[cfg(vkb_mutants)]
    {
        MUTANT.load(core::sync::atomic::Ordering::Relaxed) == _n
    }
    #[cfg(not(vkb_mutants))]
    {
        false
    }
}

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// vk_pack_color: bytes R, G, B, A into one word, R lowest.
#[inline(always)]
pub fn pack_color(c: [u8; 4]) -> u32 {
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16 | (c[3] as u32) << 24
}

/// vk_ring_alloc's test: the 16-aligned start of `size` bytes after `used` in a ring of `cap`, or None when it is full.
#[inline(always)]
pub fn ring_start(used: u64, size: u64, cap: u64) -> Option<u64> {
    let start = (used + 15) & !15u64;
    if start + size > cap {
        None
    } else {
        Some(start)
    }
}

/// The blend factors of a blend pair (gr_opengl_set_mode's glBlendFunc), colour and alpha:
/// (src colour, dst colour, src alpha, dst alpha), as Vulkan's VkBlendFactor values.
pub const BF_ZERO: i32 = 0;
pub const BF_ONE: i32 = 1;
pub const BF_ONE_MINUS_SRC_COLOR: i32 = 3;
pub const BF_DST_COLOR: i32 = 4;
pub const BF_SRC_ALPHA: i32 = 6;
pub const BF_ONE_MINUS_SRC_ALPHA: i32 = 7;
pub const BF_DST_ALPHA: i32 = 8;
pub const BLEND_PAIRS: usize = 6;
pub const PAIRS: [[i32; 2]; BLEND_PAIRS] = [
    [BF_ONE, BF_ZERO],                      // 0 (and blending off)
    [BF_ONE, BF_ONE],                       // 1 with gl_blend_add_one_one
    [BF_SRC_ALPHA, BF_ONE],                 // 1 without it, 2
    [BF_SRC_ALPHA, BF_ONE_MINUS_SRC_ALPHA], // 3
    [BF_SRC_ALPHA, BF_ONE_MINUS_SRC_COLOR], // 4
    [BF_DST_COLOR, BF_ZERO],                // 5
];
/// fault: [Debug] RustVkDrawFault=1 (the forwarding only): pair 3's destination factor ONE instead of ONE_MINUS_SRC_ALPHA.
pub fn blend_factors(p: usize, fault: i32) -> [i32; 4] {
    let mut pair = PAIRS[p];
    if fault == 1 && p == 3 {
        pair[1] = BF_ONE;
    }
    let sa = if pair[0] == BF_DST_COLOR { BF_DST_ALPHA } else { pair[0] };
    let da = if pair[1] == BF_ONE_MINUS_SRC_COLOR { BF_ONE_MINUS_SRC_ALPHA } else { pair[1] };
    [pair[0], pair[1], sa, da]
}

pub const CMP_EQUAL: i32 = 2;
pub const CMP_LESS_OR_EQUAL: i32 = 3;

/// OpenGL's state as gr_opengl_set_mode / set_fog / set_viewport leave it (vk_draw.cpp's `vs`).
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct State {
    pub texture_source: i32,
    pub blend_pair: i32,
    pub depth_test: bool,
    pub depth_write: bool,
    pub depth_op: i32,
    pub fog: bool,
    pub fog_start: f32,
    pub fog_end: f32,
    pub fog_color: [f32; 3],
    pub view_x: f32,
    pub view_y: f32,
    pub view_w: f32,
    pub view_h: f32,
    pub clip_x: f32,
    pub clip_y: f32,
    pub clip_w: f32,
    pub clip_h: f32,
}

/// What gr_opengl_set_mode does to the texture stage before the state (vk_gr_opengl_set_mode's first switch).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TexAction {
    None,
    Unbind,      // vk_gr_opengl_tcache_set(-1, ...)
    Clamp(bool), // vk_tcache_set_clamp(0, ...)
}

/// The rest of vk_gr_opengl_set_mode after the early-out: the new state, the stage action, and the two OpenGL back end flags
/// (None: unchanged). `fog_enabled`: gr_fog_enabled.
pub fn apply_mode(
    s: &mut State, mode: u32, blend_add_one_one: bool, fog_enabled: bool, vertex_color: &mut bool, vertex_alpha: &mut bool,
) -> TexAction {
    let texture_source = (mode & 0x1f) as i32;
    let color_source = (mode >> 5 & 0x1f) as i32;
    let alpha_source = (mode >> 10 & 0x1f) as i32;
    let alpha_blend = (mode >> 15 & 0x1f) as i32;
    let zbuffer_type = (mode >> 20 & 0x1f) as i32;
    let fog_type = (mode >> 25 & 0x1f) as i32;
    s.texture_source = texture_source;
    let act = match texture_source {
        0 => TexAction::Unbind,
        1 | 4 => TexAction::Clamp(false),
        2 | 3 => TexAction::Clamp(true),
        _ => TexAction::None,
    };
    match alpha_blend {
        0 => s.blend_pair = 0,
        1 => s.blend_pair = if blend_add_one_one && !m(2) { 1 } else { 2 },
        2 => s.blend_pair = 2,
        3 => s.blend_pair = 3,
        4 => s.blend_pair = 4,
        5 => s.blend_pair = 5,
        _ => {}
    }
    match color_source {
        0 | 2 => *vertex_color = false,
        1 => *vertex_color = true,
        _ => {}
    }
    match alpha_source {
        0 | 3 => *vertex_alpha = false,
        1 | 2 => *vertex_alpha = true,
        _ => {}
    }
    match zbuffer_type {
        0 => {
            s.depth_test = false;
            s.depth_write = false;
        }
        1 => {
            s.depth_test = true;
            s.depth_op = CMP_LESS_OR_EQUAL;
            s.depth_write = false;
        }
        2 => {
            s.depth_test = true;
            s.depth_op = CMP_EQUAL;
            s.depth_write = false;
        }
        3 => {
            s.depth_test = false;
            s.depth_write = true;
        }
        4 => {
            s.depth_test = true;
            s.depth_op = CMP_LESS_OR_EQUAL;
            s.depth_write = true;
        }
        _ => {}
    }
    match fog_type {
        0..=2 => s.fog = fog_enabled,
        3 => s.fog = false,
        _ => {}
    }
    act
}

/// floorf(a * s + 0.5f) with the C++'s evaluation (the product and sum in double, floorf's argument rounded to float).
#[inline(always)]
fn fl(a: i32, s: f32) -> f32 {
    libm_floorf((a as f64 * w(s) + 0.5) as f32)
}
#[inline(always)]
pub fn libm_floorf(x: f32) -> f32 {
    // floorf for every float: exact (no rounding can occur).
    if !(x.abs() < 8388608.0) {
        return x; // integral already, or NaN / inf
    }
    let t = x as i32 as f32;
    if t == x {
        x // keeps -0.0
    } else if t > x {
        t - 1.0
    } else {
        t
    }
}

/// vk_gr_opengl_set_viewport's arithmetic: the clip rectangle (game pixels) and its viewport in the target.
/// `x, y` = offset + clip origin, `w, h` = clip size, `max_h` = gr_screen.max_h, (s, ox, oy) = vk_game_to_window,
/// `target_h` = vkc.target_extent.height. fault 3 ([Debug] RustVkDrawFault=3): the viewport one pixel lower.
#[allow(clippy::too_many_arguments)]
pub fn set_viewport(st: &mut State, x: i32, y: i32, wd: i32, h: i32, max_h: i32, s: f32, ox: f32, oy: f32, target_h: u32, fault: i32) {
    st.clip_x = x as f32;
    st.clip_y = y as f32;
    st.clip_w = (if wd > 0 { wd } else { 1 }) as f32;
    st.clip_h = (if h > 0 { h } else { 1 }) as f32;
    let gl_y = max_h.wrapping_sub(h).wrapping_sub(y);
    let x0 = (w(ox) + w(fl(x, s))) as f32;
    let x1 = (w(ox) + w(fl(x.wrapping_add(wd), s))) as f32;
    let by0 = (w(oy) + w(fl(gl_y, s))) as f32;
    let by1 = (w(oy) + w(fl(gl_y.wrapping_add(h), s))) as f32;
    let mut ch = if target_h != 0 { target_h as f32 } else { max_h as f32 };
    // (mutant 1 leaves out this case; a float version of fl's arithmetic was tried first and is equivalent: the argument is
    // rounded to float either way, Observed in the difftest on 2026-12-22)
    if s == 1.0 && ox == 0.0 && oy == 0.0 && !m(1) {
        ch = max_h as f32;
    }
    st.view_x = x0;
    st.view_w = (w(x1) - w(x0)) as f32;
    st.view_y = (w(ch) - w(by1)) as f32;
    st.view_h = (w(by1) - w(by0)) as f32;
    if fault == 3 {
        st.view_y += 1.0;
    }
}

/// vk_draw's scissor of the viewport: (x, y, width, height).
pub fn scissor(v: [f32; 4], tw: u32, th: u32) -> (i32, i32, u32, u32) {
    let x0 = if v[0] < 0.0 { 0.0 } else { v[0] };
    let y0 = if v[1] < 0.0 { 0.0 } else { v[1] };
    let mut x1 = (w(v[0]) + w(v[2])) as f32;
    let mut y1 = (w(v[1]) + w(v[3])) as f32;
    if x1 > tw as f32 {
        x1 = tw as f32;
    }
    if y1 > th as f32 {
        y1 = th as f32;
    }
    // (uint32_t)(x1 - x0): the difference converted from the double it is evaluated in (no rounding to float before an
    // integer conversion, as levelrender.rs's difftested `(int)(x * 255.0f)` shows).
    let cw = if x1 > x0 { cvtt_u32(w(x1) - w(x0)) } else { 0 };
    let chh = if y1 > y0 { cvtt_u32(if m(9) { w(x1) - w(x0) } else { w(y1) - w(y0) }) } else { 0 };
    (cvtt(w(x0)), cvtt(w(y0)), cw, chh)
}
/// (uint32_t)d for a non-negative double (cvttsd2si with a 64-bit destination, the low word).
#[inline(always)]
fn cvtt_u32(d: f64) -> u32 {
    if d < 9.2e18 {
        d as i64 as u32
    } else {
        0
    }
}

/// The shaders' push constants (modern/shaders/gr.vert, gr.frag).
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Push {
    pub scale: [f32; 2],
    pub offset: [f32; 2],
    pub flags: u32,
    pub tex0: u32,
    pub tex1: u32,
    pub samplers: u32,
    pub fog_color: [f32; 4],
    pub fog_start: f32,
    pub fog_end: f32,
}
const _: () = assert!(core::mem::size_of::<Push>() == 56);
pub const FLAG_TEXTURE0: u32 = 1;
pub const FLAG_TEXTURE1: u32 = 2;
pub const FLAG_FOG: u32 = 4;

/// vk_draw's push constants from the state and the bound textures: t0 / t1 the descriptor slots (-1 none) and their clamps,
/// read only as the C++ reads them (`bound(stage)` is called for stage 0 when texturing, for stage 1 only after a stage 0).
pub fn push(st: &State, lines: bool, mut bound: impl FnMut(i32) -> (i32, bool)) -> Push {
    let mut pc = Push {
        scale: [(2.0 / w(st.clip_w)) as f32, (2.0 / w(st.clip_h)) as f32],
        offset: [
            if m(3) { -1.0 - (2.0 * w(st.clip_x) / w(st.clip_w)) as f32 } else { (-1.0 - 2.0 * w(st.clip_x) / w(st.clip_w)) as f32 },
            (-1.0 - 2.0 * w(st.clip_y) / w(st.clip_h)) as f32,
        ],
        ..Default::default()
    };
    if st.texture_source != 0 && !lines {
        let (t0, c0) = bound(0);
        if t0 >= 0 {
            pc.flags |= FLAG_TEXTURE0;
            pc.tex0 = t0 as u32;
            pc.samplers |= if c0 { 1 } else { 0 };
            if st.texture_source >= 4 {
                let (t1, c1) = bound(1);
                if t1 >= 0 {
                    pc.flags |= FLAG_TEXTURE1;
                    pc.tex1 = t1 as u32;
                    pc.samplers |= if c1 { 2 } else { 0 };
                }
            }
        }
    }
    if st.fog {
        pc.flags |= FLAG_FOG;
        pc.fog_color = [st.fog_color[0], st.fog_color[1], st.fog_color[2], 1.0];
        pc.fog_start = st.fog_start;
        pc.fog_end = st.fog_end;
    }
    pc
}

/// gr_opengl_tmapper's vertex colour (vk_gr_opengl_tmapper): `has` = gr_vertex::_unk1a, rgba the vertex's bytes,
/// `color` gr_color; the tint is applied after, by the caller.
pub fn tmapper_color(has: u8, rgba: [u8; 4], color: [u8; 4], vertex_color: bool, vertex_alpha: bool, lut: &[f32; 256]) -> [u8; 4] {
    let mut c = [0u8; 4];
    c[3] = if vertex_alpha {
        255
    } else if has & 8 != 0 && !m(8) {
        rgba[3]
    } else {
        color[3]
    };
    if vertex_color {
        c[0] = 255;
        c[1] = 255;
        c[2] = 255;
    } else if has & 4 != 0 {
        // (ubyte)gr_color_gamma_lut[v->r]: the float truncated to int, its low byte
        c[0] = cvtt(w(lut[rgba[0] as usize])) as u8;
        c[1] = cvtt(w(lut[rgba[1] as usize])) as u8;
        c[2] = cvtt(w(lut[rgba[2] as usize])) as u8;
    } else {
        c[0] = color[0];
        c[1] = color[1];
        c[2] = color[2];
    }
    c
}
/// gr_opengl_tmapper's texture coordinates: (s, t, r, q).
pub fn tmapper_uv(has: u8, sw: f32, u: f32, v: f32, u_scale: f32, v_scale: f32) -> [f32; 4] {
    let mut t = [0.0f32, 0.0, 0.0, 1.0];
    if has & 1 != 0 {
        t[3] = sw;
        t[0] = (w(t[3]) * w(u) * w(u_scale)) as f32;
        t[1] = (w(t[3]) * (w(v_scale) * w(v))) as f32;
    }
    t
}

/// gr_vertex_depth / gr_calc_depth: gr_calc_depth(1.0f / z), the argument rounded.
#[inline(always)]
pub fn vertex_depth(z: f32, depth_scale: f32, zmult: f32, zmax: f32) -> f32 {
    let k = (1.0 / w(z)) as f32;
    let d = if m(10) { (w(depth_scale) * w(zmult) * (1.0 / w(z))) as f32 } else { (w(depth_scale) * w(zmult) * w(k)) as f32 };
    if zmax < d {
        zmax
    } else {
        d
    }
}

/// vk_gr_opengl_bitmap's texture rectangle: (u0, v0, u1, v1).
#[allow(clippy::too_many_arguments)]
pub fn bitmap_uv(sx: i32, sy: i32, sw: i32, sh: i32, bw: i32, bh: i32, us: f32, vs: f32) -> [f32; 4] {
    [
        (sx as f32 as f64 * w(us) / bw as f32 as f64) as f32,
        (sy as f32 as f64 * w(vs) / bh as f32 as f64) as f32,
        (sx.wrapping_add(sw) as f32 as f64 * w(us) / bw as f32 as f64) as f32,
        (sy.wrapping_add(if m(12) { sw } else { sh }) as f32 as f64 * w(vs) / bh as f32 as f64) as f32,
    ]
}

/// vk_gr_opengl_read_backbuffer's mapping of the game rectangle into the window: (x0, y0, x1, y1).
pub fn read_rect(x: i32, y: i32, wd: i32, h: i32, s: f32, ox: f32, oy: f32) -> (i32, i32, i32, i32) {
    let m = |a: i32, o: f32| cvtt(w(o) + w(fl(a, s)));
    (m(x, ox), m(y, oy), m(x.wrapping_add(wd), ox), m(y.wrapping_add(h), oy))
}
/// Its box filter: `src` B, G, R, A of fw x fh, `out` R, G, B, A of w x h, alpha 255.
pub fn box_filter(src: &[u8], fw: i32, fh: i32, wd: i32, h: i32, out: &mut [u8]) {
    for dy in 0..h {
        let sy0 = dy * fh / h;
        let mut sy1 = (dy + 1) * fh / h;
        if sy1 <= sy0 {
            sy1 = sy0 + 1;
        }
        for dx in 0..wd {
            let sx0 = dx * fw / wd;
            let mut sx1 = (dx + 1) * fw / wd;
            if sx1 <= sx0 {
                sx1 = sx0 + 1;
            }
            let mut sum = [0u32; 3];
            let mut n = 0u32;
            let mut sy = sy0;
            while sy < sy1 && sy < fh {
                let mut sx = sx0;
                while sx < sx1 && sx < fw {
                    for c in 0..3 {
                        sum[c] = sum[c].wrapping_add(src[((sy as usize) * fw as usize + sx as usize) * 4 + c] as u32);
                    }
                    sx += 1;
                    n += 1;
                }
                sy += 1;
            }
            let d = ((dy as usize) * wd as usize + dx as usize) * 4;
            out[d] = if n != 0 { (if m(5) { (sum[2] + n / 2) / n } else { sum[2] / n }) as u8 } else { 0 };
            out[d + 1] = if n != 0 { (sum[1] / n) as u8 } else { 0 };
            out[d + 2] = if n != 0 { (sum[0] / n) as u8 } else { 0 };
            out[d + 3] = 0xff;
        }
    }
}

// ---- the texture cache ----

/// gr_opengl_create_texture's power-of-two size of one side: the next power of two from `n`, then clamped to [min, max].
pub fn tex_size(n: i32, min: i32, max: i32) -> i32 {
    let mut t = n;
    for i in 0..(if m(6) { 10 } else { 16 }) {
        if n > (1 << i) && n <= (1 << (i + 1)) {
            t = 1 << (i + 1);
            break;
        }
    }
    if t < min {
        t = min;
    } else if t > max {
        t = max;
    }
    t
}
/// The level count OpenGL ends up with and the image's (vk_create_texture_timed): (gl_levels, img_levels).
pub fn tex_levels(w0: i32, h0: i32, tex_w: i32, tex_h: i32, levels: i32) -> (i32, i32) {
    let mut gl_levels = 1;
    if levels != 1 {
        let (mut lw, mut lh) = (w0, h0);
        while !(lw == 1 && lh == 1) {
            lw = if lw > 1 { lw / 2 } else { 1 };
            lh = if lh > 1 { lh / 2 } else { 1 };
            gl_levels += 1;
        }
    }
    let mut full_levels = 1;
    let (mut lw, mut lh) = (tex_w, tex_h);
    while lw > 1 || lh > 1 {
        lw = if lw > 1 { lw / 2 } else { 1 };
        lh = if lh > 1 { lh / 2 } else { 1 };
        full_levels += 1;
    }
    (gl_levels, if gl_levels == full_levels || m(11) { gl_levels } else { 1 })
}
/// The bytes of `levels` RGBA8 levels from tex_w x tex_h halving.
pub fn levels_bytes(tex_w: i32, tex_h: i32, levels: i32) -> u64 {
    let mut total = 0u64;
    let (mut lw, mut lh) = (tex_w, tex_h);
    for _ in 0..levels {
        total += lw as u64 * lh as u64 * 4;
        lw = if lw > 1 { lw / 2 } else { 1 };
        lh = if lh > 1 { lh / 2 } else { 1 };
    }
    total
}

/// One block's free list (vk_block's free_list): ranges sorted by offset, merged with their neighbours.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Range {
    pub offset: u64,
    pub size: u64,
}
/// vk_block_free_insert on a list of `count` ranges with room for one more (the caller grows it).
pub fn free_insert(list: &mut [Range], count: &mut usize, offset: u64, size: u64) {
    let mut i = 0;
    while i < *count && list[i].offset < offset {
        i += 1;
    }
    list.copy_within(i..*count, i + 1);
    list[i] = Range { offset, size };
    *count += 1;
    if i + 1 < *count && list[i].offset + list[i].size == list[i + 1].offset {
        list[i].size += list[i + 1].size;
        list.copy_within(i + 2..*count, i + 1);
        *count -= 1;
    }
    if i > 0 && list[i - 1].offset + list[i - 1].size == list[i].offset && !m(7) {
        list[i - 1].size += list[i].size;
        list.copy_within(i + 1..*count, i);
        *count -= 1;
    }
}
/// vk_mem_alloc's search in one block: the first range that holds `size` at `align`; the range is taken and the front
/// padding and the rest given back (free_insert). Returns the offset. The list needs room for one more range.
pub fn block_take(list: &mut [Range], count: &mut usize, size: u64, align: u64) -> Option<u64> {
    for i in 0..*count {
        let start = (list[i].offset + align - 1) & !(align - 1);
        let end = list[i].offset + list[i].size;
        if start + size > end {
            continue;
        }
        let r_off = list[i].offset;
        list.copy_within(i + 1..*count, i);
        *count -= 1;
        if start > r_off {
            free_insert(list, count, r_off, start - r_off);
        }
        if start + size < end {
            free_insert(list, count, start + size, end - start - size);
        }
        return Some(start);
    }
    None
}

/// vk_level_draw_elements' renumbering: each index used once gets the next slot; `stamp` / `slot` per element index, `gen` the
/// draw's stamp (bumped by the caller). Returns the number of distinct elements; `out` the renumbered indices; `first` the
/// element of each slot.
pub fn renumber(idx: &[u16], stamp: &mut [u32], slot: &mut [u16], gen: u32, out: &mut [u16], first: &mut [u16]) -> usize {
    let mut nv = 0usize;
    for (k, &e) in idx.iter().enumerate() {
        let e = e as usize;
        if stamp[e] != gen || m(4) {
            stamp[e] = gen;
            slot[e] = nv as u16;
            first[nv] = e as u16;
            nv += 1;
        }
        out[k] = slot[e];
    }
    nv
}

/// The fault of [Debug] RustVkDrawFault=2: a level vertex's red and blue swapped at the conversion.
#[inline(always)]
pub fn level_color(c: [u8; 4], fault: i32) -> u32 {
    if fault == 2 {
        pack_color([c[2], c[1], c[0], c[3]])
    } else {
        pack_color(c)
    }
}
