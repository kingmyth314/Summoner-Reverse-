//! Round 10 of the parallel Rust port (2026-12-18): the effect channels, force states, dummies, materials and cameras,
//! and the 3D line / quad helpers (vsdk/unnamed_vfx_channel_0x55b440.cpp, unnamed_vfx_dummy_0x55fc70.cpp,
//! unnamed_vfx_material_0x564d70.cpp, unnamed_gr_line_0x53e520.cpp), as the 64-bit experimental build compiles them.
//! Glue: src/decomp/modern/rust_vfx_lines.cpp. Notes: src/rust/notes/vfx_lines.md.
//!
//! The rules (clang x64, -ffp-eval-method=double): an expression is evaluated in f64 and rounded to f32 at a store, an
//! argument and a return; an int in a float expression converts straight to f64. 1/15 and 1/255 are the binary's float
//! constants (D27610 in the C++); the quaternion unpack's 1/16383 is folded in double (as vfx.rs has it).
//! Calls between functions of this module go to the Rust directly; everything else through vfx_lines_cb_* or a C name.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]
#![cfg_attr(test, allow(dead_code))] // the unit tests leave out what calls the C++

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct M3 {
    pub r: V3,
    pub u: V3,
    pub f: V3,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Q4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct M43 {
    pub m: [[f32; 3]; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct CQ {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}

/// vfx_channel (0xc). `bits`: frame 0-13, done 14, bytes 15.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Channel {
    pub data: u32,
    pub size: u16,
    pub base_value: i16,
    pub cursor: u16,
    pub bits: u16,
}
/// vfx_vec_channel (0x24) and vfx_quat_channel (0x30).
pub type VecCh = [Channel; 3];
pub type QuatCh = [Channel; 4];

/// vfx_node_header (0x10).
#[repr(C)]
pub struct Header {
    pub name: u32,
    pub link: u32,
    pub data: u32,
    pub frame_word: i32,
}
/// vfx_node, vfx_dummy_desc and vfx_camera_desc (0x64): the same channels, the word at +0xc read differently.
#[repr(C)]
pub struct Node {
    pub header: Header,
    pub pos: VecCh,
    pub orient: QuatCh,
}
/// vfx_force_desc (0xa0): channels 64, 70, 7c, 88, 94.
#[repr(C)]
pub struct Force {
    pub node: Node,
    pub ch: [Channel; 5],
}
/// vfx_force_params (0x2c).
#[repr(C)]
pub struct ForceParams {
    pub pos: V3,
    pub dir: V3,
    pub strength: f32,
    pub v1c: f32,
    pub v20: f32,
    pub v24: f32,
    pub v28: f32,
}
/// fx_rec4c, a force state (0x4c). `bits`: bone 0-28, fixed 29, on_bone 30, _bit31.
#[repr(C)]
pub struct Rec4c {
    pub owner: u32,
    pub bits: u32,
    pub time: f32,
    pub pos: V3,
    pub rot: Q4,
    pub prev_pos: V3,
    pub prev_rot: Q4,
    pub next: u32,
    pub prev: u32,
}
/// fx_rec2c, a dummy state (0x2c). `bits`: tag 0-28, bound 29, placed 30, hidden 31.
#[repr(C)]
pub struct Rec2c {
    pub ci: u32,
    pub bits: u32,
    pub v08: V3,
    pub q14: Q4,
    pub next: u32,
    pub prev: u32,
}
/// vfx_tex_layer (0x14).
#[repr(C)]
pub struct TexLayer {
    pub bitmap: i32,
    pub name: u32,
    pub start: i32,
    pub rate: f32,
    pub mode: i32,
}
/// vfx_material (0x4c). `flags`: curve34_mode bits 0-2 (signed), blend 3-5, additive 6, the curve rate 7-15.
#[repr(C)]
pub struct Material {
    pub flags: u16,
    pub num34: u16,
    pub num44: u16,
    pub num48: u16,
    pub color: [u8; 4],
    pub layers: [TexLayer; 2],
    pub curve34: u32,
    pub name: u32,
    pub bitmap: i32,
    pub unk40: f32,
    pub curve44: u32,
    pub curve48: u32,
}
/// vfx_base_tag (0x14): its first 0xc bytes are read as a Header's; and vfx_tag_ref (8).
#[repr(C)]
pub struct BaseTag {
    pub name: u32,
    pub unk04: [u32; 2],
    pub count: i32,
    pub refs: u32,
}
#[repr(C)]
pub struct TagRef {
    pub kind: i32,
    pub rec: u32,
}
/// gr_vertex (0x30). `has` (_unk1a): 1 uv, 2 uv2, 4 rgb, 8 alpha.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub p: V3,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub has: u8,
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

const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Channel>() == 0xc && size_of::<VecCh>() == 0x24 && size_of::<QuatCh>() == 0x30);
    assert!(size_of::<Node>() == 0x64 && offset_of!(Node, pos) == 0x10 && offset_of!(Node, orient) == 0x34);
    assert!(size_of::<Force>() == 0xa0 && size_of::<ForceParams>() == 0x2c && size_of::<Rec4c>() == 0x4c);
    assert!(size_of::<Rec2c>() == 0x2c && size_of::<TexLayer>() == 0x14 && size_of::<Material>() == 0x4c);
    assert!(offset_of!(Material, curve34) == 0x34 && offset_of!(Material, curve48) == 0x48);
    assert!(size_of::<BaseTag>() == 0x14 && size_of::<TagRef>() == 8);
    assert!(size_of::<Vertex>() == 0x30 && offset_of!(Vertex, codes) == 0x18 && offset_of!(Vertex, r) == 0x2c);
};

