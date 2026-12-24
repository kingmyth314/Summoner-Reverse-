//! The runtime part of the pathfinding unit of Sum.exe (game/pathfinding.cpp, 0x49c840-0x4a04af) in Rust: the
//! second module of docs/future/rust-port.md (2026-12-12). The sweeps and the slide (pf_slide_move), the door-wall
//! test (pf_check_direct_walk), the nearest navigable point, the visibility marking, the A* search (pf_graph_search),
//! the path smoothing and the path-node pool. The loaders, the console command, pathfinding_init and
//! ai_path_pool_init stay C++ (they read File objects or run once).
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`): every float expression of more than one operation is evaluated in f64 and rounded
//! to f32 where C++ stores it (an assignment, a float parameter such as the vector constructors', a cast, a return),
//! as in the pilot (pfgeom.rs). Single operations on two floats are written in f32 (the same result). Constants keep
//! the C++ literal's type: `0.03f` compared with a double expression is `0.03f32 as f64`, `1.01` is a double.
//!
//! Everything stays owned by C++: the unit's globals, the path-node pool `ai_path_nodes`, the navigation graph (in
//! level_mempool) and the avoidance tables. The `extern` statics are the C++ definitions under their plain names.
//! Calls out of the module go through `extern "C"` shims in src/decomp/modern/rust_pathfinding.cpp (`rs_cb_*`: the
//! doors, the avoidance unit, the visibility sweep, the timer, the debug hook, the pool's message); calls into the
//! geometry unit are plain Rust calls into `pfgeom`. The small vector members the unit calls out of line
//! (vector2::normalize / negate / nearly_equal / to_vector3, vector3::normalize / normalize_safe / length_quick,
//! vector2_closest_point_on_segment, vector2_segment_circle_intersect) are written here, with the vector unit's
//! arithmetic.
//!
//! Two values the original never initialises are given defined values on both sides in the Rust builds
//! (game/pathfinding.cpp under RUST_PATHFINDING): `u` of pf_sweep_test_wall when the move is parallel to the wall
//! (NaN), and goal_entry.flags / goal_node.flags / goal_node.layer of pf_graph_search (0, 0, -1). Each read of them
//! is counted (`rs_pathfinding_counters`, the last two slots) so the check mode can say how often it happened.
//!
//! Every export counts its calls in `rs_pathfinding_counters` (the check mode logs them; one add per call).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

use crate::pfgeom::{
    float_max, float_min, graph_at, pf_bsp, pf_cell, pf_edge, pf_graph, pf_grid_cell, rect2d, rs_pf_bsp_find_cell,
    rs_pf_cells_along_segment, rs_pf_first_edge_crossing, rs_pf_layer_from_edges, rs_pf_point_is_navigable,
    rs_pf_select_graph, rs_pf_straight_walk_clear, rs_seg2d_intersect_params, rs_seg2d_line_intersect,
    rs_seg2d_segment_intersect, seg2d, sqrt_f64, vector2, vector2_normalize, vector3, avoid_obstacle, PF_MAX_LAYERS,
    PF_NUM_SIZES,
};
use core::mem::{offset_of, size_of, zeroed};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The C++ layouts (64-bit) -----------------------------------------------------------------------------------

pub const PFN_VISIBLE: u16 = 0x0001;
pub const PFN_FROM_START: u16 = 0x0004;
pub const PFN_FROM_GOAL: u16 = 0x0008;
pub const PFN_IN_REACH: u16 = 0x0010;
pub const PFN_LAYER_TESTED: u16 = 0x0020;
pub const PFN_WALK_TESTED: u16 = 0x0040;
pub const PFN_SKIP_DOOR_LISTS: u16 = 0x0200;
pub const PF_EDGE_SIDE: u16 = 0x1;
pub const PF_EDGE_DOOR: u16 = 0x2;
pub const AI_PATH_MAX_NODES: usize = 1000;
pub const AVOID_NUM_OBSTACLES: usize = 14;
pub const AVOID_NUM_SEGLISTS: usize = 14;
pub const AVOID_SEGLIST_MAX: usize = 30;
pub const AVOID_SEGLIST_USED: u32 = 0x1;
pub const AVOID_SEGLIST_DOOR: u32 = 0x2;
pub const AVOID_SEGLIST_OFF: u32 = 0x8;
pub const AVOID_NUM_SPLINES: i32 = 20;

/// pf_vis_node: a visibility-graph node; +0x18.. (32-bit) are the A* state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_vis_node {
    pub pos: *mut vector2,
    pub flags: u16,
    pub layer: i16,
    pub num_links: i16,
    pub _pad0a: i16,
    pub links: *mut *mut pf_vis_node,
    pub edges: [*mut pf_edge; 2],
    pub next_open: *mut pf_vis_node,
    pub parent: *mut pf_vis_node,
    pub g: f32,
    pub f: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ai_path {
    pub pos: vector3,
    pub layer: i32,
    pub dir: vector3,
    pub cost: f32,
    pub flags: i32,
    pub next: *mut ai_path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_sweep {
    pub from: vector2,
    pub to: vector2,
    pub hit: vector2,
    pub size: i32,
    pub layer: i32,
    pub search_id: i32,
    pub wall: *mut pf_edge,
    pub hit_wall: pf_edge,
    pub t: f32,
    pub hit_kind: i32,
    pub hit_corner: *mut vector2,
    pub last_corner: *mut vector2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_search_seg {
    pub a: *mut pf_vis_node,
    pub b: *mut pf_vis_node,
    pub blocked: bool,
    pub size: i32,
    pub cost: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pf_layer_list {
    pub count: i32,
    pub list: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_seg_ref {
    pub a: i16,
    pub b: i16,
    pub wall: *mut pf_edge,
    pub side: i32,
    pub normal: vector2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_corner {
    pub pos: vector2,
    pub pushed: vector2,
    pub offset: vector2,
    pub node: pf_vis_node,
    pub offset_state: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_seglist {
    pub _unk00: i32,
    pub flags: u32,
    pub poly: i32,
    pub num_segs: i16,
    pub num_corners: i16,
    pub size: i32,
    pub layer: i32,
    pub segs: [avoid_seg_ref; AVOID_SEGLIST_MAX],
    pub corners: [avoid_corner; AVOID_SEGLIST_MAX],
    pub bounds: rect2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_poly {
    pub flags: i16,
    pub count: i16,
    pub num_points: i16,
    pub seglist: i16,
    pub obstacles: [i8; 8],
    pub size: i16,
    pub layer: i16,
    pub points: [vector2; 30],
    pub bounds: rect2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_spline {
    pub flags: i16,
    pub count: i16,
    pub points: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_spline_point {
    pub flags: u16,
    pub size: i8,
    pub layer: i8,
    pub wall: pf_edge,
    pub p0: vector2,
    pub p1: vector2,
}

/// avoid_prim is avoid_obstacle (the segment primitive and the obstacle are one record).
pub type avoid_prim = avoid_obstacle;

// The same numbers as the static_asserts of engine/ai/pathfinding_rust.h (64-bit).
const _: () = {
    assert!(size_of::<pf_vis_node>() == 64 && offset_of!(pf_vis_node, flags) == 8 && offset_of!(pf_vis_node, links) == 16);
    assert!(offset_of!(pf_vis_node, next_open) == 40 && offset_of!(pf_vis_node, parent) == 48);
    assert!(offset_of!(pf_vis_node, g) == 56 && offset_of!(pf_vis_node, f) == 60);
    assert!(size_of::<ai_path>() == 48 && offset_of!(ai_path, dir) == 16 && offset_of!(ai_path, cost) == 28);
    assert!(offset_of!(ai_path, flags) == 32 && offset_of!(ai_path, next) == 40);
    assert!(size_of::<pf_sweep>() == 96 && offset_of!(pf_sweep, wall) == 40 && offset_of!(pf_sweep, hit_wall) == 48);
    assert!(offset_of!(pf_sweep, t) == 72 && offset_of!(pf_sweep, hit_corner) == 80 && offset_of!(pf_sweep, last_corner) == 88);
    assert!(size_of::<pf_search_seg>() == 32 && offset_of!(pf_search_seg, blocked) == 16 && offset_of!(pf_search_seg, cost) == 24);
    assert!(size_of::<pf_layer_list>() == 16);
    assert!(size_of::<avoid_seg_ref>() == 32 && size_of::<avoid_corner>() == 96 && offset_of!(avoid_corner, node) == 24);
    assert!(size_of::<avoid_seglist>() == 3880 && offset_of!(avoid_seglist, segs) == 24);
    assert!(offset_of!(avoid_seglist, corners) == 984 && offset_of!(avoid_seglist, bounds) == 3864);
    assert!(size_of::<avoid_poly>() == 276 && offset_of!(avoid_poly, bounds) == 260);
    assert!(size_of::<avoid_spline>() == 12);
    assert!(size_of::<avoid_spline_point>() == 48 && offset_of!(avoid_spline_point, wall) == 8);
};

// ---- The C++ globals and the shims ---------------------------------------------------------------------------------

#[cfg(not(test))]
extern "C" {
    // game/pathfinding.cpp
    pub static mut pf_layer_links: [u32; PF_MAX_LAYERS];
    pub static mut pf_search_start_nodes: [*mut pf_vis_node; 10];
    pub static mut ai_path_free_list: *mut ai_path;
    pub static mut ai_path_peak_used: i32;
    pub static mut pf_search_iterations: i32;
    pub static mut ai_path_used: i32;
    pub static mut ai_path_nodes: [ai_path; AI_PATH_MAX_NODES];
    pub static mut pf_search_insertions: i32;
    pub static mut pf_search_start_count: i32;
    pub static mut Precalc_vis_method: u8;
    pub static mut pf_search_id: i32;
    // game/unnamed_pfgeom_0x4a4ee0.cpp (the geometry unit's other globals are declared in pfgeom.rs)
    pub static mut pf_layer_lists: [pf_layer_list; PF_MAX_LAYERS];
    pub static mut pf_nodes: *mut vector2;
    // game/unnamed_avoidance_0x4a6710.cpp, game/unnamed_shadows_0x4a37d0.cpp
    pub static mut avoid_seglists: [avoid_seglist; AVOID_NUM_SEGLISTS];
    pub static mut avoid_spline_point_counts: [i8; PF_NUM_SIZES * PF_MAX_LAYERS];
    pub static mut pf_debug_mode: i32;

    // The shims (modern/rust_pathfinding.cpp; the replay harness links the same file).
    fn rs_cb_num_doors() -> i32;
    fn rs_cb_door_is_open(door: i32, fraction: f32) -> bool;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_segment_hits_prim")] fn rs_cb_avoid_segment_hits_prim(ob: *const avoid_obstacle, a: *const vector2, b: *const vector2, margin: f32) -> bool;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_spline_get")] fn rs_cb_avoid_spline_get(i: i32) -> *mut avoid_spline;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_spline_point_get")] fn rs_cb_avoid_spline_point_get(i: i32) -> *mut avoid_spline_point;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_poly_get")] fn rs_cb_avoid_poly_get(sl: *mut avoid_seglist) -> *mut avoid_poly;
    fn rs_cb_rect2d_overlap(a: *const rect2d, b: *const rect2d) -> bool;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_prim_from_segment")] fn rs_cb_avoid_prim_from_segment(out: *mut avoid_prim, a: *const vector2, b: *const vector2);
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_prim_overlap")] fn rs_cb_avoid_prim_overlap(a: *const avoid_obstacle, b: *const avoid_prim, margin: f32) -> bool;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_avoidance_avoid_poly_add_search_nodes")] fn rs_cb_avoid_poly_add_search_nodes(seg: *const avoid_prim, ob: *const avoid_obstacle) -> f32;
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_visibility_states_determine_point_visibility")] fn rs_cb_determine_point_visibility(pt: *const vector2, layer: i32);
    fn rs_cb_pf_debug_search_step(sx: f32, sy: f32, gx: f32, gy: f32, to: *mut pf_vis_node, from: *mut pf_vis_node, unused: i32, range: f32);
    #[cfg_attr(feature = "retired_pathfinding", link_name = "rs_mem_time_timer_get")] fn rs_cb_timer_get(scale: i32) -> i32;
    fn rs_cb_path_pool_empty();
}

#[cfg(not(test))]
use crate::pfgeom::{avoid_obstacles, pf_cur_graph, pf_cur_size, pf_grid_cell_results, seg2d_denom, seg2d_param};

#[cfg(test)]
pub use test_env::*;
#[cfg(test)]
use crate::pfgeom::{avoid_obstacles, pf_cur_graph, pf_cur_size, pf_grid_cell_results, seg2d_denom, seg2d_param};

// ---- The call counters ---------------------------------------------------------------------------------------------

/// One slot per exported function (address order, the check mode's names in modern/rust_pathfinding.cpp follow it),
/// then the two reads of values the original leaves uninitialised.
pub const C_NEXT_SEARCH_ID: usize = 0;
pub const C_CLOSEST_POINT: usize = 1;
pub const C_DOOR_OPEN: usize = 2;
pub const C_SWEEP_TEST_WALL: usize = 3;
pub const C_WALL_NORMAL: usize = 4;
pub const C_SWEEP_RECORD_HIT: usize = 5;
pub const C_SWEEP_SEGMENT: usize = 6;
pub const C_SLIDE_MOVE: usize = 7;
pub const C_CHECK_DIRECT_WALK: usize = 8;
pub const C_NEAREST_NAVIGABLE: usize = 9;
pub const C_CELL_CROSSING: usize = 10;
pub const C_MARK_VISIBLE: usize = 11;
pub const C_ENDPOINT_VISIBILITY: usize = 12;
pub const C_PATH_SMOOTH: usize = 13;
pub const C_AVOIDANCE_NODES: usize = 14;
pub const C_GRAPH_SEARCH: usize = 15;
pub const C_PATH_FIND: usize = 16;
pub const C_ALLOC_NODE: usize = 17;
pub const C_NODE_CREATE_B: usize = 18;
pub const C_NODE_CREATE: usize = 19;
pub const C_FREE_NODE: usize = 20;
pub const C_POP_NODE: usize = 21;
pub const C_PATH_FREE: usize = 22;
pub const C_NODE_INDEX: usize = 23;
/// pf_sweep_test_wall read `u` that seg2d_intersect_params did not write (a move parallel to the wall).
pub const C_UNINIT_SWEEP_U: usize = 24;
/// pf_graph_search read goal_entry.flags, goal_node.flags or goal_node.layer.
pub const C_UNINIT_GOAL: usize = 25;
pub const C_COUNT: usize = 26;

// 16-byte aligned: clang assumes an extern array of 16 bytes or more is, and sums it with movdqa (a crash on 2026-12-13).
rs_counters!(rs_pathfinding_counters, PfCounters, C_COUNT);

// ---- Helpers ---------------------------------------------------------------------------------------------------

/// The precision of the C++'s float expressions: f64 (the feature naive_f32, an experiment only, makes it f32: the
/// "obvious" port, to measure what the differential tests catch; pfgeom.rs has the same switch).
#[cfg(not(feature = "naive_f32"))]
type Wide = f64;
#[cfg(feature = "naive_f32")]
type Wide = f32;

#[inline(always)]
fn w(x: f32) -> Wide {
    x as Wide
}

/// vector2's operators build a vector2 through the float constructor: each component one f32 operation.
#[inline(always)]
fn v2(x: f32, y: f32) -> vector2 {
    vector2 { x, y }
}
#[inline(always)]
fn sub2(a: vector2, b: vector2) -> vector2 {
    v2(a.x - b.x, a.y - b.y)
}
#[inline(always)]
fn add2(a: vector2, b: vector2) -> vector2 {
    v2(a.x + b.x, a.y + b.y)
}
#[inline(always)]
fn scale2(s: f32, v: vector2) -> vector2 {
    v2(s * v.x, s * v.y)
}
/// vector2::dot (inline, returns float): the double sum rounded once.
#[inline(always)]
fn dot2(a: vector2, b: vector2) -> f32 {
    (w(a.x) * w(b.x) + w(a.y) * w(b.y)) as f32
}
/// vector2::len_sq (vector unit, out of line): (float)(x * x + y * y).
#[inline(always)]
fn len_sq2(v: vector2) -> f32 {
    (w(v.x) * w(v.x) + w(v.y) * w(v.y)) as f32
}
/// vector2::nearly_equal: both components within 0.001.
#[inline(always)]
unsafe fn nearly_equal(a: *const vector2, b: *const vector2) -> bool {
    let dx = (*a).x - (*b).x;
    let dy = (*a).y - (*b).y;
    dx < 0.001 && dx > -0.001 && dy < 0.001 && dy > -0.001
}
/// The sum x * x + y * y + z * z of the vector unit (double, left to right).
#[inline(always)]
fn sum_sq3(v: &vector3) -> Wide {
    w(v.x) * w(v.x) + w(v.y) * w(v.y) + w(v.z) * w(v.z)
}
/// vector3::normalize: s = 1.0f / (float)sqrt(...), no zero check.
fn v3_normalize(v: &mut vector3) {
    let l = sqrt_f64((sum_sq3(v)) as f64) as f32;
    let s = (1.0 / w(l)) as f32;
    v.x *= s;
    v.y *= s;
    v.z *= s;
}
/// vector3::normalize_safe: (1, 0, 0) at length <= 0.
fn v3_normalize_safe(v: &mut vector3) {
    let l = sqrt_f64((sum_sq3(v)) as f64) as f32;
    if l <= 0.0 {
        v.x = 1.0;
        v.y = 0.0;
        v.z = 0.0;
        return;
    }
    let s = 1.0f32 / l;
    v.x *= s;
    v.y *= s;
    v.z *= s;
}
/// vector3::len: (double)(float)sqrt(...), returned as float.
fn v3_len(v: &vector3) -> f32 {
    sqrt_f64((sum_sq3(v)) as f64) as f32
}
/// vector3::length_quick: the absolute components sorted a >= b >= c, a + 1.5 (b / 4 + c / 8).
fn v3_length_quick(v: &vector3) -> f32 {
    let mut a = if v.x < 0.0 { -v.x } else { v.x };
    let mut b = if v.y < 0.0 { -v.y } else { v.y };
    let mut c = if v.z < 0.0 { -v.z } else { v.z };
    if a < b {
        core::mem::swap(&mut a, &mut b);
    }
    if b < c {
        core::mem::swap(&mut b, &mut c);
        if a < b {
            core::mem::swap(&mut a, &mut b);
        }
    }
    let t = (w(c) * 0.125 + w(b) * 0.25) as f32;
    ((w(t) + w(t) * 0.5) + w(a)) as f32
}
/// vector2_closest_point_on_segment (vector unit): closest point to p on a-b into out; the squared distance.
unsafe fn closest_point_on_segment(p: *const vector2, a: *const vector2, b: *const vector2, out: *mut vector2) -> f32 {
    let ab = sub2(*b, *a);
    let ap = sub2(*p, *a);
    let mut t = ap.x * ab.x;
    t = ((w(t) + w(ap.y) * w(ab.y)) / w(len_sq2(ab))) as f32;
    t = float_max(t, 0.0);
    t = float_min(t, 1.0);
    *out = add2(*a, scale2(t, ab));
    len_sq2(sub2(*out, *p))
}
/// vector2_segment_circle_intersect (vector unit).
unsafe fn segment_circle_intersect(a: *const vector2, b: *const vector2, p: *const vector2, margin: f32, t: *mut f32) -> bool {
    let d = sub2(*a, *p);
    let c = len_sq2(d);
    let r2 = margin * margin;
    if c <= r2 {
        *t = 0.0;
        return true;
    }
    let e = sub2(*b, *a);
    let e2 = len_sq2(e);
    let k = dot2(d, e);
    let disc = (w(k) * w(k) - (w(c) - w(r2)) * w(e2)) as f32;
    if disc < 0.0 {
        return false;
    }
    let s = sqrt_f64((w(disc)) as f64) as f32;
    let mut t1 = ((w(s) - w(k)) / w(e2)) as f32;
    let mut t2 = ((-w(k) - w(s)) / w(e2)) as f32;
    if t2 < t1 {
        core::mem::swap(&mut t1, &mut t2);
    }
    if t1 >= 0.0 && t1 <= 1.0 {
        *t = t1;
        return true;
    }
    if t2 >= 0.0 && t2 <= 1.0 {
        *t = t2;
        return true;
    }
    false
}

#[inline(always)]
unsafe fn graph_points(g: *mut pf_graph) -> *mut pf_vis_node {
    (*g).points as *mut pf_vis_node
}

#[inline(always)]
unsafe fn seglist(j: usize) -> *mut avoid_seglist {
    (addr_of_mut!(avoid_seglists) as *mut avoid_seglist).add(j)
}

#[inline(always)]
unsafe fn corner_node(sl: *mut avoid_seglist, k: usize) -> *mut pf_vis_node {
    addr_of_mut!((*sl).corners[k].node)
}

#[inline(always)]
unsafe fn cell_result(i: i32) -> *mut pf_grid_cell {
    *(addr_of!(pf_grid_cell_results) as *const *mut pf_grid_cell).wrapping_offset(i as isize)
}

// ---- The unit, in its address order -----------------------------------------------------------------------------

/// 0x49d970
#[no_mangle]
pub unsafe extern "C" fn rs_pf_next_search_id() -> i32 {
    count(C_NEXT_SEARCH_ID);
    pf_search_id = pf_search_id.wrapping_add(1);
    pf_search_id
}

/// 0x49db20 the line through p perpendicular to s, intersected with s, clamped to its end points.
#[no_mangle]
pub unsafe extern "C" fn rs_seg2d_closest_point(p: *mut vector2, s: *const seg2d, out: *mut vector2) {
    count(C_CLOSEST_POINT);
    let (sa, sb) = ((*s).a, (*s).b);
    if nearly_equal(sa, sb) {
        *out = *sa;
        return;
    }
    let mut perp = vector2 {
        x: (w((*p).x) + (w((*sb).y) - w((*sa).y))) as f32,
        y: (w((*p).y) - (w((*sb).x) - w((*sa).x))) as f32,
    };
    let line = seg2d { a: p, b: &mut perp };
    rs_seg2d_line_intersect(s, &line, out, 0.0);
    if seg2d_param < 0.0 {
        *out = *(*s).a;
    } else if seg2d_param > 1.0 {
        *out = *(*s).b;
    }
}

/// 0x49dbe0 (out of range: open)
#[no_mangle]
pub unsafe extern "C" fn rs_pf_door_index_is_open(door: i32, fraction: f32) -> bool {
    count(C_DOOR_OPEN);
    if door >= 0 && door < rs_cb_num_doors() {
        return rs_cb_door_is_open(door, fraction);
    }
    true
}

/// The NaN `u` starts from (the Rust builds' defined value for the read the original leaves uninitialised; any NaN
/// fails the same comparisons). A payload no arithmetic produces, so an unwritten u can be told from a computed NaN.
const U_UNSET: u32 = 0x7fe5_a5a5;

/// 0x49dc20 tests the sweep against s.wall (once per search id); fills s.hit, s.t, s.hit_kind, s.hit_corner.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_sweep_test_wall(s: *mut pf_sweep) -> bool {
    count(C_SWEEP_TEST_WALL);
    let s = &mut *s;
    let wall = s.wall;
    if (*wall).search_id == s.search_id {
        return false;
    }
    (*wall).search_id = s.search_id;
    let mut a = *(*wall).seg.a;
    let mut b = *(*wall).seg.b;
    let mut dir = sub2(b, a);
    let len = vector2_normalize(&mut dir);
    let mut n = v2(dir.y, -dir.x);
    if (*wall).flags & PF_EDGE_SIDE != 0 {
        n = v2(-n.x, -n.y);
    }
    let mut kind = 2;
    if (*wall).flags & PF_EDGE_DOOR != 0 && rs_pf_door_index_is_open((*wall).door as i32, 0.4) {
        return false;
    }
    let fa = sub2(s.from, a);
    let rel = sub2(s.to, a);
    if dot2(fa, n) <= 0.0 {
        return false;
    }
    if w(rel.y) * w(n.y) + w(rel.x) * w(n.x) > w(0.03f32) {
        return false;
    }
    let off = scale2(0.03, n);
    let p = sub2(s.from, off);
    let q = sub2(s.to, off);
    let eps = 0.03f32 / len;
    let mut t: f32 = 0.0;
    let mut u: f32 = f32::from_bits(U_UNSET);
    let hit = rs_seg2d_intersect_params(&p, &q, &a, &b, &mut t, &mut u);
    if hit
        && w(u) >= w(eps) * -0.5
        && w(u) <= 1.0 + w(eps) * 0.5
        && t >= -0.001
        && t <= 1.001
    {
        kind = 0;
    } else {
        if u.to_bits() == U_UNSET {
            count(C_UNINIT_SWEEP_U);
        }
        let mut cp = vector2::default();
        let mut corner: *mut vector2 = null_mut();
        if w(u) >= w(eps) * -2.0
            && w(u) <= w(eps) * 2.0
            && s.last_corner != (*wall).seg.a
            && closest_point_on_segment(&a, &s.from, &s.to, &mut cp) < 0.0009
        {
            kind = 1;
            corner = &mut a;
        }
        if w(u) >= 1.0 - w(eps) * 2.0
            && w(u) <= w(eps) * 2.0 + 1.0
            && s.last_corner != (*wall).seg.b
            && closest_point_on_segment(&b, &s.from, &s.to, &mut cp) < 0.0009
        {
            kind = 1;
            corner = &mut b;
        }
        if kind == 1 {
            let mut tt: f32 = 0.0;
            let ok = segment_circle_intersect(&s.from, &s.to, corner, 0.03, &mut tt);
            if !ok {
                tt = 0.0;
            }
            let c = if ok && tt >= 1.0 { 1.0 } else if tt > 0.0 { tt } else { 0.0 };
            s.hit_kind = 1;
            s.hit = add2(scale2(c, sub2(s.to, s.from)), s.from);
            s.t = c;
            s.hit_corner = if u > 0.5 { (*wall).seg.b } else { (*wall).seg.a };
            return true;
        }
    }
    if kind == 0 {
        let c = if t < 1.0 {
            if t > 0.0 {
                t
            } else {
                0.0
            }
        } else {
            1.0
        };
        s.hit_kind = 0;
        s.hit = add2(scale2(c, sub2(s.to, s.from)), s.from);
        s.t = t;
        s.hit_corner = null_mut();
        return true;
    }
    false
}

/// 0x49e050 the unit normal of the wall's open side.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_wall_normal(wall: *const pf_edge, out: *mut vector2) {
    count(C_WALL_NORMAL);
    let a = *(*wall).seg.a;
    let b = *(*wall).seg.b;
    let mut d = sub2(b, a);
    vector2_normalize(&mut d);
    (*out).x = d.y;
    (*out).y = -d.x;
    if (*wall).flags & PF_EDGE_SIDE != 0 {
        (*out).x = -(*out).x;
        (*out).y = -(*out).y;
    }
}

/// 0x49e0c0
#[no_mangle]
pub unsafe extern "C" fn rs_pf_sweep_record_hit(
    s: *const pf_sweep,
    t: *mut f32,
    wall: *mut pf_edge,
    pt: *mut vector2,
    kind: *mut i32,
    corner: *mut *mut vector2,
) {
    count(C_SWEEP_RECORD_HIT);
    *t = (*s).t;
    *wall = *(*s).wall;
    *pt = (*s).hit;
    *kind = (*s).hit_kind;
    *corner = (*s).hit_corner;
}

/// 0x49e110 the nearest hit among the nav walls of the crossed grid cells, the obstacle outlines and the spline
/// walls; false when nothing is hit (best t still 99.9).
#[no_mangle]
pub unsafe extern "C" fn rs_pf_sweep_segment(s: *mut pf_sweep) -> bool {
    count(C_SWEEP_SEGMENT);
    let mut best_wall: pf_edge = zeroed();
    let mut best_t: f32 = 99.9;
    let mut best_kind: i32 = 2;
    let mut best_corner: *mut vector2 = null_mut();
    let mut best_hit = v2(0.0, 0.0);
    let size = (*s).size;
    let layer = (*s).layer;
    let n = rs_pf_cells_along_segment((*s).layer, (*s).size, &(*s).from, &(*s).to);
    let mut i = 0;
    while i < n {
        let cell = cell_result(i);
        let nw = (*cell).num_walls as i32;
        let mut k = 0;
        while k < nw {
            (*s).wall = *(*cell).walls.add(k as usize);
            if rs_pf_sweep_test_wall(s) && (*s).t.abs() < best_t.abs() {
                rs_pf_sweep_record_hit(s, &mut best_t, &mut best_wall, &mut best_hit, &mut best_kind, &mut best_corner);
            }
            k += 1;
        }
        i += 1;
    }

    let idx = size as isize * PF_MAX_LAYERS as isize + layer as isize;
    let mut found: i32 = 0;
    let obs = addr_of_mut!(avoid_obstacles) as *mut avoid_obstacle;
    let counts = addr_of!(crate::pfgeom::avoid_obstacle_counts) as *const i8;
    for j in 0..AVOID_NUM_OBSTACLES {
        if found == *counts.wrapping_offset(idx) as i32 {
            break;
        }
        let ob = obs.add(j);
        if (*ob).flags & 1 != 0 && (*ob).flags & 2 != 0 && (*ob).layer as i32 == layer && (*ob).size as i32 == size {
            if rs_cb_avoid_segment_hits_prim(ob, &(*s).from, &(*s).to, -0.1) {
                let pts = addr_of_mut!((*ob).points) as *mut vector2;
                let np = (*ob).num_points as i32;
                let mut prev = np - 1;
                let mut k = 0;
                while k < np {
                    // The C++ leaves w.door and w._pad0b unset; flags 0 means they are never read.
                    let mut wl = pf_edge {
                        seg: seg2d { a: pts.wrapping_offset(prev as isize), b: pts.wrapping_offset(k as isize) },
                        flags: 0,
                        door: 0,
                        _pad0b: 0,
                        search_id: 0,
                    };
                    prev = k;
                    (*s).wall = &mut wl;
                    if rs_pf_sweep_test_wall(s) && (*s).t.abs() < best_t.abs() {
                        rs_pf_sweep_record_hit(s, &mut best_t, &mut best_wall, &mut best_hit, &mut best_kind, &mut best_corner);
                    }
                    k += 1;
                }
            }
            found += 1;
        }
    }

    let spc = addr_of!(avoid_spline_point_counts) as *const i8;
    found = 0;
    let mut i = 0;
    while i < AVOID_NUM_SPLINES {
        if found == *spc.wrapping_offset(idx) as i32 {
            break;
        }
        let sp = rs_cb_avoid_spline_get(i);
        if !sp.is_null() {
            let mut k = 0;
            while k < (*sp).count as i32 {
                let pt = rs_cb_avoid_spline_point_get((*sp).points[k as usize] as i32);
                if !pt.is_null() && (*pt).size as i32 == size && (*pt).layer as i32 == layer {
                    (*pt).wall.search_id = 0;
                    found += 1;
                    (*s).wall = addr_of_mut!((*pt).wall);
                    if rs_pf_sweep_test_wall(s) && (*s).t.abs() < best_t.abs() {
                        rs_pf_sweep_record_hit(s, &mut best_t, &mut best_wall, &mut best_hit, &mut best_kind, &mut best_corner);
                    }
                }
                k += 1;
            }
        }
        i += 1;
    }

    if best_t == 99.9 {
        return false;
    }
    (*s).hit = best_hit;
    (*s).hit_wall = best_wall;
    (*s).last_corner = best_corner;
    (*s).hit_kind = best_kind;
    true
}

/// 0x49e470 sweeps the x / z move; on a hit slides the rest along the wall (or round the corner) and sweeps again.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_slide_move(from: *const vector3, to: *const vector3, out: *mut vector3, size: i32, layer: i32) -> bool {
    count(C_SLIDE_MOVE);
    let mut s: pf_sweep = zeroed();
    s.from = v2((*from).x, (*from).z);
    s.to = v2((*to).x, (*to).z);
    s.size = size;
    s.layer = layer;
    s.last_corner = null_mut();
    s.hit_corner = null_mut();
    s.search_id = rs_pf_next_search_id();
    if !rs_pf_sweep_segment(&mut s) {
        return false;
    }
    let mut n = vector2::default();
    if s.hit_kind == 0 {
        rs_pf_wall_normal(&s.hit_wall, &mut n);
    } else {
        n = sub2(s.hit, *s.last_corner);
        vector2_normalize(&mut n);
    }
    let d = sub2(s.to, s.hit);
    s.from = s.hit;
    let push = scale2(0.015, n);
    let proj = scale2(dot2(n, d), n);
    s.to = add2(sub2(add2(d, s.hit), proj), push);
    s.search_id = rs_pf_next_search_id();
    if !rs_pf_sweep_segment(&mut s) {
        (*out).x = s.to.x;
        (*out).y = (*from).y;
        (*out).z = s.to.y;
        return true;
    }
    (*out).x = s.hit.x;
    (*out).y = (*from).y;
    (*out).z = s.hit.y;
    true
}

/// 0x49e620 true when a closed door wall blocks the straight move (clipped to *max_len; the height term is to.y
/// itself, D15600).
#[no_mangle]
pub unsafe extern "C" fn rs_pf_check_direct_walk(from: *const vector3, to: *const vector3, layer: i32, size: i32, max_len: *const f32) -> bool {
    count(C_CHECK_DIRECT_WALK);
    let ll = (addr_of!(pf_layer_lists) as *const pf_layer_list).wrapping_offset(layer as isize);
    if (*ll).count == 0 {
        return false;
    }
    let mut end = *to;
    let d = vector3 { x: end.x - (*from).x, y: end.y, z: end.z - (*from).z };
    let len = v3_len(&d);
    if len > *max_len {
        let k = *max_len / len;
        let sd = vector3 { x: d.x * k, y: d.y * k, z: d.z * k };
        end = vector3 { x: (*from).x + sd.x, y: (*from).y + sd.y, z: (*from).z + sd.z };
    }
    let a = v2((*from).x, (*from).z);
    let b = v2(end.x, end.z);
    let n = rs_pf_cells_along_segment(layer, size, &a, &b);
    if n == 0 {
        return false;
    }
    let id = rs_pf_next_search_id();
    let mut i = 0;
    while i < n {
        let cell = cell_result(i);
        let nw = (*cell).num_walls as i32;
        let mut k = 0;
        while k < nw {
            let wl = *(*cell).walls.add(k as usize);
            k += 1;
            if (*wl).search_id == id {
                continue;
            }
            (*wl).search_id = id;
            if (*wl).flags & PF_EDGE_DOOR == 0 {
                continue;
            }
            let dir = v2(b.x - a.x, b.y - a.y);
            let (wa, wb) = (*(*wl).seg.a, *(*wl).seg.b);
            let mut nv = v2(wb.y - wa.y, -(wb.x - wa.x));
            if (*wl).flags & PF_EDGE_SIDE != 0 {
                nv = v2(-nv.x, -nv.y);
            }
            let mut tw: f32 = 0.0;
            let mut tm: f32 = 0.0;
            if w(nv.y) * w(dir.y) + w(nv.x) * w(dir.x) < 0.0
                && !rs_pf_door_index_is_open((*wl).door as i32, 0.4)
                && rs_seg2d_intersect_params((*wl).seg.a, (*wl).seg.b, &a, &b, &mut tw, &mut tm)
                && tm >= 0.0
                && tm <= 1.0
                && tw >= -0.01
                && w(tw) <= 1.01
            {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 0x49e8c0 pushes *pos 0.035 off the cell edges it is within 0.025 of (or onto the nearest edge when off the
/// mesh), repeating with the last two edges excluded; the height is kept. True when it moved the point.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_find_nearest_navigable_point(pos: *mut vector3, size: i32, layer: i32) -> bool {
    count(C_NEAREST_NAVIGABLE);
    let mut found = false;
    let mut best: f32 = 1e9;
    let mut p1 = vector3::default();
    let mut p2 = vector3::default();
    let mut best_edge: *mut pf_edge = null_mut();
    let mut prev: *mut pf_edge = null_mut();
    let y = (*pos).y;
    let mut last: *mut pf_edge = null_mut();
    let lim = w(0.025f32) * w(0.025f32);
    let mut again = !rs_pf_point_is_navigable(pos, size, layer);
    loop {
        let mut p = v2((*pos).x, (*pos).z);
        let mut c: *mut pf_cell = (*graph_at(size, layer)).cells;
        while !c.is_null() {
            let b = (*c).bounds;
            let in_x = w(b.max_x) + 1.0 > w((*pos).x) && w(b.min_x) - 1.0 < w((*pos).x);
            let in_z = w(b.max_y) + 1.0 > w((*pos).z) && w(b.min_y) - 1.0 < w((*pos).z);
            if (in_x && in_z) || again {
                let mut e = (*c).edges;
                let mut i = 0;
                while i < (*c).num_edges {
                    if e != last && e != prev {
                        let mut cp = vector2::default();
                        rs_seg2d_closest_point(&mut p, e as *const seg2d, &mut cp);
                        let dx = cp.x - p.x;
                        let dy = cp.y - p.y;
                        let d2 = (w(dy) * w(dy) + w(dx) * w(dx)) as f32;
                        let mut take = true;
                        if w(d2) < lim {
                            again = true;
                        } else if !again {
                            take = false;
                        }
                        if take && d2 < best {
                            best = d2;
                            best_edge = e;
                            let (ea, eb) = (*(*e).seg.a, *(*e).seg.b);
                            let mut nrm = vector3 { x: eb.y - ea.y, y: 0.0, z: ea.x - eb.x };
                            v3_normalize(&mut nrm);
                            let t = vector3 { x: cp.x, y: 0.0, z: cp.y };
                            let sn = vector3 { x: nrm.x * 0.035, y: nrm.y * 0.035, z: nrm.z * 0.035 };
                            *pos = if (*e).flags & PF_EDGE_SIDE != 0 {
                                vector3 { x: t.x - sn.x, y: t.y - sn.y, z: t.z - sn.z }
                            } else {
                                vector3 { x: t.x + sn.x, y: t.y + sn.y, z: t.z + sn.z }
                            };
                        }
                    }
                    i += 1;
                    e = e.wrapping_add(1);
                }
            }
            c = (*c).next;
        }
        if !again {
            break;
        }
        prev = last;
        last = best_edge;
        p2 = p1;
        again = false;
        found = true;
        best = 1e9;
        p1 = *pos;
    }
    if !rs_pf_point_is_navigable(pos, size, layer) && !last.is_null() && !prev.is_null() {
        let s = vector3 { x: p1.x + p2.x, y: p1.y + p2.y, z: p1.z + p2.z };
        *pos = vector3 { x: s.x * 0.5, y: s.y * 0.5, z: s.z * 0.5 };
    }
    (*pos).y = y;
    found
}

/// 0x49ecb0 the edge crossing nearest to `to` over the cells of the current graph the segment's box meets (the y
/// test is reversed, as in the binary); out = from + (to - from) * (t - 0.02).
#[no_mangle]
pub unsafe extern "C" fn rs_pf_find_cell_crossing(out: *mut vector2, from: *mut vector2, to: *mut vector2) -> bool {
    count(C_CELL_CROSSING);
    let mut found = false;
    let mut best: f32 = 1e9;
    let seg = seg2d { a: from, b: to };
    let mut c: *mut pf_cell = (*pf_cur_graph).cells;
    while !c.is_null() {
        let (min_x, max_x) = if (*from).x < (*to).x { ((*from).x, (*to).x) } else { ((*to).x, (*from).x) };
        let (min_y, max_y) = if (*from).y < (*to).y { ((*from).y, (*to).y) } else { ((*to).y, (*from).y) };
        let b = (*c).bounds;
        if min_x < b.max_x && max_x > b.min_x && min_y < b.min_y && max_y > b.max_y {
            let mut e = (*c).edges;
            let mut i = 0;
            while i < (*c).num_edges {
                let mut hit = vector2::default();
                if rs_seg2d_segment_intersect(&seg, e as *const seg2d, &mut hit) > 0 {
                    let dx = hit.x - (*to).x;
                    let dy = hit.y - (*to).y;
                    let d2 = (w(dy) * w(dy) + w(dx) * w(dx)) as f32;
                    if d2 < best {
                        seg2d_param = (w(seg2d_param) / w(seg2d_denom) - w(0.02f32)) as f32;
                        found = true;
                        (*out).x = ((w((*to).x) - w((*from).x)) * w(seg2d_param) + w((*from).x)) as f32;
                        (*out).y = ((w((*to).y) - w((*from).y)) * w(seg2d_param) + w((*from).y)) as f32;
                        best = d2;
                    }
                }
                i += 1;
                e = e.wrapping_add(1);
            }
        }
        c = (*c).next;
    }
    found
}

#[inline(always)]
unsafe fn layer_reachable(layer: i32, l: i32) -> bool {
    let links = *(addr_of!(pf_layer_links) as *const u32).wrapping_offset(layer as isize);
    links & (1u32 << l) != 0 || l == layer
}

#[inline(always)]
unsafe fn seglist_marks(sl: *const avoid_seglist, layer: i32) -> bool {
    (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).flags & AVOID_SEGLIST_OFF == 0 && (*sl).layer == layer && (*sl).size == pf_cur_size
}

/// 0x49ee80 grows a box round pt until enough nodes of the reachable layers are inside (PFN_IN_REACH), walk-tests
/// them (PFN_VISIBLE); repeats until `passes` are visible or more than 50 are in reach. Returns the visible count.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_mark_nodes_visible_from_point(pt: *const vector2, layer: i32, walk_flags: i32) -> i32 {
    count(C_MARK_VISIBLE);
    let mut passes: i32 = 3;
    let mut iter: i32 = 0;
    let mut min_x = (*pt).x - 5.0;
    let mut max_x = (*pt).x + 5.0;
    let mut max_y = (*pt).y + 5.0;
    let mut min_y = (*pt).y - 5.0;
    const CLEAR: u16 = !(PFN_VISIBLE | PFN_IN_REACH | PFN_LAYER_TESTED | PFN_WALK_TESTED);
    for l in 0..PF_MAX_LAYERS as i32 {
        let g = graph_at(pf_cur_size, l);
        let pts = graph_points(g);
        for i in 0..(*g).count.max(0) as usize {
            (*pts.add(i)).flags &= CLEAR;
        }
    }
    for j in 0..AVOID_NUM_SEGLISTS {
        let sl = seglist(j);
        if seglist_marks(sl, layer) {
            for k in 0..(*sl).num_corners.max(0) as usize {
                (*corner_node(sl, k)).flags &= CLEAR;
            }
        }
    }
    let mut in_reach: i32;
    let mut visible: i32;
    loop {
        loop {
            iter += 1;
            if iter & 0x10 != 0 {
                passes -= 1;
            }
            min_x -= 5.0;
            max_x += 5.0;
            max_y += 5.0;
            min_y -= 5.0;
            let mut considered: i32 = 0;
            in_reach = 0;
            for l in 0..PF_MAX_LAYERS as i32 {
                if !layer_reachable(layer, l) {
                    continue;
                }
                let g = graph_at(pf_cur_size, l);
                considered = considered.wrapping_add((*g).count);
                let pts = graph_points(g);
                let mut i = 0;
                while i < (*g).count {
                    let n = pts.add(i as usize);
                    i += 1;
                    let v = (*n).pos;
                    if (*v).x < min_x || (*v).x > max_x || (*v).y > max_y || (*v).y < min_y {
                        continue;
                    }
                    let mut ok: u8 = 1;
                    if l != layer {
                        if (*n).flags & PFN_LAYER_TESTED != 0 {
                            ok &= ((*n).flags as u32 >> 4) as u8;
                        } else {
                            let mut cur = *pt;
                            let seg = seg2d { a: &mut cur, b: v };
                            let mut cl = layer;
                            let mut hit = vector2::default();
                            let mut hl: i32 = 0;
                            while rs_pf_first_edge_crossing(&seg, cl, &mut hit, &mut hl) {
                                *seg.a = hit;
                                cl = hl;
                            }
                            if cl != l {
                                ok = 0;
                            }
                            (*n).flags |= PFN_LAYER_TESTED;
                        }
                    }
                    if ok != 0 {
                        (*n).flags |= PFN_IN_REACH;
                        in_reach += 1;
                    }
                }
            }
            for j in 0..AVOID_NUM_SEGLISTS {
                let sl = seglist(j);
                if seglist_marks(sl, layer) {
                    let mut k = 0;
                    while k < (*sl).num_corners as i32 {
                        let nd = corner_node(sl, k as usize);
                        k += 1;
                        let v = (*nd).pos;
                        if (*v).x < min_x || (*v).x > max_x || (*v).y > max_y || (*v).y < min_y {
                            continue;
                        }
                        (*nd).flags |= PFN_IN_REACH;
                        in_reach += 1;
                    }
                }
            }
            let max_reach = if considered > 12 { 12 } else { considered };
            if !(passes >= 0 && in_reach < max_reach) {
                break;
            }
        }
        visible = 0;
        for l in 0..PF_MAX_LAYERS as i32 {
            if !layer_reachable(layer, l) {
                continue;
            }
            let g = graph_at(pf_cur_size, l);
            let pts = graph_points(g);
            let mut i = 0;
            while i < (*g).count {
                let n = pts.add(i as usize);
                i += 1;
                if (*n).flags & PFN_IN_REACH != 0 {
                    if (*n).flags & PFN_WALK_TESTED == 0 {
                        if rs_pf_straight_walk_clear(pt, layer, (*n).pos, l, walk_flags) {
                            (*n).flags |= PFN_VISIBLE;
                        }
                        (*n).flags |= PFN_WALK_TESTED;
                    }
                    if (*n).flags & PFN_VISIBLE != 0 {
                        visible += 1;
                    }
                }
            }
        }
        for j in 0..AVOID_NUM_SEGLISTS {
            let sl = seglist(j);
            if seglist_marks(sl, layer) {
                let mut k = 0;
                while k < (*sl).num_corners as i32 {
                    let nd = corner_node(sl, k as usize);
                    k += 1;
                    if (*nd).flags & PFN_IN_REACH != 0 {
                        if (*nd).flags & PFN_WALK_TESTED == 0 {
                            if rs_pf_straight_walk_clear(pt, layer, (*nd).pos, (*sl).layer, walk_flags) {
                                (*nd).flags |= PFN_VISIBLE;
                            }
                            (*nd).flags |= PFN_WALK_TESTED;
                        }
                        if (*nd).flags & PFN_VISIBLE != 0 {
                            visible += 1;
                        }
                    }
                }
            }
        }
        if !(visible < passes && in_reach <= 50) {
            break;
        }
    }
    visible
}

/// For each graph node of the current size class (all layers).
#[inline(always)]
unsafe fn for_graph_nodes(mut f: impl FnMut(*mut pf_vis_node)) {
    for l in 0..PF_MAX_LAYERS as i32 {
        let g = graph_at(pf_cur_size, l);
        let pts = graph_points(g);
        let mut i = 0;
        while i < (*g).count {
            f(pts.add(i as usize));
            i += 1;
        }
    }
}

/// For each corner node of the used segment lists of the current size class (pf_compute_endpoint_visibility's
/// filter: no layer or OFF test; the corner count read once as a short).
#[inline(always)]
unsafe fn for_corner_nodes(mut f: impl FnMut(*mut pf_vis_node)) {
    for j in 0..AVOID_NUM_SEGLISTS {
        let sl = seglist(j);
        if (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).size == pf_cur_size {
            let n = (*sl).num_corners;
            let mut k: i32 = 0;
            while k < n as i32 {
                f(corner_node(sl, k as usize));
                k += 1;
            }
        }
    }
}

/// 0x49f340 PFN_VISIBLE from the start goes to PFN_FROM_START, from the end to PFN_FROM_GOAL.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_compute_endpoint_visibility(start: *const vector2, start_layer: i32, end: *const vector2, end_layer: i32) {
    count(C_ENDPOINT_VISIBILITY);
    rs_cb_timer_get(1000);
    if Precalc_vis_method != 0 {
        rs_cb_determine_point_visibility(start, start_layer);
        for_graph_nodes(|n| {
            if (*n).flags & PFN_VISIBLE != 0 {
                (*n).flags |= PFN_FROM_START;
            } else {
                (*n).flags &= !PFN_FROM_START;
            }
        });
        rs_cb_determine_point_visibility(end, end_layer);
        for_graph_nodes(|n| {
            if (*n).flags & PFN_VISIBLE != 0 {
                (*n).flags |= PFN_FROM_GOAL;
            } else {
                (*n).flags &= !PFN_FROM_GOAL;
            }
        });
    } else {
        for_graph_nodes(|n| (*n).flags &= 0xfe80);
        for_corner_nodes(|n| (*n).flags &= 0xfe80);
        rs_pf_mark_nodes_visible_from_point(start, start_layer, 3);
        let to_start = |n: *mut pf_vis_node| {
            if (*n).flags & PFN_VISIBLE != 0 {
                (*n).flags |= PFN_FROM_START;
            }
            (*n).flags &= !PFN_VISIBLE;
        };
        for_graph_nodes(to_start);
        for_corner_nodes(to_start);
        rs_pf_mark_nodes_visible_from_point(end, end_layer, 3);
        let to_goal = |n: *mut pf_vis_node| {
            if (*n).flags & PFN_VISIBLE != 0 {
                (*n).flags |= PFN_FROM_GOAL;
            }
        };
        for_graph_nodes(to_goal);
        for_corner_nodes(to_goal);
    }
    rs_cb_timer_get(1000);
}

#[inline(always)]
fn xz(v: &vector3) -> vector2 {
    v2(v.x, v.z)
}

/// 0x49f650 drops leading nodes the start sees past, the first node of each inner layer change, and (paths of 3 or
/// more) nodes before the goal while the goal is walkable from further back (last 32 nodes); flag 2 stops both walks.
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_smooth(path: *mut ai_path, start: *const vector3, start_layer: i32) -> *mut ai_path {
    count(C_PATH_SMOOTH);
    let mut path = path;
    if path.is_null() {
        return null_mut();
    }
    let from = xz(&*start);
    while !(*path).next.is_null() && (*path).flags & 2 == 0 {
        let to = xz(&(*(*path).next).pos);
        if !rs_pf_straight_walk_clear(&from, start_layer, &to, (*(*path).next).layer, 7) {
            break;
        }
        let n = path;
        path = (*path).next;
        rs_ai_path_free_node(n);
    }
    let mut layer: i32 = -1;
    let mut prev: *mut ai_path = null_mut();
    let mut n = path;
    loop {
        if layer == -1 || (*n).layer == layer {
            layer = (*n).layer;
        } else if !(*n).next.is_null() {
            (*prev).next = (*n).next;
            layer = (*n).layer;
            rs_ai_path_free_node(n);
            n = (*prev).next;
        }
        prev = n;
        n = (*n).next;
        if n.is_null() {
            break;
        }
    }
    let mut cnt: i32 = 0;
    n = path;
    while !n.is_null() {
        cnt += 1;
        n = (*n).next;
    }
    if cnt <= 2 {
        return path;
    }
    let num = if cnt > 32 { 32 } else { cnt };
    let mut nodes: [*mut ai_path; 32] = [null_mut(); 32];
    let mut i = num - cnt;
    n = path;
    while !n.is_null() {
        if i >= 0 {
            nodes[(num - 1 - i) as usize] = n;
        }
        n = (*n).next;
        i += 1;
    }
    let from = xz(&(*nodes[0]).pos);
    let mut i = 2;
    while i < num {
        if (*nodes[(i - 1) as usize]).flags & 2 != 0 {
            break;
        }
        let to = xz(&(*nodes[i as usize]).pos);
        if !rs_pf_straight_walk_clear(&to, (*nodes[i as usize]).layer, &from, (*nodes[0]).layer, 7) {
            break;
        }
        (*nodes[i as usize]).next = nodes[0];
        rs_ai_path_free_node(nodes[(i - 1) as usize]);
        i += 1;
    }
    path
}

/// The goal nodes of the running search (their flags / layer are the values the original leaves uninitialised):
/// pf_add_avoidance_nodes counts its reads of them. Null outside pf_graph_search.
static mut GOAL_ENTRY: *const pf_vis_node = core::ptr::null();
static mut GOAL_NODE: *const pf_vis_node = core::ptr::null();

/// 0x49f810 for a search edge on one layer: the avoidance polygons of its layer / size whose bounds meet it either
/// block it (door-type lists, unless an end has PFN_SKIP_DOOR_LISTS) or add the cost of going round their obstacles.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_add_avoidance_nodes(s: *mut pf_search_seg) -> bool {
    count(C_AVOIDANCE_NODES);
    let (a, b) = ((*s).a, (*s).b);
    (*s).blocked = false;
    (*s).cost = 0.0;
    if a as *const _ == GOAL_NODE || b as *const _ == GOAL_NODE {
        count(C_UNINIT_GOAL); // goal_node.layer
    }
    if (*a).layer != (*b).layer {
        return false;
    }
    if a as *const _ == GOAL_ENTRY || b as *const _ == GOAL_ENTRY || a as *const _ == GOAL_NODE || b as *const _ == GOAL_NODE {
        count(C_UNINIT_GOAL); // the flags below
    }
    let mut have_rect = false;
    let mut r = rect2d { max_y: 0.0, min_y: f32::MAX, min_x: 0.0, max_x: 0.0 };
    let any = !((*a).flags & PFN_SKIP_DOOR_LISTS != 0 || (*b).flags & PFN_SKIP_DOOR_LISTS != 0);
    let mut prim: avoid_prim = zeroed();
    for j in 0..AVOID_NUM_SEGLISTS {
        let sl = seglist(j);
        if (*sl).flags & AVOID_SEGLIST_USED == 0 {
            continue;
        }
        let door = (*sl).flags & AVOID_SEGLIST_DOOR != 0;
        if !any && door {
            continue;
        }
        if (*sl).layer != (*a).layer as i32 || (*sl).size != (*s).size {
            continue;
        }
        if !have_rect {
            let (pa, pb) = ((*a).pos, (*b).pos);
            r.min_y = (*pa).y;
            r.max_y = (*pa).y;
            r.min_x = (*pa).x;
            r.max_x = (*pa).x;
            r.min_y = float_min(r.min_y, (*pb).y);
            r.max_y = float_max(r.max_y, (*pb).y);
            r.min_x = float_min(r.min_x, (*pb).x);
            r.max_x = float_max(r.max_x, (*pb).x);
            have_rect = true;
        }
        let poly = rs_cb_avoid_poly_get(sl);
        if !rs_cb_rect2d_overlap(&r, addr_of!((*poly).bounds)) {
            continue;
        }
        rs_cb_avoid_prim_from_segment(&mut prim, (*a).pos, (*b).pos);
        let obs = addr_of_mut!(avoid_obstacles) as *mut avoid_obstacle;
        let mut k = 0;
        while k < (*poly).count as i32 {
            let ob = obs.wrapping_offset((*poly).obstacles[k as usize] as isize);
            if door {
                if rs_cb_avoid_prim_overlap(ob, &prim, 0.0) {
                    (*s).blocked = true;
                    return true;
                }
            } else {
                (*s).cost += rs_cb_avoid_poly_add_search_nodes(&prim, ob);
            }
            k += 1;
        }
    }
    (*s).cost != 0.0
}

/// (float)sqrt(dx * dx + dy * dy) of two floats.
#[inline(always)]
fn dist2(dx: f32, dy: f32) -> f32 {
    sqrt_f64((w(dx) * w(dx) + w(dy) * w(dy)) as f64) as f32
}

/// 0x49fa70 A* over the visibility graph of the size class, from a local start node linked to the nodes it sees
/// (PFN_FROM_START, up to 100) to a local goal reached through the nodes that see the goal (PFN_FROM_GOAL) and the
/// avoidance corners. On a full node pool it frees NULL and leaks the partial path, as the binary does.
#[no_mangle]
pub unsafe extern "C" fn rs_pf_graph_search(from: *const vector3, from_layer: i32, to: *mut vector3, to_layer: i32, size: i32, cost_bias: f32) -> *mut ai_path {
    count(C_GRAPH_SEARCH);
    let r = graph_search(from, from_layer, to, to_layer, size, cost_bias);
    GOAL_ENTRY = core::ptr::null();
    GOAL_NODE = core::ptr::null();
    r
}

unsafe fn graph_search(from: *const vector3, from_layer: i32, to: *mut vector3, to_layer: i32, size: i32, cost_bias: f32) -> *mut ai_path {
    let mut to_layer = to_layer;
    rs_pf_select_graph(size, from_layer);
    let mut start = v2((*from).x, (*from).z);
    let mut goal = v2((*to).x, (*to).z);
    pf_search_insertions = 0;
    pf_search_iterations = 0;
    let start_cell: *mut pf_bsp = rs_pf_bsp_find_cell(from, from_layer);
    let mut end_cell: *mut pf_bsp = rs_pf_bsp_find_cell(to, to_layer);
    if end_cell.is_null() {
        if start_cell.is_null() {
            return null_mut();
        }
        let mut pt = vector2::default();
        if !rs_pf_find_cell_crossing(&mut pt, &mut start, &mut goal) {
            return null_mut();
        }
        goal = pt;
        (*to).x = pt.x;
        (*to).z = pt.y;
        end_cell = rs_pf_bsp_find_cell(to, to_layer);
        if end_cell.is_null() {
            return null_mut();
        }
    }
    let mut found_layer: i32 = -1;
    let links = *(addr_of!(pf_layer_links) as *const u32).wrapping_offset(to_layer as isize);
    for l in 0..PF_MAX_LAYERS as i32 {
        if links & (1u32 << l) != 0 && rs_pf_point_is_navigable(to, size, l) {
            found_layer = l;
            break;
        }
    }
    rs_pf_select_graph(size, from_layer);
    if found_layer != -1 {
        to_layer = rs_pf_layer_from_edges(found_layer, to_layer, to);
    }
    let mut path = rs_ai_path_node_create_b(to, to_layer, null_mut());
    if path.is_null() {
        return null_mut();
    }
    (*path).cost = -cost_bias;

    let mut start_node: pf_vis_node = zeroed();
    let mut goal_entry: pf_vis_node = zeroed();
    let mut goal_node: pf_vis_node = zeroed();
    let mut start_links: [*mut pf_vis_node; 100] = [null_mut(); 100];
    let sn: *mut pf_vis_node = &mut start_node;
    let ge: *mut pf_vis_node = &mut goal_entry;
    let gn: *mut pf_vis_node = &mut goal_node;
    let mut goal_link: *mut pf_vis_node = gn;
    let start_p: *mut vector2 = &mut start;
    let goal_p: *mut vector2 = &mut goal;
    (*sn).pos = start_p;
    (*gn).pos = goal_p;
    let walk = if start_cell == end_cell {
        let w2 = rs_pf_straight_walk_clear(start_p, from_layer, goal_p, to_layer, 2);
        if w2 && rs_pf_straight_walk_clear(start_p, from_layer, goal_p, to_layer, 4) {
            return path;
        }
        w2
    } else {
        let w3 = rs_pf_straight_walk_clear(start_p, from_layer, goal_p, to_layer, 3);
        if w3 && rs_pf_straight_walk_clear(start_p, from_layer, goal_p, to_layer, 4) {
            return path;
        }
        w3
    };
    rs_pf_compute_endpoint_visibility(start_p, from_layer, goal_p, to_layer);
    for_graph_nodes(|n| (*n).parent = null_mut());
    for j in 0..AVOID_NUM_SEGLISTS {
        let sl = seglist(j);
        if (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).size == size {
            for k in 0..(*sl).num_corners.max(0) as usize {
                (*corner_node(sl, k)).parent = null_mut();
            }
        }
    }

    (*sn).parent = sn;
    (*ge).pos = goal_p;
    (*ge).links = &mut goal_link;
    let dx = (*to).x - (*from).x;
    let dy = (*to).z - (*from).z;
    (*sn).f = dist2(dx, dy);
    (*sn).next_open = null_mut();
    (*sn).g = 0.0;
    (*sn).flags = 0;
    (*sn).layer = from_layer as i16;
    (*gn).parent = null_mut();
    (*gn).num_links = 0;
    (*ge).parent = null_mut();
    (*ge).num_links = 1;
    (*ge).layer = to_layer as i16;
    // The Rust builds' defined values for the fields the original never stores (game/pathfinding.cpp, RUST_PATHFINDING).
    (*ge).flags = 0;
    (*gn).flags = 0;
    (*gn).layer = -1;
    GOAL_ENTRY = ge;
    GOAL_NODE = gn;
    (*sn).num_links = 0;
    (*sn).links = start_links.as_mut_ptr();
    if walk {
        *(*sn).links = ge; // through the pointer taken above, not the array (no second borrow)
        (*sn).num_links = 1;
    }
    for_graph_nodes(|n| {
        if (*n).flags & PFN_FROM_START != 0 && (*sn).num_links < 100 {
            *(*sn).links.add((*sn).num_links as usize) = n;
            (*sn).num_links += 1;
        }
    });
    for j in 0..AVOID_NUM_SEGLISTS {
        let sl = seglist(j);
        if (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).layer == from_layer && (*sl).size == size {
            let mut k = 0;
            while k < (*sl).num_corners as i32 {
                let nd = corner_node(sl, k as usize);
                if (*nd).flags & PFN_FROM_START != 0 && (*sn).num_links < 100 {
                    *(*sn).links.add((*sn).num_links as usize) = nd;
                    (*sn).num_links += 1;
                }
                k += 1;
            }
        }
    }

    let starts = addr_of_mut!(pf_search_start_nodes) as *mut *mut pf_vis_node;
    let mut cur = sn;
    while !cur.is_null() {
        pf_search_iterations = pf_search_iterations.wrapping_add(1);
        if cur == gn {
            let mut p = (*cur).parent;
            if p.is_null() {
                rs_ai_path_free(path);
                return null_mut();
            }
            while p != sn {
                path = rs_ai_path_node_create((*p).pos, (*p).layer as i32, path);
                if path.is_null() {
                    rs_ai_path_free(path);
                    return null_mut();
                }
                p = (*p).parent;
            }
            return path;
        }
        pf_search_start_count = 0;
        if cur == ge {
            count(C_UNINIT_GOAL); // goal_entry.flags
        }
        if (*cur).flags & PFN_FROM_GOAL != 0 {
            *starts = ge;
            pf_search_start_count = 1;
        }
        for j in 0..AVOID_NUM_SEGLISTS {
            let sl = seglist(j);
            if (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).layer == (*cur).layer as i32 && (*sl).size == size {
                let mut k = 0;
                while k < (*sl).num_corners as i32 {
                    let c = corner_node(sl, k as usize);
                    let mut jj = 0;
                    while jj < (*c).num_links as i32 {
                        if *(*c).links.add(jj as usize) == cur {
                            if pf_search_start_count < 10 {
                                *starts.add(pf_search_start_count as usize) = c;
                                pf_search_start_count += 1;
                            }
                            break;
                        }
                        jj += 1;
                    }
                    k += 1;
                }
            }
        }
        let nl = (*cur).num_links as i32;
        let mut k = 0;
        while k < nl + pf_search_start_count {
            let nb = if k < nl { *(*cur).links.add(k as usize) } else { *starts.add((k - nl) as usize) };
            k += 1;
            let pt = *(*nb).pos;
            let dx = (*(*cur).pos).x - pt.x;
            let dy = (*(*cur).pos).y - pt.y;
            let mut cost = dist2(dx, dy) + (*cur).g;
            if cur != nb {
                let mut seg = pf_search_seg { a: cur, b: nb, blocked: false, size, cost: 0.0 };
                if rs_pf_add_avoidance_nodes(&mut seg) {
                    if seg.blocked {
                        continue;
                    }
                    cost += seg.cost;
                }
            }
            if !(*nb).parent.is_null() {
                if cost < (*nb).g {
                    let mut p = cur;
                    while !(*p).next_open.is_null() && (*p).next_open != nb {
                        p = (*p).next_open;
                    }
                    if !(*p).next_open.is_null() {
                        (*p).next_open = (*(*p).next_open).next_open;
                    }
                    (*nb).parent = null_mut();
                }
                if !(*nb).parent.is_null() {
                    continue;
                }
            }
            (*nb).parent = cur;
            (*nb).g = cost;
            let dx = pt.x - (*to).x;
            let dy = pt.y - (*to).z;
            cost += dist2(dx, dy);
            (*nb).f = cost;
            let mut p = cur;
            while !(*p).next_open.is_null() && (*(*p).next_open).f < cost {
                p = (*p).next_open;
            }
            pf_search_insertions = pf_search_insertions.wrapping_add(1);
            (*nb).next_open = (*p).next_open;
            (*p).next_open = nb;
            if pf_debug_mode == 7 {
                rs_cb_pf_debug_search_step(start.x, start.y, goal.x, goal.y, nb, cur, 0, 1e9);
            }
        }
        cur = (*cur).next_open;
    }
    rs_ai_path_free(path);
    null_mut()
}

/// 0x4a01d0 searches, smooths without Precalc_vis_method, stores each node's normalised x / z step.
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_find(from: *const vector3, from_layer: i32, to: *mut vector3, to_layer: i32, size: i32, cost_bias: f32) -> *mut ai_path {
    count(C_PATH_FIND);
    rs_cb_timer_get(1000);
    let mut path = rs_pf_graph_search(from, from_layer, to, to_layer, size, cost_bias);
    if Precalc_vis_method == 0 {
        path = rs_ai_path_smooth(path, from, from_layer);
    }
    let mut prev = *from;
    let mut n = path;
    while !n.is_null() {
        let p = (*n).pos;
        (*n).dir = vector3 { x: p.x - prev.x, y: p.y - prev.y, z: p.z - prev.z };
        (*n).dir.y = 0.0;
        v3_normalize_safe(&mut (*n).dir);
        prev = p;
        n = (*n).next;
    }
    rs_cb_timer_get(1000);
    path
}

/// 0x4a02d0 (the "out of nodes" message is formatted into string_buffer, not shown)
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_alloc_node() -> *mut ai_path {
    count(C_ALLOC_NODE);
    if ai_path_free_list.is_null() {
        rs_cb_path_pool_empty();
        return null_mut();
    }
    let n = ai_path_free_list;
    ai_path_free_list = (*ai_path_free_list).next;
    (*n).next = null_mut();
    ai_path_used = ai_path_used.wrapping_add(1);
    if ai_path_used > ai_path_peak_used {
        ai_path_peak_used = ai_path_used;
    }
    n
}

/// 0x4a0330 (pos by value in C++; a pointer to the caller's copy here)
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_node_create_b(pos: *const vector3, layer: i32, next: *mut ai_path) -> *mut ai_path {
    count(C_NODE_CREATE_B);
    let pos = *pos;
    let n = rs_ai_path_alloc_node();
    if n.is_null() {
        return null_mut();
    }
    (*n).layer = layer;
    (*n).pos.x = pos.x;
    (*n).cost = 0.0;
    (*n).pos.y = pos.y;
    (*n).pos.z = pos.z;
    (*n).next = next;
    (*n).flags = 0;
    if !next.is_null() {
        let d = vector3 { x: (*next).pos.x - pos.x, y: 0.0, z: (*next).pos.z - pos.z };
        (*n).cost = (w((*n).cost) + (w(v3_length_quick(&d)) + w((*next).cost))) as f32;
    }
    n
}

/// 0x4a03c0 (pos by value in C++; a pointer to the caller's copy here) like node_create_b from an x / z point; pos.y is not written (the pool's stale value stays, as in the
/// binary).
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_node_create(pos: *const vector2, layer: i32, next: *mut ai_path) -> *mut ai_path {
    count(C_NODE_CREATE);
    let pos = *pos;
    let n = rs_ai_path_alloc_node();
    if n.is_null() {
        return null_mut();
    }
    (*n).layer = layer;
    (*n).next = next;
    (*n).cost = 0.0;
    (*n).flags = 0;
    (*n).pos.x = pos.x;
    (*n).pos.z = pos.y;
    if !next.is_null() {
        let d = vector3 { x: (*next).pos.x - pos.x, y: 0.0, z: (*next).pos.z - pos.y };
        (*n).cost = (w((*n).cost) + (w(v3_length_quick(&d)) + w((*next).cost))) as f32;
    }
    n
}

/// 0x4a0440
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_free_node(node: *mut ai_path) {
    count(C_FREE_NODE);
    (*node).next = ai_path_free_list;
    ai_path_free_list = node;
    ai_path_used = ai_path_used.wrapping_sub(1);
}

/// 0x4a0460
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_pop_node(node: *mut ai_path) -> *mut ai_path {
    count(C_POP_NODE);
    if node.is_null() {
        return null_mut();
    }
    let next = (*node).next;
    rs_ai_path_free_node(node);
    next
}

/// 0x4a0480
#[no_mangle]
pub unsafe extern "C" fn rs_ai_path_free(path: *mut ai_path) {
    count(C_PATH_FREE);
    let mut path = path;
    while !path.is_null() {
        let next = (*path).next;
        rs_ai_path_free_node(path);
        path = next;
    }
}

/// 0x4a04a0 (the pointer difference truncated to int)
#[no_mangle]
pub unsafe extern "C" fn rs_pf_node_index(node: *const vector2) -> i32 {
    count(C_NODE_INDEX);
    (node as isize).wrapping_sub(pf_nodes as isize).wrapping_div(size_of::<vector2>() as isize) as i32
}

// ---- cargo test: stand-ins for the C++ globals and shims ------------------------------------------------------------

#[cfg(test)]
#[allow(static_mut_refs)]
mod test_env {
    use super::*;
    pub static mut pf_layer_links: [u32; PF_MAX_LAYERS] = [0; PF_MAX_LAYERS];
    pub static mut pf_search_start_nodes: [*mut pf_vis_node; 10] = [null_mut(); 10];
    pub static mut ai_path_free_list: *mut ai_path = null_mut();
    pub static mut ai_path_peak_used: i32 = 0;
    pub static mut pf_search_iterations: i32 = 0;
    pub static mut ai_path_used: i32 = 0;
    pub static mut ai_path_nodes: [ai_path; AI_PATH_MAX_NODES] = unsafe { zeroed() };
    pub static mut pf_search_insertions: i32 = 0;
    pub static mut pf_search_start_count: i32 = 0;
    pub static mut Precalc_vis_method: u8 = 0;
    pub static mut pf_search_id: i32 = 0;
    pub static mut pf_layer_lists: [pf_layer_list; PF_MAX_LAYERS] = unsafe { zeroed() };
    pub static mut pf_nodes: *mut vector2 = null_mut();
    pub static mut avoid_seglists: [avoid_seglist; AVOID_NUM_SEGLISTS] = unsafe { zeroed() };
    pub static mut avoid_spline_point_counts: [i8; PF_NUM_SIZES * PF_MAX_LAYERS] = [0; 60];
    pub static mut pf_debug_mode: i32 = 1;
    pub static mut POOL_EMPTY_CALLS: u32 = 0;
    pub unsafe fn rs_cb_num_doors() -> i32 {
        0
    }
    pub unsafe fn rs_cb_door_is_open(_: i32, _: f32) -> bool {
        true
    }
    pub unsafe fn rs_cb_avoid_segment_hits_prim(_: *const avoid_obstacle, _: *const vector2, _: *const vector2, _: f32) -> bool {
        false
    }
    pub unsafe fn rs_cb_avoid_spline_get(_: i32) -> *mut avoid_spline {
        null_mut()
    }
    pub unsafe fn rs_cb_avoid_spline_point_get(_: i32) -> *mut avoid_spline_point {
        null_mut()
    }
    pub unsafe fn rs_cb_avoid_poly_get(_: *mut avoid_seglist) -> *mut avoid_poly {
        null_mut()
    }
    pub unsafe fn rs_cb_rect2d_overlap(_: *const rect2d, _: *const rect2d) -> bool {
        false
    }
    pub unsafe fn rs_cb_avoid_prim_from_segment(_: *mut avoid_prim, _: *const vector2, _: *const vector2) {}
    pub unsafe fn rs_cb_avoid_prim_overlap(_: *const avoid_obstacle, _: *const avoid_prim, _: f32) -> bool {
        false
    }
    pub unsafe fn rs_cb_avoid_poly_add_search_nodes(_: *const avoid_prim, _: *const avoid_obstacle) -> f32 {
        0.0
    }
    pub unsafe fn rs_cb_determine_point_visibility(_: *const vector2, _: i32) {}
    pub unsafe fn rs_cb_pf_debug_search_step(_: f32, _: f32, _: f32, _: f32, _: *mut pf_vis_node, _: *mut pf_vis_node, _: i32, _: f32) {}
    pub unsafe fn rs_cb_timer_get(_: i32) -> i32 {
        0
    }
    pub unsafe fn rs_cb_path_pool_empty() {
        POOL_EMPTY_CALLS += 1;
    }
}

#[cfg(test)]
mod tests;
