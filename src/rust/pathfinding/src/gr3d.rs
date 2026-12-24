//! Round 10 of the parallel Rust port (2026-12-18): the 3D view state, projection, clipping and polygons, five
//! vsdk\gr / vsdk\geom objects of Sum.exe: vsdk/unnamed_gr_3d_0x50d9b0.cpp, unnamed_clip_0x5590b0.cpp,
//! unnamed_poly_clip_0x5519c0.cpp, unnamed_poly_split_0x55f110.cpp and unnamed_gr_poly_0x5450c0.cpp. Notes:
//! src/rust/notes/gr3d.md. Glue: src/decomp/modern/rust_gr3d.cpp; header:
//! src/decomp/include/engine/rust/gr3d_rust.h.
//!
//! As the 64-bit experimental build compiles the units (clang x64, `-ffp-eval-method=double`; read in its assembly,
//! 2026-12-18): an expression of more than one float operation is evaluated in double and rounded to float at the
//! store, the argument, the cast or the return; the inline vector3 operators round each component (one operation
//! each, written in f32). Where clang folds `rounded value > constant` into a compare of the double with an odd
//! constant (2^-150, 0x3ffffffff0000000, 0x3f70624defffffff), this file rounds and compares, which is the same.
//!
//! These functions run per vertex, so:
//! - the functions of this module call each other directly (inlined bodies under the exports);
//! - the few vector3 and matrix members they use (rotated, unrotated, unrotate, normalize, the two products) are
//!   written out here instead of called through the C names;
//! - the functions called more than a million times a run are not counted in `--rust`: `seen` sets their counter to 1
//!   once, so the report's NOT CALLED line stays true. The check build counts their compared calls in the glue.
//!
//! All data stays the C++'s. Only the back end and the bitmap table are reached through shims (`gr3d_cb_*`).

#![allow(clippy::missing_safety_doc)]
#![allow(non_upper_case_globals)]

// ---- The function table (the glue's fn_names, in this order) ------------------------------------------------------

macro_rules! fn_table {
    (@ $n:expr; $id:ident, $($rest:ident,)*) => { pub const $id: usize = $n; fn_table!(@ $n + 1; $($rest,)*); };
    (@ $n:expr;) => { pub const F_COUNT: usize = $n; };
}
fn_table!(@ 0usize;
    F_SETUP_3D, F_SETUP_FRUSTUM, F_GET_VIEW_FOV, F_FOV_TO_VERTICAL, F_START_INSTANCE, F_STOP_INSTANCE, F_SET_FAR_CLIP,
    F_CODE_VERTEX, F_ROTATE_VERTEX, F_ROTATE_VERTICES, F_OFFSET_POINT_DEPTH, F_PROJECT_VERTEX, F_CHECK_NORMAL_FACING,
    F_SCREEN_TO_WORLD_RAY, F_PROJECT_SIZE, F_SCALE_BY_FAR_CLIP, F_VECTOR_SCALED_Z, F_CULL_SPHERE, F_CULL_BOUNDING_BOX,
    F_GET_EYE, F_SORT_BY_FLOAT_KEY, F_FLOAT_KEY_LESS, F_MATRIX43_COMPOSE, F_LIGHT_DESC_RESET,
    F_CLIP_EDGE, F_CLIP_ALLOC, F_CLIP_LINE, F_CLIP_PLANE, F_CLIP_POLYGON, F_BBOX_FROM_POINTS, F_BBOX_EXPAND,
    F_BBOX_GET_CORNER, F_BBOX_CORNER_INDICES,
    F_POLYGON_CLIP_TO_PLANE, F_PLANE_CLASSIFY, F_POLYGON_CLIP_TO_PLANES, F_POLYGON_TOUCHES_PLANES,
    F_SPLIT_DRAW, F_SPLIT_AT_LINE, F_STRICTLY_BETWEEN, F_SPLIT_EDGE_VERTEX,
    F_POLY_RESET_CLIP_VERTS, F_POLY_BEGIN, F_BUF_SKIP, F_BUF_PUT_BYTE, F_BUF_PUT_FLOAT, F_POLY_VERTEX, F_BUF_PUT_VECTOR,
    F_POLY_SET_TEXTURE, F_BUF_PUT_INT, F_BUF_PUT_DATA, F_POLY_UV, F_POLY_RGB, F_POLY_ALPHA, F_POLY_END,
    F_POLY_CLIP_AND_DRAW, F_POLY_CLIP_PLANES, F_POLY_CLIP_PLANE, F_POLY_CLIP_EDGE, F_BUF_FLUSH, F_BUF_GET_BYTE,
    F_BUF_GET_FLOAT, F_BUF_GET_INT, F_BUF_GET_VECTOR, F_BUF_GET_DATA,
);

