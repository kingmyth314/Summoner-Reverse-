//! The pathfinding geometry unit of Sum.exe (0x4a4ee0-0x4a670f; the C++ reference is
//! src/decomp/game/unnamed_pfgeom_0x4a4ee0.cpp) in Rust: the Rust pilot of docs/future/rust-port.md (2026-12-12).
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), bit for bit. The C++ stays the reference; the 64-bit build links this library
//! only with `tools/link-build.mjs --rust` / `--rust-check`, and `src/decomp/modern/rust_pfgeom.cpp` forwards the C++
//! names here (or, with `--rust-check`, runs both and compares).
//!
//! Floating point: the 64-bit build compiles with `-ffp-eval-method=double` (FLT_EVAL_METHOD 1, as the original's
//! x87 code at 53-bit precision). Every float expression is evaluated in f64 and rounded to f32 only where C++ stores
//! it: an assignment to a float, a float parameter (the `vector2(float, float)` constructor, `float_min`), a cast to
//! float, a return. So this file computes every expression of more than one operation in f64 (`w()` widens) and
//! rounds with `as f32` exactly where the C++ does. A single operation on two floats rounded once to f32 equals the
//! f32 operation (f64 has more than 2 * 24 + 2 bits), so those are written in f32. No fused multiply-add: Rust never
//! contracts, and the C++ build has no FMA instructions (no -march). Conversions to int follow x86's cvttss2si /
//! cvttsd2si (out of range or NaN: i32::MIN), not Rust's saturating `as`.
//!
//! The globals and the navigation mesh stay owned by C++: the `extern` statics below are the C++ definitions of the
//! unit (MinGW uses the Itanium C++ ABI, which does not mangle variables of the global namespace, so the C++ names
//! are the link names). The structs are `#[repr(C)]` mirrors of the 64-bit layout, checked at compile time here and
//! in src/decomp/include/engine/ai/pfgeom_rust.h.

#![cfg_attr(not(test), no_std)]
#![allow(non_upper_case_globals, non_camel_case_types, clippy::missing_safety_doc)]

use core::mem::{offset_of, size_of};
use core::ptr::{self, addr_of, addr_of_mut, null_mut};

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // Nothing in this crate panics on its own (no bounds-checked indexing, no unwrap); an integer division by zero
    // or i32::MIN % -1 in grid_hash_bucket would, where the C++ raises the CPU's divide fault. Both end the game.
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

/// The precompiled core of the stable toolchain is built for unwinding and its unwind tables name this personality
/// routine; with panic = "abort" nothing unwinds, so it is never called. (A no_std staticlib on stable Rust needs it
/// to link; the alternative, -Zbuild-std, needs nightly.)
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