const INV_15: f64 = (1.0f64 / 15.0) as f32 as f64;
const INV_255: f64 = (1.0f64 / 255.0) as f32 as f64;
const CQUAT_TO_FLOAT: f64 = 1.0f64 / 16383.0;
const FIX4: f32 = 1.0 / 16.0;
const FIX8: f32 = 1.0 / 256.0;
const FIX12: f32 = 1.0 / 4096.0;

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
#[inline(always)]
fn add(a: V3, b: V3) -> V3 {
    v3(a.x + b.x, a.y + b.y, a.z + b.z)
}
#[inline(always)]
fn sub(a: V3, b: V3) -> V3 {
    v3(a.x - b.x, a.y - b.y, a.z - b.z)
}
#[inline(always)]
fn scale(a: V3, s: f32) -> V3 {
    v3(a.x * s, a.y * s, a.z * s)
}
#[inline(always)]
fn cross(a: V3, b: V3) -> V3 {
    v3(
        (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
        (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
        (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
    )
}
/// a * u + b * f, the blend of two keys (each product rounded, then the sum: the vector operators).
#[inline(always)]
fn blend(a: V3, u: f32, b: V3, f: f32) -> V3 {
    add(scale(a, u), scale(b, f))
}
/// A fixed-point key value (k a power of two: exact).
#[inline(always)]
fn fixed(v: i16, k: f32) -> f32 {
    v as f32 * k
}
/// matrix43::transform (inline).
#[inline(always)]
fn transform(m: &M43, v: V3) -> V3 {
    let m = &m.m;
    let row = |i: usize| (w(v.x) * w(m[0][i]) + w(v.y) * w(m[1][i]) + w(v.z) * w(m[2][i]) + w(m[3][i])) as f32;
    v3(row(0), row(1), row(2))
}
/// quaternion::unpack_short4 (inline).
#[inline(always)]
fn unpack(q: CQ) -> Q4 {
    let c = |v: i16| (v as f64 * CQUAT_TO_FLOAT) as f32;
    Q4 { x: c(q.x), y: c(q.y), z: c(q.z), w: c(q.w) }
}
/// ptr_relocate (inline): a 4-byte pointer slot, 0 stays.
#[inline(always)]
fn ptr_relocate(slot: &mut u32, base: *const u8) {
    if *slot != 0 {
        *slot = slot.wrapping_add(base as usize as u32);
    }
}

// ---- The key channels ---------------------------------------------------------------------------------------------------

/// vfx_channel::eval 0x55bc00. The cache (cursor, frame) only moves forward; it is written back at every return.
#[inline]
unsafe fn ch_eval(c: *mut Channel, t: i32) -> i16 {
    let f = t as u16 as u32;
    let bits = (*c).bits;
    if bits & 0x4000 != 0 {
        return 4000;
    }
    let bytes = bits & 0x8000 != 0;
    let size = (*c).size;
    let base = (*c).base_value;
    let data = (*c).data as usize as *const u8;
    let mut frame = (bits & 0x3fff) as u32;
    let mut cursor = (*c).cursor;
    if f < frame {
        frame = 0;
        cursor = 0;
    }
    let mut done = 0u16;
    let mut r = 0i16;
    while cursor < size {
        let p = data.wrapping_add(cursor as usize);
        let k = *p;
        let inc;
        if k & 1 != 0 {
            let n = *p.add(1) as u32;
            if n == 0 {
                done = 0x4000;
                break;
            }
            if frame <= f && f < frame + n {
                if k == 1 {
                    let v = if bytes { *p.add(2) as i16 } else { i16::from_le_bytes([*p.add(2), *p.add(3)]) };
                    r = base.wrapping_add(v);
                }
                break;
            }
            if k != 1 {
                done = 0x4000;
                break;
            }
            inc = if bytes { 3 } else { 4 };
            frame = (frame + n) & 0x3fff;
        } else {
            if f == frame {
                r = base.wrapping_add(i16::from_le_bytes([k, *p.add(1)]));
                break;
            }
            frame = (frame + 1) & 0x3fff;
            inc = if bytes { 1 } else { 2 };
        }
        cursor = cursor.wrapping_add(inc);
    }
    (*c).cursor = cursor;
    (*c).bits = (bits & 0x8000) | done | frame as u16;
    if done != 0 {
        4000
    } else {
        r
    }
}
/// The three channels of a vector key, each times the fixed-point factor.
#[inline]
unsafe fn vec_eval(c: *mut VecCh, frame: i32, k: f32) -> V3 {
    let c = c as *mut Channel;
    let x = fixed(ch_eval(c, frame), k);
    let y = fixed(ch_eval(c.add(1), frame), k);
    let z = fixed(ch_eval(c.add(2), frame), k);
    v3(x, y, z)
}
#[inline]
unsafe fn quat_eval(c: *mut QuatCh, frame: i32) -> CQ {
    let c = c as *mut Channel;
    let x = ch_eval(c, frame);
    let y = ch_eval(c.add(1), frame);
    let z = ch_eval(c.add(2), frame);
    let w = ch_eval(c.add(3), frame);
    CQ { x, y, z, w }
}

/// vfx_channel::relocate (inline) of n channels: the caches cleared, `bytes` kept.
unsafe fn chs_relocate(c: *mut Channel, n: usize, base: *const u8) {
    for i in 0..n {
        let c = &mut *c.add(i);
        c.bits &= 0x8000;
        c.cursor = 0;
        ptr_relocate(&mut c.data, base);
    }
}

/// The force channels: 0 (+0x64) is the strength (int16 * 2000), the others 8.8.
#[inline]
unsafe fn force_ch(f: *mut Force, i: usize, frame: i32) -> f32 {
    let v = ch_eval(core::ptr::addr_of_mut!((*f).ch[i]), frame);
    if i == 0 {
        (v as f64 * 2000.0) as f32
    } else {
        fixed(v, FIX8)
    }
}

/// VFX_EVAL_CURVE: n bytes sampled at rate * t / 15 with linear blending, / 255, clamped to 0..1.
#[inline]
unsafe fn curve(flags: u16, num: u16, data: u32, t: f32) -> f32 {
    let rate = (flags >> 7) as f64;
    let at = |i: i32| *(data.wrapping_add(i as u32) as usize as *const u8) as f64;
    let f = (rate * w(t) * INV_15) as f32;
    let i = crate::glue::floor_i32(f);
    let f = (w(f) - i as f64) as f32;
    let j = i.wrapping_add(1);
    let num = num as i32;
    let v = if j >= num {
        (at(num - 1) * INV_255) as f32
    } else {
        // 1.0f - f is inside the expression: unrounded.
        ((at(i) * (1.0 - w(f)) + at(j) * w(f)) * INV_255) as f32
    };
    let v = if v > 0.0 { v } else { 0.0 }; // float_max(v, 0)
    if v < 1.0 {
        v // float_min(v, 1)
    } else {
        1.0
    }
}

/// The frame after the wrap (modes 0, 2) or clamp (mode 1) both samplers share.
#[inline(always)]
fn wrap_frame(mode: i32, f: i32, n: i32) -> i32 {
    match mode {
        0 | 2 if f >= n => f.wrapping_rem(n),
        1 if f >= n => n.wrapping_sub(1),
        _ => f,
    }
}

// What calls the C++ is left out of `cargo test` (its unit tests link no C++), as vfx.rs does.
#[cfg(not(test))]
pub use game::*;
#[cfg(not(test))]
mod game {
    use super::*;
    use crate::glue::floor_i32;
    use core::ptr::{addr_of, addr_of_mut};

    extern "C" {
        // The glue's shims (modern/rust_vfx_lines.cpp). Modes travel as their 32-bit value.
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_vq_q_slerp")] fn vfx_lines_cb_slerp(out: *mut Q4, a: *const Q4, b: *const Q4, t: f32);
        fn vfx_lines_cb_bone(ci: u32, bone: i32, out: *mut M43);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_matrix43_set")] fn vfx_lines_cb_m43_set(m: *mut M43, q: *const Q4, pos: *const V3);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_matrix43_set_product_4x4")] fn vfx_lines_cb_m43_product(m: *mut M43, a: *const M43, b: *const M43);
        fn vfx_lines_cb_quat_from(q: *mut Q4, m: *const M43);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_vq_q_to_matrix_b")] fn vfx_lines_cb_to_matrix_b(q: *const Q4, m: *mut M3);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_vq_v3_unrotate")] fn vfx_lines_cb_unrotate(v: *mut V3, m: *const M3);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_vq_v3_normalize_safe")] fn vfx_lines_cb_normalize_safe(v: *mut V3);
        fn vfx_lines_cb_rotated(v: *const V3, m: *const M3, out: *mut V3);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_engine_misc_reloc_ptr")] fn vfx_lines_cb_reloc_ptr(slot: *mut u32, base: *const u8);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_bitmaps_get_num_frames")] fn vfx_lines_cb_num_frames(bm: i32, secs: *mut f32) -> i32;
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_bitmaps_get_dimensions")] fn vfx_lines_cb_dimensions(bm: i32, bw: *mut i32, bh: *mut i32);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_bitmaps_load")] fn vfx_lines_cb_bm_load(name: *const u8, path: i32, flags: i32) -> i32;
        fn vfx_lines_cb_back_line_3d(a: *mut Vertex, b: *mut Vertex, mode: u32);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_rotate_vertex")] fn vfx_lines_cb_rotate_vertex(out: *mut Vertex, p: *const V3) -> u8;
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_project_vertex")] fn vfx_lines_cb_project_vertex(v: *mut Vertex) -> u8;
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_code_vertex")] fn vfx_lines_cb_code_vertex(v: *mut Vertex) -> u8;
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_scale_by_far_clip")] fn vfx_lines_cb_scale_by_far_clip(f: f32) -> f32;
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_clip_line")] fn vfx_lines_cb_clip_line(a: *mut *mut Vertex, b: *mut *mut Vertex, codes: u8);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_clip_polygon")] fn vfx_lines_cb_clip_polygon(
            src: *mut *mut Vertex, tmp: *mut *mut Vertex, n: *mut i32, codes: *mut u8,
        ) -> *mut *mut Vertex;
        fn vfx_lines_cb_free_temp_verts();
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_begin")] fn vfx_lines_cb_poly_begin(buffered: bool, z: f32, a2: i32, fixed_depth: bool, depth: f32);
        fn vfx_lines_cb_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_vertex")] fn vfx_lines_cb_poly_vertex(v: *mut Vertex);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_uv")] fn vfx_lines_cb_poly_uv(u: f32, v: f32);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_rgb")] fn vfx_lines_cb_poly_rgb(r: u8, g: u8, b: u8);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_alpha")] fn vfx_lines_cb_poly_alpha(a: u8);
        #[cfg_attr(feature = "retired_vfx_lines", link_name = "rs_gr3d_poly_end")] fn vfx_lines_cb_poly_end() -> bool;
        fn vfx_lines_cb_sin(angle: f32) -> f32;
        fn vfx_lines_cb_cos(angle: f32) -> f32;
        fn vfx_lines_cb_process_command();
        fn vfx_lines_cb_print_usage();
        fn vfx_lines_cb_print_status();
        // The C++'s globals, by name (the layouts are asserted in engine/rust/vfx_lines_rust.h). All `mut`: the C++
        // writes them, also during the calls made here (gr_poly_begin can flush and set the colour and the texture).
        static mut gr_screen: Screen;
        static mut gr_matrix_scale: V3;
        static mut gr_view_pos: V3;
        static mut gr_view_matrix: M3;
        static mut gr_clip_vlist_a: [*mut Vertex; 25];
        static mut gr_clip_vlist_b: [*mut Vertex; 25];
        static mut Use_buffered_alpha_polys: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;
    }
    /// The fields of gr__Screen (0xa8) this module reads.
    #[repr(C)]
    struct Screen {
        _00: [u8; 0x54],
        color: [u8; 4], // +0x54
        bitmap: i32,    // +0x58
        _5c: [u8; 0xa4 - 0x5c],
        poly_arg_a4: i32, // +0xa4
    }
    const _: () = assert!(core::mem::size_of::<Screen>() == 0xa8);

    // The order of fn_names in modern/rust_vfx_lines.cpp.
    #[rustfmt::skip]
    #[repr(usize)]
    enum F {
        ForceClear, ForceUpdate, ForceGetTransform, ForceRelocate, NodeGetPos, VecEval, NodeGetOrient, QuatEval,
        Ch64, Ch70, Ch7c, Ch88, Ch94, VecRelocate, QuatRelocate, HeaderRelocate, ChannelEval,
        DummyReset, DummyUpdate, DummyRelocate,
        FrameBitmap, FrameBitmapFrac, Curve34, Curve44, Curve48, MatRelocate, MatLoadBitmaps, TexRelocate, TexLoadBitmap,
        TagRelocate, CamGetTransform, CamRelocate,
        Line3d, Line3dWorld, CmdBuffered, SetBuffered, Poly, ClipAndProject, Bitmap3dProjected, OrientedQuad,
        Bitmap3d, Bitmap3dOriented, LineQuad3d,
        Count,
    }
    // A plain add, no atomic (one thread renders); only at the exports, so the calls inside the module cost nothing.
    rs_counters!(rs_vfx_lines_counters, VfxLinesCounters, 43);
    const _: () = assert!(F::Count as usize == 43);

    /// The two frames around t and the fraction between them.
    #[inline(always)]
    fn split(t: f32) -> (i32, i32, f32) {
        let f0 = floor_i32(t);
        (f0, f0.wrapping_add(1), (w(t) - f0 as f64) as f32)
    }
    #[inline(always)]
    unsafe fn slerp_keys(out: *mut Q4, ch: *mut QuatCh, f0: i32, f1: i32, frac: f32) {
        let a = unpack(quat_eval(ch, f0));
        let b = unpack(quat_eval(ch, f1));
        vfx_lines_cb_slerp(out, &a, &b, frac);
    }
    /// The position keys f0 and f1 blended by frac.
    #[inline(always)]
    unsafe fn pos_keys(ch: *mut VecCh, f0: i32, f1: i32, frac: f32, k: f32) -> V3 {
        let a = vec_eval(ch, f0, k);
        let b = vec_eval(ch, f1, k);
        blend(a, (1.0 - w(frac)) as f32, b, frac)
    }

    // ---- fx_rec4c: the force states ------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_force_clear(r: *mut Rec4c) {
        count(F::ForceClear as usize);
        (*r).time = 0.0;
        (*r).bits &= 0x1fff_ffff;
    }

    /// 0x55b460
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_force_update(r: *mut Rec4c, f: *mut Force, t: f32) {
        count(F::ForceUpdate as usize);
        let r = &mut *r;
        let frames = (*f).node.header.frame_word >> 8;
        if r.time > 0.0 {
            r.prev_pos = r.pos;
            r.prev_rot = r.rot;
        }
        if r.bits & (1 << 29) == 0 {
            let (f0, mut f1, frac) = split(t);
            if f1 >= frames {
                f1 = f0;
            }
            r.pos = pos_keys(addr_of_mut!((*f).node.pos), f0, f1, frac, FIX8);
            slerp_keys(&mut r.rot, addr_of_mut!((*f).node.orient), f0, f1, frac);
            if r.bits & (1 << 30) != 0 {
                // The original takes the bone matrix apart (get_rotation, get_position) and builds `world` from the
                // parts: the same twelve floats.
                let mut world = M43::default();
                vfx_lines_cb_bone(r.owner, (r.bits & 0x1fff_ffff) as i32, &mut world);
                r.pos = transform(&world, r.pos);
                let mut rm = M43::default();
                vfx_lines_cb_m43_set(&mut rm, &r.rot, &r.pos);
                let p: *mut M43 = &mut rm;
                vfx_lines_cb_m43_product(p, &world, p);
                vfx_lines_cb_quat_from(&mut r.rot, p);
            }
        }
        if r.time <= 0.0 {
            r.prev_pos = r.pos;
            r.prev_rot = r.rot;
        }
        r.time = if frames as f32 > t { t } else { frames.wrapping_sub(1) as f32 };
    }

    /// 0x55b730
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_force_get_transform(
        r: *const Rec4c, f: *mut Force, out: *mut ForceParams, t: f32,
    ) {
        count(F::ForceGetTransform as usize);
        let (f0, mut f1, frac) = split(t);
        if f1 >= (*f).node.header.frame_word >> 8 {
            f1 = f0;
        }
        let inv = (1.0 - w(frac)) as f32;
        (*out).pos = blend((*r).prev_pos, inv, (*r).pos, frac);
        let mut q = Q4::default();
        let mut m = M3::default();
        vfx_lines_cb_slerp(&mut q, addr_of!((*r).prev_rot), addr_of!((*r).rot), frac);
        vfx_lines_cb_to_matrix_b(&q, &mut m);
        let dir = addr_of_mut!((*out).dir);
        *dir = v3(0.0, 1.0, 0.0);
        vfx_lines_cb_unrotate(dir, &m);
        vfx_lines_cb_normalize_safe(dir);
        // The later frame first: the channels' caches end at f0.
        let lerp = |i: usize| {
            let b = force_ch(f, i, f1);
            let a = force_ch(f, i, f0);
            (w(b) * w(frac) + w(a) * w(inv)) as f32
        };
        (*out).strength = lerp(0);
        (*out).v1c = lerp(1);
        (*out).v20 = lerp(2);
        (*out).v24 = lerp(3);
        (*out).v28 = lerp(4);
    }

    unsafe fn header_relocate(h: *mut Header, header_base: *const u8, base: *const u8) {
        vfx_lines_cb_reloc_ptr(addr_of_mut!((*h).name), header_base);
        vfx_lines_cb_reloc_ptr(addr_of_mut!((*h).link), header_base);
        ptr_relocate(&mut (*h).data, base);
    }
    /// The header, the position and the orientation channels (dummies, cameras, the head of a force).
    unsafe fn node_relocate(n: *mut Node, header_base: *const u8, base: *const u8) {
        header_relocate(addr_of_mut!((*n).header), header_base, base);
        chs_relocate(addr_of_mut!((*n).pos) as *mut Channel, 3, base);
        chs_relocate(addr_of_mut!((*n).orient) as *mut Channel, 4, base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_force_relocate(f: *mut Force, header_base: *const u8, base: *const u8) {
        count(F::ForceRelocate as usize);
        node_relocate(addr_of_mut!((*f).node), header_base, base);
        chs_relocate(addr_of_mut!((*f).ch) as *mut Channel, 5, base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_node_get_pos(n: *mut Node, frame: i32, out: *mut V3) {
        count(F::NodeGetPos as usize);
        *out = vec_eval(addr_of_mut!((*n).pos), frame, FIX8);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_vec_eval(c: *mut VecCh, frame: i32, out: *mut V3) {
        count(F::VecEval as usize);
        *out = vec_eval(c, frame, FIX8);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_node_get_orient(n: *mut Node, frame: i32, out: *mut CQ) {
        count(F::NodeGetOrient as usize);
        *out = quat_eval(addr_of_mut!((*n).orient), frame);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_quat_eval(c: *mut QuatCh, frame: i32, out: *mut CQ) {
        count(F::QuatEval as usize);
        *out = quat_eval(c, frame);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_get_channel64(f: *mut Force, frame: i32) -> f32 {
        count(F::Ch64 as usize);
        force_ch(f, 0, frame)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_get_channel70(f: *mut Force, frame: i32) -> f32 {
        count(F::Ch70 as usize);
        force_ch(f, 1, frame)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_get_channel7c(f: *mut Force, frame: i32) -> f32 {
        count(F::Ch7c as usize);
        force_ch(f, 2, frame)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_get_channel88(f: *mut Force, frame: i32) -> f32 {
        count(F::Ch88 as usize);
        force_ch(f, 3, frame)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_get_channel94(f: *mut Force, frame: i32) -> f32 {
        count(F::Ch94 as usize);
        force_ch(f, 4, frame)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_vec_relocate(c: *mut VecCh, base: *const u8) {
        count(F::VecRelocate as usize);
        chs_relocate(c as *mut Channel, 3, base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_quat_relocate(c: *mut QuatCh, base: *const u8) {
        count(F::QuatRelocate as usize);
        chs_relocate(c as *mut Channel, 4, base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_header_relocate(h: *mut Header, header_base: *const u8, base: *const u8) {
        count(F::HeaderRelocate as usize);
        header_relocate(h, header_base, base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_channel_eval(c: *mut Channel, frame: i32) -> i16 {
        count(F::ChannelEval as usize);
        ch_eval(c, frame)
    }

    // ---- fx_rec2c: the dummies -----------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_dummy_reset(d: *mut Rec2c) {
        count(F::DummyReset as usize);
        (*d).bits &= 0x1fff_ffff;
        (*d).v08 = V3::default();
        (*d).q14 = Q4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    }

    /// 0x55fc90. On a bone the rotation stays the effect frame's (game bug, kept): the original builds the product in a
    /// local matrix, then overwrites that matrix with q14. Those three calls write only the local; they are left out.
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_dummy_update(d: *mut Rec2c, desc: *mut Node, t: f32) {
        count(F::DummyUpdate as usize);
        let d = &mut *d;
        if d.bits & (1 << 30) != 0 {
            return;
        }
        let (frame, mut next, frac) = split(t);
        if next >= (*desc).header.frame_word & 0x7fff {
            next = frame;
        }
        d.v08 = pos_keys(addr_of_mut!((*desc).pos), frame, next, frac, FIX4);
        slerp_keys(&mut d.q14, addr_of_mut!((*desc).orient), frame, next, frac);
        if d.bits & (1 << 29) != 0 {
            let mut world = M43::default();
            vfx_lines_cb_bone(d.ci, (d.bits & 0x1fff_ffff) as i32, &mut world);
            d.v08 = transform(&world, d.v08);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_dummy_relocate(d: *mut Node, header_base: *const u8, base: *const u8) {
        count(F::DummyRelocate as usize);
        node_relocate(d, header_base, base);
    }

    // ---- The materials -------------------------------------------------------------------------------------------------

    /// 0x564d90
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_frame_bitmap(l: *const TexLayer, t: f32) -> i32 {
        count(F::FrameBitmap as usize);
        let l = &*l;
        if l.bitmap <= 0 {
            return l.bitmap;
        }
        let mut secs = 0.0f32;
        let n = vfx_lines_cb_num_frames(l.bitmap, &mut secs);
        if n == 1 {
            return l.bitmap;
        }
        let fps = n as f64 / w(secs) * w(l.rate); // unrounded, as the binary keeps it (D27610)
        let f = floor_i32((w(t) - l.start as f64) * fps * INV_15).max(0);
        let mut f = wrap_frame(l.mode, f, n);
        if f >= n {
            f = n.wrapping_sub(1);
        }
        l.bitmap.wrapping_add(f).wrapping_add(1)
    }

    /// 0x564e40
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_frame_bitmap_frac(l: *const TexLayer, frac: f32) -> i32 {
        count(F::FrameBitmapFrac as usize);
        let l = &*l;
        if l.bitmap <= 0 {
            return l.bitmap;
        }
        let mut secs = 0.0f32;
        let n = vfx_lines_cb_num_frames(l.bitmap, &mut secs);
        if n == 1 {
            return l.bitmap;
        }
        let f = floor_i32(n as f64 * w(frac)).wrapping_sub(l.start);
        let mut f = wrap_frame(l.mode, f, n);
        if f < 0 {
            f = f.wrapping_add(n);
        }
        if f < 0 {
            f = 0;
        } else if f >= n {
            f = n.wrapping_sub(1);
        }
        l.bitmap.wrapping_add(f).wrapping_add(1)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_curve34(m: *const Material, t: f32) -> f32 {
        count(F::Curve34 as usize);
        if (*m).flags & 7 == 1 {
            curve((*m).flags, (*m).num34, (*m).curve34, t)
        } else {
            0.0
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_curve44(m: *const Material, t: f32) -> f32 {
        count(F::Curve44 as usize);
        curve((*m).flags, (*m).num44, (*m).curve44, t)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_curve48(m: *const Material, t: f32) -> f32 {
        count(F::Curve48 as usize);
        curve((*m).flags, (*m).num48, (*m).curve48, t)
    }

    unsafe fn tex_relocate(l: *mut TexLayer, header_base: *const u8) {
        vfx_lines_cb_reloc_ptr(addr_of_mut!((*l).name), header_base);
        (*l).bitmap = 0;
    }
    /// The bitmap of a name: none for NULL, "" or "$..."; with the flags, else retried without.
    unsafe fn load_named(name: u32, flags: i32) -> i32 {
        let s = name as usize as *const u8;
        if s.is_null() || *s == 0 || *s == b'$' {
            return 0;
        }
        match vfx_lines_cb_bm_load(s, -1, flags) {
            0 => vfx_lines_cb_bm_load(s, -1, -1),
            bm => bm,
        }
    }
    unsafe fn tex_load(l: *mut TexLayer, flags: i32) {
        (*l).bitmap = load_named((*l).name, flags);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_material_relocate(m: *mut Material, header_base: *const u8, base: *const u8) {
        count(F::MatRelocate as usize);
        let layers = addr_of_mut!((*m).layers) as *mut TexLayer;
        tex_relocate(layers, header_base);
        tex_relocate(layers.add(1), header_base);
        vfx_lines_cb_reloc_ptr(addr_of_mut!((*m).name), header_base);
        ptr_relocate(&mut (*m).curve34, base);
        ptr_relocate(&mut (*m).curve44, base);
        ptr_relocate(&mut (*m).curve48, base);
        (*m).bitmap = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_material_load_bitmaps(m: *mut Material, flags: i32) {
        count(F::MatLoadBitmaps as usize);
        let layers = addr_of_mut!((*m).layers) as *mut TexLayer;
        tex_load(layers, flags);
        tex_load(layers.add(1), flags);
        (*m).bitmap = load_named((*m).name, flags);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_tex_relocate(l: *mut TexLayer, header_base: *const u8) {
        count(F::TexRelocate as usize);
        tex_relocate(l, header_base);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_tex_load_bitmap(l: *mut TexLayer, flags: i32) {
        count(F::TexLoadBitmap as usize);
        tex_load(l, flags);
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_tag_relocate(t: *mut BaseTag, header_base: *const u8, base: *const u8) {
        count(F::TagRelocate as usize);
        header_relocate(t as *mut Header, header_base, base);
        ptr_relocate(&mut (*t).refs, base);
        for i in 0..(*t).count.max(0) as u32 {
            let r = (*t).refs.wrapping_add(i.wrapping_mul(8)) as usize as *mut TagRef;
            ptr_relocate(&mut (*r).rec, base);
        }
    }

    /// 0x565470
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_camera_get_transform(c: *mut Node, t: f32, pos: *mut V3, rot: *mut Q4) -> bool {
        count(F::CamGetTransform as usize);
        let (frame, next, t) = split(t);
        let range = (*c).header.frame_word; // start_frame, end_frame (two shorts)
        let (start, end) = (range as i16 as i32, range >> 16);
        if frame < start || next >= end {
            return false;
        }
        let (frame, next) = (frame.wrapping_sub(start), next.wrapping_sub(start));
        *pos = pos_keys(addr_of_mut!((*c).pos), frame, next, t, FIX12);
        slerp_keys(rot, addr_of_mut!((*c).orient), frame, next, t);
        true
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_camera_relocate(c: *mut Node, header_base: *const u8, base: *const u8) {
        count(F::CamRelocate as usize);
        node_relocate(c, header_base, base);
    }

    // ---- unnamed_gr_line: lines, polygons, quads -------------------------------------------------------------------------

    /// 0x53e520
    unsafe fn line_3d(p0: *mut Vertex, p1: *mut Vertex, mode: u32) -> bool {
        let (mut a, mut b) = (p0, p1);
        if (*a).codes & (*b).codes != 0 {
            return false;
        }
        let codes = (*a).codes | (*b).codes;
        if codes != 0 {
            vfx_lines_cb_clip_line(&mut a, &mut b, codes);
            if (*a).codes | (*b).codes != 0 {
                vfx_lines_cb_free_temp_verts();
                return false;
            }
        }
        if (*a).flags & 1 == 0 {
            vfx_lines_cb_project_vertex(a);
        }
        if (*b).flags & 1 == 0 {
            vfx_lines_cb_project_vertex(b);
        }
        vfx_lines_cb_back_line_3d(a, b, mode);
        if codes != 0 {
            vfx_lines_cb_free_temp_verts();
        }
        true
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_line_3d(p0: *mut Vertex, p1: *mut Vertex, mode: u32) -> bool {
        count(F::Line3d as usize);
        line_3d(p0, p1, mode)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_line_3d_world(a: *const V3, b: *const V3, mode: u32) {
        count(F::Line3dWorld as usize);
        let (mut p0, mut p1) = (Vertex::default(), Vertex::default());
        vfx_lines_cb_rotate_vertex(&mut p0, a);
        vfx_lines_cb_rotate_vertex(&mut p1, b);
        line_3d(&mut p0, &mut p1, mode);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_cmd_buffered() {
        count(F::CmdBuffered as usize);
        if calling_a_command_function != 0 {
            vfx_lines_cb_process_command(); console_stop!();
            if arg_type & 0x40 != 0 {
                Use_buffered_alpha_polys = 1;
            } else if arg_type & 0x80 != 0 {
                Use_buffered_alpha_polys = 0;
            } else if arg_type & 0x01 != 0 {
                Use_buffered_alpha_polys ^= 1;
            }
        }
        if doing_help_for_comand != 0 {
            vfx_lines_cb_print_usage();
        }
        if checking_status_for_command != 0 {
            vfx_lines_cb_print_status();
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_set_buffered(on: bool) {
        count(F::SetBuffered as usize);
        Use_buffered_alpha_polys = on as i32;
    }

    /// gr_poly_set_texture with the current texture and colour, read now.
    #[inline(always)]
    unsafe fn set_current_texture(mode: u32) {
        let [r, g, b, a] = gr_screen.color;
        vfx_lines_cb_poly_set_texture(mode, gr_screen.bitmap, r, g, b, a);
    }

    /// 0x53e770
    unsafe fn poly(n: i32, verts: *const *mut Vertex, mode: u32, fixed_depth: bool, depth: f32) -> bool {
        let n = n.max(0) as usize;
        let v = |i: usize| *verts.add(i);
        let mut buffered = false;
        if Use_buffered_alpha_polys != 0 {
            let source = (mode >> 10) & 0x1f; // gr::Mode::get_alpha_source
            buffered = source == 3 || source == 1;
            let mut i = 0;
            while !buffered && i < n {
                let a = if (*v(i)).has & 8 != 0 { (*v(i)).a } else { gr_screen.color[3] };
                buffered = a != 0xff;
                i += 1;
            }
        }
        let mut z = 0.0f32;
        if buffered {
            z = (*v(0)).p.z;
            for i in 1..n {
                if (*v(i)).p.z > z {
                    z = (*v(i)).p.z;
                }
            }
        }
        vfx_lines_cb_poly_begin(buffered, z, gr_screen.poly_arg_a4, fixed_depth, depth);
        set_current_texture(mode); // after the begin: a full buffer flushes there and leaves another colour and texture
        for i in 0..n {
            let p = v(i);
            vfx_lines_cb_poly_vertex(p);
            let has = (*p).has;
            if has & 1 != 0 {
                vfx_lines_cb_poly_uv((*p).u, (*p).v);
            }
            if has & 4 != 0 {
                vfx_lines_cb_poly_rgb((*p).r, (*p).g, (*p).b);
            }
            if has & 8 != 0 {
                vfx_lines_cb_poly_alpha((*p).a);
            }
        }
        vfx_lines_cb_poly_end()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_poly(
        n: i32, verts: *const *mut Vertex, mode: u32, fixed_depth: bool, depth: f32,
    ) -> bool {
        count(F::Poly as usize);
        poly(n, verts, mode, fixed_depth, depth)
    }

    /// 0x53e9d0. No index check on the 25-entry lists, as the C++. A vertex behind the viewer returns 0 without freeing
    /// the temporary vertices (the original's).
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_clip_and_project(n: i32, verts: *mut *mut Vertex) -> i32 {
        count(F::ClipAndProject as usize);
        let mut n = n;
        let a = addr_of_mut!(gr_clip_vlist_a) as *mut *mut Vertex;
        let b = addr_of_mut!(gr_clip_vlist_b) as *mut *mut Vertex;
        let mut list = a;
        let (mut or, mut and) = (0u8, 0xffu8);
        for i in 0..n.max(0) as usize {
            let v = *verts.add(i);
            *a.add(i) = v;
            and &= (*v).codes;
            or |= (*v).codes;
        }
        if and != 0 {
            return 0;
        }
        if or != 0 {
            let mut codes = [or, 0u8];
            list = vfx_lines_cb_clip_polygon(a, b, &mut n, codes.as_mut_ptr());
            if n == 0 || codes[1] != 0 {
                vfx_lines_cb_free_temp_verts();
                return 0;
            }
        }
        for i in 0..n.max(0) as usize {
            let v = *list.add(i);
            if (*v).flags & 1 == 0 {
                vfx_lines_cb_project_vertex(v);
            }
            if (*v).flags & 2 != 0 {
                return 0;
            }
            *verts.add(i) = v;
        }
        if or != 0 {
            vfx_lines_cb_free_temp_verts();
        }
        n
    }

    /// The size scaled by the current texture's proportions, the larger side up; None when it has no width.
    unsafe fn texture_size(size: f32) -> Option<(f32, f32)> {
        if gr_screen.bitmap > -1 {
            let (mut bw, mut bh) = (0i32, 0i32);
            vfx_lines_cb_dimensions(gr_screen.bitmap, &mut bw, &mut bh);
            if bw == 0 {
                return None;
            }
            if bw < bh {
                return Some((size, (w(size) * bh as f64 / bw as f64) as f32));
            } else if bw > bh {
                return Some(((w(size) * bw as f64 / bh as f64) as f32, size));
            }
        }
        Some((size, size))
    }
    /// The quad both projected functions build around pnt, its depth pulled towards the viewer by `pull`, and gr_poly.
    /// (gr_bitmap_3d_projected also calls gr_noop_507d20, an empty function: left out.)
    unsafe fn quad(pnt: *const Vertex, angle: f32, width: f32, height: f32, pull: f32, mode: u32) -> bool {
        let sa = w(vfx_lines_cb_sin(angle));
        let ca = w(vfx_lines_cb_cos(angle));
        let (wd, ht) = (w(width), w(height));
        let p = (*pnt).p;
        let s = gr_matrix_scale;
        let mk = |x: f64, y: f64, u: f32, v: f32| Vertex {
            p: v3((x * w(s.x) + w(p.x)) as f32, (y * w(s.y) + w(p.y)) as f32, p.z),
            u,
            v,
            has: 1,
            ..Vertex::default()
        };
        let mut v = [
            mk(ht * sa - wd * ca, -wd * sa - ht * ca, 0.0, 1.0),
            mk(wd * ca + ht * sa, wd * sa - ht * ca, 1.0, 1.0),
            mk(wd * ca - ht * sa, ht * ca + wd * sa, 1.0, 0.0),
            mk(-wd * ca - ht * sa, ht * ca - wd * sa, 0.0, 0.0),
        ];
        let off = vfx_lines_cb_scale_by_far_clip(pull);
        let mut depth = p.z;
        if off < depth {
            depth -= off;
        }
        let q = v.as_mut_ptr();
        let mut and = 0xffu8;
        for i in 0..4 {
            and &= vfx_lines_cb_code_vertex(q.add(i));
            (*q.add(i)).flags = 0;
        }
        if and != 0 {
            return false;
        }
        let list = [q.add(3), q.add(2), q.add(1), q];
        poly(4, list.as_ptr(), mode, true, depth)
    }
    /// Projects pnt when it is not yet; false when its flags stay 0. The original's `(!pnt->flags) & 1` (game bug, kept:
    /// meant !(flags & 1)) never fails after gr_project_vertex, which sets bit 0 or bit 1.
    #[inline(always)]
    unsafe fn project_centre(pnt: *mut Vertex) -> bool {
        if (*pnt).flags & 1 == 0 {
            vfx_lines_cb_project_vertex(pnt);
        }
        (*pnt).flags != 0
    }
    unsafe fn bitmap_3d_projected(pnt: *mut Vertex, angle: f32, size: f32, mode: u32) -> bool {
        if !project_centre(pnt) {
            return false;
        }
        match texture_size(size) {
            Some((wd, ht)) => quad(pnt, angle, wd, ht, size, mode),
            None => false,
        }
    }
    unsafe fn oriented_quad(pnt: *mut Vertex, angle: f32, width: f32, height: f32, mode: u32) -> bool {
        if !project_centre(pnt) {
            return false;
        }
        let width = width * 0.5;
        quad(pnt, angle, width, height * 0.5, width, mode)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_bitmap_3d_projected(pnt: *mut Vertex, angle: f32, size: f32, mode: u32) -> bool {
        count(F::Bitmap3dProjected as usize);
        bitmap_3d_projected(pnt, angle, size, mode)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_oriented_quad(
        pnt: *mut Vertex, angle: f32, width: f32, height: f32, mode: u32,
    ) -> bool {
        count(F::OrientedQuad as usize);
        oriented_quad(pnt, angle, width, height, mode)
    }
    /// A point turned into the view and projected; None when it is behind the viewer.
    #[inline(always)]
    unsafe fn view_point(pos: *const V3) -> Option<Vertex> {
        let mut pnt = Vertex::default();
        vfx_lines_cb_rotate_vertex(&mut pnt, pos);
        vfx_lines_cb_project_vertex(&mut pnt);
        if pnt.flags & 1 != 0 {
            Some(pnt)
        } else {
            None
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_bitmap_3d(pos: *const V3, angle: f32, size: f32, mode: u32) -> bool {
        count(F::Bitmap3d as usize);
        match view_point(pos) {
            Some(mut p) => bitmap_3d_projected(&mut p, angle, size, mode),
            None => false,
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_bitmap_3d_oriented(
        pos: *const V3, angle: f32, width: f32, height: f32, mode: u32,
    ) -> bool {
        count(F::Bitmap3dOriented as usize);
        match view_point(pos) {
            Some(mut p) => oriented_quad(&mut p, angle, width, height, mode),
            None => false,
        }
    }

    /// 0x53f470. Always buffered: gr_poly_vertex copies the clip codes and the position, which gr_rotate_vertex set.
    #[no_mangle]
    pub unsafe extern "C" fn rs_vfx_lines_line_quad_3d(p0: *const V3, p1: *const V3, width: f32, mode: u32) -> bool {
        count(F::LineQuad3d as usize);
        let (p0, p1) = (*p0, *p1);
        let eye = gr_view_pos;
        let mut dir = sub(p0, p1);
        vfx_lines_cb_normalize_safe(&mut dir);
        let mid = scale(add(p0, p1), 0.5);
        let mut view = sub(eye, mid);
        vfx_lines_cb_normalize_safe(&mut view);
        let mut side = cross(dir, view);
        vfx_lines_cb_normalize_safe(&mut side);
        let d = scale(side, width * 0.5);
        let mut v = [Vertex::default(); 4];
        vfx_lines_cb_rotate_vertex(&mut v[0], &add(p0, d));
        vfx_lines_cb_rotate_vertex(&mut v[3], &sub(p0, d));
        vfx_lines_cb_rotate_vertex(&mut v[1], &add(p1, d));
        vfx_lines_cb_rotate_vertex(&mut v[2], &sub(p1, d));
        // The centre again, from the halves: not always mid's bits.
        let centre = sub(add(scale(p0, 0.5), scale(p1, 0.5)), eye);
        let mut c = V3::default();
        vfx_lines_cb_rotated(&centre, addr_of!(gr_view_matrix), &mut c);
        vfx_lines_cb_poly_begin(true, c.z, 0, false, 0.0);
        for q in v.iter_mut() {
            vfx_lines_cb_poly_vertex(q);
        }
        set_current_texture(mode);
        vfx_lines_cb_poly_uv(0.0, 0.0);
        vfx_lines_cb_poly_uv(0.0, 1.0);
        vfx_lines_cb_poly_uv(1.0, 1.0);
        vfx_lines_cb_poly_uv(1.0, 0.0);
        vfx_lines_cb_poly_end();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_the_binarys() {
        assert_eq!((INV_15 as f32).to_bits(), 0x3d88_8889);
        assert_eq!((INV_255 as f32).to_bits(), 0x3b80_8081);
    }

    #[test]
    fn wrap_modes() {
        assert_eq!(wrap_frame(0, 9, 4), 1);
        assert_eq!(wrap_frame(2, 4, 4), 0);
        assert_eq!(wrap_frame(1, 9, 4), 3);
        assert_eq!(wrap_frame(5, 9, 4), 9);
        assert_eq!(wrap_frame(0, -3, 4), -3);
    }

    #[test]
    fn empty_and_broken_channels() {
        // No data is read: size 0 gives 0, a channel already found broken gives 4000.
        let mut c = Channel { bits: 5, cursor: 3, ..Channel::default() };
        assert_eq!(unsafe { ch_eval(&mut c, 2) }, 0);
        assert_eq!((c.bits, c.cursor), (0, 0));
        c.bits = 0xc000;
        assert_eq!(unsafe { ch_eval(&mut c, 2) }, 4000);
    }
}