// ---- The C++ layouts (64-bit; the header asserts the same numbers) ------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mat {
    pub r: V3,
    pub u: V3,
    pub f: V3,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub p: V3,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub has: u8, // gr_vertex::_unk1a: 1 uv, 2 uv2, 4 rgb, 8 alpha
    pub index: u8,
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    pub rgba: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Plane {
    pub n: V3,
    pub d: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClipPlane {
    pub flag: u8,
    _pad: [u8; 3],
    pub pl: Plane,
    pub near_corner: i32,
    pub far_corner: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instance {
    pub lighting: i32,
    pub view_pos: V3,
    pub view_matrix: Mat,
    pub light_base: V3,
    pub light_matrix: Mat,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortEntry {
    pub key: f32,
    pub value: i32,
}
#[repr(C)]
pub struct Ray {
    pub origin: V3,
    pub dir: V3,
}
#[repr(C)]
pub struct LightDesc {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: f32,
    pub appearance: *mut u8,
    pub f14: f32,
    pub tint: [u8; 4],
    pub model_prefix: *const u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PassVertex {
    pub u: f32,
    pub v: f32,
    pub rgba: [u8; 4],
}
/// gr_poly_vertex_rec, and gr_multipass_vertex (the same record declared with one pass; only pointers to it are used).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multi {
    pub v: *mut Vertex,
    pub pass: [PassVertex; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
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
    _pad: [u8; 3],
}
#[repr(C)]
pub struct SplitRec {
    pub nv: i32,
    pub verts: [*mut Multi; 32],
    pub next: *mut SplitRec,
    pub prev: *mut SplitRec,
}
/// gr__Screen, the fields used here.
#[repr(C)]
pub struct Screen {
    _a: [u8; 0x0c],
    pub mode: i32, // +0x0c
    _b: [u8; 8],
    pub aspect: f32, // +0x18
    _c: [u8; 0x10],
    pub offset_x: i32, // +0x2c
    pub offset_y: i32,
    pub clip_width: i32,
    pub clip_height: i32,
    pub max_bitmap_w: i32, // +0x3c
    pub max_bitmap_h: i32,
    _d: [u8; 0x4c],
    pub tint_enabled: u8, // +0x90
    _e: [u8; 3],
    pub tint_r: f32, // +0x94
    pub tint_g: f32,
    pub tint_b: f32,
    _f: [u8; 8],
}

macro_rules! layout {
    ($t:ty, $size:expr $(, $f:ident = $off:expr)*) => {
        const _: () = assert!(core::mem::size_of::<$t>() == $size $(&& core::mem::offset_of!($t, $f) == $off)*);
    };
}
layout!(V3, 12);
layout!(Mat, 36, u = 12, f = 24);
layout!(Vertex, 0x30, sx = 0x0c, sw = 0x14, codes = 0x18, flags = 0x19, has = 0x1a, u = 0x1c, u2 = 0x24, rgba = 0x2c);
layout!(Plane, 0x10, d = 0x0c);
layout!(ClipPlane, 0x1c, pl = 4, near_corner = 0x14, far_corner = 0x18);
layout!(Instance, 0x64, view_pos = 4, view_matrix = 0x10, light_base = 0x34, light_matrix = 0x40);
layout!(SortEntry, 8);
layout!(Ray, 0x18, dir = 0x0c);
layout!(LightDesc, 40, appearance = 16, f14 = 24, model_prefix = 32);
layout!(PassVertex, 12, rgba = 8);
layout!(Multi, 56, pass = 8);
layout!(Pass, 0x14, enabled = 8, stage = 0x0b, sectioned = 0x0c, r = 0x0d, a = 0x10);
layout!(SplitRec, 280, verts = 8, next = 264, prev = 272);
layout!(Screen, 0xa8, mode = 0x0c, aspect = 0x18, offset_x = 0x2c, clip_height = 0x38, max_bitmap_w = 0x3c,
        tint_enabled = 0x90, tint_b = 0x9c);

// ---- The arithmetic (no C++ global) -------------------------------------------------------------------------------

#[cfg_attr(test, allow(dead_code))]
mod maths {
    use super::*;
    use crate::glue::{cvtt, sqrt_f64};

    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    pub fn v3(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    // The vector3 operators: one operation a component, rounded (f32 arithmetic is the same).
    #[inline(always)]
    pub fn add(a: V3, b: V3) -> V3 {
        v3(a.x + b.x, a.y + b.y, a.z + b.z)
    }
    #[inline(always)]
    pub fn sub(a: V3, b: V3) -> V3 {
        v3(a.x - b.x, a.y - b.y, a.z - b.z)
    }
    #[inline(always)]
    pub fn scale(a: V3, s: f32) -> V3 {
        v3(a.x * s, a.y * s, a.z * s)
    }
    /// vector3::dot: summed in double, rounded at the return.
    #[inline(always)]
    pub fn dot(a: V3, b: V3) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
    }
    #[inline(always)]
    fn cross(a: V3, b: V3) -> V3 {
        v3(
            (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
            (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
            (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
        )
    }
    /// vector3::rotated / rotate: the dot product with each row.
    #[inline(always)]
    pub fn rotated(v: V3, m: &Mat) -> V3 {
        v3(dot(v, m.r), dot(v, m.u), dot(v, m.f))
    }
    /// vector3::unrotated: the last two products are added first (D15200).
    #[inline(always)]
    pub fn unrotated(v: V3, m: &Mat) -> V3 {
        v3(
            (w(v.x) * w(m.r.x) + (w(v.y) * w(m.u.x) + w(v.z) * w(m.f.x))) as f32,
            (w(v.x) * w(m.r.y) + (w(v.y) * w(m.u.y) + w(v.z) * w(m.f.y))) as f32,
            (w(v.x) * w(m.r.z) + (w(v.y) * w(m.u.z) + w(v.z) * w(m.f.z))) as f32,
        )
    }
    /// vector3::unrotate (in place): summed left to right, unlike `unrotated`.
    #[inline(always)]
    pub fn unrotate(v: V3, m: &Mat) -> V3 {
        v3(
            (w(v.x) * w(m.r.x) + w(v.y) * w(m.u.x) + w(v.z) * w(m.f.x)) as f32,
            (w(v.x) * w(m.r.y) + w(v.y) * w(m.u.y) + w(v.z) * w(m.f.y)) as f32,
            (w(v.x) * w(m.r.z) + w(v.y) * w(m.u.z) + w(v.z) * w(m.f.z)) as f32,
        )
    }
    #[inline(always)]
    pub fn normalized(v: V3) -> V3 {
        let k = 1.0f32 / (sqrt_f64(w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)) as f32);
        scale(v, k)
    }
    /// matrix::operator* (a * m).
    pub fn mat_mul(a: &Mat, m: &Mat) -> Mat {
        Mat { r: unrotate(m.r, a), u: unrotate(m.u, a), f: unrotate(m.f, a) }
    }
    /// matrix::multiply_transposed (a.multiply_transposed(m)): each row of m in a's frame.
    pub fn mat_mul_transposed(a: &Mat, m: &Mat) -> Mat {
        Mat { r: rotated(m.r, a), u: rotated(m.u, a), f: rotated(m.f, a) }
    }

    // plane
    #[inline(always)]
    pub fn plane_distance(pl: &Plane, p: V3) -> f32 {
        dot(p, pl.n) + pl.d
    }
    pub fn plane_from_points(p0: V3, p1: V3, p2: V3) -> Plane {
        let n = normalized(cross(sub(p1, p0), sub(p2, p1)));
        Plane { n, d: -dot(n, p0) }
    }
    pub fn plane_from_normal(n: V3, p: V3) -> Plane {
        Plane { n, d: -((w(p.y) * w(n.y) + w(p.z) * w(n.z) + w(p.x) * w(n.x)) as f32) }
    }
    const POLY_EPSILON: f32 = 0.0001;
    #[inline(always)]
    pub fn classify(pl: &Plane, p: V3, offset: f32) -> i32 {
        let d = w(plane_distance(pl, p));
        if d > w(offset) + w(POLY_EPSILON) {
            1
        } else if d < w(offset) - w(POLY_EPSILON) {
            2
        } else {
            3
        }
    }

    #[inline(always)]
    pub fn fmin(a: f32, b: f32) -> f32 {
        if a < b {
            a
        } else {
            b
        }
    }
    #[inline(always)]
    pub fn fmax(a: f32, b: f32) -> f32 {
        if a > b {
            a
        } else {
            b
        }
    }
    /// `(off - on) * t + on`, rounded once.
    #[inline(always)]
    pub fn lerp(on: f32, off: f32, t: f32) -> f32 {
        ((w(off) - w(on)) * w(t) + w(on)) as f32
    }
    /// The same on a byte, through `(ubyte)(int)`.
    #[inline(always)]
    pub fn lerp8(on: u8, off: u8, t: f32) -> u8 {
        cvtt((off as f64 - on as f64) * w(t) + on as f64) as u8
    }
    /// One tint factor on the grey sum: clamped to 0..255, `(ubyte)`.
    #[inline(always)]
    pub fn tint(factor: f32, sum: f32) -> u8 {
        cvtt(w(fmin(fmax(factor * sum, 0.0), 255.0))) as u8
    }

    #[inline(always)]
    pub fn codes_of(p: V3, far_enabled: bool, far_z: f32) -> u8 {
        let mut c = 0u8;
        if p.x > p.z {
            c = 4;
        }
        if p.y > p.z {
            c |= 0x10;
        }
        if -p.z > p.x {
            c |= 2;
        }
        if -p.z > p.y {
            c |= 8;
        }
        if p.z <= 0.0 {
            c |= 0x20;
        }
        if far_enabled && p.z > far_z {
            c |= 1;
        }
        c
    }
    #[inline(always)]
    pub fn box_corner(corner: i32, mins: V3, maxs: V3) -> Option<V3> {
        Some(match corner {
            0 => v3(maxs.x, maxs.y, mins.z),
            1 => v3(maxs.x, mins.y, mins.z),
            2 => v3(mins.x, mins.y, mins.z),
            3 => v3(mins.x, maxs.y, mins.z),
            4 => v3(maxs.x, maxs.y, maxs.z),
            5 => v3(maxs.x, mins.y, maxs.z),
            6 => v3(mins.x, mins.y, maxs.z),
            7 => v3(mins.x, maxs.y, maxs.z),
            _ => return None,
        })
    }
    /// (near, far): the box corners nearest to and farthest along the normal.
    pub fn corner_indices(n: V3) -> (i32, i32) {
        match (n.x > 0.0, n.y > 0.0, n.z > 0.0) {
            (true, true, true) => (2, 4),
            (true, true, false) => (6, 0),
            (true, false, true) => (3, 5),
            (true, false, false) => (7, 1),
            (false, true, true) => (1, 7),
            (false, true, false) => (5, 3),
            (false, false, true) => (0, 6),
            (false, false, false) => (4, 2),
        }
    }
}

// ---- The game side ------------------------------------------------------------------------------------------------

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::*;
    use super::*;
    use crate::glue::{ceil_i32, floor_i32};
    use core::mem::MaybeUninit;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    rs_counters!(rs_gr3d_counters, Gr3dCounters, F_COUNT);
    /// A function called more than a million times a run: its counter only says that it ran.
    #[inline(always)]
    unsafe fn seen(i: usize) {
        let p = (addr_of_mut!(rs_gr3d_counters) as *mut u64).add(i);
        if *p == 0 {
            *p = 1;
        }
    }

    const FAR: i32 = 1;
    const LEFT: i32 = 2;
    const RIGHT: i32 = 4;
    const BOTTOM: i32 = 8;
    const TOP: i32 = 0x10;
    const DEG_TO_RAD: f32 = 0.017453292;
    const RAD_TO_DEG: f32 = 57.295776;

    extern "C" {
        // unnamed_gr_3d_0x50d9b0.cpp
        static mut Gr_far_min: f32;
        static mut Gr_far_max: f32;
        static mut gr_depth_scale: f32;
        static mut gr_view_zfar: f32;
        static mut gr_view_matrix: Mat;
        static mut gr_view_pos: V3;
        static mut gr_light_matrix: Mat;
        static mut gr_light_base: V3;
        static mut gr_eye_matrix: Mat;
        static mut gr_eye_pos: V3;
        static mut gr_matrix_scale: V3;
        static mut gr_instance_stack: [Instance; 5];
        static mut gr_frustum_planes: [ClipPlane; 8];
        static mut gr_frustum_fog_plane: ClipPlane;
        static mut gr_view_clip_width: i32;
        static mut gr_view_clip_height: i32;
        static mut gr_projection_xadd: f32;
        static mut gr_projection_yadd: f32;
        static mut gr_projection_xmul: f32;
        static mut gr_projection_ymul: f32;
        static mut gr_projection_xmul_copy: f32;
        static mut gr_projection_ymul_neg: f32;
        static mut gr_one_over_matrix_scale_z: f32;
        static mut gr_far_clip_enabled: u8;
        static mut gr_far_clip_dist: f32;
        static mut gr_far_clip_z: f32;
        static mut gr_view_depth_scale: f32;
        static mut gr_instance_depth: i32;
        static mut gr_num_frustum_planes: i32;
        // unnamed_clip_0x5590b0.cpp
        static mut gr_clip_temp_verts: [Vertex; 64];
        static mut gr_clip_num_temp_verts: i32;
        // unnamed_poly_split_0x55f110.cpp
        static mut gr_poly_split_free_list: *mut SplitRec;
        static mut gr_poly_split_pool: [SplitRec; 64];
        static mut gr_poly_split_active_list: *mut SplitRec;
        // unnamed_gr_poly_0x5450c0.cpp
        static mut gr_poly_clip_vertices: [Vertex; 64];
        static mut gr_poly_texture_slots: [Pass; 4];
        static mut gr_poly_active: u8;
        static mut gr_poly_clip_records: [Multi; 64];
        static mut gr_poly_buffer_polys: [*mut u8; 0x400];
        static mut gr_poly_depth: f32;
        static mut gr_poly_vertices: [Multi; 32];
        static mut gr_poly_buffer: [u8; 0x20000];
        static mut gr_poly_multitexture: u8;
        static mut gr_poly_clip_vertex_ptrs: [*mut Multi; 64];
        static mut gr_poly_fixed_depth: u8;
        static mut gr_poly_clip_vertex_count: i32;
        static mut gr_poly_clip_verts_ready: u8;
        static mut gr_poly_in_progress: u8;
        static mut gr_poly_num_vertices: i32;
        static mut gr_poly_num_textures: i32;
        static mut gr_poly_cur_texture: *mut Pass;
        static mut gr_poly_cur_texture_index: i32;
        static mut gr_poly_uv_cursor: *mut Multi;
        static mut gr_poly_rgb_cursor: *mut Multi;
        static mut gr_poly_alpha_cursor: *mut Multi;
        static mut gr_poly_arg2: i32;
        static mut gr_poly_buffer_count: i32;
        static mut gr_poly_buffer_limit: *mut u8;
        static mut gr_poly_buffer_ptr: *mut u8;
        static mut gr_poly_buffer_first_overflow: u8;
        // other units
        static mut gr_screen: Screen;
        static mut Gr_level_fog_multiplier: f32;

        fn tan(x: f64) -> f64;
        fn atan(x: f64) -> f64;
        fn atanf(x: f32) -> f32;
        fn gr3d_cb_zbuffer_clear(on: bool);
        fn gr3d_cb_d3d_default_transforms(zfar: f32);
        #[cfg_attr(feature = "retired_gr3d", link_name = "rs_bitmaps_get_dimensions")] fn gr3d_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
        #[cfg_attr(feature = "retired_gr3d", link_name = "rs_gr2d_tmapper_multipass")] fn gr3d_cb_tmapper_multipass(nv: i32, verts: *mut *mut Multi, npasses: i32, passes: *mut Pass);
    }

    // ---- unnamed_gr_3d_0x50d9b0.cpp ----

    /// 0x50dec0. Calls the back end (the z buffer clear, Direct3D's transforms).
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_setup_3d(orient: *const Mat, pos: *const V3, fov: f32, zbuffer: bool, _a5: i32) {
        count(F_SETUP_3D);
        gr_instance_depth = 0;
        gr_view_clip_width = gr_screen.clip_width;
        gr_view_clip_height = gr_screen.clip_height;
        let cw = gr_screen.clip_width as f32;
        let ch = gr_screen.clip_height as f32;
        gr_projection_xmul = cw * 0.5;
        gr_projection_ymul = ch * 0.5;
        let ratio = (w(ch) * w(gr_screen.aspect) / w(cw)) as f32;
        gr_clip_num_temp_verts = 0;
        if gr_poly_clip_verts_ready == 0 {
            gr_poly_clip_verts_ready = 1;
            poly_reset_clip_verts();
        }
        gr3d_cb_zbuffer_clear(zbuffer);

        let t = if fov < 2.0 { fov } else { tan(w(fov * DEG_TO_RAD) * 0.5) as f32 };

        gr_view_pos = *pos;
        gr_view_matrix = *orient;
        gr_eye_matrix = gr_view_matrix;
        gr_eye_pos = gr_view_pos;
        gr_light_matrix = Mat { r: v3(1.0, 0.0, 0.0), u: v3(0.0, 1.0, 0.0), f: v3(0.0, 0.0, 1.0) };
        gr_light_base = v3(0.0, 0.0, 0.0);

        const GLIDE: i32 = 0x67;
        const DIRECT3D: i32 = 0x66;
        let mode = gr_screen.mode;
        gr_view_depth_scale = if mode == GLIDE { 65536.0 } else { 0.98 };
        if mode == GLIDE {
            gr_view_zfar = 8000.0;
        } else {
            let old = gr_view_zfar;
            gr_view_zfar = fmin(fmax(Gr_far_min, gr_far_clip_dist), Gr_far_max);
            if mode == DIRECT3D && old != gr_view_zfar {
                gr3d_cb_d3d_default_transforms(gr_view_zfar);
            }
        }

        let s = gr_view_depth_scale / gr_view_zfar;
        gr_matrix_scale = v3(s / t, (w(s) / (w(t) * w(ratio))) as f32, s);
        gr_one_over_matrix_scale_z = 1.0 / s;
        gr_view_matrix.r = scale(gr_view_matrix.r, gr_matrix_scale.x);
        gr_view_matrix.u = scale(gr_view_matrix.u, gr_matrix_scale.y);
        gr_view_matrix.f = scale(gr_view_matrix.f, gr_matrix_scale.z);
        gr_projection_ymul_neg = -gr_projection_ymul;
        gr_projection_xmul_copy = gr_projection_xmul;
        gr_projection_xadd = (gr_screen.offset_x as f64 + w(gr_projection_xmul)) as f32;
        gr_projection_yadd = (gr_screen.offset_y as f64 + w(gr_projection_ymul)) as f32;
        setup_frustum();
    }

    unsafe fn set_clip_plane(c: *mut ClipPlane, flag: u8, pl: Plane) {
        (*c).flag = flag;
        (*c).pl = pl;
        let (near, far) = corner_indices(pl.n);
        (*c).near_corner = near;
        (*c).far_corner = far;
    }
    unsafe fn next_plane() -> *mut ClipPlane {
        let i = gr_num_frustum_planes;
        gr_num_frustum_planes = i + 1;
        (addr_of_mut!(gr_frustum_planes) as *mut ClipPlane).offset(i as isize)
    }

    unsafe fn setup_frustum() {
        seen(F_BBOX_CORNER_INDICES);
        let ms = gr_matrix_scale;
        let m = gr_eye_matrix;
        let eye = gr_view_pos;
        gr_far_clip_z = ms.z * gr_far_clip_dist;
        let hx = ms.z / ms.x;
        let hy = ms.z / ms.y;
        let c = add(scale(m.f, 1.0), eye);
        let corner = |x: f32, y: f32| add(add(scale(m.r, x), scale(m.u, y)), c);
        let ur = corner(hx, hy);
        let ul = corner(-hx, hy);
        let ll = corner(-hx, -hy);
        let lr = corner(hx, -hy);

        gr_num_frustum_planes = 0;
        set_clip_plane(next_plane(), 2, plane_from_points(eye, ll, ul));
        set_clip_plane(next_plane(), 4, plane_from_points(eye, ur, lr));
        set_clip_plane(next_plane(), 8, plane_from_points(eye, lr, ll));
        set_clip_plane(next_plane(), 0x10, plane_from_points(eye, ul, ur));
        set_clip_plane(next_plane(), 0x20, plane_from_normal(scale(m.f, -1.0), eye));
        if gr_far_clip_enabled != 0 {
            set_clip_plane(next_plane(), 1, plane_from_normal(m.f, add(eye, scale(m.f, gr_far_clip_dist))));
            let fog = gr_far_clip_dist / Gr_level_fog_multiplier;
            set_clip_plane(addr_of_mut!(gr_frustum_fog_plane), 1, plane_from_normal(m.f, add(eye, scale(m.f, fog))));
        }
    }
    /// 0x50e150
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_setup_frustum() {
        count(F_SETUP_FRUSTUM);
        setup_frustum();
    }

    /// 0x50e5a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_get_view_fov(h_fov: *mut f32, v_fov: *mut f32) {
        count(F_GET_VIEW_FOV);
        let a = atan(w(gr_matrix_scale.z) / w(gr_matrix_scale.x)) as f32 * 2.0;
        *h_fov = a * RAD_TO_DEG;
        let a = atan(w(gr_matrix_scale.z) / w(gr_matrix_scale.y)) as f32 * 2.0;
        *v_fov = a * RAD_TO_DEG;
    }

    /// 0x50e5e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_fov_to_vertical(fov: f32) -> f32 {
        count(F_FOV_TO_VERTICAL);
        let a = if fov < 2.0 { atanf(fov) * 2.0 } else { fov * DEG_TO_RAD };
        let t = tan(w(a) * 0.5) as f32;
        let cw = gr_screen.clip_width as f32;
        let ch = gr_screen.clip_height as f32;
        let a = atan(w(t) * (1.0 / (w(ch) * w(gr_screen.aspect) / w(cw)))) as f32 * 2.0;
        a * RAD_TO_DEG
    }

    /// 0x50e640
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_start_instance(pos: *const V3, orient: *const Mat, lighting: i32) {
        count(F_START_INSTANCE);
        let e = (addr_of_mut!(gr_instance_stack) as *mut Instance).offset(gr_instance_depth as isize);
        (*e).view_pos = gr_view_pos;
        (*e).view_matrix = gr_view_matrix;
        gr_view_pos = sub(gr_view_pos, *pos);
        gr_view_pos = rotated(gr_view_pos, &*orient);
        let m = gr_view_matrix;
        gr_view_matrix = mat_mul_transposed(&*orient, &m);
        (*e).lighting = lighting;
        if lighting != 0 {
            (*e).light_base = gr_light_base;
            (*e).light_matrix = gr_light_matrix;
            let lm = (*e).light_matrix;
            gr_light_base = add(unrotated(*pos, &lm), (*e).light_base);
            gr_light_matrix = mat_mul(&lm, &*orient);
        }
        gr_instance_depth += 1;
    }

    /// 0x50e750
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_stop_instance() {
        count(F_STOP_INSTANCE);
        gr_instance_depth -= 1;
        let e = (addr_of_mut!(gr_instance_stack) as *mut Instance).offset(gr_instance_depth as isize);
        gr_view_pos = (*e).view_pos;
        gr_view_matrix = (*e).view_matrix;
        if (*e).lighting != 0 {
            gr_light_base = (*e).light_base;
            gr_light_matrix = (*e).light_matrix;
        }
    }

    /// 0x50e7c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_set_far_clip(dist: f32) {
        count(F_SET_FAR_CLIP);
        seen(F_SETUP_FRUSTUM);
        if dist > 1.0 {
            gr_far_clip_enabled = 1;
            let d = Gr_level_fog_multiplier * dist;
            gr_far_clip_dist = d;
            gr_depth_scale = 1.0 / d;
        } else {
            gr_far_clip_enabled = 0;
        }
        setup_frustum();
    }

    #[inline(always)]
    unsafe fn code_vertex(v: *mut Vertex) -> u8 {
        let c = codes_of((*v).p, gr_far_clip_enabled != 0, gr_far_clip_z);
        (*v).codes = c;
        c
    }
    /// 0x50e890
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_code_vertex(v: *mut Vertex) -> u8 {
        seen(F_CODE_VERTEX);
        code_vertex(v)
    }

    /// 0x50e910
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_rotate_vertex(out: *mut Vertex, p: *const V3) -> u8 {
        seen(F_ROTATE_VERTEX);
        let m = gr_view_matrix;
        (*out).p = rotated(sub(*p, gr_view_pos), &m);
        (*out).flags = 0;
        code_vertex(out)
    }

    /// 0x50e990. The view state is read once: no caller's output overlaps it.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_rotate_vertices(mut out: *mut Vertex, mut p: *const V3, mut n: i32) {
        count(F_ROTATE_VERTICES);
        let m = gr_view_matrix;
        let eye = gr_view_pos;
        let (far, far_z) = (gr_far_clip_enabled != 0, gr_far_clip_z);
        while n != 0 {
            n = n.wrapping_sub(1);
            let q = rotated(sub(*p, eye), &m);
            (*out).p = q;
            (*out).flags = 0;
            (*out).codes = codes_of(q, far, far_z);
            p = p.add(1);
            out = out.add(1);
        }
    }

    #[inline(always)]
    unsafe fn scaled_z(v: *const Vertex) -> f32 {
        gr_one_over_matrix_scale_z * (*v).p.z
    }
    /// 0x50ea00
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_offset_point_depth(v: *mut Vertex, d: f32) {
        count(F_OFFSET_POINT_DEPTH);
        seen(F_VECTOR_SCALED_Z);
        let oz = (*v).p.z;
        let z = (w(oz) / w(scaled_z(v)) * w(d) + w(oz)) as f32;
        let s = z / oz;
        if z > 0.004 {
            (*v).p = v3(s * (*v).p.x, s * (*v).p.y, z);
        }
    }

    #[inline(always)]
    unsafe fn project_vertex(v: *mut Vertex) -> u8 {
        #[inline(always)]
        fn clamp(x: f32) -> f32 {
            if x <= 0.0 {
                0.0
            } else if x >= 2.0 {
                2.0
            } else {
                x
            }
        }
        let flags = (*v).flags;
        if flags & 3 != 0 {
            return flags;
        }
        let p = (*v).p;
        if p.z <= 0.0 {
            (*v).flags = flags | 2;
            return flags | 2;
        }
        let k = 1.0f32 / p.z;
        (*v).flags = flags | 1;
        (*v).sw = k;
        let x = clamp((w(k) * w(p.x) + 1.0) as f32);
        let y = clamp((1.0 - w(k) * w(p.y)) as f32);
        (*v).sx = (w(gr_projection_xmul) * w(x) + gr_screen.offset_x as f64) as f32;
        (*v).sy = (w(gr_projection_ymul) * w(y) + gr_screen.offset_y as f64) as f32;
        flags | 1
    }
    /// 0x50ea50
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_project_vertex(v: *mut Vertex) -> u8 {
        seen(F_PROJECT_VERTEX);
        project_vertex(v)
    }

    /// 0x50eb30 (the hottest function of the module)
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_check_normal_facing(normal: *const V3, point: *const V3) -> bool {
        seen(F_CHECK_NORMAL_FACING);
        dot(sub(gr_view_pos, *point), *normal) > 0.0
    }

    /// 0x50ebe0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_screen_to_world_ray(out: *mut Ray, sx: f32, sy: f32) {
        count(F_SCREEN_TO_WORLD_RAY);
        let (xm, ym, ms) = (gr_projection_xmul, gr_projection_ymul, gr_matrix_scale);
        let x = ((w(sx) - w(xm)) / w(xm)) as f32;
        let y = (-((w(sy) - w(ym)) / w(ym))) as f32;
        let dir = v3((w(ms.z) * w(x) / w(ms.x)) as f32, (w(ms.z) * w(y) / w(ms.y)) as f32, 1.0);
        let m = gr_eye_matrix;
        let dir = unrotate(normalized(dir), &m);
        (*out).origin = gr_eye_pos;
        (*out).dir = dir;
    }

    /// 0x50ec90
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_project_size(v: *const Vertex, size: *const f32) -> f32 {
        count(F_PROJECT_SIZE);
        (w(gr_matrix_scale.x) * w(*size) * w(gr_projection_xmul) / w((*v).p.z)) as f32
    }
    /// 0x50ecb0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_scale_by_far_clip(f: f32) -> f32 {
        count(F_SCALE_BY_FAR_CLIP);
        gr_matrix_scale.z * f
    }
    /// 0x50ecc0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_vector_scaled_z(v: *const Vertex) -> f32 {
        count(F_VECTOR_SCALED_Z);
        scaled_z(v)
    }

    /// 0x50ecd0. The first plane is tested before the count.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_cull_sphere(pos: *const V3, radius: f32, ignore_far: bool) -> bool {
        seen(F_CULL_SPHERE);
        let p = *pos;
        let mut n = gr_num_frustum_planes;
        if gr_far_clip_enabled != 0 && !ignore_far {
            n -= 1;
        }
        let planes = addr_of!(gr_frustum_planes) as *const ClipPlane;
        let mut i = 0;
        loop {
            if plane_distance(&(*planes.offset(i as isize)).pl, p) > radius {
                return true;
            }
            i += 1;
            if i >= n {
                break;
            }
        }
        !ignore_far && plane_distance(&(*addr_of!(gr_frustum_fog_plane)).pl, p) > radius
    }

    /// 0x50edc0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_cull_bounding_box(mins: *const V3, maxs: *const V3) -> bool {
        count(F_CULL_BOUNDING_BOX);
        seen(F_BBOX_GET_CORNER);
        let (lo, hi) = (*mins, *maxs);
        let n = gr_num_frustum_planes;
        let planes = addr_of!(gr_frustum_planes) as *const ClipPlane;
        let mut corner = v3(0.0, 0.0, 0.0);
        let mut i = 0;
        loop {
            let c = &*planes.offset(i as isize);
            if let Some(p) = box_corner(c.near_corner, lo, hi) {
                corner = p;
            }
            if plane_distance(&c.pl, corner) > 0.0 {
                return true;
            }
            i += 1;
            if i >= n {
                return false;
            }
        }
    }

    /// 0x50ef30
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_get_eye(pos: *mut V3, orient: *mut Mat) {
        count(F_GET_EYE);
        *pos = gr_eye_pos;
        *orient = gr_eye_matrix;
    }

    /// 0x50f2e0: shell sort, the largest key first.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_sort_by_float_key(e: *mut SortEntry, n: i32) {
        count(F_SORT_BY_FLOAT_KEY);
        if n <= 0 {
            return;
        }
        seen(F_FLOAT_KEY_LESS);
        let mut gap = n / 2;
        while gap > 0 {
            let mut i = gap;
            while i < n {
                let mut j = i - gap;
                while j >= 0 {
                    let a = e.offset(j as isize);
                    let b = e.offset((j + gap) as isize);
                    if !((*a).key < (*b).key) {
                        break;
                    }
                    core::ptr::swap(a, b);
                    j -= gap;
                }
                i += 1;
            }
            gap /= 2;
        }
    }
    /// 0x50f380
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_float_key_less(a: *const SortEntry, b: *const SortEntry) -> bool {
        seen(F_FLOAT_KEY_LESS);
        (*a).key < (*b).key
    }

    /// 0x50f3a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_matrix43_compose(oa: *const Mat, pa: *const V3, ob: *mut Mat, pb: *mut V3) {
        count(F_MATRIX43_COMPOSE);
        let b = *ob;
        let m = *oa;
        *ob = mat_mul(&m, &b);
        let m = *oa;
        *pb = unrotate(*pb, &m);
        *pb = add(*pb, *pa);
    }

    /// 0x50f400. +0x0c and the tint are left alone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_light_desc_reset(d: *mut LightDesc) {
        count(F_LIGHT_DESC_RESET);
        (*d).unk04 = -1;
        (*d).unk00 = 0;
        (*d).unk08 = 0xff;
        (*d).appearance = null_mut();
        (*d).f14 = -1.0;
        (*d).model_prefix = core::ptr::null();
    }

    // ---- unnamed_clip_0x5590b0.cpp ----

    #[inline(always)]
    unsafe fn clip_alloc() -> *mut Vertex {
        let i = gr_clip_num_temp_verts;
        gr_clip_num_temp_verts = i + 1;
        let v = (addr_of_mut!(gr_clip_temp_verts) as *mut Vertex).offset(i as isize);
        (*v).flags = 4;
        v
    }
    /// 0x559330. No bound check against the 64 vertices, as the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_clip_alloc_temp_vertex() -> *mut Vertex {
        seen(F_CLIP_ALLOC);
        clip_alloc()
    }

    /// The crossing of an edge with a view plane (gr_clip_edge and gr_poly_clip_edge): t and the new position.
    #[inline(always)]
    unsafe fn edge_crossing(plane: i32, on: V3, off: V3) -> (f32, V3) {
        if plane & FAR != 0 {
            let d = off.z - on.z;
            let t = if d == 0.0 { 1.0 } else { ((w(gr_far_clip_z) - w(on.z)) / w(d)) as f32 };
            return (t, v3(lerp(on.x, off.x, t), lerp(on.y, off.y, t), gr_far_clip_z));
        }
        let (mut a, mut b) = if plane & (LEFT | RIGHT) != 0 { (on.x, off.x) } else { (on.y, off.y) };
        let negate = plane & (LEFT | BOTTOM) != 0;
        if negate {
            a = -a;
            b = -b;
        }
        let k = w(a) - w(on.z);
        let t = (k / (k - w(b) + w(off.z))) as f32;
        let x = lerp(on.x, off.x, t);
        let y = lerp(on.y, off.y, t);
        let z = if plane & (BOTTOM | TOP) != 0 { y } else { x };
        (t, v3(x, y, if negate { -z } else { z }))
    }

    unsafe fn clip_edge(plane: i32, on: *const Vertex, off: *const Vertex) -> *mut Vertex {
        let tmp = clip_alloc();
        let (t, p) = edge_crossing(plane, (*on).p, (*off).p);
        (*tmp).p = p;
        let f = (*on).has & (*off).has;
        (*tmp).has = f;
        if f & 1 != 0 {
            (*tmp).u = lerp((*on).u, (*off).u, t);
            (*tmp).v = lerp((*on).v, (*off).v, t);
        }
        if f & 2 != 0 {
            (*tmp).u2 = lerp((*on).u2, (*off).u2, t);
            (*tmp).v2 = lerp((*on).v2, (*off).v2, t);
        }
        let (c, d) = ((*on).rgba, (*off).rgba);
        if f & 4 != 0 {
            (*tmp).rgba[0] = lerp8(c[0], d[0], t);
            (*tmp).rgba[1] = lerp8(c[1], d[1], t);
            (*tmp).rgba[2] = lerp8(c[2], d[2], t);
        }
        if f & 8 != 0 {
            (*tmp).rgba[3] = if d[3] == 0 && plane & FAR != 0 { 0 } else { lerp8(c[3], d[3], t) };
        }
        code_vertex(tmp);
        tmp
    }
    /// 0x5590e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_clip_edge(plane: i32, on: *mut Vertex, off: *mut Vertex) -> *mut Vertex {
        seen(F_CLIP_EDGE);
        clip_edge(plane, on, off)
    }

    /// 0x559350
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_clip_line(p0: *mut *mut Vertex, p1: *mut *mut Vertex, mut codes: u8) {
        count(F_CLIP_LINE);
        let mut bit = 1;
        while bit < 0x20 {
            if bit & codes as i32 != 0 {
                if (**p0).codes as i32 & bit != 0 {
                    core::ptr::swap(p0, p1);
                }
                let t = clip_edge(bit, *p0, *p1);
                *p1 = t;
                codes = (**p0).codes | (*t).codes;
            }
            bit <<= 1;
        }
    }

    /// One clipping pass over a list of vertex pointers (gr_clip_plane and gr_poly_clip_plane; `code` reads a vertex's
    /// codes, `edge` makes a crossing). The first two entries are repeated at the end of src.
    #[inline(always)]
    unsafe fn clip_pass<T>(
        plane: i32,
        src: *mut *mut T,
        dst: *mut *mut T,
        n: i32,
        codes: *mut u8,
        code: impl Fn(*mut T) -> u8,
        edge: impl Fn(i32, *mut T, *mut T) -> *mut T,
    ) -> i32 {
        *src.offset(n as isize) = *src;
        *src.offset(n as isize + 1) = *src.add(1);
        let (mut or, mut and) = (0u8, 0xffu8);
        let mut out = dst;
        let mut i = 1;
        while i <= n {
            let cur = *src.offset(i as isize);
            let c = code(cur);
            if c as i32 & plane != 0 {
                for side in [-1isize, 1] {
                    let other = *src.offset(i as isize + side);
                    if code(other) as i32 & plane == 0 {
                        let t = edge(plane, other, cur);
                        *out = t;
                        or |= code(t);
                        and &= code(t);
                        out = out.add(1);
                    }
                }
            } else {
                *out = cur;
                out = out.add(1);
                or |= c;
                and &= c;
            }
            i += 1;
        }
        *codes = or;
        *codes.add(1) = and;
        out.offset_from(dst) as i32
    }

    unsafe fn clip_plane(plane: i32, src: *mut *mut Vertex, dst: *mut *mut Vertex, nv: i32, codes: *mut u8) -> i32 {
        seen(F_CLIP_PLANE);
        seen(F_CLIP_EDGE);
        seen(F_CLIP_ALLOC);
        clip_pass(plane, src, dst, nv, codes, |v| (*v).codes, |p, a, b| clip_edge(p, a, b))
    }
    /// 0x5593a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_clip_plane(
        plane: i32,
        src: *mut *mut Vertex,
        dst: *mut *mut Vertex,
        nv: *mut i32,
        codes: *mut u8,
    ) -> i32 {
        clip_plane(plane, src, dst, *nv, codes)
    }

    /// 0x559490
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_clip_polygon(
        mut src: *mut *mut Vertex,
        mut tmp: *mut *mut Vertex,
        nv: *mut i32,
        codes: *mut u8,
    ) -> *mut *mut Vertex {
        seen(F_CLIP_POLYGON);
        let mut bit = 1;
        while bit < 0x20 {
            if *codes as i32 & bit != 0 {
                *nv = clip_plane(bit, src, tmp, *nv, codes);
                if *codes.add(1) != 0 {
                    return tmp;
                }
                core::mem::swap(&mut src, &mut tmp);
            }
            bit <<= 1;
        }
        src
    }

    /// 0x5595e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_bbox_from_points(min: *mut V3, max: *mut V3, a: *const V3, b: *const V3) {
        count(F_BBOX_FROM_POINTS);
        macro_rules! axis {
            ($c:ident) => {
                if (*a).$c < (*b).$c {
                    (*min).$c = (*a).$c;
                    (*max).$c = (*b).$c;
                } else {
                    (*min).$c = (*b).$c;
                    (*max).$c = (*a).$c;
                }
            };
        }
        axis!(x);
        axis!(y);
        axis!(z);
    }
    /// 0x559810
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_bbox_expand_by_vector(min: *mut V3, max: *mut V3, v: *const V3) {
        count(F_BBOX_EXPAND);
        macro_rules! axis {
            ($c:ident) => {
                if (*v).$c < 0.0 {
                    (*min).$c += (*v).$c;
                } else {
                    (*max).$c += (*v).$c;
                }
            };
        }
        axis!(x);
        axis!(y);
        axis!(z);
    }
    /// 0x559960. An index outside 0..7 writes nothing.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_bbox_get_corner(out: *mut V3, corner: i32, min: *const V3, max: *const V3) {
        seen(F_BBOX_GET_CORNER);
        if let Some(p) = box_corner(corner, *min, *max) {
            *out = p;
        }
    }
    /// 0x559a80
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_bbox_corner_indices(n: *const V3, near: *mut i32, far: *mut i32) {
        count(F_BBOX_CORNER_INDICES);
        let (a, b) = corner_indices(*n);
        *far = b;
        *near = a;
    }

    // ---- unnamed_poly_clip_0x5519c0.cpp ----

    /// 0x551e00
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_plane_classify_point(pl: *const Plane, p: *const V3, offset: f32) -> i32 {
        seen(F_PLANE_CLASSIFY);
        classify(&*pl, *p, offset)
    }

    unsafe fn clip_to_plane(n: i32, src: *const V3, out: *mut V3, pl: *const Plane) -> i32 {
        let pl = *pl;
        let mut next = 1;
        let mut made = 0;
        let mut i = 0;
        while i < n {
            let inside = classify(&pl, *src.offset(i as isize), 0.0) != 1;
            let next_inside = classify(&pl, *src.offset(next as isize), 0.0) != 1;
            if inside {
                *out.offset(made as isize) = *src.offset(i as isize);
                made += 1;
            }
            if inside != next_inside {
                let a = *src.offset(i as isize);
                let b = *src.offset(next as isize);
                let d0 = -dot(a, pl.n);
                let d1 = -dot(b, pl.n);
                let t = ((w(pl.d) - w(d0)) / (w(d1) - w(d0))) as f32;
                *out.offset(made as isize) = add(a, scale(sub(b, a), t));
                made += 1;
            }
            i += 1;
            next += 1;
            if next == n {
                next = 0;
            }
        }
        made
    }
    /// 0x551ca0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_polygon_clip_to_plane(n: i32, src: *const V3, out: *mut V3, pl: *const Plane) -> i32 {
        seen(F_PLANE_CLASSIFY);
        count(F_POLYGON_CLIP_TO_PLANE);
        clip_to_plane(n, src, out, pl)
    }

    /// 0x551e90. The scratch polygon has 32 entries in the C++; 64 here, so that a polygon that grows past 32 (which
    /// would overwrite the C++'s stack) stays in bounds.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_polygon_clip_to_planes(
        mut n: i32,
        p: *const V3,
        out: *mut V3,
        planes: *const Plane,
        num_planes: i32,
    ) -> i32 {
        count(F_POLYGON_CLIP_TO_PLANES);
        seen(F_PLANE_CLASSIFY);
        seen(F_POLYGON_CLIP_TO_PLANE);
        if n >= 32 {
            return 0;
        }
        let mut tmp = MaybeUninit::<[V3; 64]>::uninit();
        let mut i = 0;
        while i < n {
            *out.offset(i as isize) = *p.offset(i as isize);
            i += 1;
        }
        let mut src = out;
        let mut dst = tmp.as_mut_ptr() as *mut V3;
        i = 0;
        while i < num_planes {
            n = clip_to_plane(n, src, dst, planes.offset(i as isize));
            if n < 3 {
                return 0;
            }
            core::mem::swap(&mut src, &mut dst);
            i += 1;
        }
        if src != out {
            i = 0;
            while i < n {
                *out.offset(i as isize) = *src.offset(i as isize);
                i += 1;
            }
        }
        n
    }

    /// 0x551f90
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_polygon_touches_planes(
        n: i32,
        pts: *const V3,
        planes: *const Plane,
        num_planes: i32,
        offset: f32,
    ) -> i32 {
        seen(F_POLYGON_TOUCHES_PLANES);
        seen(F_PLANE_CLASSIFY);
        let mut p = 0;
        while p < num_planes {
            let pl = *planes.offset(p as isize);
            let mut i = 0;
            while i < n {
                if classify(&pl, *pts.offset(i as isize), offset) == 2 {
                    break;
                }
                i += 1;
            }
            if i == n {
                break;
            }
            p += 1;
        }
        (p >= num_planes) as i32
    }

    // ---- unnamed_poly_split_0x55f110.cpp (a bitmap larger than the back end's limit, 2048) ----

    unsafe fn list_append(head: *mut *mut SplitRec, e: *mut SplitRec) {
        let h = *head;
        if h.is_null() {
            (*e).next = e;
            (*e).prev = e;
            *head = e;
        } else {
            (*e).prev = (*h).prev;
            (*e).next = h;
            (*(*h).prev).next = e;
            (*h).prev = e;
        }
    }
    unsafe fn list_remove(head: *mut *mut SplitRec, e: *mut SplitRec) {
        if *head == e {
            if (*e).next == e {
                (*e).next = null_mut();
                (*e).prev = null_mut();
                *head = null_mut();
                return;
            }
            *head = (*e).next;
        }
        (*(*e).prev).next = (*e).next;
        (*(*e).next).prev = (*e).prev;
        (*e).next = null_mut();
        (*e).prev = null_mut();
    }
    #[inline(always)]
    unsafe fn vert(p: *const SplitRec, i: i32) -> *mut Multi {
        *(addr_of!((*p).verts) as *const *mut Multi).offset(i as isize)
    }
    #[inline(always)]
    unsafe fn pass_of(m: *mut Multi, pass: i32) -> *mut PassVertex {
        (addr_of_mut!((*m).pass) as *mut PassVertex).offset(pass as isize)
    }
    #[inline(always)]
    unsafe fn coord(m: *mut Multi, pass: i32, axis: i32) -> f32 {
        let p = pass_of(m, pass);
        if axis == 0 {
            (*p).u
        } else {
            (*p).v
        }
    }

    unsafe fn split_draw(nv: i32, verts: *mut *mut Multi, npasses: i32, passes: *mut Pass) {
        count(F_SPLIT_DRAW);
        let free = addr_of_mut!(gr_poly_split_free_list);
        let active = addr_of_mut!(gr_poly_split_active_list);
        let pool = addr_of_mut!(gr_poly_split_pool) as *mut SplitRec;
        let mut head: *mut SplitRec = null_mut();
        for i in 0..64 {
            list_append(&mut head, pool.add(i));
        }
        *free = head;
        let mut p = head;
        list_remove(free, p);
        *active = null_mut();
        list_append(active, p);
        (*p).nv = nv;
        let dst = addr_of_mut!((*p).verts) as *mut *mut Multi;
        let mut i = 0;
        while i < nv {
            *dst.offset(i as isize) = *verts.offset(i as isize);
            i += 1;
        }
        i = 0;
        while i < npasses {
            if (*passes.offset(i as isize)).sectioned == 0 {
                i += 1;
                continue;
            }
            let (mut bw, mut bh) = (0i32, 0i32);
            gr3d_cb_bm_get_dimensions((*passes.offset(i as isize)).bitmap, &mut bw, &mut bh);
            for axis in 0..2 {
                let step = (256.0f64 / (if axis == 0 { bw } else { bh }) as f64) as f32;
                if !(step < 1.0) {
                    continue;
                }
                let c = coord(*verts, i, axis);
                let (mut lo, mut hi) = (c, c);
                let mut j = 1;
                while j < nv {
                    let c = coord(*verts.offset(j as isize), i, axis);
                    lo = fmin(lo, c);
                    hi = fmax(hi, c);
                    j += 1;
                }
                let first = ceil_i32(w(lo) / w(step));
                let last = floor_i32(w(hi) / w(step));
                let mut k = first;
                while k <= last {
                    let line = (k as f64 * w(step)) as f32;
                    p = *active;
                    while !p.is_null() {
                        // The free list never runs empty here (an odd count, two taken at a time), so `a` is not null.
                        let a = *free;
                        let b = if (*a).next != a { (*a).next } else { null_mut() };
                        if b.is_null() {
                            return;
                        }
                        if split_at_line(p, a, b, npasses, passes, i, axis, line) {
                            list_remove(free, a);
                            list_remove(free, b);
                            (*a).next = (*p).next;
                            (*a).prev = p;
                            (*(*p).next).prev = a;
                            (*p).next = a;
                            (*b).next = a;
                            (*b).prev = p;
                            (*(*p).next).prev = b;
                            (*p).next = b;
                            list_remove(active, p);
                            p = a;
                        } else {
                            p = (*p).next;
                            if p == *active {
                                break;
                            }
                        }
                    }
                    if k == i32::MAX {
                        break;
                    }
                    k += 1;
                }
            }
            i += 1;
        }
        p = *active;
        while !p.is_null() {
            gr3d_cb_tmapper_multipass((*p).nv, addr_of_mut!((*p).verts) as *mut *mut Multi, npasses, passes);
            p = (*p).next;
            if p == *active {
                break;
            }
        }
    }
    /// 0x55f110. Draws.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_split_sections_draw(nv: i32, verts: *mut *mut Multi, npasses: i32, passes: *mut Pass) {
        split_draw(nv, verts, npasses, passes);
    }

    unsafe fn split_at_line(
        p: *mut SplitRec,
        a: *mut SplitRec,
        b: *mut SplitRec,
        npasses: i32,
        passes: *mut Pass,
        pass: i32,
        axis: i32,
        line: f32,
    ) -> bool {
        count(F_SPLIT_AT_LINE);
        let nv = (*p).nv;
        let (mut e1a, mut e1b, mut e2a, mut e2b, mut crossings) = (0, 0, 0, 0, 0);
        let mut j = 0;
        while j < nv {
            let k = (j + 1) % nv;
            if strictly_between(coord(vert(p, j), pass, axis), coord(vert(p, k), pass, axis), line) {
                if crossings == 0 {
                    e1a = j;
                    e1b = k;
                } else if crossings == 1 {
                    e2a = j;
                    e2b = k;
                }
                crossings += 1;
            }
            j += 1;
        }
        if crossings == 0 {
            return false;
        }
        if crossings < 2 {
            let mut best = -1;
            let mut bestd = f32::MAX;
            j = 0;
            while j < nv {
                let d = crate::glue::fabsf(coord(vert(p, j), pass, axis) - line);
                if d < bestd {
                    bestd = d;
                    best = j;
                }
                j += 1;
            }
            e2a = best;
            e2b = (best + 1) % nv;
            if e2a == e1a || e2a == e1b || e2b == e1a || e2b == e1b {
                return false;
            }
        }
        let cut = |x: i32, y: i32| -> f32 {
            let (c0, c1) = (coord(vert(p, x), pass, axis), coord(vert(p, y), pass, axis));
            ((w(line) - w(c0)) / (w(c1) - w(c0))) as f32
        };
        let t1 = cut(e1a, e1b);
        let t2 = cut(e2a, e2b);
        let n1 = split_edge_vertex(vert(p, e1a), vert(p, e1b), t1, npasses, passes);
        let n2 = split_edge_vertex(vert(p, e2a), vert(p, e2b), t2, npasses, passes);
        for n in [n1, n2] {
            let q = pass_of(n, pass);
            if axis == 0 {
                (*q).u = line;
            } else {
                (*q).v = line;
            }
        }
        // Each half: from one cut's end round to the other cut, closed by the two new vertices.
        for (out, from, to, x, y) in [(a, e1b, e2b, n2, n1), (b, e2b, e1b, n1, n2)] {
            let v = addr_of_mut!((*out).verts) as *mut *mut Multi;
            let mut n = 0isize;
            j = 0;
            while j < nv {
                let k = (from + j) % nv;
                if k == to {
                    break;
                }
                *v.offset(n) = vert(p, k);
                n += 1;
                j += 1;
            }
            *v.offset(n) = x;
            *v.offset(n + 1) = y;
            (*out).nv = n as i32 + 2;
        }
        true
    }
    /// 0x55f580
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_split_at_tex_line(
        p: *mut SplitRec,
        a: *mut SplitRec,
        b: *mut SplitRec,
        npasses: i32,
        passes: *mut Pass,
        pass: i32,
        axis: i32,
        line: f32,
    ) -> bool {
        split_at_line(p, a, b, npasses, passes, pass, axis, line)
    }

    #[inline(always)]
    unsafe fn strictly_between(a: f32, b: f32, x: f32) -> bool {
        seen(F_STRICTLY_BETWEEN);
        x > fmin(a, b) && x < fmax(a, b)
    }
    /// 0x55f8b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_float_strictly_between(a: f32, b: f32, x: f32) -> bool {
        strictly_between(a, b, x)
    }

    unsafe fn split_edge_vertex(a: *mut Multi, b: *mut Multi, t: f32, npasses: i32, passes: *mut Pass) -> *mut Multi {
        count(F_SPLIT_EDGE_VERTEX);
        let n = poly_alloc();
        let nv = (*n).v;
        let (pa, pb) = ((*(*a).v).p, (*(*b).v).p);
        (*nv).p = add(scale(sub(pb, pa), t), pa);
        (*nv).codes = 0;
        (*nv).flags = 0;
        project_vertex(nv);
        let mut i = 0;
        while i < npasses {
            let (x, y) = (*pass_of(a, i), *pass_of(b, i));
            pass_lerp(&*passes.offset(i as isize), &x, &y, pass_of(n, i), t, false);
            i += 1;
        }
        n
    }
    /// The values a pass takes per vertex, t of the way from x to y (gr_poly_clip_edge, gr_poly_split_edge_vertex).
    #[inline(always)]
    unsafe fn pass_lerp(ps: &Pass, x: &PassVertex, y: &PassVertex, o: *mut PassVertex, t: f32, far: bool) {
        if ps.enabled != 0 {
            (*o).u = lerp(x.u, y.u, t);
            (*o).v = lerp(x.v, y.v, t);
        }
        if ps.vertex_color != 0 {
            (*o).rgba[0] = lerp8(x.rgba[0], y.rgba[0], t);
            (*o).rgba[1] = lerp8(x.rgba[1], y.rgba[1], t);
            (*o).rgba[2] = lerp8(x.rgba[2], y.rgba[2], t);
        }
        if ps.vertex_alpha != 0 {
            (*o).rgba[3] = if far && y.rgba[3] == 0 { 0 } else { lerp8(x.rgba[3], y.rgba[3], t) };
        }
    }
    /// 0x55f900
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_split_edge_vertex(
        a: *mut Multi,
        b: *mut Multi,
        t: f32,
        npasses: i32,
        passes: *mut Pass,
    ) -> *mut Multi {
        split_edge_vertex(a, b, t, npasses, passes)
    }

    // ---- unnamed_gr_poly_0x5450c0.cpp ----

    unsafe fn poly_reset_clip_verts() {
        count(F_POLY_RESET_CLIP_VERTS);
        gr_poly_clip_vertex_count = 0;
        let recs = addr_of_mut!(gr_poly_clip_records) as *mut Multi;
        let ptrs = addr_of_mut!(gr_poly_clip_vertex_ptrs) as *mut *mut Multi;
        let verts = addr_of_mut!(gr_poly_clip_vertices) as *mut Vertex;
        for i in 0..64 {
            *ptrs.add(i) = recs.add(i);
            (*recs.add(i)).v = verts.add(i);
        }
    }
    /// 0x545120
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_reset_clip_verts() {
        poly_reset_clip_verts();
    }
    /// gr_poly_alloc_clip_vertex (a header inline, 0x546130): no bound check.
    #[inline(always)]
    unsafe fn poly_alloc() -> *mut Multi {
        let i = gr_poly_clip_vertex_count;
        gr_poly_clip_vertex_count = i + 1;
        let r = *(addr_of!(gr_poly_clip_vertex_ptrs) as *const *mut Multi).offset(i as isize);
        (*(*r).v).flags = 0;
        r
    }

    // The command buffer.
    #[inline(always)]
    unsafe fn skip(n: i32) {
        gr_poly_buffer_ptr = gr_poly_buffer_ptr.offset(n as isize);
    }
    #[inline(always)]
    unsafe fn put<T>(v: T) {
        let p = gr_poly_buffer_ptr as *mut T;
        p.write_unaligned(v);
        gr_poly_buffer_ptr = p.add(1) as *mut u8;
    }
    #[inline(always)]
    unsafe fn get<T: Copy>() -> T {
        let p = gr_poly_buffer_ptr as *const T;
        gr_poly_buffer_ptr = p.add(1) as *mut u8;
        p.read_unaligned()
    }
    /// 0x545260
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_skip(n: i32) {
        seen(F_BUF_SKIP);
        skip(n);
    }
    /// 0x545280
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_put_byte(b: u8) {
        seen(F_BUF_PUT_BYTE);
        put(b);
    }
    /// 0x5452a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_put_float(f: f32) {
        seen(F_BUF_PUT_FLOAT);
        put(f);
    }
    /// 0x545310
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_put_vector(v: *const V3) {
        seen(F_BUF_PUT_VECTOR);
        put(*v);
    }
    /// 0x545550
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_put_int(i: i32) {
        seen(F_BUF_PUT_INT);
        put(i);
    }
    /// 0x545570
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_put_data(src: *const u8, n: i32) {
        seen(F_BUF_PUT_DATA);
        core::ptr::copy(src, gr_poly_buffer_ptr, n as usize);
        skip(n);
    }
    /// 0x546070
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_get_byte() -> u8 {
        seen(F_BUF_GET_BYTE);
        get()
    }
    /// 0x546080
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_get_float() -> f32 {
        seen(F_BUF_GET_FLOAT);
        get()
    }
    /// 0x546090
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_get_int() -> i32 {
        seen(F_BUF_GET_INT);
        get()
    }
    /// 0x5460b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_get_vector(out: *mut V3) {
        seen(F_BUF_GET_VECTOR);
        *out = get();
    }
    /// 0x5460e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_get_data(dst: *mut u8, n: i32) {
        seen(F_BUF_GET_DATA);
        core::ptr::copy(gr_poly_buffer_ptr, dst, n as usize);
        skip(n);
    }

    #[inline(always)]
    unsafe fn reset_cursors() {
        let v = addr_of_mut!(gr_poly_vertices) as *mut Multi;
        gr_poly_uv_cursor = v;
        gr_poly_rgb_cursor = v;
        gr_poly_alpha_cursor = v;
    }
    #[inline(always)]
    unsafe fn begin_direct(a2: i32, fixed_depth: bool, depth: f32) {
        gr_poly_in_progress = 1;
        gr_poly_num_vertices = 0;
        gr_poly_num_textures = 0;
        gr_poly_arg2 = a2;
        reset_cursors();
        gr_poly_multitexture = 0;
        gr_poly_fixed_depth = fixed_depth as u8;
        gr_poly_depth = depth;
    }
    /// 0x545150. Flushes (draws) when the buffer is full.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_begin(buffered: bool, z: f32, a2: i32, fixed_depth: bool, depth: f32) {
        seen(F_POLY_BEGIN);
        if !buffered {
            begin_direct(a2, fixed_depth, depth);
            return;
        }
        seen(F_BUF_PUT_BYTE);
        seen(F_BUF_PUT_FLOAT);
        seen(F_BUF_SKIP);
        if gr_poly_buffer_ptr >= gr_poly_buffer_limit || gr_poly_buffer_count >= 0x3ff {
            gr_poly_buffer_first_overflow = 0;
            flush();
        }
        gr_poly_active = 1;
        *(addr_of_mut!(gr_poly_buffer_polys) as *mut *mut u8).offset(gr_poly_buffer_count as isize) = gr_poly_buffer_ptr;
        gr_poly_buffer_count += 1;
        put(if fixed_depth { 2u8 } else { 1 });
        put(a2 as u8);
        skip(2);
        put(z);
        if fixed_depth {
            put(depth);
        }
    }

    #[inline(always)]
    unsafe fn vertex(v: *mut Vertex) {
        if gr_poly_active != 0 {
            seen(F_BUF_PUT_VECTOR);
            put(3u8);
            put((*v).codes);
            skip(2);
            put((*v).p);
            return;
        }
        let i = gr_poly_num_vertices;
        gr_poly_num_vertices = i + 1;
        (*(addr_of_mut!(gr_poly_vertices) as *mut Multi).offset(i as isize)).v = v;
    }
    /// 0x5452c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_vertex(v: *mut Vertex) {
        seen(F_POLY_VERTEX);
        vertex(v);
    }

    unsafe fn set_texture(mode: u32, bm: i32, mut r: u8, mut g: u8, mut b: u8, a: u8, stage: i32) {
        if gr_screen.tint_enabled != 0 {
            let sum = (r as i32 + g as i32 + b as i32) as f32;
            r = tint(gr_screen.tint_r, sum);
            g = tint(gr_screen.tint_g, sum);
            b = tint(gr_screen.tint_b, sum);
        }
        if gr_poly_active != 0 {
            seen(F_BUF_PUT_DATA);
            seen(F_BUF_PUT_INT);
            put(4u8);
            put(stage as u8);
            skip(2);
            put(mode);
            put(bm);
            put([r, g, b, a]);
            return;
        }
        gr_poly_cur_texture_index = gr_poly_num_textures;
        let t = (addr_of_mut!(gr_poly_texture_slots) as *mut Pass).offset(gr_poly_num_textures as isize);
        gr_poly_num_textures += 1;
        gr_poly_cur_texture = t;
        (*t).mode = mode;
        (*t).bitmap = bm;
        (*t).sectioned = 0;
        if bm > -1 {
            let (mut bw, mut bh) = (0i32, 0i32);
            gr3d_cb_bm_get_dimensions(bm, &mut bw, &mut bh);
            if bw > gr_screen.max_bitmap_w || bh > gr_screen.max_bitmap_h {
                gr_poly_multitexture = 1;
                (*t).sectioned = 1;
            }
        }
        (*t).enabled = 0;
        (*t).vertex_color = 0;
        (*t).vertex_alpha = 0;
        (*t).stage = stage as u8;
        (*t).r = r;
        (*t).g = g;
        (*t).b = b;
        (*t).a = a;
        reset_cursors();
    }
    /// 0x545340
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_set_texture(mode: u32, bm: i32, r: u8, g: u8, b: u8, a: u8, stage: i32) {
        seen(F_POLY_SET_TEXTURE);
        set_texture(mode, bm, r, g, b, a, stage);
    }

    #[inline(always)]
    unsafe fn cur_pass(m: *mut Multi) -> *mut PassVertex {
        pass_of(m, gr_poly_cur_texture_index)
    }
    #[inline(always)]
    unsafe fn uv(u: f32, v: f32) {
        if gr_poly_active != 0 {
            put(5u8);
            skip(3);
            put(u);
            put(v);
            return;
        }
        (*gr_poly_cur_texture).enabled = 1;
        let c = gr_poly_uv_cursor;
        let p = cur_pass(c);
        (*p).u = u;
        (*p).v = v;
        gr_poly_uv_cursor = c.add(1);
    }
    /// 0x5455a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_uv(u: f32, v: f32) {
        seen(F_POLY_UV);
        uv(u, v);
    }

    /// The original's slip kept (D5012): with the tint on, red takes the green tint's result and green stays
    /// untinted.
    #[inline(always)]
    unsafe fn rgb(mut r: u8, g: u8, mut b: u8) {
        if gr_screen.tint_enabled != 0 {
            let sum = (r as i32 + g as i32 + b as i32) as f32;
            r = tint(gr_screen.tint_g, sum);
            b = tint(gr_screen.tint_b, sum);
        }
        if gr_poly_active != 0 {
            put([6u8, r, g, b]);
            return;
        }
        (*gr_poly_cur_texture).vertex_color = 1;
        let c = gr_poly_rgb_cursor;
        let p = cur_pass(c);
        (*p).rgba[0] = r;
        (*p).rgba[1] = g;
        (*p).rgba[2] = b;
        gr_poly_rgb_cursor = c.add(1);
    }
    /// 0x545610
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_rgb(r: u8, g: u8, b: u8) {
        seen(F_POLY_RGB);
        rgb(r, g, b);
    }

    #[inline(always)]
    unsafe fn alpha(a: u8) {
        if gr_poly_active != 0 {
            put(7u8);
            put(a);
            skip(2);
            return;
        }
        (*gr_poly_cur_texture).vertex_alpha = 1;
        let c = gr_poly_alpha_cursor;
        (*cur_pass(c)).rgba[3] = a;
        gr_poly_alpha_cursor = c.add(1);
    }
    /// 0x545760
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_alpha(a: u8) {
        seen(F_POLY_ALPHA);
        alpha(a);
    }

    /// The two lists have 32 entries in the C++; 80 here (32 vertices, one more a plane, the two repeated ones), so
    /// that no polygon the vertex array holds can leave them.
    const LIST: usize = 80;

    unsafe fn end() -> bool {
        if gr_poly_active != 0 {
            put(8u8);
            skip(3);
            gr_poly_active = 0;
            return true;
        }
        let mut list = MaybeUninit::<[*mut Multi; LIST]>::uninit();
        let mut tmp = MaybeUninit::<[*mut Multi; LIST]>::uninit();
        let l = list.as_mut_ptr() as *mut *mut Multi;
        let n = gr_poly_num_vertices;
        gr_poly_in_progress = 0;
        let verts = addr_of_mut!(gr_poly_vertices) as *mut Multi;
        let mut codes = [0u8, 0xff];
        let mut i = 0;
        while i < n {
            let m = verts.offset(i as isize);
            *l.offset(i as isize) = m;
            codes[0] |= (*(*m).v).codes;
            codes[1] &= (*(*m).v).codes;
            i += 1;
        }
        if codes[1] != 0 {
            return false;
        }
        clip_and_draw(codes.as_mut_ptr(), l, tmp.as_mut_ptr() as *mut *mut Multi)
    }
    /// 0x5457b0. Draws.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_end() -> bool {
        seen(F_POLY_END);
        end()
    }

    unsafe fn clip_and_draw(codes: *mut u8, list: *mut *mut Multi, tmp: *mut *mut Multi) -> bool {
        seen(F_POLY_CLIP_AND_DRAW);
        if gr_poly_num_textures == 0 {
            return false;
        }
        let mut l = list;
        let mut nv = gr_poly_num_vertices;
        if *codes != 0 {
            l = poly_clip_planes(l, tmp, &mut nv, codes);
            if nv == 0 || *codes.add(1) != 0 {
                gr_poly_clip_vertex_count = 0;
                return true;
            }
        }
        let fixed = gr_poly_fixed_depth != 0 && gr_poly_multitexture == 0;
        let mut i = 0;
        while i < nv {
            let v = (**l.offset(i as isize)).v;
            if (*v).flags & 1 == 0 {
                project_vertex(v);
            }
            if (*v).flags & 2 != 0 {
                gr_poly_clip_vertex_count = 0;
                return true;
            }
            if fixed {
                (*v).p.z = gr_poly_depth;
                (*v).sw = 1.0 / gr_poly_depth;
            }
            i += 1;
        }
        let slots = addr_of_mut!(gr_poly_texture_slots) as *mut Pass;
        if gr_poly_multitexture != 0 {
            split_draw(nv, l, gr_poly_num_textures, slots);
            poly_reset_clip_verts();
        } else {
            gr3d_cb_tmapper_multipass(nv, l, gr_poly_num_textures, slots);
        }
        gr_poly_clip_vertex_count = 0;
        true
    }
    /// 0x545870. Draws.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_clip_and_draw(codes: *mut u8, list: *mut *mut Multi, tmp: *mut *mut Multi) -> bool {
        clip_and_draw(codes, list, tmp)
    }

    /// As gr_clip_polygon, up to plane bit 0x20 (the behind plane included).
    unsafe fn poly_clip_planes(
        mut src: *mut *mut Multi,
        mut tmp: *mut *mut Multi,
        nv: *mut i32,
        codes: *mut u8,
    ) -> *mut *mut Multi {
        seen(F_POLY_CLIP_PLANES);
        let mut bit = 1;
        while bit <= 0x20 {
            if *codes as i32 & bit != 0 {
                *nv = poly_clip_plane(bit, src, tmp, *nv, codes);
                if *codes.add(1) != 0 {
                    return tmp;
                }
                core::mem::swap(&mut src, &mut tmp);
            }
            bit <<= 1;
        }
        src
    }
    /// 0x545970
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_clip_planes(
        src: *mut *mut Multi,
        tmp: *mut *mut Multi,
        nv: *mut i32,
        codes: *mut u8,
    ) -> *mut *mut Multi {
        poly_clip_planes(src, tmp, nv, codes)
    }

    unsafe fn poly_clip_plane(plane: i32, src: *mut *mut Multi, dst: *mut *mut Multi, nv: i32, codes: *mut u8) -> i32 {
        seen(F_POLY_CLIP_PLANE);
        seen(F_POLY_CLIP_EDGE);
        clip_pass(plane, src, dst, nv, codes, |m| (*(*m).v).codes, |p, a, b| poly_clip_edge(p, a, b))
    }
    /// 0x5459d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_clip_plane(
        plane: i32,
        src: *mut *mut Multi,
        dst: *mut *mut Multi,
        nv: *mut i32,
        codes: *mut u8,
    ) -> i32 {
        poly_clip_plane(plane, src, dst, *nv, codes)
    }

    unsafe fn poly_clip_edge(plane: i32, on: *mut Multi, off: *mut Multi) -> *mut Multi {
        let tmp = poly_alloc();
        let tv = (*tmp).v;
        let (t, p) = edge_crossing(plane, (*(*on).v).p, (*(*off).v).p);
        (*tv).p = p;
        code_vertex(tv);
        let slots = addr_of!(gr_poly_texture_slots) as *const Pass;
        let mut i = 0;
        while i < gr_poly_num_textures {
            let (x, y) = (*pass_of(on, i), *pass_of(off, i));
            pass_lerp(&*slots.offset(i as isize), &x, &y, pass_of(tmp, i), t, plane & FAR != 0);
            i += 1;
        }
        tmp
    }
    /// 0x545ac0
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_poly_clip_edge(plane: i32, on: *mut Multi, off: *mut Multi) -> *mut Multi {
        seen(F_POLY_CLIP_EDGE);
        poly_clip_edge(plane, on, off)
    }

    /// The recorded polygons, sorted far to near and replayed with the tint off (the colours were tinted when
    /// recorded).
    unsafe fn flush() {
        #[inline(always)]
        unsafe fn depth_of(p: *mut u8) -> f32 {
            (p.add(4) as *const f32).read_unaligned()
        }
        count(F_BUF_FLUSH);
        let base = addr_of_mut!(gr_poly_buffer) as *mut u8;
        if gr_poly_buffer_ptr == base {
            return;
        }
        seen(F_BUF_GET_BYTE);
        seen(F_BUF_GET_FLOAT);
        seen(F_BUF_GET_INT);
        seen(F_BUF_GET_VECTOR);
        seen(F_BUF_GET_DATA);
        let saved_tint = gr_screen.tint_enabled;
        gr_screen.tint_enabled = 0;
        let polys = addr_of_mut!(gr_poly_buffer_polys) as *mut *mut u8;
        let total = gr_poly_buffer_count;
        let mut gap = total / 2;
        while gap > 0 {
            let mut i = gap;
            while i < total {
                let mut j = i - gap;
                while j >= 0 {
                    let (a, b) = (polys.offset(j as isize), polys.offset((j + gap) as isize));
                    if !(depth_of(*a) < depth_of(*b)) {
                        break;
                    }
                    core::ptr::swap(a, b);
                    j -= gap;
                }
                i += 1;
            }
            gap /= 2;
        }
        // 25 in the C++ (no bound check there either); 40 here covers the 32 vertices gr_poly_vertices can hold.
        // Only the fields set below, and those gr_project_vertex and gr_tmapper_multipass set, are read later.
        let mut verts = MaybeUninit::<[Vertex; 40]>::uninit();
        let verts = verts.as_mut_ptr() as *mut Vertex;
        let mut nv = 0isize;
        let mut k = 0;
        while k < gr_poly_buffer_count {
            gr_poly_buffer_ptr = *polys.offset(k as isize);
            loop {
                match get::<u8>() {
                    op @ (1 | 2) => {
                        let a2 = get::<u8>();
                        skip(2);
                        let _z: f32 = get();
                        let depth = if op == 2 { get::<f32>() } else { 0.0 };
                        nv = 0;
                        begin_direct(a2 as i32, op == 2, depth);
                    }
                    3 => {
                        let v = verts.offset(nv);
                        nv += 1;
                        (*v).codes = get();
                        skip(2);
                        (*v).p = get();
                        (*v).flags = 0;
                        vertex(v);
                    }
                    4 => {
                        let stage = get::<u8>();
                        skip(2);
                        let mode: u32 = get();
                        let bm: i32 = get();
                        let [r, g, b, a] = get::<[u8; 4]>();
                        set_texture(mode, bm, r, g, b, a, stage as i32);
                    }
                    5 => {
                        skip(3);
                        let u: f32 = get();
                        let v: f32 = get();
                        uv(u, v);
                    }
                    6 => {
                        let [r, g, b] = get::<[u8; 3]>();
                        rgb(r, g, b);
                    }
                    7 => {
                        let a = get::<u8>();
                        skip(2);
                        alpha(a);
                    }
                    8 => {
                        skip(3);
                        end();
                        break;
                    }
                    _ => {}
                }
            }
            k += 1;
        }
        gr_screen.tint_enabled = saved_tint;
        gr_poly_buffer_ptr = base;
        gr_poly_buffer_count = 0;
    }
    /// 0x545d70. Draws.
    #[no_mangle]
    pub unsafe extern "C" fn rs_gr3d_buf_flush() {
        flush();
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    use super::*;

    #[test]
    fn clip_codes() {
        assert_eq!(codes_of(v3(0.0, 0.0, 1.0), false, 0.0), 0);
        assert_eq!(codes_of(v3(2.0, 0.0, 1.0), false, 0.0), 4);
        assert_eq!(codes_of(v3(-2.0, 2.0, 1.0), true, 0.5), 2 | 0x10 | 1);
        assert_eq!(codes_of(v3(0.0, 0.0, -1.0), true, 5.0), 4 | 0x10 | 2 | 8 | 0x20);
    }

    #[test]
    fn corners_follow_the_normal() {
        let (lo, hi) = (v3(-1.0, -2.0, -3.0), v3(1.0, 2.0, 3.0));
        for s in 0..8 {
            let sign = |b: i32| if s & b != 0 { 1.0 } else { -1.0 };
            let n = v3(sign(1), sign(2), sign(4));
            let (near, far) = corner_indices(n);
            let (a, b) = (box_corner(near, lo, hi).unwrap(), box_corner(far, lo, hi).unwrap());
            assert!(dot(a, n) == -6.0 && dot(b, n) == 6.0);
        }
        assert!(box_corner(8, lo, hi).is_none() && box_corner(-1, lo, hi).is_none());
    }

    #[test]
    fn classify_bands() {
        let pl = Plane { n: v3(0.0, 1.0, 0.0), d: -1.0 };
        assert_eq!(classify(&pl, v3(0.0, 1.5, 0.0), 0.0), 1);
        assert_eq!(classify(&pl, v3(0.0, 0.5, 0.0), 0.0), 2);
        assert_eq!(classify(&pl, v3(9.0, 1.0, 9.0), 0.0), 3);
    }

    #[test]
    fn byte_lerp_and_tint() {
        assert_eq!(lerp8(0, 255, 0.5), 127);
        assert_eq!(lerp8(200, 100, 0.25), 175);
        assert_eq!(tint(2.0, 200.0), 255);
        assert_eq!(tint(-1.0, 200.0), 0);
        assert_eq!(tint(f32::NAN, 200.0), 0);
    }

    #[test]
    fn table() {
        assert_eq!(F_COUNT, 65);
    }
}