// ---- The C++ layouts (64-bit) -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct vector2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// seg2d: two point pointers. pf_edge and pf_wall derive from it, so a pointer to either is a seg2d pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct seg2d {
    pub a: *mut vector2,
    pub b: *mut vector2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_edge {
    pub seg: seg2d,
    pub flags: u16,
    pub door: u8,
    pub _pad0b: u8,
    pub search_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_wall {
    pub seg: seg2d,
    pub layer_a: i32,
    pub layer_b: i32,
    pub next: *mut pf_wall,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct rect2d {
    pub max_y: f32,
    pub min_y: f32,
    pub min_x: f32,
    pub max_x: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_cell {
    pub num_edges: i32,
    pub edges: *mut pf_edge,
    pub _unk08: i32,
    pub bounds: rect2d,
    pub next: *mut pf_cell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_bsp {
    pub type_: i32,
    pub data: *mut u8,
    pub front: *mut pf_bsp,
    pub back: *mut pf_bsp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_grid_cell {
    pub _unk00: i32,
    pub num_walls: u16,
    pub _pad06: u16,
    pub walls: *mut *mut pf_edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_grid_row {
    pub num_cells: u16,
    pub _pad02: u16,
    pub cells: *mut pf_grid_cell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_grid {
    pub bounds: [f32; 6],
    pub _unk18: i32, // width in cells
    pub _unk1c: i32, // height in cells
    pub num_rows: i32,
    pub rows: *mut pf_grid_row,
    pub _unk28: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_graph {
    pub count: i32,
    pub count_b: i32,
    pub _unk08: i32,
    pub num_bsp: i32,
    pub points: *mut u8,
    pub points_b: *mut u8,
    pub _unk18: i32,
    pub bsp: *mut pf_bsp,
    pub cells: *mut pf_cell,
    pub grid: pf_grid,
    pub _unk50: [u8; 0x10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_obstacle {
    pub flags: u16,
    pub num_points: i16,
    pub size: i16,
    pub layer: i16,
    pub centre: vector2,
    pub axis_a: vector2,
    pub axis_b: vector2,
    pub axis_c: vector2,
    pub axis_d: vector2,
    pub half_a: f32,
    pub half_b: f32,
    pub points: [vector2; 8],
    pub bounds: rect2d,
}

pub const PF_NUM_SIZES: usize = 3;
pub const PF_MAX_LAYERS: usize = 20;
pub const AVOID_NUM_OBSTACLES: usize = 14;
pub const AVOID_OB_USED: u16 = 0x01;
pub const AVOID_OB_PROHIBIT: u16 = 0x02;
pub const AVOID_OB_AVOID: u16 = 0x04;

// The same numbers as the static_asserts of engine/ai/pfgeom_rust.h (64-bit): a layout drift fails both builds.
const _: () = {
    assert!(size_of::<vector2>() == 8);
    assert!(size_of::<vector3>() == 12);
    assert!(size_of::<seg2d>() == 16);
    assert!(size_of::<pf_edge>() == 24 && offset_of!(pf_edge, flags) == 16 && offset_of!(pf_edge, search_id) == 20);
    assert!(size_of::<pf_wall>() == 32 && offset_of!(pf_wall, layer_a) == 16 && offset_of!(pf_wall, layer_b) == 20);
    assert!(offset_of!(pf_wall, next) == 24);
    assert!(size_of::<rect2d>() == 16);
    assert!(size_of::<pf_cell>() == 48 && offset_of!(pf_cell, edges) == 8 && offset_of!(pf_cell, bounds) == 20);
    assert!(offset_of!(pf_cell, next) == 40);
    assert!(size_of::<pf_bsp>() == 32 && offset_of!(pf_bsp, data) == 8 && offset_of!(pf_bsp, front) == 16);
    assert!(offset_of!(pf_bsp, back) == 24);
    assert!(size_of::<pf_grid_cell>() == 16 && offset_of!(pf_grid_cell, num_walls) == 4);
    assert!(offset_of!(pf_grid_cell, walls) == 8);
    assert!(size_of::<pf_grid_row>() == 16 && offset_of!(pf_grid_row, cells) == 8);
    assert!(size_of::<pf_grid>() == 56 && offset_of!(pf_grid, _unk18) == 24 && offset_of!(pf_grid, num_rows) == 32);
    assert!(offset_of!(pf_grid, rows) == 40);
    assert!(size_of::<pf_graph>() == 128 && offset_of!(pf_graph, bsp) == 40 && offset_of!(pf_graph, cells) == 48);
    assert!(offset_of!(pf_graph, grid) == 56);
    assert!(size_of::<avoid_obstacle>() == 0x88 && offset_of!(avoid_obstacle, bounds) == 0x78);
    assert!(offset_of!(avoid_obstacle, layer) == 6);
};

// ---- The C++ globals ---------------------------------------------------------------------------------------------
// Defined by game/unnamed_pfgeom_0x4a4ee0.cpp (and the avoidance unit for avoid_*). The unit tests (cargo test)
// define their own copies instead (mod test_globals).

#[cfg(not(test))]
extern "C" {
    pub static mut seg2d_denom: f32;
    pub static mut seg2d_cross: f32;
    pub static mut seg2d_param: f32;
    pub static mut pf_cur_layer: i32;
    pub static mut pf_cur_size: i32;
    pub static mut pf_graphs: [[pf_graph; PF_MAX_LAYERS]; PF_NUM_SIZES];
    pub static mut pf_cur_graph: *mut pf_graph;
    pub static mut pf_grid_cell_results: [*mut pf_grid_cell; 100];
    pub static mut pf_grid_cell_count: i32;
    pub static mut pf_wall_count: i32;
    pub static mut pf_walls: *mut pf_wall;
    pub static mut avoid_obstacles: [avoid_obstacle; AVOID_NUM_OBSTACLES];
    pub static mut avoid_obstacle_counts: [i8; PF_NUM_SIZES * PF_MAX_LAYERS];
    pub static mut avoid_obstacle_counts_b: [i8; PF_NUM_SIZES * PF_MAX_LAYERS];
    /// avoid_segment_hits_prim of the avoidance unit (not ported), through an extern "C" shim
    /// (modern/rust_pfgeom.cpp; the difftest has its own).
    fn rs_cb_avoid_segment_hits_prim(ob: *const avoid_obstacle, a: *const vector2, b: *const vector2, margin: f32) -> bool;
}

#[cfg(test)]
pub use test_globals::*;
#[cfg(test)]
#[allow(static_mut_refs)]
mod test_globals {
    use super::*;
    pub static mut seg2d_denom: f32 = 0.0;
    pub static mut seg2d_cross: f32 = 0.0;
    pub static mut seg2d_param: f32 = 0.0;
    pub static mut pf_cur_layer: i32 = 0;
    pub static mut pf_cur_size: i32 = 0;
    pub static mut pf_graphs: [[pf_graph; PF_MAX_LAYERS]; PF_NUM_SIZES] = unsafe { core::mem::zeroed() };
    pub static mut pf_cur_graph: *mut pf_graph = core::ptr::null_mut();
    pub static mut pf_grid_cell_results: [*mut pf_grid_cell; 100] = [core::ptr::null_mut(); 100];
    pub static mut pf_grid_cell_count: i32 = 0;
    pub static mut pf_wall_count: i32 = 0;
    pub static mut pf_walls: *mut pf_wall = core::ptr::null_mut();
    pub static mut avoid_obstacles: [avoid_obstacle; AVOID_NUM_OBSTACLES] = unsafe { core::mem::zeroed() };
    pub static mut avoid_obstacle_counts: [i8; PF_NUM_SIZES * PF_MAX_LAYERS] = [0; 60];
    pub static mut avoid_obstacle_counts_b: [i8; PF_NUM_SIZES * PF_MAX_LAYERS] = [0; 60];
    pub unsafe fn rs_cb_avoid_segment_hits_prim(_: *const avoid_obstacle, _: *const vector2, _: *const vector2, _: f32) -> bool {
        false
    }
}

// ---- Helpers ---------------------------------------------------------------------------------------------------

/// The precision of the C++'s float expressions: f64. The feature naive_f32 (an experiment only, never for the game)
/// makes it f32, the "obvious" port, to measure what the differential test catches (docs/future/rust-port.md).
#[cfg(not(feature = "naive_f32"))]
type Wide = f64;
#[cfg(feature = "naive_f32")]
type Wide = f32;

/// Widen: an f32 operand of an expression the C++ evaluates in double.
#[inline(always)]
fn w(x: f32) -> Wide {
    x as Wide
}

/// x86 cvttsd2si: truncation, i32::MIN (0x80000000, "integer indefinite") when out of range or NaN. The feature
/// naive_int (an experiment only) uses Rust's saturating `as` instead (NaN 0, out of range i32::MIN / i32::MAX).
#[inline(always)]
pub fn cvtt(x: f64) -> i32 {
    if cfg!(feature = "naive_int") {
        return x as i32;
    }
    if x > -2147483649.0 && x < 2147483648.0 {
        x as i32
    } else {
        i32::MIN
    }
}

/// cvtt(floor(x)) (C's floor, then the int conversion; floorf of a float gives the same value).
pub fn floor_i32(x: impl Into<f64>) -> i32 {
    let x: f64 = x.into();
    if cfg!(feature = "naive_int") {
        let t = x as i32;
        return if (t as f64) > x { t.saturating_sub(1) } else { t };
    }
    if !(x > -2147483649.0 && x < 2147483648.0) {
        return i32::MIN;
    }
    let t = x as i32;
    if (t as f64) > x {
        if t == i32::MIN {
            i32::MIN // floor is -2^31 - 1: out of range
        } else {
            t - 1
        }
    } else {
        t
    }
}

/// cvtt(ceil(x)).
pub fn ceil_i32(x: impl Into<f64>) -> i32 {
    let x: f64 = x.into();
    if cfg!(feature = "naive_int") {
        let t = x as i32;
        return if (t as f64) < x { t.saturating_add(1) } else { t };
    }
    if !(x > -2147483649.0 && x < 2147483648.0) {
        return i32::MIN;
    }
    let t = x as i32;
    if (t as f64) < x {
        if t == i32::MAX {
            i32::MIN // ceil is 2^31: out of range
        } else {
            t + 1
        }
    } else {
        t
    }
}

/// C's sqrt (double), through SSE2's sqrtsd (core has no sqrt in no_std).
#[inline(always)]
fn sqrt_f64(x: f64) -> f64 {
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::{_mm_cvtsd_f64, _mm_set_sd, _mm_sqrt_pd};
        #[allow(unused_unsafe)]
        unsafe {
            _mm_cvtsd_f64(_mm_sqrt_pd(_mm_set_sd(x)))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        compile_error!("pfgeom: x86_64 only (the 64-bit player build)")
    }
}

/// float_min / float_max of vector.h (inline): `a < b ? a : b`, so a NaN in either gives b.
#[inline(always)]
fn float_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}
#[inline(always)]
fn float_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// vector2::len of the vector unit: (float)sqrt(x * x + y * y), the sum in double.
fn vector2_len(v: &vector2) -> f32 {
    sqrt_f64((w(v.x) * w(v.x) + w(v.y) * w(v.y)) as f64) as f32
}

/// vector2::normalize of the vector unit (vsdk/unnamed_vector_0x523f30.cpp): returns the length; (1, 0) at 0.
fn vector2_normalize(v: &mut vector2) -> f32 {
    let l = vector2_len(v);
    if l == 0.0 {
        v.x = 1.0;
        v.y = 0.0;
        return 1.0;
    }
    v.x /= l;
    v.y /= l;
    l
}

#[inline(always)]
unsafe fn graph_at(size: i32, layer: i32) -> *mut pf_graph {
    // &pf_graphs[size][layer] without a bounds check, as the C++ (64-bit index arithmetic on sign-extended ints).
    (addr_of_mut!(pf_graphs) as *mut pf_graph).wrapping_offset(size as isize * PF_MAX_LAYERS as isize + layer as isize)
}

#[inline(always)]
unsafe fn results_push(c: *mut pf_grid_cell) {
    // pf_grid_cell_results[pf_grid_cell_count++] = c, unchecked like the C++ (more than 100 writes past the array).
    let base = addr_of_mut!(pf_grid_cell_results) as *mut *mut pf_grid_cell;
    let n = pf_grid_cell_count;
    *base.wrapping_offset(n as isize) = c;
    pf_grid_cell_count = n.wrapping_add(1);
}

// ---- The unit, in its address order -----------------------------------------------------------------------------

/// 0x4a4ee0 vector2::from_xz (this = v).
#[no_mangle]
pub unsafe extern "C" fn rs_vector2_from_xz(this: *mut vector2, v: *const vector3) {
    (*this).x = (*v).x;
    (*this).y = (*v).z;
}

/// 0x4a4f00
#[no_mangle]
pub extern "C" fn rs_float_lerp_range(x: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    ((w(y1) - w(y0)) / (w(x1) - w(x0)) * (w(x) - w(x0)) + w(y0)) as f32
}

/// 0x4a4f30
#[no_mangle]
pub unsafe extern "C" fn rs_pf_select_graph(size: i32, layer: i32) {
    pf_cur_size = size;
    pf_cur_layer = layer;
    pf_cur_graph = graph_at(size, layer);
}

/// 0x4a4f60 (flags not read)
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_point_left_of(p: *const vector2, s: *const seg2d, _flags: i32) -> bool {
    let a = &*(*s).a;
    let b = &*(*s).b;
    // vector2 n(b.y - a.y, a.x - b.x): the constructor's float parameters round each difference.
    let nx = b.y - a.y;
    let ny = a.x - b.x;
    (w((*p).x) - w(a.x)) * w(nx) + (w((*p).y) - w(a.y)) * w(ny) > 0.0
}

/// 0x4a4fb0 true when a-b is clear (the name says the opposite, D3707).
#[no_mangle]
pub unsafe extern "C" fn rs_pf_segment_hits_walls(a: *const vector2, b: *const vector2, layer: i32, flags: i32) -> bool {
    let seg = seg2d { a: a as *mut vector2, b: b as *mut vector2 };
    let layer = if layer == -1 { pf_cur_layer } else { layer };
    let (a_, b_) = (&*a, &*b);
    let min_x = float_min(a_.x, b_.x);
    let max_x = float_max(a_.x, b_.x);
    let min_y = float_min(a_.y, b_.y);
    let max_y = float_max(a_.y, b_.y);
    if flags & 1 != 0 {
        let mut cell = (*graph_at(pf_cur_size, layer)).cells;
        while !cell.is_null() {
            let c = &*cell;
            let next = c.next;
            if !(min_x < c.bounds.max_x) || !(max_x > c.bounds.min_x) || !(min_y < c.bounds.max_y) || !(max_y > c.bounds.min_y) {
                cell = next;
                continue;
            }
            let side = |x: f32, y: f32| -> i32 {
                let p = vector2 { x, y };
                if rs_seg2d_point_left_of(&p, &seg, 0) {
                    1
                } else {
                    2
                }
            };
            let mut sides = side(c.bounds.min_x, c.bounds.max_y);
            sides |= side(c.bounds.max_x, c.bounds.max_y);
            sides |= side(c.bounds.min_x, c.bounds.min_y);
            sides |= side(c.bounds.max_x, c.bounds.min_y);
            if sides != 3 {
                cell = next;
                continue;
            }
            let mut e = c.edges;
            let mut i = 0;
            while i < c.num_edges {
                let eb = &*(*e).seg.b;
                let ea = &*(*e).seg.a;
                let e_min_x = float_min(ea.x, eb.x);
                let e_max_x = float_max(ea.x, eb.x);
                let e_min_y = float_min(ea.y, eb.y);
                let e_max_y = float_max(ea.y, eb.y);
                if e_min_x < max_x && e_max_x > min_x && e_min_y < max_y && e_max_y > min_y {
                    let r = rs_seg2d_segment_intersect(&seg, e as *const seg2d, null_mut());
                    if r == 1 || r == 4 {
                        return false;
                    }
                }
                i += 1;
                e = e.wrapping_add(1);
            }
            cell = next;
        }
    }
    let prohibit = flags & 2;
    let avoid = flags & 4;
    let idx = (pf_cur_size as isize) * PF_MAX_LAYERS as isize + layer as isize;
    let mut n: i32 = 0;
    if prohibit != 0 {
        n = *(addr_of!(avoid_obstacle_counts) as *const i8).wrapping_offset(idx) as i32;
    }
    if avoid != 0 {
        n = n.wrapping_add(*(addr_of!(avoid_obstacle_counts_b) as *const i8).wrapping_offset(idx) as i32);
    }
    let mut found: i32 = 0;
    let obs = addr_of!(avoid_obstacles) as *const avoid_obstacle;
    for i in 0..AVOID_NUM_OBSTACLES {
        let ob = &*obs.add(i);
        if found == n {
            break;
        }
        if ob.flags & AVOID_OB_USED == 0 || ob.layer as i32 != layer || ob.size as i32 != pf_cur_size {
            continue;
        }
        if prohibit == 0 && ob.flags & AVOID_OB_PROHIBIT != 0 {
            continue;
        }
        if avoid == 0 && ob.flags & AVOID_OB_AVOID != 0 {
            continue;
        }
        found += 1;
        if max_y < ob.bounds.min_y || min_y > ob.bounds.max_y || max_x < ob.bounds.min_x || min_x > ob.bounds.max_x {
            continue;
        }
        if rs_cb_avoid_segment_hits_prim(ob, a, b, 0.0) {
            return false;
        }
    }
    true
}

/// 0x4a53d0 nearest crossing of seg with a pf_walls edge leaving `layer`. Game bug kept: dx * dx + dx * dx.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_first_edge_crossing(seg: *const seg2d, layer: i32, hit: *mut vector2, hit_layer: *mut i32) -> bool {
    let mut found = false;
    let mut best: f32 = 9.9e10; // 0x51b866e1
    let mut wp = pf_walls;
    let mut pt = vector2::default();
    while !wp.is_null() {
        let wl = &*wp;
        let ws = seg2d { a: wl.seg.a, b: wl.seg.b };
        if rs_seg2d_segment_intersect(seg, &ws, &mut pt) != 1 {
            wp = wl.next;
            continue;
        }
        let (from, to) = if rs_seg2d_point_left_of((*seg).a, &ws, 0) { (wl.layer_b, wl.layer_a) } else { (wl.layer_a, wl.layer_b) };
        if from != layer {
            wp = wl.next;
            continue;
        }
        let dx = (*(*seg).a).x - pt.x;
        let dy = (*(*seg).a).x - pt.x; // sic: x again
        let d = (w(dx) * w(dx) + w(dy) * w(dy)) as f32;
        if !found || d < best {
            best = d;
            *hit = pt;
            *hit_layer = to;
            found = true;
        }
        wp = wl.next;
    }
    found
}

/// 0x4a54b0 (dest by value in C++; a pointer to the caller's copy here)
#[no_mangle]
pub unsafe extern "C" fn rs_pf_trace_edge_crossings(pos: *const vector3, layer: i32, dest: *const vector3) -> i32 {
    let mut layer = layer;
    let mut cur = vector2 { x: (*pos).x, y: (*pos).z };
    let mut to = vector2 { x: (*dest).x, y: (*dest).z };
    let seg = seg2d { a: &mut cur, b: &mut to };
    let mut hit = vector2::default();
    let mut hit_layer = 0;
    while rs_pf_first_edge_crossing(&seg, layer, &mut hit, &mut hit_layer) {
        *seg.a = hit;
        layer = hit_layer;
    }
    layer
}

/// 0x4a5570
#[no_mangle]
pub unsafe extern "C" fn rs_segments_intersect_xz(a: *const vector3, b: *const vector3, c: *const vector3, d: *const vector3) -> bool {
    let mut pa = vector2 { x: (*a).x, y: (*a).z };
    let mut pb = vector2 { x: (*b).x, y: (*b).z };
    let mut pc = vector2 { x: (*c).x, y: (*c).z };
    let mut pd = vector2 { x: (*d).x, y: (*d).z };
    let s1 = seg2d { a: &mut pa, b: &mut pb };
    let s2 = seg2d { a: &mut pc, b: &mut pd };
    rs_seg2d_segment_intersect(&s1, &s2, null_mut()) == 1
}

/// 0x4a55f0
#[no_mangle]
pub unsafe extern "C" fn rs_pf_straight_walk_clear(a: *const vector2, a_layer: i32, b: *const vector2, b_layer: i32, flags: i32) -> bool {
    let mut a_layer = a_layer;
    let mut cur = *a;
    let mut hit = vector2::default();
    let mut hit_layer = 0;
    let seg = seg2d { a: &mut cur, b: b as *mut vector2 };
    while rs_pf_first_edge_crossing(&seg, a_layer, &mut hit, &mut hit_layer) {
        if !rs_pf_segment_hits_walls(seg.a, &hit, a_layer, flags) {
            return false;
        }
        let c = *seg.a;
        let mid = vector3 { x: ((w(c.x) + w(hit.x)) * 0.5) as f32, y: 0.0, z: ((w(c.y) + w(hit.y)) * 0.5) as f32 };
        if rs_pf_bsp_find_cell(&mid, a_layer).is_null() {
            return false;
        }
        *seg.a = hit;
        a_layer = hit_layer;
    }
    if a_layer != b_layer {
        return false;
    }
    let c = *seg.a;
    let mid = vector3 { x: ((w(c.x) + w((*b).x)) * 0.5) as f32, y: 0.0, z: ((w(c.y) + w((*b).y)) * 0.5) as f32 };
    if rs_pf_bsp_find_cell(&mid, a_layer).is_null() {
        return false;
    }
    rs_pf_segment_hits_walls(seg.a, b, b_layer, flags)
}

/// abs((int)x) of seg2d_segment_intersect's collinear cases, compared as clang compiles it: cvttsd2si of the double
/// difference (not rounded to float first), abs as neg / cmovs (abs(INT_MIN) = INT_MIN), and the `<` of two abs
/// values as an unsigned compare (clang assumes abs is non-negative), so INT_MIN counts as 2^31.
#[inline(always)]
fn abs_trunc(x: impl Into<f64>) -> i64 {
    if cfg!(feature = "naive_int") {
        return cvtt(x.into()).wrapping_abs() as i64; // a signed compare
    }
    cvtt(x.into()).wrapping_abs() as u32 as i64
}

/// 0x4a5750 classifies the crossing of segments a and b (see the C++ for the codes); writes seg2d_denom / cross /
/// param once the shared-end-point tests pass.
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_segment_intersect(a: *const seg2d, b: *const seg2d, out: *mut vector2) -> i32 {
    let (a, b) = (&*a, &*b);
    let put = |v: *const vector2| {
        if !out.is_null() {
            *out = *v;
        }
    };
    let p = a.a;
    let q = b.a;
    if (*p).x == (*q).x && (*p).y == (*q).y {
        put(p);
        return 3;
    }
    let t = b.b;
    if (*p).x == (*t).x && (*p).y == (*t).y {
        put(p);
        return 3;
    }
    let p = a.b;
    if (*p).x == (*q).x && (*p).y == (*q).y {
        put(t); // game bug: b's far end, not the shared point
        return 3;
    }
    if (*p).x == (*t).x && (*p).y == (*t).y {
        put(p);
        return 3;
    }
    let (aa, ab, ba, bb) = (*a.a, *a.b, *b.a, *b.b);
    let dax = ab.x - aa.x;
    let day = ab.y - aa.y;
    let dbx = bb.x - ba.x;
    let dby = bb.y - ba.y;
    let cx = ba.x - aa.x;
    let cy = ba.y - aa.y;
    seg2d_denom = (w(dby) * w(dax) - w(dbx) * w(day)) as f32;
    seg2d_cross = (w(cx) * w(day) - w(cy) * w(dax)) as f32;
    seg2d_param = (w(cx) * w(dby) - w(cy) * w(dbx)) as f32;
    if seg2d_denom == 0.0 {
        if seg2d_cross != 0.0 {
            return -1;
        }
        let (mut lo, mut hi) = (b.a, b.b);
        if dax == 0.0 {
            if (*b.a).y > (*b.b).y {
                lo = b.b;
                hi = b.a;
            }
            let p = a.a;
            if (*p).y > (*lo).y && (*p).y < (*hi).y {
                put(p);
                return 2;
            }
            if (*p).y < (*lo).y && (*a.b).y < (*lo).y {
                return -1;
            }
            if (*p).y > (*hi).y && (*a.b).y > (*hi).y {
                return -1;
            }
            if abs_trunc(w((*a.b).y) - w((*lo).y)) < abs_trunc(w((*a.b).y) - w((*hi).y)) {
                put(lo);
                return 2;
            } else {
                put(hi);
                return 2;
            }
        } else {
            if (*b.a).x > (*b.b).x {
                lo = b.b;
                hi = b.a;
            }
            let p = a.a;
            if (*p).x > (*lo).x && (*p).x < (*hi).x {
                put(p);
                return 2;
            }
            if (*p).x < (*lo).x && (*a.b).x < (*lo).x {
                return -1;
            }
            if (*p).x > (*hi).x && (*a.b).x > (*hi).x {
                return -1;
            }
            let t = a.b;
            if abs_trunc(w((*t).x) - w((*lo).x)) < abs_trunc(w((*t).x) - w((*hi).x)) {
                put(lo);
                return 2;
            }
        }
        put(hi);
        return 2;
    }
    if seg2d_denom > 0.0 {
        if seg2d_cross < 0.0 || seg2d_cross > seg2d_denom {
            return 0;
        }
        if seg2d_param < 0.0 || seg2d_param > seg2d_denom {
            return 0;
        }
    } else {
        if seg2d_cross > 0.0 || seg2d_cross < seg2d_denom {
            return 0;
        }
        if seg2d_param > 0.0 || seg2d_param < seg2d_denom {
            return 0;
        }
    }
    if !out.is_null() {
        // The C++ reads a->a again for each store (out may alias it).
        (*out).x = (w(seg2d_param) * w(dax) / w(seg2d_denom) + w((*a.a).x)) as f32;
        (*out).y = (w(seg2d_param) * w(day) / w(seg2d_denom) + w((*a.a).y)) as f32;
    }
    if seg2d_cross != 0.0 && seg2d_cross != seg2d_denom && seg2d_param != 0.0 && seg2d_param != seg2d_denom {
        return 1;
    }
    4
}

/// 0x4a5bd0 the crossing of segment s's line with `line`; parameter + bias in seg2d_param.
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_line_intersect(s: *const seg2d, line: *const seg2d, out: *mut vector2, bias: f32) {
    let (sa, sb, la, lb) = (*(*s).a, *(*s).b, *(*line).a, *(*line).b);
    let dx = sb.x - sa.x;
    let dy = sb.y - sa.y;
    let lx = lb.x - la.x;
    let ly = lb.y - la.y;
    let cx = la.x - sa.x;
    let cy = la.y - sa.y;
    seg2d_denom = (w(ly) * w(dx) - w(lx) * w(dy)) as f32;
    seg2d_param = ((w(cx) * w(ly) - w(cy) * w(lx)) / w(seg2d_denom) + w(bias)) as f32;
    (*out).x = (w(seg2d_param) * w(dx) + w((*(*s).a).x)) as f32;
    (*out).y = (w(seg2d_param) * w(dy) + w((*(*s).a).y)) as f32;
}

/// 0x4a5c60 descends a navigation BSP to the leaf (type 3) holding pt; both sides near a split.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_bsp_node_find(node: *mut pf_bsp, pt: *const vector2) -> *mut pf_bsp {
    let mut node = node;
    let pt = &*pt;
    while !node.is_null() {
        let nd = &*node;
        match nd.type_ {
            1 => {
                let v = &*(nd.data as *const vector2);
                let d = pt.x - v.x;
                if d > -0.0001 && d < 0.0001 {
                    let r = rs_pf_bsp_node_find(nd.front, pt);
                    if !r.is_null() {
                        return r;
                    }
                    node = nd.back;
                } else if pt.x < v.x {
                    node = nd.front;
                } else {
                    node = nd.back;
                }
            }
            2 => {
                let e = &*(nd.data as *const pf_edge);
                let (ea, eb) = (&*e.seg.a, &*e.seg.b);
                let nx = eb.y - ea.y;
                let ny = ea.x - eb.x;
                let d = ((w(pt.x) - w(ea.x)) * w(nx) + (w(pt.y) - w(ea.y)) * w(ny)) as f32;
                if d > -0.003 && d < 0.003 {
                    let r = rs_pf_bsp_node_find(nd.front, pt);
                    if !r.is_null() {
                        return r;
                    }
                    node = nd.back;
                } else if d > 0.0 {
                    node = nd.back;
                } else {
                    node = nd.front;
                }
            }
            3 => return node,
            _ => {} // the C++ loops on the same node for ever
        }
    }
    null_mut()
}

/// 0x4a5d40 (layer -1: the current graph)
#[no_mangle]
pub unsafe extern "C" fn rs_pf_bsp_find_cell(pos: *const vector3, layer: i32) -> *mut pf_bsp {
    let p = vector2 { x: (*pos).x, y: (*pos).z };
    let root = if layer == -1 { (*pf_cur_graph).bsp } else { (*graph_at(pf_cur_size, layer)).bsp };
    rs_pf_bsp_node_find(root, &p)
}

/// 0x4a5dc0
#[no_mangle]
pub unsafe extern "C" fn rs_pf_point_is_navigable(pos: *const vector3, size: i32, layer: i32) -> bool {
    rs_pf_select_graph(size, layer);
    if (*pf_cur_graph).count == 0 {
        return false;
    }
    if (*pf_cur_graph).bsp.is_null() {
        return true;
    }
    !rs_pf_bsp_find_cell(pos, -1).is_null()
}

/// 0x4a5e00 (x + y * w) % n, wrapping like the C++'s imul / add; % by 0 (or i32::MIN % -1) ends the game in both.
#[no_mangle]
pub extern "C" fn rs_grid_hash_bucket(x: i32, y: i32, wd: i32, n: i32) -> i32 {
    x.wrapping_add(y.wrapping_mul(wd)) % n
}

/// 0x4a5e20
#[no_mangle]
pub extern "C" fn rs_grid_linear_index(x: i32, y: i32, wd: i32) -> i32 {
    x.wrapping_add(y.wrapping_mul(wd))
}

/// 0x4a5e30 the cell (x, y) of the hashed wall grid, null when out of range or empty.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_grid_hash_find(x: i32, y: i32, grid: *mut pf_grid) -> *mut pf_grid_cell {
    let g = &*grid;
    if g.num_rows == 0 || x < 0 || x >= g._unk18 || y < 0 || y >= g._unk1c {
        return null_mut();
    }
    let bucket = rs_grid_hash_bucket(x, y, g._unk18, g.num_rows);
    let index = rs_grid_linear_index(x, y, g._unk18);
    let row = &*g.rows.wrapping_offset(bucket as isize);
    for i in 0..row.num_cells as usize {
        let c = row.cells.wrapping_add(i);
        if (*c)._unk00 == index {
            return c;
        }
    }
    null_mut()
}

/// 0x4a5eb0 parameters of the crossing of a-b with c-d; false when parallel (|den| < 1e-6) or either is NaN.
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_intersect_params(
    a: *const vector2,
    b: *const vector2,
    c: *const vector2,
    d: *const vector2,
    t: *mut f32,
    u: *mut f32,
) -> bool {
    let (a, b, c, d) = (*a, *b, *c, *d);
    let ey = d.y - c.y;
    let ex = d.x - c.x;
    let den = ((w(b.x) - w(a.x)) * w(ey) - (w(b.y) - w(a.y)) * w(ex)) as f32;
    if den.abs() < 1e-6 {
        return false;
    }
    *t = (((w(a.y) - w(c.y)) * w(ex) - (w(a.x) - w(c.x)) * w(ey)) / w(den)) as f32;
    *u = (((w(a.y) - w(c.y)) * (w(b.x) - w(a.x)) - (w(b.y) - w(a.y)) * (w(a.x) - w(c.x))) / w(den)) as f32;
    !(*t).is_nan() && !(*u).is_nan()
}

/// 0x4a5f70 the grid cells overlapping the square of half size `half` around pt, into pf_grid_cell_results.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_grid_cells_in_box(pt: *const vector2, half: f32, grid: *mut pf_grid) -> i32 {
    let (p, g) = (*pt, &*grid);
    let fx0 = ((w(p.x) - w(half) - w(g.bounds[0])) / w(g.bounds[4])) as f32;
    let fx1 = ((w(half) + w(p.x) - w(g.bounds[0])) / w(g.bounds[4])) as f32;
    let fy0 = ((w(p.y) - w(half) - w(g.bounds[2])) / w(g.bounds[5])) as f32;
    let fy1 = ((w(half) + w(p.y) - w(g.bounds[2])) / w(g.bounds[5])) as f32;
    let x0 = floor_i32(w(fx0));
    let x1 = floor_i32(w(fx1));
    let y0 = floor_i32(w(fy0));
    let y1 = floor_i32(w(fy1));
    pf_grid_cell_count = 0;
    let mut x = x0;
    while x <= x1 {
        let mut y = y0;
        while y <= y1 {
            let c = rs_pf_grid_hash_find(x, y, grid);
            if !c.is_null() {
                results_push(c);
            }
            y = y.wrapping_add(1);
        }
        x = x.wrapping_add(1);
    }
    pf_grid_cell_count
}

/// 0x4a6060 the grid cells crossed by a-b (a DDA in cell units), into pf_grid_cell_results.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_grid_cells_along_segment(a: *const vector2, b: *const vector2, grid: *mut pf_grid) -> i32 {
    let (a, b, g) = (*a, *b, &*grid);
    let ax = ((w(a.x) - w(g.bounds[0])) / w(g.bounds[4])) as f32;
    let ay = ((w(a.y) - w(g.bounds[2])) / w(g.bounds[5])) as f32;
    let ex = ((w(b.x) - w(g.bounds[0])) / w(g.bounds[4])) as f32;
    let ey = ((w(b.y) - w(g.bounds[2])) / w(g.bounds[5])) as f32;
    let dx = ex - ax;
    let dy = ey - ay;
    let xpos = !(dx < 0.0);
    let ypos = !(dy < 0.0);
    let mut cx = floor_i32(w(ax));
    let mut cy = floor_i32(w(ay));
    // (float)cx: exact here (cx comes from a float), so f32 or f64 give the same.
    let mut fx = (w(ax) - w(cx as f32)) as f32;
    let mut fy = (w(ay) - w(cy as f32)) as f32;
    // floor / ceil of the double difference (the C++ calls the double floor and ceil: the expression is not rounded
    // to float first).
    let mut n = if xpos { floor_i32(w(ex) - w(cx as f32)) } else { ceil_i32(w(cx as f32) - w(ex)) };
    n = n.wrapping_add(if ypos { floor_i32(w(ey) - w(cy as f32)) } else { ceil_i32(w(cy as f32) - w(ey)) });
    pf_grid_cell_count = 0;
    let c = rs_pf_grid_hash_find(cx, cy, grid);
    if !c.is_null() {
        results_push(c);
    }
    let mut py = ay;
    let mut px = ax;
    let mut dir = 0;
    if xpos {
        dir = 2;
    }
    if ypos {
        dir += 1;
    }
    let mut bx = cx.wrapping_add(1);
    let mut by = cy.wrapping_add(1);
    while n != 0 {
        n = n.wrapping_sub(1);
        match dir {
            3 => {
                let sx = ((1.0 - w(fy)) * w(dx)) as f32;
                let sy = ((1.0 - w(fx)) * w(dy)) as f32;
                if sx < sy {
                    let s = sx / dy;
                    cy = cy.wrapping_add(1);
                    by = by.wrapping_add(1);
                    fy = 0.0;
                    px += s;
                    fx += s;
                    py = cy as f32;
                } else {
                    let s = sy / dx;
                    cx = cx.wrapping_add(1);
                    bx = bx.wrapping_add(1);
                    fx = 0.0;
                    py += s;
                    fy += s;
                    px = cx as f32;
                }
            }
            2 => {
                let sx = fy * dx;
                let sy = ((1.0 - w(fx)) * w(dy)) as f32;
                if sx < -sy {
                    let s = -(sx / dy);
                    px += s;
                    fx += s;
                    cy = cy.wrapping_sub(1);
                    by = by.wrapping_sub(1);
                    fy = 1.0;
                    py = by as f32;
                } else {
                    let s = sy / dx;
                    cx = cx.wrapping_add(1);
                    bx = bx.wrapping_add(1);
                    fx = 0.0;
                    py += s;
                    fy += s;
                    px = cx as f32;
                }
            }
            1 => {
                let sx = ((1.0 - w(fy)) * w(dx)) as f32;
                let sy = fx * dy;
                if -sx < sy {
                    let s = sx / dy;
                    px += s;
                    fx += s;
                    cy = cy.wrapping_add(1);
                    by = by.wrapping_add(1);
                    fy = 0.0;
                    py = cy as f32;
                } else {
                    let s = -(sy / dx);
                    py += s;
                    fy += s;
                    cx = cx.wrapping_sub(1);
                    bx = bx.wrapping_sub(1);
                    fx = 1.0;
                    px = bx as f32;
                }
            }
            _ => {
                let sx = fy * dx;
                let sy = fx * dy;
                if -sx < -sy {
                    let s = sx / dy;
                    px -= s;
                    fx -= s;
                    cy = cy.wrapping_sub(1);
                    by = by.wrapping_sub(1);
                    fy = 1.0;
                    py = by as f32;
                } else {
                    let s = sy / dx;
                    py -= s;
                    fy -= s;
                    cx = cx.wrapping_sub(1);
                    bx = bx.wrapping_sub(1);
                    fx = 1.0;
                    px = bx as f32;
                }
            }
        }
        let c = rs_pf_grid_hash_find(cx, cy, grid);
        if !c.is_null() {
            results_push(c);
        }
    }
    let _ = (px, py);
    pf_grid_cell_count
}

/// 0x4a64b0 (layer, size): graph pf_graphs[size][layer]
#[no_mangle]
pub unsafe extern "C" fn rs_pf_cells_along_segment(layer: i32, size: i32, a: *const vector2, b: *const vector2) -> i32 {
    let g = graph_at(size, layer);
    if (*g).grid.num_rows == 0 {
        return 0;
    }
    rs_pf_grid_cells_along_segment(a, b, ptr::addr_of_mut!((*g).grid))
}

/// 0x4a64f0
#[no_mangle]
pub unsafe extern "C" fn rs_pf_cells_in_box(layer: i32, size: i32, pt: *const vector2, half: f32) -> i32 {
    let g = graph_at(size, layer);
    if (*g).grid.num_rows == 0 {
        return 0;
    }
    rs_pf_grid_cells_in_box(pt, half, ptr::addr_of_mut!((*g).grid))
}

/// 0x4a6530 1 when pt projects within half the segment's length of its midpoint and lies closer than dist to its line.
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_point_near_middle(pt: *const vector2, s: *const seg2d, dist: f32) -> i32 {
    let a = *(*s).a;
    let b = *(*s).b;
    // mid = 0.5f * (*a + *s->b): operator+ and operator* build vector2s, so each component is rounded.
    let sum = vector2 { x: a.x + b.x, y: a.y + b.y };
    let mid = vector2 { x: 0.5 * sum.x, y: 0.5 * sum.y };
    let mut dir = vector2 { x: b.x - mid.x, y: b.y - mid.y };
    let half = vector2_normalize(&mut dir);
    let perp = vector2 { x: -dir.y, y: dir.x };
    let p = *pt;
    let d = vector2 { x: mid.x - p.x, y: mid.y - p.y };
    // (float)fabs(double sum): fabs then the rounding (the same as rounding then fabs).
    if ((w(d.y) * w(dir.y) + w(d.x) * w(dir.x)).abs() as f32) < half
        && ((w(d.x) * w(perp.x) + w(perp.y) * w(d.y)).abs() as f32) < dist
    {
        return 1;
    }
    0
}

/// 0x4a6600 which of two layers joined by a transition edge within 3.0 of pos the point is on; layer_b when none.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_layer_from_edges(layer_a: i32, layer_b: i32, pos: *const vector3) -> i32 {
    let p = vector2 { x: (*pos).x, y: (*pos).z };
    let mut i = 0;
    while i < pf_wall_count {
        let wp = pf_walls.wrapping_offset(i as isize);
        let wl = &*wp;
        if wl.layer_a == layer_a && wl.layer_b == layer_b && rs_seg2d_point_near_middle(&p, wp as *const seg2d, 3.0) != 0 {
            let s = seg2d { a: wl.seg.a, b: wl.seg.b };
            return if rs_seg2d_point_left_of(&p, &s, 0) { layer_b } else { layer_a };
        }
        if wl.layer_a == layer_b && wl.layer_b == layer_a && rs_seg2d_point_near_middle(&p, wp as *const seg2d, 3.0) != 0 {
            let s = seg2d { a: wl.seg.a, b: wl.seg.b };
            return if rs_seg2d_point_left_of(&p, &s, 0) { layer_a } else { layer_b };
        }
        i += 1;
    }
    layer_b
}

#[cfg(test)]
mod tests;
