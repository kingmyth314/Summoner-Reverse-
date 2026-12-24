//! Round 4 of the parallel Rust port (2026-12-15): game/unnamed_avoidance_0x4a6710.cpp (Sum.exe 0x4a6710-0x4aa77f),
//! the obstacle avoidance: the avoidance areas ("AA") and their obstacle primitives (a box or an octagon per size
//! class), the overlap tests, the merged avoidance polygons, their segment lists clipped against the nav walls (the
//! corners join the A* graph), the link blocks, the avoidance splines and the "avoidance" console command.
//! src/rust/notes/avoidance.md has the pre-port check, the ledger and the traps.
//!
//! Each `rs_avoidance_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), as read in the clang x64 assembly of the unit (2026-12-15):
//! - every float expression of more than one operation is evaluated in double and rounded to float at a store, a
//!   float argument, a cast or a return (`w` below widens);
//! - `fabs(expr)` takes the unrounded double (the double overload: the expression's evaluation type), `fabsf(expr)`
//!   rounds its argument to float first (avoid_circle_contains_point);
//! - `asin(s)` of a float `s` is `asinf`; `sin(ang * 0.5f)` is the double `sin` of the double product;
//! - vector2's inline members round per component: `a - b`, `a + b`, `s * v`, the (x, y) constructor; `dot` returns a
//!   rounded float; `len`, `len_sq`, `normalize`, `negate` are out of line (the vector unit) and called through shims;
//! - `p - base` of two record pointers is clang's exact division (shift by the power of two, multiply by the odd
//!   factor's inverse modulo 2^64), as `exact_index` computes it, so a pointer that is not at a record boundary gives
//!   the same (wrong) index as the C++;
//! - x87's NaN behaviour of the original's comparisons is not the 64-bit build's: both are IEEE (`ucomiss`).
//!
//! Raw pointer arithmetic throughout, no Rust bounds checks: an index the C++ takes out of range reaches the same
//! memory here. Where the C++ would overrun one of its own stack arrays (undefined: avoid_area_rebuild's `others[3]`,
//! avoid_clip_segments' `hits[98]`, avoid_merge_shared_segments' `refs[40]` / `done[40]`), the Rust's array is larger
//! and the event is counted (the C_EV_* slots after the functions), as are other reads of undefined memory.
//!
//! All data stays C++'s (every avoid_* table and counter, avoidance_enabled and the other three switches), reached by
//! plain names, as are pf_cur_size, pf_grid_cell_results and the console globals. Calls out of the unit go through
//! the `extern "C"` shims `avoidance_cb_*` (src/decomp/modern/rust_avoidance.cpp); the C runtime's printf, puts, qsort,
//! memset, memcpy, strcat, _stricmp, sprintf, asinf and sin are called directly (the CRT symbols the C++ calls).
//! Calls between the unit's functions are plain Rust calls, counted.
//!
//! `cargo test` builds only the arithmetic below (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]

/// The arithmetic of the unit that is worth a host test.
pub mod maths {
    /// The inverse of an odd number modulo 2^64 (Newton's iteration).
    pub const fn inverse_odd(m: u64) -> u64 {
        let mut x: u64 = m; // correct to 3 bits for odd m
        let mut i = 0;
        while i < 6 {
            x = x.wrapping_mul(2u64.wrapping_sub(m.wrapping_mul(x)));
            i += 1;
        }
        x
    }
    /// `p - base` for records of `size` bytes, as clang computes a pointer difference (exact division: shift by the
    /// power of two of `size`, then multiply by the inverse of its odd factor).
    #[inline(always)]
    pub fn exact_index(p: usize, base: usize, size: usize) -> i64 {
        let tz = size.trailing_zeros();
        let odd = (size >> tz) as u64;
        let d = (p as i64).wrapping_sub(base as i64) >> tz;
        d.wrapping_mul(inverse_odd(odd) as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn exact() {
        for m in [1u64, 3, 17, 21, 69, 485] {
            assert_eq!(m.wrapping_mul(inverse_odd(m)), 1);
        }
        assert_eq!(exact_index(0x1000 + 3 * 0x88, 0x1000, 0x88), 3);
        assert_eq!(exact_index(0x1000 + 5 * 3880, 0x1000, 3880), 5);
        assert_eq!(exact_index(0x1000, 0x1000 + 168, 168), -1);
        assert_eq!(exact_index(0x1000 + 13 * 276, 0x1000, 276), 13);
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::exact_index;
    use core::ffi::{c_char, c_int, c_void};
    use core::mem::{offset_of, size_of, zeroed};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The C++ layouts (64-bit; the same numbers are static_asserts in engine/rust/avoidance_rust.h) ----------

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector2 {
        pub x: f32,
        pub y: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct vector3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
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
    pub struct pf_edge {
        pub a: *mut vector2,
        pub b: *mut vector2,
        pub flags: u16,
        pub door: u8,
        pub _pad0b: u8,
        pub search_id: i32,
    }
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
    pub struct pf_grid_cell {
        pub _unk00: i32,
        pub num_walls: u16,
        pub _pad06: u16,
        pub walls: *mut *mut pf_edge,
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
    pub type avoid_prim = avoid_obstacle;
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
    pub struct avoid_seg_ref {
        pub a: i16,
        pub b: i16,
        pub wall: *mut pf_edge,
        pub side: i32,
        pub normal: vector2,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct avoid_link_block {
        pub links: [*mut pf_vis_node; 20],
        pub flags: u32,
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
        pub segs: [avoid_seg_ref; 30],
        pub corners: [avoid_corner; 30],
        pub bounds: rect2d,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct avoid_area {
        pub flags: i16,
        pub count: i16,
        pub obstacles: [i8; 4],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct avoid_area_desc {
        pub _unk00: i32,
        pub shape: i32,
        pub cx: f32,
        pub cz: f32,
        pub ax: f32,
        pub az: f32,
        pub bx: f32,
        pub bz: f32,
        pub extent_a: f32,
        pub extent_b: f32,
        pub _unk28: f32,
        pub owner: i32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct avoid_spline_def {
        pub count: i32,
        pub cell_x: [i32; 8],
        pub cell_y: [i32; 8],
        pub p0: [vector2; 8],
        pub p1: [vector2; 8],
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
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct avoid_seg_ref_entry {
        pub t: f32,
        pub list: *mut avoid_seglist,
        pub index: i32,
    }
    /// avoid_clip_segments' stack record (8 bytes in the original, 16 here).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct avoid_clip_hit {
        t: f32,
        wall: *mut pf_edge,
    }

    const _: () = {
        assert!(size_of::<avoid_obstacle>() == 0x88 && offset_of!(avoid_obstacle, half_a) == 0x30);
        assert!(offset_of!(avoid_obstacle, points) == 0x38 && offset_of!(avoid_obstacle, bounds) == 0x78);
        assert!(size_of::<avoid_poly>() == 276 && offset_of!(avoid_poly, size) == 16 && offset_of!(avoid_poly, points) == 20);
        assert!(offset_of!(avoid_poly, bounds) == 260);
        assert!(size_of::<avoid_seg_ref>() == 32 && offset_of!(avoid_seg_ref, wall) == 8 && offset_of!(avoid_seg_ref, side) == 16);
        assert!(offset_of!(avoid_seg_ref, normal) == 20);
        assert!(size_of::<pf_vis_node>() == 64 && offset_of!(pf_vis_node, flags) == 8 && offset_of!(pf_vis_node, links) == 16);
        assert!(size_of::<avoid_corner>() == 96 && offset_of!(avoid_corner, node) == 24 && offset_of!(avoid_corner, offset_state) == 88);
        assert!(size_of::<avoid_seglist>() == 3880 && offset_of!(avoid_seglist, segs) == 24);
        assert!(offset_of!(avoid_seglist, corners) == 984 && offset_of!(avoid_seglist, bounds) == 3864);
        assert!(size_of::<avoid_link_block>() == 168 && offset_of!(avoid_link_block, flags) == 160);
        assert!(size_of::<pf_edge>() == 24 && offset_of!(pf_edge, flags) == 16 && offset_of!(pf_edge, _pad0b) == 19);
        assert!(offset_of!(pf_edge, search_id) == 20);
        assert!(size_of::<avoid_spline_point>() == 48 && offset_of!(avoid_spline_point, wall) == 8);
        assert!(offset_of!(avoid_spline_point, p0) == 32 && offset_of!(avoid_spline_point, p1) == 40);
        assert!(size_of::<avoid_spline>() == 12 && size_of::<avoid_area>() == 8 && size_of::<avoid_area_desc>() == 0x30);
        assert!(size_of::<avoid_spline_def>() == 0xc4);
        assert!(size_of::<avoid_seg_ref_entry>() == 24 && offset_of!(avoid_seg_ref_entry, list) == 8);
        assert!(size_of::<pf_grid_cell>() == 16 && offset_of!(pf_grid_cell, walls) == 8);
        assert!(size_of::<avoid_clip_hit>() == 16);
    };

    const AVOID_OB_USED: u16 = 0x01;
    const AVOID_OB_PROHIBIT: u16 = 0x02;
    const AVOID_OB_AVOID: u16 = 0x04;
    const AVOID_OB_BOX: u16 = 0x08;
    const AVOID_OB_CIRCLE: u16 = 0x10;
    const AVOID_OB_SEGMENT: u16 = 0x20;
    const AVOID_SEGLIST_USED: u32 = 0x1;
    const AVOID_SEGLIST_DOOR: u32 = 0x2;
    const AVOID_SEGLIST_AVOID: u32 = 0x4;
    const AVOID_SEGLIST_OFF: u32 = 0x8;
    const AVOID_SEGLIST_MAX: i32 = 30;
    const NUM_OBSTACLES: usize = 14;
    const NUM_POLYS: usize = 14;
    const NUM_SEGLISTS: usize = 14;
    const NUM_AREAS: usize = 14;
    const NUM_SPLINES: usize = 20;
    const NUM_SPLINE_POINTS: usize = 100;
    const NUM_LINK_BLOCKS: usize = 500;
    const PF_MAX_LAYERS: i32 = 20;
    const PF_EDGE_SIDE: u16 = 0x1;
    const PF_EDGE_DOOR: u16 = 0x2;
    const PFN_VISIBLE: u16 = 0x0001;
    const PFN_SKIP_DOOR_LISTS: u16 = 0x0200;
    const ARG_NONE: c_int = 0x01;
    const ARG_STRING: u32 = 0x02;
    const PI_F: f32 = 3.14159265;
    const FLT_MAX: f32 = f32::MAX;

    // ---- The counters -------------------------------------------------------------------------------------------

    pub const C_CMD_AVOIDANCE: usize = 0;
    pub const C_CLEAR_SEGMENT_FLAGS: usize = 1;
    pub const C_BOX_CONTAINS: usize = 2;
    pub const C_CIRCLE_CONTAINS: usize = 3;
    pub const C_BOX_CONTAINS_EXACT: usize = 4;
    pub const C_CIRCLE_CONTAINS_EXACT: usize = 5;
    pub const C_PRIM_TEST: usize = 6;
    pub const C_PRIM_FROM_SEGMENT: usize = 7;
    pub const C_PRIM_OVERLAP: usize = 8;
    pub const C_SEGMENT_HITS_PRIM: usize = 9;
    pub const C_BOX_BOX_OVERLAP: usize = 10;
    pub const C_POINTS_IN_BOX: usize = 11;
    pub const C_POINTS_IN_CIRCLE: usize = 12;
    pub const C_RECT2D_OVERLAP: usize = 13;
    pub const C_SEG_PARAMS_IN_RANGE: usize = 14;
    pub const C_NEAREST_EDGE_HIT: usize = 15;
    pub const C_POLY_FROM_OBSTACLE: usize = 16;
    pub const C_PRIM_TEST_EXACT: usize = 17;
    pub const C_MERGE_OBSTACLE_POLYS: usize = 18;
    pub const C_LINK_BLOCK_ALLOC: usize = 19;
    pub const C_LINK_BLOCK_FREE: usize = 20;
    pub const C_SPLINE_POINT_ALLOC: usize = 21;
    pub const C_SPLINE_POINT_GET: usize = 22;
    pub const C_SPLINE_ALLOC: usize = 23;
    pub const C_SPLINE_GET: usize = 24;
    pub const C_SPLINE_POINT_FREE: usize = 25;
    pub const C_SPLINE_POINT_FREE_INDEX: usize = 26;
    pub const C_SPLINE_FREE: usize = 27;
    pub const C_SPLINE_POINT_CREATE: usize = 28;
    pub const C_SPLINE_CREATE: usize = 29;
    pub const C_SEGLIST_ALLOC: usize = 30;
    pub const C_POLY_ALLOC: usize = 31;
    pub const C_OBSTACLE_ALLOC: usize = 32;
    pub const C_AREA_ALLOC: usize = 33;
    pub const C_OBSTACLE_FREE: usize = 34;
    pub const C_SEGLIST_MARK_FREE: usize = 35;
    pub const C_AREA_FREE: usize = 36;
    pub const C_SEGLISTS_CLEAR_REFS: usize = 37;
    pub const C_SEGLIST_FREE: usize = 38;
    pub const C_POLY_RELEASE: usize = 39;
    pub const C_AREA_REBUILD: usize = 40;
    pub const C_CORNER_OFFSET: usize = 41;
    pub const C_SHARED_CORNER_OFFSET: usize = 42;
    pub const C_ENSURE_CORNER_OFFSET: usize = 43;
    pub const C_SEG_LIST_LINKS: usize = 44;
    pub const C_RECT2D_ADD_POINT: usize = 45;
    pub const C_ADD_SEGMENT: usize = 46;
    pub const C_PTR_ARRAY_CONTAINS: usize = 47;
    pub const C_COLLECT_SEGMENT_REFS: usize = 48;
    pub const C_CMP_FLOAT_ASC: usize = 49;
    pub const C_REF_ENTRY: usize = 50;
    pub const C_SORT_REFS: usize = 51;
    pub const C_MERGE_SHARED_SEGMENTS: usize = 52;
    pub const C_CLIP_SEGMENTS: usize = 53;
    pub const C_CMP_POLY_WORD: usize = 54;
    pub const C_AGE_SEGMENTS: usize = 55;
    pub const C_CREATE_OBSTACLE_POLYS: usize = 56;
    pub const C_AREA_ADD: usize = 57;
    pub const C_RESET: usize = 58;
    pub const C_AREA_REMOVE: usize = 59;
    pub const C_OBSTACLES_OVERLAP: usize = 60;
    pub const C_ADD_PRIMITIVE: usize = 61;
    pub const C_POLY_GET: usize = 62;
    pub const C_POLY_ADD_SEARCH_NODES: usize = 63;
    pub const C_POINT_BLOCKED: usize = 64;
    pub const C_AREA_CONTAINS_POINT: usize = 65;
    pub const C_RECORD_AXIS_AT: usize = 66;
    pub const C_FN_COUNT: usize = 67;
    // Events (after the functions): what the C++ does with undefined memory or past its own arrays.
    /// avoid_area_rebuild: more than 3 other obstacles (the original's `others[3]` overruns its frame, D7503).
    pub const C_EV_REBUILD_OTHERS: usize = 67;
    /// avoid_clip_segments: more than 98 wall crossings on one polygon edge (past the C++'s `hits[98]`).
    pub const C_EV_CLIP_HITS: usize = 68;
    /// avoid_merge_shared_segments: more than 40 references or walls (past `refs[40]` / `done[40]`).
    pub const C_EV_SHARED_REFS: usize = 69;
    /// avoid_seglist_ensure_corner_offset: a corner on no segment (reads `segs[-1]`).
    pub const C_EV_CORNER_NO_SEG: usize = 70;
    /// avoid_merge_obstacle_polys: an obstacle that is neither box nor circle (the C++ then reads an uninitialised
    /// stack polygon's bounds; the Rust's is zeroed).
    pub const C_EV_MERGE_UNINIT: usize = 71;
    /// avoid_do_poly_seg_list_links: a link written at index 20 or more (past the link block's 20 links).
    pub const C_EV_LINKS_OVER: usize = 72;
    /// avoid_seglist_add_segment: a segment written at index 30 or more (past segs[30]).
    pub const C_EV_SEGS_OVER: usize = 73;
    /// avoid_spline_create: more than 8 points stored, or a description of more than 8.
    pub const C_EV_SPLINE_OVER: usize = 74;
    /// avoid_merge_shared_segments: the previous segment of a reference taken at a negative index (segs[-1] or
    /// before: the original then indexes corners with what it reads there).
    pub const C_EV_SHARED_NEG: usize = 75;
    pub const C_COUNT: usize = 76;

    rs_counters!(rs_avoidance_counters, AvoidanceCounters, C_COUNT);

    // ---- The C++ globals and the shims --------------------------------------------------------------------------

    extern "C" {
        // game/unnamed_avoidance_0x4a6710.cpp
        static mut avoid_polys: [avoid_poly; NUM_POLYS];
        static mut avoid_obstacles: [avoid_obstacle; NUM_OBSTACLES];
        static mut avoid_seglists: [avoid_seglist; NUM_SEGLISTS];
        static mut avoid_splines: [avoid_spline; NUM_SPLINES];
        static mut avoid_obstacle_counts: [i8; 60];
        static mut avoid_obstacle_counts_b: [i8; 60];
        static mut avoid_backup_seg_count: i32;
        static mut avoid_backup_segs: [*mut pf_edge; 100];
        static mut avoid_spline_point_counts: [i8; 60];
        static mut avoid_areas: [avoid_area; NUM_AREAS];
        static mut avoid_spline_points: [avoid_spline_point; NUM_SPLINE_POINTS];
        static mut avoid_link_blocks: [avoid_link_block; NUM_LINK_BLOCKS];
        static mut avoidance_enabled: i32;
        static mut avoidance_no_remove: i32;
        static mut avoidance_area_type: i32;
        static mut avoidance_prohibit: i32;
        // game/pathfinding.cpp, game/unnamed_pfgeom_0x4a4ee0.cpp
        static mut pf_cur_size: i32;
        static mut pf_grid_cell_results: [*mut pf_grid_cell; 100];
        // vsdk/os/console.cpp
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;
        static mut next_arg: [c_char; 256];
        static mut string_buffer: [c_char; 1];

        // The C runtime.
        fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
        fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
        fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);
        fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
        fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
        fn asinf(x: f32) -> f32;
        fn sin(x: f64) -> f64;

        // The shims (modern/rust_avoidance.cpp).
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_vq_v2_len")] fn avoidance_cb_vector2_len(v: *const vector2) -> f32;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_vq_v2_len_sq")] fn avoidance_cb_vector2_len_sq(v: *const vector2) -> f32;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_vq_v2_normalize")] fn avoidance_cb_vector2_normalize(v: *mut vector2) -> f32;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_vq_v2_negate")] fn avoidance_cb_vector2_negate(v: *mut vector2);
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_vq_v3_random_direction")] fn avoidance_cb_random_direction(v: *mut vector3);
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_seg2d_intersect_params")] fn avoidance_cb_seg2d_intersect_params(a: *const vector2, b: *const vector2, c: *const vector2, d: *const vector2,
                                               t: *mut f32, u: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_seg2d_point_left_of")] fn avoidance_cb_seg2d_point_left_of(p: *const vector2, s: *const pf_edge, flags: c_int) -> bool;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_pf_node_index")] fn avoidance_cb_pf_node_index(node: *const vector2) -> c_int;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_pf_mark_nodes_visible_from_point")] fn avoidance_cb_pf_mark_nodes_visible_from_point(pt: *const vector2, layer: c_int, walk_flags: c_int) -> c_int;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_pf_point_is_navigable")] fn avoidance_cb_pf_point_is_navigable(pos: *const vector3, size: c_int, layer: c_int) -> bool;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_pf_cells_along_segment")] fn avoidance_cb_pf_cells_along_segment(layer: c_int, size: c_int, a: *const vector2, b: *const vector2) -> c_int;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_pf_next_search_id")] fn avoidance_cb_pf_next_search_id() -> c_int;
        fn avoidance_cb_pf_graph(size: c_int, layer: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_mem_time_timer_get")] fn avoidance_cb_timer_get(scale: c_int) -> c_int;
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_console_saves_process_command")] fn avoidance_cb_process_command(arg_types: c_int);
        #[cfg_attr(feature = "retired_avoidance", link_name = "rs_engine_misc_print_to_console")] fn avoidance_cb_print_to_console(text: *const c_char, flags: c_int);
    }
    use crate::glue::cfmt::{printf, puts, sprintf};

    // ---- Helpers ------------------------------------------------------------------------------------------------

    #[inline(always)]
    fn w(x: f32) -> f64 {
        x as f64
    }
    #[inline(always)]
    fn absd(x: f64) -> f64 {
        f64::from_bits(x.to_bits() & 0x7fff_ffff_ffff_ffff)
    }
    #[inline(always)]
    fn absf(x: f32) -> f32 {
        f32::from_bits(x.to_bits() & 0x7fff_ffff)
    }
    #[inline(always)]
    fn v2(x: f32, y: f32) -> vector2 {
        vector2 { x, y }
    }
    #[inline(always)]
    fn sub(a: vector2, b: vector2) -> vector2 {
        v2(a.x - b.x, a.y - b.y)
    }
    #[inline(always)]
    fn add(a: vector2, b: vector2) -> vector2 {
        v2(a.x + b.x, a.y + b.y)
    }
    #[inline(always)]
    fn scale(s: f32, v: vector2) -> vector2 {
        v2(s * v.x, s * v.y)
    }
    /// vector2::dot: `x * v.x + y * v.y` in double, returned as a float.
    #[inline(always)]
    fn dot(a: vector2, b: vector2) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y)) as f32
    }
    #[inline(always)]
    fn min_f(a: f32, b: f32) -> f32 {
        if a < b { a } else { b }
    }
    #[inline(always)]
    fn max_f(a: f32, b: f32) -> f32 {
        if a > b { a } else { b }
    }
    #[inline(always)]
    unsafe fn normalize(v: *mut vector2) -> f32 {
        avoidance_cb_vector2_normalize(v)
    }
    #[inline(always)]
    unsafe fn obstacles_base() -> *mut avoid_obstacle {
        addr_of_mut!(avoid_obstacles) as *mut avoid_obstacle
    }
    #[inline(always)]
    unsafe fn polys_base() -> *mut avoid_poly {
        addr_of_mut!(avoid_polys) as *mut avoid_poly
    }
    #[inline(always)]
    unsafe fn seglists_base() -> *mut avoid_seglist {
        addr_of_mut!(avoid_seglists) as *mut avoid_seglist
    }
    #[inline(always)]
    unsafe fn link_blocks_base() -> *mut avoid_link_block {
        addr_of_mut!(avoid_link_blocks) as *mut avoid_link_block
    }
    #[inline(always)]
    unsafe fn spline_points_base() -> *mut avoid_spline_point {
        addr_of_mut!(avoid_spline_points) as *mut avoid_spline_point
    }
    #[inline(always)]
    unsafe fn splines_base() -> *mut avoid_spline {
        addr_of_mut!(avoid_splines) as *mut avoid_spline
    }
    #[inline(always)]
    unsafe fn areas_base() -> *mut avoid_area {
        addr_of_mut!(avoid_areas) as *mut avoid_area
    }
    #[inline(always)]
    unsafe fn ob_at(i: i32) -> *mut avoid_obstacle {
        obstacles_base().wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn poly_at(i: i32) -> *mut avoid_poly {
        polys_base().wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn seglist_at(i: i32) -> *mut avoid_seglist {
        seglists_base().wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn seg(sl: *mut avoid_seglist, i: i32) -> *mut avoid_seg_ref {
        (addr_of_mut!((*sl).segs) as *mut avoid_seg_ref).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn corner(sl: *mut avoid_seglist, i: i32) -> *mut avoid_corner {
        (addr_of_mut!((*sl).corners) as *mut avoid_corner).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn ob_point(ob: *const avoid_obstacle, i: i32) -> *mut vector2 {
        (addr_of!((*ob).points) as *mut vector2).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn poly_point(p: *const avoid_poly, i: i32) -> *mut vector2 {
        (addr_of!((*p).points) as *mut vector2).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn poly_ob(p: *const avoid_poly, i: i32) -> *mut i8 {
        (addr_of!((*p).obstacles) as *mut i8).wrapping_offset(i as isize)
    }
    /// `(char)(ob - avoid_obstacles)`.
    #[inline(always)]
    unsafe fn ob_index(ob: *const avoid_obstacle) -> i64 {
        exact_index(ob as usize, obstacles_base() as usize, size_of::<avoid_obstacle>())
    }
    /// The counts entry `size * 20 + layer` of a 60-byte table.
    #[inline(always)]
    unsafe fn count_at(table: *mut i8, size: i32, layer: i32) -> *mut i8 {
        table.wrapping_offset(size.wrapping_mul(PF_MAX_LAYERS).wrapping_add(layer) as isize)
    }
    #[inline(always)]
    unsafe fn timer() {
        avoidance_cb_timer_get(1000);
    }

    // ---- The console command ------------------------------------------------------------------------------------

    unsafe fn con(s: &core::ffi::CStr) {
        avoidance_cb_print_to_console(s.as_ptr(), 0);
    }

    /// 0x4a6810 cmd_avoidance.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_cmd_avoidance() {
        count(C_CMD_AVOIDANCE);
        let mut buf = [0 as c_char; 512];
        buf[0] = 0;
        if calling_a_command_function != 0 {
            avoidance_cb_process_command(ARG_NONE | ARG_STRING as c_int); console_stop!();
            if arg_type & ARG_STRING != 0 {
                strcat(buf.as_mut_ptr(), addr_of!(next_arg) as *const c_char);
                let b = buf.as_ptr();
                if _stricmp(b, c"enable".as_ptr()) == 0 {
                    if avoidance_enabled == 0 {
                        avoidance_enabled = 1;
                        con(c"Avoidance areas enabled");
                    } else {
                        avoidance_enabled = 0;
                        con(c"Avoidance areas disabled");
                    }
                } else if _stricmp(b, c"no_remove".as_ptr()) == 0 {
                    if avoidance_no_remove == 0 {
                        avoidance_no_remove = 1;
                        con(c"Avoidance areas will not be removed");
                    } else {
                        avoidance_no_remove = 0;
                        con(c"Avoidance areas will be removed");
                    }
                } else if _stricmp(b, c"reset".as_ptr()) == 0 {
                    rs_avoidance_avoid_clear_segment_flags();
                    rs_avoidance_avoid_reset();
                    con(c"Avoidance areas have been reset");
                } else if _stricmp(b, c"rect".as_ptr()) == 0 {
                    avoidance_area_type = 1;
                    con(c"Avoidance areas type rectangle selected");
                } else if _stricmp(b, c"circle".as_ptr()) == 0 {
                    avoidance_area_type = 0;
                    con(c"Avoidance areas type circle selected");
                } else if _stricmp(b, c"prohibit".as_ptr()) == 0 {
                    avoidance_prohibit = 1;
                    con(c"Avoidance areas type prohibite selected");
                } else if _stricmp(b, c"avoid".as_ptr()) == 0 {
                    avoidance_prohibit = 0;
                    con(c"Avoidance areas parameter not supported");
                } else {
                    doing_help_for_comand = 1;
                }
                checking_status_for_command = 0;
            } else {
                checking_status_for_command = 1;
            }
        }
        if checking_status_for_command != 0 {
            let sb = addr_of_mut!(string_buffer) as *mut c_char;
            sprintf!(sb, c"enable: %d".as_ptr(), avoidance_enabled);
            avoidance_cb_print_to_console(sb, 0);
            sprintf!(sb, c"no_remove: %d".as_ptr(), avoidance_no_remove);
            avoidance_cb_print_to_console(sb, 0);
            if avoidance_area_type != 0 {
                con(c"type: prohibit rect");
            } else {
                con(c"type: prohibit circle");
            }
        }
        if doing_help_for_comand != 0 {
            con(c"Usage: avoidance enable -- enable avoidance areas.");
            con(c"       avoidance no_remove -- do not remove avoidance areas.");
            con(c"       avoidance reset --  deletes all current avoidance areas.  initializes avoidance area.");
            con(c"       avoidance rect -- select rectangle avoidance areas.");
            con(c"       avoidance circle -- select circle avoidance areas.");
            con(c"       avoidance prohibit -- select prohibit avoidance areas.");
            con(c"       avoidance avoid -- [not supported yet] selects avoid (non-prohibit) avoidance areas.");
        }
    }

    /// 0x4a6b40 avoid_clear_segment_flags.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_clear_segment_flags() {
        count(C_CLEAR_SEGMENT_FLAGS);
        for k in 0..NUM_SEGLISTS as i32 {
            let sl = seglist_at(k);
            if (*sl).flags & AVOID_SEGLIST_USED == 0 {
                continue;
            }
            let mut i = 0;
            while i < (*sl).num_segs as i32 {
                let wl = (*seg(sl, i)).wall;
                if !wl.is_null() {
                    (*wl).flags &= !0x20;
                    (*wl)._pad0b = 0;
                }
                i += 1;
            }
        }
    }

    // ---- The point and overlap tests ----------------------------------------------------------------------------

    /// 0x4a6b90 avoid_box_contains_point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_box_contains_point(p: *const vector2, ob: *const avoid_obstacle, margin: f32) -> bool {
        count(C_BOX_CONTAINS);
        let dx = (*p).x - (*ob).centre.x;
        let dy = (*p).y - (*ob).centre.y;
        absd(w(dy) * w((*ob).axis_a.y) + w(dx) * w((*ob).axis_a.x)) < w(margin) + w((*ob).half_a)
            && absd(w(dy) * w((*ob).axis_b.y) + w(dx) * w((*ob).axis_b.x)) < w(margin) + w((*ob).half_b)
    }

    /// 0x4a6bf0 avoid_circle_contains_point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_circle_contains_point(p: *const vector2, ob: *const avoid_obstacle, margin: f32) -> bool {
        count(C_CIRCLE_CONTAINS);
        let c = (*ob).centre;
        let d = v2((*p).x - c.x, (*p).y - c.y);
        let lsq = avoidance_cb_vector2_len_sq(&d);
        let r = margin + (*ob).half_b;
        let s = w(margin) + w((*ob).half_b);
        let r2 = (s * s) as f32;
        if lsq < r2 {
            return true;
        }
        if w(lsq) <= w(r2) * w(1.1717894f32) {
            let m = margin + (*ob).half_a;
            if absf((w(d.y) * w((*ob).axis_a.y) + w(d.x) * w((*ob).axis_a.x)) as f32) < m
                && absf((w(d.y) * w((*ob).axis_b.y) + w(d.x) * w((*ob).axis_b.x)) as f32) < r
                && absf((w(d.y) * w((*ob).axis_c.y) + w(d.x) * w((*ob).axis_c.x)) as f32) < m
                && absf((w(d.y) * w((*ob).axis_d.y) + w(d.x) * w((*ob).axis_d.x)) as f32) < r
            {
                return true;
            }
        }
        false
    }

    /// 0x4a6ce0 avoid_box_contains_point_exact.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_box_contains_point_exact(p: *const vector2, ob: *const avoid_obstacle) -> bool {
        count(C_BOX_CONTAINS_EXACT);
        rs_avoidance_avoid_box_contains_point(p, ob, 0.0)
    }

    /// 0x4a6d00 avoid_circle_contains_point_exact.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_circle_contains_point_exact(p: *const vector2, ob: *const avoid_obstacle) -> bool {
        count(C_CIRCLE_CONTAINS_EXACT);
        rs_avoidance_avoid_circle_contains_point(p, ob, 0.0)
    }

    /// 0x4a6d20 avoid_prim_test.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_prim_test(p: *const vector2, ob: *const avoid_obstacle, margin: f32) -> bool {
        count(C_PRIM_TEST);
        if (*ob).flags & AVOID_OB_BOX != 0 {
            return rs_avoidance_avoid_box_contains_point(p, ob, margin);
        }
        if (*ob).flags & AVOID_OB_CIRCLE != 0 {
            return rs_avoidance_avoid_circle_contains_point(p, ob, margin);
        }
        false
    }

    /// 0x4a6d60 avoid_prim_from_segment: a box of zero width around a-b.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_prim_from_segment(out: *mut avoid_prim, a: *const vector2, b: *const vector2) {
        count(C_PRIM_FROM_SEGMENT);
        (*out).flags = AVOID_OB_SEGMENT | AVOID_OB_USED;
        (*out).centre = scale(0.5, add(*a, *b));
        (*out).axis_a = sub(*b, (*out).centre);
        (*out).half_a = normalize(addr_of_mut!((*out).axis_a));
        let ax = (*out).axis_a;
        (*out).axis_b = v2(-ax.y, ax.x);
        (*out).half_b = 0.0;
        (*out).points[0] = *a;
        (*out).points[1] = *b;
    }

    /// 0x4a6e00 avoid_prim_overlap: the separating-axis test of a against the segment primitive b.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_prim_overlap(a: *const avoid_obstacle, b: *const avoid_prim, margin: f32) -> bool {
        count(C_PRIM_OVERLAP);
        let dx = (*a).centre.x - (*b).centre.x;
        let dy = (*a).centre.y - (*b).centre.y;
        let mut v = (*a).axis_b;
        let mut u = (*a).axis_a;
        let m = w(margin);
        let bha = w((*b).half_a);
        let (aha, ahb) = (w((*a).half_a), w((*a).half_b));
        for _pass in 0..2 {
            let ku = absf(dot((*b).axis_a, u));
            if absd(w(dx) * w(u.x) + w(dy) * w(u.y)) > w(ku) * bha + aha - m {
                return false;
            }
            let ba = (*b).axis_a;
            let kv = absd(w(ba.y) * w(v.y) + w(ba.x) * w(v.x)) as f32;
            if absd(w(dx) * w(v.x) + w(dy) * w(v.y)) > w(kv) * bha + ahb - m {
                return false;
            }
            let bb = (*b).axis_b;
            let kw = absf(dot(bb, v));
            if absd(w(dy) * w(bb.y) + w(dx) * w(bb.x)) > w(kw) * ahb + w(absf(dot(bb, u))) * aha - m {
                return false;
            }
            if absd(w(dy) * w(ba.y) + w(dx) * w(ba.x)) > w(ku) * aha + w(kv) * ahb + bha - m {
                return false;
            }
            if (*a).flags & AVOID_OB_BOX != 0 {
                break;
            }
            v = (*a).axis_d;
            u = (*a).axis_c;
        }
        true
    }

    /// 0x4a6f50 avoid_segment_hits_prim.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_segment_hits_prim(ob: *const avoid_obstacle, a: *const vector2, b: *const vector2, margin: f32) -> bool {
        count(C_SEGMENT_HITS_PRIM);
        let mut s: avoid_prim = zeroed();
        rs_avoidance_avoid_prim_from_segment(&mut s, a, b);
        rs_avoidance_avoid_prim_overlap(ob, &s, margin)
    }

    /// 0x4a6f90 avoid_box_box_overlap: the separating-axis test of two oriented boxes.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_box_box_overlap(a: *const avoid_obstacle, b: *const avoid_obstacle) -> bool {
        count(C_BOX_BOX_OVERLAP);
        let d = sub((*a).centre, (*b).centre);
        let (aa, ab, ba, bb) = ((*a).axis_a, (*a).axis_b, (*b).axis_a, (*b).axis_b);
        let k_bb = absd(w(bb.y) * w(ab.y) + w(bb.x) * w(ab.x)) as f32;
        let k_ab = absf(dot(ba, ab));
        let k_ba = absf(dot(aa, bb));
        let k_aa = absf(dot(aa, ba));
        let (aha, ahb, bha, bhb) = (w((*a).half_a), w((*a).half_b), w((*b).half_a), w((*b).half_b));
        if absd(w(d.y) * w(ab.y) + w(d.x) * w(ab.x)) > w(k_bb) * bhb + w(k_ab) * bha + ahb {
            return false;
        }
        if absd(w(d.y) * w(aa.y) + w(d.x) * w(aa.x)) > w(k_ba) * bhb + w(k_aa) * bha + aha {
            return false;
        }
        if absd(w(d.y) * w(bb.y) + w(d.x) * w(bb.x)) > w(k_ba) * aha + w(k_bb) * ahb + bhb {
            return false;
        }
        if absd(w(d.y) * w(ba.y) + w(d.x) * w(ba.x)) > w(k_aa) * aha + w(k_ab) * ahb + bha {
            return false;
        }
        true
    }

    /// 0x4a70e0 avoid_poly_points_in_box.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_points_in_box(bx: *const avoid_obstacle, other: *const avoid_obstacle) -> bool {
        count(C_POINTS_IN_BOX);
        let mut i = 0;
        while i < (*other).num_points as i32 {
            if rs_avoidance_avoid_box_contains_point_exact(ob_point(other, i), bx) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 0x4a7120 avoid_poly_points_in_circle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_points_in_circle(circle: *const avoid_obstacle, other: *const avoid_obstacle) -> bool {
        count(C_POINTS_IN_CIRCLE);
        let mut i = 0;
        while i < (*other).num_points as i32 {
            if rs_avoidance_avoid_circle_contains_point_exact(ob_point(other, i), circle) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 0x4a7160 rect2d_overlap.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_rect2d_overlap(a: rect2d, b: rect2d) -> bool {
        count(C_RECT2D_OVERLAP);
        !(a.max_y < b.min_y || a.min_y > b.max_y || a.max_x < b.min_x || a.min_x > b.max_x)
    }

    /// 0x4a71b0 seg_params_in_range: both inside [0.0002, 0.9998].
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_seg_params_in_range(t: *const f32, u: *const f32) -> bool {
        count(C_SEG_PARAMS_IN_RANGE);
        !(*t < 0.0002 || *t > 0.9998 || *u < 0.0002 || *u > 0.9998)
    }

    /// 0x4a7210 avoid_poly_nearest_edge_hit.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_nearest_edge_hit(p: *const vector2, q: *const vector2, poly: *const avoid_poly,
                                                                      edge: *mut c_int, hit: *mut vector2) -> bool {
        count(C_NEAREST_EDGE_HIT);
        let mut best = FLT_MAX;
        let mut t: f32 = 0.0;
        let mut u: f32 = 0.0;
        let n = (*poly).num_points as i32;
        let mut i = 0;
        let mut j = n - 1;
        while i < n {
            if avoidance_cb_seg2d_intersect_params(p, q, poly_point(poly, j), poly_point(poly, i), &mut t, &mut u)
                && rs_avoidance_seg_params_in_range(&t, &u)
                && t < best
            {
                best = t;
                *edge = i;
                *hit = add(*p, scale(t, sub(*q, *p)));
            }
            j = i;
            i += 1;
        }
        best != FLT_MAX
    }

    /// 0x4a7320 avoid_poly_from_obstacle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_from_obstacle(out: *mut avoid_poly, ob: *const avoid_obstacle) -> bool {
        count(C_POLY_FROM_OBSTACLE);
        if (*ob).flags & (AVOID_OB_BOX | AVOID_OB_CIRCLE) == 0 {
            return false;
        }
        let mut i = 0;
        while i < (*ob).num_points as i32 {
            *poly_point(out, i) = *ob_point(ob, i);
            i += 1;
        }
        (*out).size = (*ob).size;
        (*out).layer = (*ob).layer;
        (*out).num_points = (*ob).num_points;
        (*out).count = 1;
        (*out).obstacles[0] = ob_index(ob) as i8;
        (*out).bounds = (*ob).bounds;
        (*out).flags = ((*ob).flags & 7) as i16;
        true
    }

    /// 0x4a73d0 avoid_prim_test_exact.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_prim_test_exact(p: *const vector2, ob: *const avoid_obstacle) -> bool {
        count(C_PRIM_TEST_EXACT);
        rs_avoidance_avoid_prim_test(p, ob, 0.0)
    }

    /// 0x4a73f0 avoid_merge_obstacle_polys: the union outline of a polygon and an obstacle of the same kind.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_merge_obstacle_polys(poly: *mut avoid_poly, ob: *const avoid_obstacle) -> bool {
        count(C_MERGE_OBSTACLE_POLYS);
        if ((*poly).flags as u16 ^ (*ob).flags) & 7 != 0 {
            return false;
        }
        let mut other: avoid_poly = zeroed();
        let mut out = [vector2::default(); 30];
        let mut hit = vector2::default();
        let mut edge: c_int = 0;
        other.count = 0;
        other.num_points = 0;
        let mut switches = 0;
        if (*ob).flags & (AVOID_OB_BOX | AVOID_OB_CIRCLE) == 0 {
            count(C_EV_MERGE_UNINIT);
        }
        rs_avoidance_avoid_poly_from_obstacle(&mut other, ob);
        let otherp: *mut avoid_poly = &mut other;
        let mut cur: *mut avoid_poly = poly;
        let mut alt: *mut avoid_poly = otherp;
        let mut i = 0;
        while i < (*poly).num_points as i32 {
            if !rs_avoidance_avoid_prim_test_exact(poly_point(poly, i), ob) {
                break;
            }
            i += 1;
        }
        if i >= (*poly).num_points as i32 {
            (*poly).bounds = (*ob).bounds;
            (*poly).num_points = (*ob).num_points;
            *poly_ob(poly, (*poly).count as i32) = ob_index(ob) as i8;
            (*poly).count = (*poly).count.wrapping_add(1);
            let mut k = 0;
            while k < (*poly).num_points as i32 {
                *poly_point(poly, k) = *ob_point(ob, k);
                k += 1;
            }
            return true;
        }
        let start = i;
        out[0] = *poly_point(poly, i);
        let mut next = (i + 1) % (*poly).num_points as i32;
        let mut count_ = 1usize;
        let mut done = false;
        let mut p: *const vector2 = poly_point(poly, i);
        loop {
            if count_ >= 30 {
                return false;
            }
            if rs_avoidance_avoid_poly_nearest_edge_hit(p, poly_point(cur, next), alt, &mut edge, &mut hit) {
                core::mem::swap(&mut cur, &mut alt);
                switches += 1;
                out[count_] = hit;
                count_ += 1;
                p = &out[count_ - 1];
                next = edge;
                continue;
            }
            if next == start && cur == poly {
                done = true;
            } else {
                out[count_] = *poly_point(cur, next);
                count_ += 1;
                p = &out[count_ - 1];
            }
            next = (next + 1) % (*cur).num_points as i32;
            if done {
                break;
            }
        }
        if switches <= 0 || switches % 2 != 0 {
            return false;
        }
        for k in 0..count_ {
            *poly_point(poly, k as i32) = out[k];
        }
        let b = &mut (*poly).bounds;
        b.max_y = max_f(b.max_y, other.bounds.max_y);
        b.min_y = min_f(b.min_y, other.bounds.min_y);
        b.max_x = max_f(b.max_x, other.bounds.max_x);
        b.min_x = min_f(b.min_x, other.bounds.min_x);
        *poly_ob(poly, (*poly).count as i32) = ob_index(ob) as i8;
        (*poly).count = (*poly).count.wrapping_add(1);
        (*poly).num_points = count_ as i16;
        true
    }

    // ---- The pools ----------------------------------------------------------------------------------------------

    /// 0x4a7720 avoid_link_block_alloc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_link_block_alloc() -> *mut avoid_link_block {
        count(C_LINK_BLOCK_ALLOC);
        for i in 0..NUM_LINK_BLOCKS {
            let b = link_blocks_base().add(i);
            if (*b).flags & 1 == 0 {
                (*b).flags |= 1;
                return b;
            }
        }
        null_mut()
    }

    /// 0x4a7760 avoid_link_block_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_link_block_free(b: *mut avoid_link_block) {
        count(C_LINK_BLOCK_FREE);
        if !b.is_null() {
            let i = exact_index(b as usize, link_blocks_base() as usize, size_of::<avoid_link_block>());
            (*link_blocks_base().wrapping_offset(i as isize)).flags = 0;
        }
    }

    /// 0x4a77a0 avoid_spline_point_alloc (does not mark the point used).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_point_alloc() -> *mut avoid_spline_point {
        count(C_SPLINE_POINT_ALLOC);
        for i in 0..NUM_SPLINE_POINTS {
            let p = spline_points_base().add(i);
            if (*p).flags & 1 == 0 {
                (*p).flags = 0;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a77d0 avoid_spline_point_get.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_point_get(i: c_int) -> *mut avoid_spline_point {
        count(C_SPLINE_POINT_GET);
        if !(i >= 0 && i < NUM_SPLINE_POINTS as i32) {
            return null_mut();
        }
        let p = spline_points_base().add(i as usize);
        if (*p).flags & 1 != 0 { p } else { null_mut() }
    }

    /// 0x4a7800 avoid_spline_alloc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_alloc() -> *mut avoid_spline {
        count(C_SPLINE_ALLOC);
        for i in 0..NUM_SPLINES {
            let p = splines_base().add(i);
            if (*p).flags & 1 == 0 {
                (*p).flags = 1;
                (*p).count = 0;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a7830 avoid_spline_get.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_get(i: c_int) -> *mut avoid_spline {
        count(C_SPLINE_GET);
        if !(i >= 0 && i < NUM_SPLINES as i32) {
            return null_mut();
        }
        let p = splines_base().add(i as usize);
        if (*p).flags & 1 != 0 { p } else { null_mut() }
    }

    /// 0x4a7860 avoid_spline_point_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_point_free(pt: *mut avoid_spline_point) {
        count(C_SPLINE_POINT_FREE);
        let c = count_at(addr_of_mut!(avoid_spline_point_counts) as *mut i8, (*pt).size as i32, (*pt).layer as i32);
        if *c > 0 {
            *c -= 1;
        }
        (*pt).flags = 0;
        (*pt).size = -1;
        (*pt).layer = -1;
    }

    /// 0x4a7890 avoid_spline_point_free_index.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_point_free_index(i: c_int) {
        count(C_SPLINE_POINT_FREE_INDEX);
        if i >= 0 && i < NUM_SPLINE_POINTS as i32 {
            rs_avoidance_avoid_spline_point_free(spline_points_base().add(i as usize));
        }
    }

    /// 0x4a78b0 avoid_spline_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_free(index: c_int) {
        count(C_SPLINE_FREE);
        if index == -1 {
            return;
        }
        if index < 0 || index >= NUM_SPLINES as i32 {
            return;
        }
        let sp = splines_base().add(index as usize);
        let mut i = 0;
        while i < (*sp).count as i32 {
            let pi = *(addr_of!((*sp).points) as *const i8).wrapping_offset(i as isize);
            rs_avoidance_avoid_spline_point_free_index(pi as i32);
            i += 1;
        }
        (*sp).flags = 0;
        (*sp).count = 0;
    }

    /// 0x4a7900 avoid_spline_point_create.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_point_create(a: *const vector2, b: *const vector2, size: c_int, layer: c_int) -> c_int {
        count(C_SPLINE_POINT_CREATE);
        let pt = rs_avoidance_avoid_spline_point_alloc();
        if pt.is_null() {
            return -1;
        }
        (*pt).p0 = *a;
        (*pt).p1 = *b;
        (*pt).wall.a = addr_of_mut!((*pt).p0);
        (*pt).wall.b = addr_of_mut!((*pt).p1);
        (*pt).size = size as i8;
        (*pt).layer = layer as i8;
        (*pt).flags = 1;
        (*pt).wall.door = 0;
        (*pt).wall.flags = 0;
        let c = count_at(addr_of_mut!(avoid_spline_point_counts) as *mut i8, (*pt).size as i32, (*pt).layer as i32);
        *c = (*c).wrapping_add(1);
        exact_index(pt as usize, spline_points_base() as usize, size_of::<avoid_spline_point>()) as c_int
    }

    /// 0x4a7990 avoid_spline_create: points that fail to allocate are skipped.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_spline_create(def: *mut avoid_spline_def) -> c_int {
        count(C_SPLINE_CREATE);
        let sp = rs_avoidance_avoid_spline_alloc();
        if sp.is_null() {
            return -1;
        }
        let mut n: i32 = 0;
        let p0 = addr_of!((*def).p0) as *const vector2;
        let p1 = addr_of!((*def).p1) as *const vector2;
        let cx = addr_of!((*def).cell_x) as *const i32;
        let cy = addr_of!((*def).cell_y) as *const i32;
        if (*def).count > 8 {
            count(C_EV_SPLINE_OVER);
        }
        let mut i = 0;
        while i < (*def).count {
            let r = rs_avoidance_avoid_spline_point_create(p0.wrapping_offset(i as isize), p1.wrapping_offset(i as isize),
                                                          *cx.wrapping_offset(i as isize), *cy.wrapping_offset(i as isize));
            if r != -1 {
                if n >= 8 {
                    count(C_EV_SPLINE_OVER);
                }
                *(addr_of_mut!((*sp).points) as *mut i8).wrapping_offset(n as isize) = r as i8;
                n += 1;
            }
            i += 1;
        }
        (*sp).count = n as i16;
        exact_index(sp as usize, splines_base() as usize, size_of::<avoid_spline>()) as c_int
    }

    /// 0x4a7a30 avoid_seglist_alloc (does not mark the list used).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_alloc() -> *mut avoid_seglist {
        count(C_SEGLIST_ALLOC);
        for i in 0..NUM_SEGLISTS {
            let p = seglists_base().add(i);
            if (*p).flags & AVOID_SEGLIST_USED == 0 {
                (*p).num_corners = 0;
                (*p).num_segs = 0;
                (*p).poly = -1;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a7a80 avoid_poly_alloc (does not mark the polygon used).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_alloc() -> *mut avoid_poly {
        count(C_POLY_ALLOC);
        for i in 0..NUM_POLYS {
            let p = polys_base().add(i);
            if (*p).flags & 1 == 0 {
                (*p).flags = 0;
                (*p).num_points = 0;
                (*p).count = 0;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a7ac0 avoid_obstacle_alloc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_obstacle_alloc() -> *mut avoid_obstacle {
        count(C_OBSTACLE_ALLOC);
        for i in 0..NUM_OBSTACLES {
            let p = obstacles_base().add(i);
            if (*p).flags & AVOID_OB_USED == 0 {
                (*p).num_points = 0;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a7b00 avoid_area_alloc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_alloc() -> *mut avoid_area {
        count(C_AREA_ALLOC);
        for i in 0..NUM_AREAS {
            let p = areas_base().add(i);
            if (*p).flags & 1 == 0 {
                (*p).flags |= 1;
                (*p).count = 0;
                return p;
            }
        }
        null_mut()
    }

    /// 0x4a7b30 avoid_obstacle_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_obstacle_free(ob: *mut avoid_obstacle) {
        count(C_OBSTACLE_FREE);
        if (*ob).flags & AVOID_OB_PROHIBIT != 0 {
            let c = count_at(addr_of_mut!(avoid_obstacle_counts) as *mut i8, (*ob).size as i32, (*ob).layer as i32);
            *c = (*c).wrapping_sub(1);
        }
        if (*ob).flags & AVOID_OB_AVOID != 0 {
            let c = count_at(addr_of_mut!(avoid_obstacle_counts_b) as *mut i8, (*ob).size as i32, (*ob).layer as i32);
            *c = (*c).wrapping_sub(1);
        }
        (*ob).flags = 0;
    }

    /// 0x4a7b70 avoid_seglist_mark_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_mark_free(sl: *mut avoid_seglist) {
        count(C_SEGLIST_MARK_FREE);
        (*sl).flags = 0;
    }

    /// 0x4a7b80 avoid_area_free: clears the first word of a slot (areas and polygons).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_free(slot: *mut c_void) {
        count(C_AREA_FREE);
        *(slot as *mut i16) = 0;
    }

    /// 0x4a7b90 avoid_seglists_clear_refs.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglists_clear_refs() {
        count(C_SEGLISTS_CLEAR_REFS);
        for k in 0..NUM_SEGLISTS as i32 {
            let sl = seglist_at(k);
            if (*sl).flags & AVOID_SEGLIST_USED == 0 {
                continue;
            }
            let mut i = 0;
            while i < (*sl).num_segs as i32 {
                let s = seg(sl, i);
                if !(*s).wall.is_null() {
                    (*s).wall = null_mut();
                }
                i += 1;
            }
        }
    }

    /// 0x4a7bd0 avoid_seglist_free.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_free(sl: *mut avoid_seglist) {
        count(C_SEGLIST_FREE);
        let index = exact_index(sl as usize, seglists_base() as usize, size_of::<avoid_seglist>()) as i32;
        if index < 0 || index >= NUM_SEGLISTS as i32 || (*sl).flags & AVOID_SEGLIST_USED == 0 {
            return;
        }
        let mut i = 0;
        while i < (*sl).num_corners as i32 {
            rs_avoidance_avoid_link_block_free((*corner(sl, i)).node.links as *mut avoid_link_block);
            i += 1;
        }
        i = 0;
        while i < (*sl).num_segs as i32 {
            let wl = (*seg(sl, i)).wall;
            if !wl.is_null() {
                (*wl)._pad0b = (*wl)._pad0b.wrapping_sub(1);
                if (*wl)._pad0b == 0 {
                    (*wl).flags &= !0x20;
                }
            }
            i += 1;
        }
        rs_avoidance_avoid_seglist_mark_free(sl);
    }

    /// 0x4a7c70 avoid_poly_release.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_release(poly: *mut avoid_poly) {
        count(C_POLY_RELEASE);
        let index = exact_index(poly as usize, polys_base() as usize, size_of::<avoid_poly>()) as i32;
        if index >= 0 && index < NUM_POLYS as i32 && (*poly).flags & 1 != 0 {
            rs_avoidance_avoid_area_free(poly as *mut c_void);
        }
    }

    /// 0x4a7cb0 avoid_area_rebuild: takes an obstacle out of its polygon and rebuilds the rest.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_rebuild(ob: *mut avoid_obstacle) {
        count(C_AREA_REBUILD);
        let index = ob_index(ob) as i32;
        let size = (*ob).size as i32;
        let layer = (*ob).layer as i32;
        let mut poly: *mut avoid_poly = null_mut();
        'search: for p in 0..NUM_POLYS as i32 {
            let q = poly_at(p);
            if (*q).flags & 1 != 0 && (*q).size == (*ob).size && (*q).layer == (*ob).layer {
                let mut k = 0;
                while k < (*q).count as i32 {
                    if index == *poly_ob(q, k) as i32 {
                        poly = q;
                        break 'search;
                    }
                    k += 1;
                }
            }
        }
        if poly.is_null() {
            return;
        }
        const CAP: usize = 64;
        let mut others = [0i32; CAP];
        let mut n = 0usize;
        let mut k = 0;
        while k < (*poly).count as i32 {
            let o = *poly_ob(poly, k) as i32;
            if o != index {
                if n >= 3 {
                    count(C_EV_REBUILD_OTHERS);
                }
                if n < CAP {
                    others[n] = o;
                    n += 1;
                }
            }
            k += 1;
        }
        rs_avoidance_avoid_seglist_free(seglist_at((*poly).seglist as i32));
        rs_avoidance_avoid_poly_release(poly);
        rs_avoidance_avoid_obstacle_free(ob);
        for &o in &others[..n] {
            rs_avoidance_avoid_create_obstacle_polys(ob_at(o), false);
        }
        timer();
        for k in 0..NUM_SEGLISTS as i32 {
            let sl = seglist_at(k);
            if (*sl).flags & AVOID_SEGLIST_USED != 0 && (*sl).size == size && (*sl).layer == layer {
                rs_avoidance_avoid_do_poly_seg_list_links(sl);
            }
        }
        timer();
    }

    // ---- The corner offsets -------------------------------------------------------------------------------------

    /// The miter scale of the corner offsets: 1 when convex, else 1 / sin(half the angle) clamped to 1.01..5.
    #[inline(always)]
    unsafe fn miter_scale(n2: vector2, d1: vector2, n1: vector2) -> f32 {
        let dt = dot(n2, d1);
        if dt > 0.0 {
            return 1.0;
        }
        let mut s = -dt;
        if s >= 1.0 {
            s = 1.0;
        }
        let ang: f32 = if dot(n2, n1) > 0.0 { PI_F - asinf(s) } else { asinf(s) };
        s = (1.0 / w(sin(w(ang) * 0.5) as f32)) as f32;
        if s >= 5.0 {
            s = 5.0;
        } else if s <= 1.01 {
            s = 1.01;
        }
        s
    }

    /// 0x4a7e30 avoid_seglist_calc_corner_offset: the miter offset where a list segment meets a nav wall.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_calc_corner_offset(sl: *mut avoid_seglist, sg: *mut avoid_seg_ref,
                                                                           wall: *const pf_edge, cn: c_int, swap: c_int) {
        count(C_CORNER_OFFSET);
        let mut d1 = sub((*corner(sl, (*sg).b as i32)).pos, (*corner(sl, (*sg).a as i32)).pos);
        normalize(&mut d1);
        let mut n1 = v2(d1.y, -d1.x);
        (*sg).normal = n1;
        let mut d2 = sub(*(*wall).b, *(*wall).a);
        normalize(&mut d2);
        if (*wall).flags & PF_EDGE_SIDE != 0 {
            avoidance_cb_vector2_negate(&mut d2);
        }
        let mut n2 = v2(d2.y, -d2.x);
        if swap != 0 {
            d1 = d2;
            core::mem::swap(&mut n1, &mut n2);
        }
        let s = miter_scale(n2, d1, n1);
        let mut bis = add(n2, n1);
        normalize(&mut bis);
        bis.x *= s;
        bis.y *= s;
        let c = corner(sl, cn);
        (*c).offset = bis;
        (*c).offset_state = -1;
    }

    /// 0x4a8060 avoid_seglist_calc_shared_corner_offset: the miter of a corner two segments share.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_calc_shared_corner_offset(sla: *mut avoid_seglist, slb: *mut avoid_seglist,
                                                                                  sega: *mut avoid_seg_ref, segb: *mut avoid_seg_ref,
                                                                                  corner_a: c_int, corner_b: c_int) {
        count(C_SHARED_CORNER_OFFSET);
        let mut da = sub((*corner(sla, (*sega).b as i32)).pos, (*corner(sla, (*sega).a as i32)).pos);
        normalize(&mut da);
        let na = v2(da.y, -da.x);
        (*sega).normal = na;
        let mut db = sub((*corner(slb, (*segb).b as i32)).pos, (*corner(slb, (*segb).a as i32)).pos);
        normalize(&mut db);
        let nb = v2(db.y, -db.x);
        (*segb).normal = nb;
        let s = miter_scale(nb, da, na);
        let mut bis = add(nb, na);
        normalize(&mut bis);
        bis.x *= s;
        bis.y *= s;
        (*corner(sla, corner_a)).offset = bis;
        (*corner(slb, corner_b)).offset = bis;
        (*corner(sla, corner_a)).offset_state = 1;
        (*corner(slb, corner_b)).offset_state = 1;
    }

    /// 0x4a82a0 avoid_seglist_ensure_corner_offset. A corner on no segment reads segs[-1], as the C++.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_ensure_corner_offset(sl: *mut avoid_seglist, cn: c_int) {
        count(C_ENSURE_CORNER_OFFSET);
        let c = corner(sl, cn);
        if (*c).offset_state == 1 {
            return;
        }
        let mut first = -1;
        let mut second = -1;
        let mut i = 0;
        while i < (*sl).num_segs as i32 {
            let s = seg(sl, i);
            if (*s).a as i32 == cn || (*s).b as i32 == cn {
                if first == -1 {
                    first = i;
                } else {
                    second = i;
                    break;
                }
            }
            i += 1;
        }
        if second == -1 {
            if first == -1 {
                count(C_EV_CORNER_NO_SEG);
            }
            let wl = (*seg(sl, first)).wall;
            if (*c).pos.x == (*(*wl).a).x && (*c).pos.y == (*(*wl).a).y {
                avoidance_cb_pf_node_index((*wl).a);
            } else {
                avoidance_cb_pf_node_index((*wl).b);
            }
            (*c).offset.x = 1.0;
            (*c).offset.y = 1.0;
            (*c).offset_state = 1;
            return;
        }
        let mut s1 = seg(sl, first);
        let mut s2 = seg(sl, second);
        if (*s1).b as i32 != cn {
            core::mem::swap(&mut s1, &mut s2);
        }
        rs_avoidance_avoid_seglist_calc_shared_corner_offset(sl, sl, s1, s2, cn, cn);
    }

    /// 0x4a8390 avoid_do_poly_seg_list_links: links every corner of a list to its neighbours, the visible corners of
    /// the other lists of its size class and layer, and the visible graph nodes (up to 20 links).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_do_poly_seg_list_links(sl: *mut avoid_seglist) {
        count(C_SEG_LIST_LINKS);
        let saved_size = pf_cur_size;
        pf_cur_size = (*sl).size;
        let layer = (*sl).layer;
        let mut k = 0;
        while k < (*sl).num_corners as i32 {
            let node: *mut pf_vis_node = addr_of_mut!((*corner(sl, k)).node);
            if (*node).links.is_null() {
                puts(c"do_poly_seg_list_links -- out of memory".as_ptr());
                break;
            }
            let mut p = v2((*(*node).pos).x, (*(*node).pos).y);
            if (*sl).flags & AVOID_SEGLIST_DOOR != 0 {
                let d = scale(0.03, (*corner(sl, k)).offset);
                p.x = p.x + d.x;
                p.y = d.y + p.y;
            }
            let mut visible = avoidance_cb_pf_mark_nodes_visible_from_point(&p, layer, 7);
            let mut n: i32 = 0;
            let links = (*node).links;
            let put = move |n: &mut i32, other: *mut pf_vis_node| {
                if *n >= 20 {
                    count(C_EV_LINKS_OVER);
                }
                *links.wrapping_offset(*n as isize) = other;
                *n += 1;
                (*node).num_links = *n as i16;
            };
            if (*node).flags & PFN_VISIBLE != 0 {
                (*node).flags &= !PFN_VISIBLE;
                visible -= 1;
            }
            let mut found = 0;
            let mut i = 0;
            while i < (*sl).num_segs as i32 {
                let s = seg(sl, i);
                if (*s).a as i32 == k {
                    found += 1;
                    let other: *mut pf_vis_node = addr_of_mut!((*corner(sl, (*s).b as i32)).node);
                    put(&mut n, other);
                    if (*other).flags & PFN_VISIBLE != 0 {
                        (*other).flags &= !PFN_VISIBLE;
                    } else {
                        visible += 1;
                    }
                }
                if (*s).b as i32 == k {
                    found += 1;
                    let other: *mut pf_vis_node = addr_of_mut!((*corner(sl, (*s).a as i32)).node);
                    put(&mut n, other);
                    if (*other).flags & PFN_VISIBLE != 0 {
                        (*other).flags &= !PFN_VISIBLE;
                    } else {
                        visible += 1;
                    }
                }
                if found == 2 {
                    break;
                }
                i += 1;
            }
            for j in 0..NUM_SEGLISTS as i32 {
                let o = seglist_at(j);
                if (*o).flags & AVOID_SEGLIST_USED == 0 || (*o).flags & AVOID_SEGLIST_OFF != 0 || (*o).layer != layer
                    || (*o).size != pf_cur_size
                {
                    continue;
                }
                let nc = (*o).num_corners as i32;
                let mut i = 0;
                while i < nc {
                    let c = corner(o, i);
                    if (*c).node.flags & PFN_VISIBLE != 0 && n < 20 {
                        put(&mut n, addr_of_mut!((*c).node));
                    }
                    i += 1;
                }
            }
            let g = avoidance_cb_pf_graph(pf_cur_size, layer);
            let gcount = *(g as *const i32);
            let gpoints = *(g.add(16) as *const *mut pf_vis_node);
            let mut i = 0;
            while i < gcount {
                let gp = gpoints.wrapping_offset(i as isize);
                if (*gp).flags & PFN_VISIBLE != 0 {
                    put(&mut n, gp);
                    if n >= 20 || n == visible {
                        break;
                    }
                }
                i += 1;
            }
            k += 1;
        }
        pf_cur_size = saved_size;
    }

    /// 0x4a8600 rect2d_add_point.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_rect2d_add_point(r: *mut rect2d, p: *const vector2) {
        count(C_RECT2D_ADD_POINT);
        (*r).min_x = min_f((*r).min_x, (*p).x);
        (*r).max_x = max_f((*r).max_x, (*p).x);
        (*r).max_y = max_f((*r).max_y, (*p).y);
        (*r).min_y = min_f((*r).min_y, (*p).y);
    }

    /// 0x4a8680 avoid_seglist_add_segment: appends a-b (reusing corners at the same points); -1 when full.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_seglist_add_segment(a: *const vector2, b: *const vector2, wall_a: *mut pf_edge,
                                                                    wall_b: *mut pf_edge, sl: *mut avoid_seglist) -> c_int {
        count(C_ADD_SEGMENT);
        let mut nc = (*sl).num_corners as i32;
        let mut ns = (*sl).num_segs as i32;
        let mut ia = -1;
        let mut ib = -1;
        let mut i = nc - 1;
        while i >= 0 {
            let p = (*corner(sl, i)).pos;
            if (*a).x == p.x && (*a).y == p.y {
                ia = i;
                break;
            }
            i -= 1;
        }
        i = nc - 1;
        while i >= 0 {
            let p = (*corner(sl, i)).pos;
            if (*b).x == p.x && (*b).y == p.y {
                ib = i;
                break;
            }
            i -= 1;
        }
        if ia == -1 {
            if nc == AVOID_SEGLIST_MAX {
                return -1;
            }
            ia = nc;
            nc += 1;
            (*corner(sl, ia)).pos = v2((*a).x, (*a).y);
        }
        if ib == -1 {
            if nc == AVOID_SEGLIST_MAX {
                return -1;
            }
            ib = nc;
            nc += 1;
            (*corner(sl, ib)).pos = v2((*b).x, (*b).y);
        }
        let put_seg = move |ns: &mut i32, a: i32, b: i32, side: Option<i32>, wall: *mut pf_edge| {
            if *ns >= AVOID_SEGLIST_MAX {
                count(C_EV_SEGS_OVER);
            }
            let s = seg(sl, *ns);
            (*s).a = a as i16;
            (*s).b = b as i16;
            if let Some(sd) = side {
                (*s).side = sd;
            }
            (*s).wall = wall;
            *ns += 1;
        };
        put_seg(&mut ns, ia, ib, None, null_mut());
        rs_avoidance_rect2d_add_point(addr_of_mut!((*sl).bounds), addr_of!((*corner(sl, ia)).pos));
        rs_avoidance_rect2d_add_point(addr_of_mut!((*sl).bounds), addr_of!((*corner(sl, ib)).pos));
        if (*sl).flags & AVOID_SEGLIST_AVOID != 0 {
            if !wall_a.is_null() {
                let s = seg(sl, ns - 1);
                rs_avoidance_avoid_seglist_calc_corner_offset(sl, s, wall_a, (*s).a as i32, 1);
            }
            if !wall_b.is_null() {
                let s = seg(sl, ns - 1);
                rs_avoidance_avoid_seglist_calc_corner_offset(sl, s, wall_b, (*s).b as i32, 0);
            }
        } else {
            // ws: a pf_edge on the stack with only a and b set (seg2d_point_left_of reads those).
            let mut ws: pf_edge = zeroed();
            if !wall_a.is_null() {
                ws.a = a as *mut vector2;
                ws.b = b as *mut vector2;
                let ep = if avoidance_cb_seg2d_point_left_of((*wall_a).a, &ws, 0) { (*wall_a).a } else { (*wall_a).b };
                if nc == AVOID_SEGLIST_MAX {
                    return -1;
                }
                let idx = nc;
                nc += 1;
                (*corner(sl, nc - 1)).pos = v2((*ep).x, (*ep).y);
                rs_avoidance_rect2d_add_point(addr_of_mut!((*sl).bounds), addr_of!((*corner(sl, nc - 1)).pos));
                put_seg(&mut ns, idx, ia, Some(0), wall_a);
            }
            if !wall_b.is_null() {
                ws.a = a as *mut vector2;
                ws.b = b as *mut vector2;
                let ep = if avoidance_cb_seg2d_point_left_of((*wall_b).a, &ws, 0) { (*wall_b).a } else { (*wall_b).b };
                if nc == AVOID_SEGLIST_MAX {
                    return -1;
                }
                let idx = nc;
                nc += 1;
                (*corner(sl, nc - 1)).pos = v2((*ep).x, (*ep).y);
                rs_avoidance_rect2d_add_point(addr_of_mut!((*sl).bounds), addr_of!((*corner(sl, nc - 1)).pos));
                put_seg(&mut ns, ib, idx, Some(1), wall_b);
            }
        }
        (*sl).num_corners = nc as i16;
        (*sl).num_segs = ns as i16;
        0
    }

    /// 0x4a89b0 ptr_array_contains.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_ptr_array_contains(value: *const c_void, array: *const *mut c_void, n: c_int) -> bool {
        count(C_PTR_ARRAY_CONTAINS);
        let mut i = 0;
        while i < n {
            if *array.wrapping_offset(i as isize) as *const c_void == value {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 0x4a89e0 avoid_collect_segment_refs: the segments of the used prohibit lists of the size class and layer that
    /// end on `wall`.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_collect_segment_refs(cnt: *mut c_int, refs: *mut avoid_seg_ref_entry, wall: *const pf_edge,
                                                                     size: c_int, layer: c_int) {
        count(C_COLLECT_SEGMENT_REFS);
        for k in 0..NUM_SEGLISTS as i32 {
            let sl = seglist_at(k);
            if (*sl).flags & AVOID_SEGLIST_USED == 0 || (*sl).flags & AVOID_SEGLIST_DOOR == 0 || (*sl).flags & AVOID_SEGLIST_OFF != 0
                || (*sl).layer != layer || (*sl).size != size
            {
                continue;
            }
            let mut i = 0;
            while i < (*sl).num_segs as i32 {
                if (*seg(sl, i)).wall as *const pf_edge == wall {
                    let r = refs.wrapping_offset(*cnt as isize);
                    *cnt += 1;
                    (*r).index = i;
                    (*r).list = sl;
                }
                i += 1;
            }
        }
    }

    /// 0x4a8a60 qsort_cmp_float_asc.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_qsort_cmp_float_asc(a: *const c_void, b: *const c_void) -> c_int {
        count(C_CMP_FLOAT_ASC);
        if *(a as *const f32) < *(b as *const f32) { -1 } else { 1 }
    }

    /// 0x4a8a80 avoid_ref_entry.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_ref_entry(e: *const avoid_seg_ref_entry) -> *mut avoid_seg_ref {
        count(C_REF_ENTRY);
        seg((*e).list, (*e).index)
    }

    /// 0x4a8aa0 avoid_sort_refs_along_segment.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_sort_refs_along_segment(n: c_int, refs: *mut avoid_seg_ref_entry) {
        count(C_SORT_REFS);
        let wl = (*rs_avoidance_avoid_ref_entry(refs)).wall;
        let (wa, wb) = (*(*wl).a, *(*wl).b);
        let dx = wb.x - wa.x;
        let dy = wb.y - wa.y;
        let use_x = absf(dx) > absf(dy);
        let mut i = 0;
        while i < n {
            let r = refs.wrapping_offset(i as isize);
            let s = rs_avoidance_avoid_ref_entry(r);
            let p = if (*s).side != 0 { (*corner((*r).list, (*s).a as i32)).pos } else { (*corner((*r).list, (*s).b as i32)).pos };
            let mut t = if use_x { ((w(p.x) - w(wa.x)) / w(dx)) as f32 } else { ((w(p.y) - w(wa.y)) / w(dy)) as f32 };
            if (*wl).flags & PF_EDGE_SIDE != 0 {
                t = 1.0 - t;
            }
            (*r).t = t;
            i += 1;
        }
        qsort(refs as *mut c_void, n as usize, size_of::<avoid_seg_ref_entry>(), cmp_float_asc);
    }

    unsafe extern "C" fn cmp_float_asc(a: *const c_void, b: *const c_void) -> c_int {
        rs_avoidance_qsort_cmp_float_asc(a, b)
    }

    /// 0x4a8b80 avoid_merge_shared_segments: joins the corners of prohibit lists that end on the same nav wall.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_merge_shared_segments(sl: *mut avoid_seglist) {
        count(C_MERGE_SHARED_SEGMENTS);
        const CAP: usize = 40 + 14 * 30;
        let mut done: [*mut c_void; CAP] = [null_mut(); CAP];
        let mut refs: [avoid_seg_ref_entry; CAP] = zeroed();
        let mut n_done: i32 = 0;
        let mut i = 0;
        while i < (*sl).num_segs as i32 {
            let wl = (*seg(sl, i)).wall;
            if wl.is_null() || ((*wl)._pad0b as i8) < 2 || rs_avoidance_ptr_array_contains(wl as *const c_void, done.as_ptr(), n_done) {
                i += 1;
                continue;
            }
            let mut cnt: c_int = 0;
            rs_avoidance_avoid_collect_segment_refs(&mut cnt, refs.as_mut_ptr(), wl, (*sl).size, (*sl).layer);
            if cnt > 40 {
                count(C_EV_SHARED_REFS);
            }
            if cnt != 1 {
                rs_avoidance_avoid_sort_refs_along_segment(cnt, refs.as_mut_ptr());
                let rp = refs.as_mut_ptr();
                let mut k = 0;
                while k < cnt {
                    let rk = rp.wrapping_offset(k as isize);
                    if (*rs_avoidance_avoid_ref_entry(rk)).side == 0 {
                        if k == 0 {
                            k += 1;
                            continue;
                        }
                        let rprev = rp.wrapping_offset(k as isize - 1);
                        let c = (*rs_avoidance_avoid_ref_entry(rprev)).a as i32;
                        let pc = corner((*rprev).list, c);
                        let cc = (*rs_avoidance_avoid_ref_entry(rk)).a as i32;
                        (*corner((*rk).list, cc)).pos = (*pc).pos;
                        let l = (*rprev).list;
                        let nn = (*rprev).index - 1;
                        let mut sp = seg(l, nn);
                        let mut si = nn;
                        if (*sp).b as i32 != c {
                            sp = seg(l, nn - 1);
                            si = nn - 1;
                        }
                        if si < 0 {
                            count(C_EV_SHARED_NEG);
                        }
                        let ml = (*rk).list;
                        let e = rs_avoidance_avoid_ref_entry(rk);
                        rs_avoidance_avoid_seglist_calc_shared_corner_offset(l, ml, sp, e, (*sp).b as i32, cc);
                    } else {
                        if k == cnt - 1 {
                            k += 1;
                            continue;
                        }
                        let rnext = rp.wrapping_offset(k as isize + 1);
                        let c = (*rs_avoidance_avoid_ref_entry(rnext)).b as i32;
                        let pc = corner((*rnext).list, c);
                        let cc = (*rs_avoidance_avoid_ref_entry(rk)).b as i32;
                        (*corner((*rk).list, cc)).pos = (*pc).pos;
                        let l = (*rnext).list;
                        let nn = (*rnext).index - 1;
                        let mut sp = seg(l, nn);
                        let mut si = nn;
                        if (*sp).a as i32 != c {
                            sp = seg(l, nn - 1);
                            si = nn - 1;
                        }
                        if si < 0 {
                            count(C_EV_SHARED_NEG);
                        }
                        let ml = (*rk).list;
                        let e = rs_avoidance_avoid_ref_entry(rk);
                        rs_avoidance_avoid_seglist_calc_shared_corner_offset(ml, l, e, sp, cc, (*sp).a as i32);
                    }
                    k += 1;
                }
            }
            if n_done >= 40 {
                count(C_EV_SHARED_REFS);
            }
            if (n_done as usize) < CAP {
                done[n_done as usize] = wl as *mut c_void;
            }
            n_done += 1;
            i += 1;
        }
    }

    /// 0x4a8df0 avoid_clip_segments: clips the polygon outline against the nav walls into a new segment list.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_clip_segments(poly: *mut avoid_poly, link: bool) -> c_int {
        count(C_CLIP_SEGMENTS);
        const HCAP: usize = 2048;
        let layer = (*poly).layer as i32;
        let size = (*poly).size as i32;
        let sl = rs_avoidance_avoid_seglist_alloc();
        if sl.is_null() {
            return -1;
        }
        let mut hits: [avoid_clip_hit; HCAP] = zeroed();
        (*sl).num_corners = 0;
        (*sl).num_segs = 0;
        (*sl).size = (*poly).size as i32;
        (*sl).layer = (*poly).layer as i32;
        (*sl).flags = AVOID_SEGLIST_USED;
        (*sl).poly = exact_index(poly as usize, polys_base() as usize, size_of::<avoid_poly>()) as i32;
        (*sl).bounds.min_x = FLT_MAX;
        (*sl).bounds.max_x = -FLT_MAX;
        (*sl).bounds.min_y = FLT_MAX;
        (*sl).bounds.max_y = -FLT_MAX;
        (*sl).flags = if (*poly).flags & 4 != 0 { AVOID_SEGLIST_USED | AVOID_SEGLIST_AVOID } else { AVOID_SEGLIST_USED | AVOID_SEGLIST_DOOR };
        let mut prev: *mut vector2 = poly_point(poly, (*poly).num_points as i32 - 1);
        let v = vector3 { x: (*prev).x, y: 0.0, z: (*prev).y };
        let mut total = 0;
        let mut inside = avoidance_cb_pf_point_is_navigable(&v, size, layer);
        let mut t: f32 = 0.0;
        let mut u: f32 = 0.0;
        let mut i = 0;
        'edges: while i < (*poly).num_points as i32 {
            let cur = poly_point(poly, i);
            let mut nhits: usize = 0;
            let n = avoidance_cb_pf_cells_along_segment(layer, size, prev, cur);
            let id = avoidance_cb_pf_next_search_id();
            let cells = addr_of!(pf_grid_cell_results) as *const *mut pf_grid_cell;
            let mut j = 0;
            while j < n {
                let cell = *cells.wrapping_offset(j as isize);
                let mut m = 0;
                while m < (*cell).num_walls as i32 {
                    let wl = *(*cell).walls.wrapping_offset(m as isize);
                    if (*wl).flags & PF_EDGE_DOOR != 0 || (*wl).search_id == id {
                        m += 1;
                        continue;
                    }
                    (*wl).search_id = id;
                    if avoidance_cb_seg2d_intersect_params(prev, cur, (*wl).a, (*wl).b, &mut t, &mut u)
                        && rs_avoidance_seg_params_in_range(&t, &u)
                    {
                        if nhits == 98 {
                            count(C_EV_CLIP_HITS);
                        }
                        if nhits < HCAP {
                            hits[nhits] = avoid_clip_hit { t, wall: wl };
                            nhits += 1;
                        }
                        total += 1;
                    }
                    m += 1;
                }
                j += 1;
            }
            let mut from = v2((*prev).x, (*prev).y);
            if nhits == 0 {
                if inside && rs_avoidance_avoid_seglist_add_segment(&from, cur, null_mut(), null_mut(), sl) == -1 {
                    break 'edges;
                }
            } else {
                if nhits > 1 {
                    qsort(hits.as_mut_ptr() as *mut c_void, nhits, size_of::<avoid_clip_hit>(), cmp_float_asc);
                }
                for k in 0..nhits {
                    let tk = hits[k].t;
                    let hit = v2(((w((*cur).x) - w((*prev).x)) * w(tk) + w((*prev).x)) as f32,
                                 ((w((*cur).y) - w((*prev).y)) * w(tk) + w((*prev).y)) as f32);
                    let wprev = if k == 0 { null_mut() } else { hits[k - 1].wall };
                    if inside && rs_avoidance_avoid_seglist_add_segment(&from, &hit, wprev, hits[k].wall, sl) == -1 {
                        rs_avoidance_avoid_seglist_mark_free(sl);
                        return -1;
                    }
                    from = hit;
                    inside = !inside;
                }
                if inside && rs_avoidance_avoid_seglist_add_segment(&from, cur, hits[nhits - 1].wall, null_mut(), sl) == -1 {
                    break 'edges;
                }
            }
            prev = cur;
            i += 1;
        }
        if i < (*poly).num_points as i32 || total % 2 != 0 {
            rs_avoidance_avoid_seglist_mark_free(sl);
            return -1;
        }
        let mut k = 0;
        while k < (*sl).num_segs as i32 {
            let s = seg(sl, k);
            if !(*s).wall.is_null() {
                (*(*s).wall).flags |= 0x20;
                (*(*s).wall)._pad0b = (*(*s).wall)._pad0b.wrapping_add(1);
                if avoid_backup_seg_count <= 99 {
                    *(addr_of_mut!(avoid_backup_segs) as *mut *mut pf_edge).wrapping_offset(avoid_backup_seg_count as isize) = (*s).wall;
                    avoid_backup_seg_count += 1;
                } else {
                    printf!(c"ran out of backup segs".as_ptr());
                }
            }
            let ca = corner(sl, (*s).a as i32);
            (*ca).offset_state = ((*ca).offset_state == -1) as i32;
            let cb = corner(sl, (*s).b as i32);
            (*cb).offset_state = ((*cb).offset_state == -1) as i32;
            k += 1;
        }
        if (*sl).flags & AVOID_SEGLIST_DOOR != 0 && total > 0 {
            rs_avoidance_avoid_merge_shared_segments(sl);
        }
        k = 0;
        while k < (*sl).num_segs as i32 {
            rs_avoidance_avoid_seglist_ensure_corner_offset(sl, (*seg(sl, k)).a as i32);
            rs_avoidance_avoid_seglist_ensure_corner_offset(sl, (*seg(sl, k)).b as i32);
            k += 1;
        }
        k = 0;
        while k < (*sl).num_corners as i32 {
            let c = corner(sl, k);
            let pp: *mut vector2 = if (*sl).flags & AVOID_SEGLIST_DOOR != 0 {
                addr_of_mut!((*c).pos)
            } else {
                (*c).pushed.x = (w((*c).offset.x) * w(0.03f32) + w((*c).pos.x)) as f32;
                (*c).pushed.y = (w((*c).offset.y) * w(0.03f32) + w((*c).pos.y)) as f32;
                addr_of_mut!((*c).pushed)
            };
            (*c).node.pos = pp;
            (*c).node._pad0a = 0;
            (*c).node.num_links = 0;
            (*c).node.layer = layer as i16;
            (*c).node.flags = PFN_SKIP_DOOR_LISTS;
            (*c).node.links = rs_avoidance_avoid_link_block_alloc() as *mut *mut pf_vis_node;
            k += 1;
        }
        if link {
            timer();
            for j in 0..NUM_SEGLISTS as i32 {
                let o = seglist_at(j);
                if (*o).flags & AVOID_SEGLIST_USED != 0 && (*o).flags & AVOID_SEGLIST_OFF == 0 && (*o).size == (*sl).size
                    && (*o).layer == (*sl).layer
                {
                    rs_avoidance_avoid_do_poly_seg_list_links(o);
                }
            }
            timer();
        }
        exact_index(sl as usize, seglists_base() as usize, size_of::<avoid_seglist>()) as c_int
    }

    /// 0x4a93c0 avoid_qsort_cmp_poly_word: polygon indices, more points first.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_qsort_cmp_poly_word(a: *const c_void, b: *const c_void) -> c_int {
        count(C_CMP_POLY_WORD);
        (*poly_at(*(b as *const i32))).num_points as i32 - (*poly_at(*(a as *const i32))).num_points as i32
    }

    unsafe extern "C" fn cmp_poly_word(a: *const c_void, b: *const c_void) -> c_int {
        rs_avoidance_avoid_qsort_cmp_poly_word(a, b)
    }

    /// 0x4a9400 avoid_age_segments: undoes the reference counts raised since the last reset of the backup count.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_age_segments() {
        count(C_AGE_SEGMENTS);
        let segs = addr_of_mut!(avoid_backup_segs) as *mut *mut pf_edge;
        let mut i = 0;
        while i < avoid_backup_seg_count {
            let wl = *segs.wrapping_offset(i as isize);
            if ((*wl)._pad0b as i8) > 0 {
                (*wl)._pad0b = (*wl)._pad0b.wrapping_sub(1);
            }
            if (*wl)._pad0b == 0 {
                (*wl).flags &= !0x20;
            }
            i += 1;
        }
    }

    /// 0x4a9440 avoid_create_obstacle_polys: the polygon of a new obstacle, alone or merged with the overlapping
    /// polygons of its kind, size class and layer.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_create_obstacle_polys(ob: *mut avoid_obstacle, link: bool) -> bool {
        count(C_CREATE_OBSTACLE_POLYS);
        let mut prohibit_list = [0i32; 14];
        let mut avoid_list = [0i32; 14];
        let prohibit = (((!((*ob).flags as u8)) as i8 as i32) & AVOID_OB_AVOID as i32) >> 2;
        let mut n_prohibit = 0usize;
        let mut n_avoid = 0usize;
        for i in 0..NUM_POLYS as i32 {
            let p = poly_at(i);
            if (*p).flags & 1 == 0 || (*p).size != (*ob).size || (*p).layer != (*ob).layer
                || !rs_avoidance_rect2d_overlap((*p).bounds, (*ob).bounds)
            {
                continue;
            }
            let mut k = 0;
            while k < (*p).count as i32 {
                let o = ob_at(*poly_ob(p, k) as i32);
                if rs_avoidance_rect2d_overlap((*o).bounds, (*ob).bounds) && rs_avoidance_avoid_obstacles_overlap(o, ob) {
                    if (*p).flags as u16 & AVOID_OB_PROHIBIT != 0 {
                        prohibit_list[n_prohibit] = i;
                        n_prohibit += 1;
                    } else {
                        avoid_list[n_avoid] = i;
                        n_avoid += 1;
                    }
                    break;
                }
                k += 1;
            }
        }
        let (n, list): (usize, *mut i32) =
            if prohibit == 1 { (n_prohibit, prohibit_list.as_mut_ptr()) } else { (n_avoid, avoid_list.as_mut_ptr()) };
        let poly = rs_avoidance_avoid_poly_alloc();
        if poly.is_null() {
            return false;
        }
        let l0 = *list;
        let r: i32;
        if n == 0 {
            if !rs_avoidance_avoid_poly_from_obstacle(poly, ob) {
                return false;
            }
            (*poly).seglist = rs_avoidance_avoid_clip_segments(poly, link) as i16;
            if (*poly).seglist == -1 {
                rs_avoidance_avoid_area_free(poly as *mut c_void);
                return false;
            }
            return true;
        }
        if n == 1 {
            if (*poly_at(l0)).count > 3 {
                return false;
            }
            memcpy(poly as *mut c_void, poly_at(l0) as *const c_void, size_of::<avoid_poly>());
            avoid_backup_seg_count = 0;
            if !rs_avoidance_avoid_merge_obstacle_polys(poly, ob) {
                puts(c"add_primative_to_avoid_poly failed".as_ptr());
                rs_avoidance_avoid_area_free(poly as *mut c_void);
                return false;
            }
            (*seglist_at((*poly_at(l0)).seglist as i32)).flags |= AVOID_SEGLIST_OFF;
            r = rs_avoidance_avoid_clip_segments(poly, link) as i16 as i32;
        } else {
            if n > 3 {
                rs_avoidance_avoid_area_free(poly as *mut c_void);
                return false;
            }
            let mut total = 0;
            for i in 0..n {
                total += (*poly_at(*list.add(i))).count as i32;
            }
            if total > 3 {
                rs_avoidance_avoid_area_free(poly as *mut c_void);
                return false;
            }
            qsort(list as *mut c_void, n, size_of::<i32>(), cmp_poly_word);
            let l0 = *list;
            memcpy(poly as *mut c_void, poly_at(l0) as *const c_void, size_of::<avoid_poly>());
            if !rs_avoidance_avoid_merge_obstacle_polys(poly, ob) {
                rs_avoidance_avoid_area_free(poly as *mut c_void);
                return false;
            }
            for i in 1..n {
                let q = poly_at(*list.add(i));
                let mut c = 0;
                while c < (*q).count as i32 {
                    let mut k = 0;
                    while k < (*q).count as i32 {
                        if *poly_ob(q, k) as i32 == -1 {
                            k += 1;
                            continue;
                        }
                        let o = ob_at(*poly_ob(q, k) as i32);
                        if !rs_avoidance_rect2d_overlap((*poly).bounds, (*o).bounds) || (*poly).count <= 0 {
                            k += 1;
                            continue;
                        }
                        let mut m = 0;
                        while m < (*poly).count as i32 {
                            let pm = ob_at(*poly_ob(poly, m) as i32);
                            if !rs_avoidance_rect2d_overlap((*pm).bounds, (*o).bounds) {
                                m += 1;
                                continue;
                            }
                            if rs_avoidance_avoid_obstacles_overlap(pm, o) {
                                *poly_ob(q, k) = -1;
                                rs_avoidance_avoid_merge_obstacle_polys(poly, o);
                                break;
                            }
                            puts(c"bad intersection -- multiple avoid_polys".as_ptr());
                            m += 1;
                        }
                        k += 1;
                    }
                    c += 1;
                }
            }
            for i in 0..n {
                (*seglist_at((*poly_at(*list.add(i))).seglist as i32)).flags |= AVOID_SEGLIST_OFF;
            }
            r = rs_avoidance_avoid_clip_segments(poly, link);
        }
        if r < 0 {
            puts(c"create_obstacle_poly_from_avoid_poly failed".as_ptr());
            rs_avoidance_avoid_age_segments();
            (*seglist_at((*poly_at(*list)).seglist as i32)).flags &= !AVOID_SEGLIST_OFF;
            rs_avoidance_avoid_area_free(poly as *mut c_void);
            return false;
        }
        (*poly).seglist = r as i16;
        for i in 0..n {
            let li = *list.add(i);
            rs_avoidance_avoid_seglist_free(seglist_at((*poly_at(li)).seglist as i32));
            rs_avoidance_avoid_area_free(poly_at(li) as *mut c_void);
        }
        true
    }

    /// 0x4a9b40 avoid_area_add: an obstacle for size class 1 (jittered) and one for size class 2.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_add(d: *mut avoid_area_desc) -> c_int {
        count(C_AREA_ADD);
        let area = rs_avoidance_avoid_area_alloc();
        if area.is_null() {
            return -1;
        }
        let mut flags: c_int = ((*d).shape != 0) as c_int + 1;
        if (*d)._unk00 == 0 {
            flags |= 8;
        } else {
            flags |= 4;
        }
        let mut rv = vector3::default();
        avoidance_cb_random_direction(&mut rv);
        let mut r = v2(rv.x, rv.z);
        normalize(&mut r);
        let dc = v2((*d).cx, (*d).cz);
        let da = v2((*d).ax, (*d).az);
        let db = v2((*d).bx, (*d).bz);
        let centre = add(scale(0.3, r), dc);
        avoidance_cb_random_direction(&mut rv);
        r = v2(rv.x, rv.z);
        normalize(&mut r);
        let mut axis = add(scale(0.1, r), da);
        normalize(&mut axis);
        let perp = v2(-axis.y, axis.x);
        let mut ha = scale((*d).extent_a, axis);
        let mut hb = scale((*d).extent_b, perp);
        let put = move |ob: c_int| {
            if ob >= 0 {
                *(addr_of_mut!((*area).obstacles) as *mut i8).wrapping_offset((*area).count as isize) = ob as i8;
                (*area).count = (*area).count.wrapping_add(1);
            } else {
                puts(c"AA - primative not added!!".as_ptr());
            }
        };
        put(rs_avoidance_avoid_add_primitive(&centre, flags, &ha, &hb, 1, (*d).owner));
        ha = scale((*d)._unk28 + (*d).extent_a, da);
        hb = scale((*d)._unk28 + (*d).extent_b, db);
        put(rs_avoidance_avoid_add_primitive(&centre, flags, &ha, &hb, 2, (*d).owner));
        if (*area).count == 0 {
            rs_avoidance_avoid_area_free(area as *mut c_void);
            return -1;
        }
        exact_index(area as usize, areas_base() as usize, size_of::<avoid_area>()) as c_int
    }

    /// 0x4a9d60 avoid_reset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_reset() {
        count(C_RESET);
        memset(addr_of_mut!(avoid_polys) as *mut c_void, 0, size_of::<[avoid_poly; NUM_POLYS]>());
        memset(addr_of_mut!(avoid_obstacles) as *mut c_void, 0, size_of::<[avoid_obstacle; NUM_OBSTACLES]>());
        memset(addr_of_mut!(avoid_seglists) as *mut c_void, 0, size_of::<[avoid_seglist; NUM_SEGLISTS]>());
        memset(addr_of_mut!(avoid_link_blocks) as *mut c_void, 0, size_of::<[avoid_link_block; NUM_LINK_BLOCKS]>());
        memset(addr_of_mut!(avoid_areas) as *mut c_void, 0, size_of::<[avoid_area; NUM_AREAS]>());
        memset(addr_of_mut!(avoid_obstacle_counts_b) as *mut c_void, 0, 60);
        memset(addr_of_mut!(avoid_obstacle_counts) as *mut c_void, 0, 60);
        memset(addr_of_mut!(avoid_spline_point_counts) as *mut c_void, 0, 60);
        memset(addr_of_mut!(avoid_spline_points) as *mut c_void, 0, size_of::<[avoid_spline_point; NUM_SPLINE_POINTS]>());
        memset(addr_of_mut!(avoid_splines) as *mut c_void, 0, size_of::<[avoid_spline; NUM_SPLINES]>());
        avoid_backup_seg_count = 0;
    }

    /// 0x4a9df0 avoid_area_remove.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_remove(slot: c_int) {
        count(C_AREA_REMOVE);
        if slot < 0 || slot >= NUM_AREAS as i32 {
            return;
        }
        let area = areas_base().add(slot as usize);
        if (*area).flags & 1 == 0 || avoidance_no_remove != 0 {
            return;
        }
        let mut i = 0;
        while i < (*area).count as i32 {
            let ob = ob_at(*(addr_of!((*area).obstacles) as *const i8).wrapping_offset(i as isize) as i32);
            if (*ob).flags & AVOID_OB_USED == 0 {
                return;
            }
            rs_avoidance_avoid_area_rebuild(ob);
            i += 1;
        }
        rs_avoidance_avoid_area_free(area as *mut c_void);
    }

    /// 0x4a9e60 avoid_obstacles_overlap.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_obstacles_overlap(a: *const avoid_obstacle, b: *const avoid_obstacle) -> bool {
        count(C_OBSTACLES_OVERLAP);
        let a_box = (*a).flags & AVOID_OB_BOX != 0;
        let b_box = (*b).flags & AVOID_OB_BOX != 0;
        if a_box && b_box {
            return rs_avoidance_avoid_box_box_overlap(a, b);
        }
        if a_box {
            return rs_avoidance_avoid_poly_points_in_box(a, b);
        }
        if b_box {
            return rs_avoidance_avoid_poly_points_in_box(b, a);
        }
        rs_avoidance_avoid_poly_points_in_circle(a, b)
    }

    /// 0x4a9eb0 avoid_add_primitive: an obstacle (box or octagon) and its polygon; the obstacle index or -1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_add_primitive(centre: *const vector2, flags: c_int, a: *const vector2, b: *const vector2,
                                                              size: c_int, layer: c_int) -> c_int {
        count(C_ADD_PRIMITIVE);
        if avoidance_enabled == 0 {
            return -1;
        }
        timer();
        let ob = rs_avoidance_avoid_obstacle_alloc();
        if ob.is_null() {
            return -1;
        }
        (*ob).centre = v2((*centre).x, (*centre).y);
        (*ob).size = size as i16;
        (*ob).layer = layer as i16;
        let cnt = if flags & 4 != 0 {
            (*ob).flags = AVOID_OB_PROHIBIT;
            count_at(addr_of_mut!(avoid_obstacle_counts) as *mut i8, size, layer)
        } else {
            (*ob).flags = AVOID_OB_AVOID;
            count_at(addr_of_mut!(avoid_obstacle_counts_b) as *mut i8, size, layer)
        };
        *cnt = (*cnt).wrapping_add(1);
        let (c, av, bv) = (*centre, *a, *b);
        let (cx, cy, ax, ay, bx, by) = (w(c.x), w(c.y), w(av.x), w(av.y), w(bv.x), w(bv.y));
        let pts = ob_point(ob, 0);
        let set = move |i: isize, x: f64, y: f64| {
            *pts.offset(i) = v2(x as f32, y as f32);
        };
        if flags & 1 != 0 {
            (*ob).flags |= AVOID_OB_BOX | AVOID_OB_USED;
            (*ob).num_points = 4;
            set(0, cx + ax + bx, ay + cy + by);
            set(1, cx - ax + bx, cy - ay + by);
            set(2, cx - ax - bx, cy - ay - by);
            set(3, cx + ax - bx, ay + cy - by);
            let mut ta = av;
            let mut tb = bv;
            (*ob).half_a = normalize(&mut ta);
            (*ob).axis_a = ta;
            (*ob).half_b = normalize(&mut tb);
            (*ob).axis_b = tb;
        } else {
            (*ob).flags |= AVOID_OB_CIRCLE | AVOID_OB_USED;
            (*ob).num_points = 8;
            let k = w(0.4142135f32);
            set(0, ax * k + cx + bx, ay * k + cy + by);
            set(1, cx - ax * k + bx, cy - ay * k + by);
            set(2, cx - ax + bx * k, cy - ay + by * k);
            set(3, cx - ax - bx * k, cy - ay - by * k);
            set(4, cx - ax * k - bx, cy - ay * k - by);
            set(5, ax * k + cx - bx, ay * k + cy - by);
            set(6, cx + ax - bx * k, ay + cy - by * k);
            let kb = v2(bv.x * 0.4142135, bv.y * 0.4142135);
            let ca = v2(c.x + av.x, av.y + c.y);
            *pts.offset(7) = add(ca, kb);
            let mut ta = av;
            let h = normalize(&mut ta);
            (*ob).half_b = h;
            (*ob).half_a = h;
            (*ob).axis_a = ta;
            (*ob).axis_b = v2(-ta.y, ta.x);
            let mut sum = add((*ob).axis_a, (*ob).axis_b);
            normalize(&mut sum);
            (*ob).axis_c = sum;
            (*ob).axis_d = v2(-sum.y, sum.x);
        }
        let mut r = rect2d { max_x: -FLT_MAX, max_y: -FLT_MAX, min_x: FLT_MAX, min_y: FLT_MAX };
        let mut i = 0;
        while i < (*ob).num_points as i32 {
            let p = *ob_point(ob, i);
            r.max_x = max_f(r.max_x, p.x);
            r.min_x = min_f(r.min_x, p.x);
            r.max_y = max_f(r.max_y, p.y);
            r.min_y = min_f(r.min_y, p.y);
            i += 1;
        }
        (*ob).bounds = r;
        let ok = rs_avoidance_avoid_create_obstacle_polys(ob, true);
        timer();
        if !ok {
            rs_avoidance_avoid_obstacle_free(ob);
            return -1;
        }
        ob_index(ob) as c_int
    }

    /// 0x4aa3e0 avoid_poly_get.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_get(s: *mut avoid_seglist) -> *mut avoid_poly {
        count(C_POLY_GET);
        poly_at((*s).poly)
    }

    /// 0x4aa400 avoid_poly_add_search_nodes: the extra path length of an A* edge through an obstacle.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_poly_add_search_nodes(sg: *const avoid_prim, ob: *const avoid_obstacle) -> f32 {
        count(C_POLY_ADD_SEARCH_NODES);
        if !rs_avoidance_avoid_prim_overlap(ob, sg, 0.0) {
            return 0.0;
        }
        let a = ob_point(sg, 0);
        let mut inside = 0;
        let mut a_inside = false;
        if rs_avoidance_avoid_prim_test(a, ob, 0.0) {
            a_inside = true;
            inside = 1;
        }
        let b = ob_point(sg, 1);
        if rs_avoidance_avoid_prim_test(b, ob, 0.0) {
            inside += 1;
        }
        if inside == 2 {
            return (*sg).half_a;
        }
        let mut hits = [vector2::default(); 2];
        let mut nhits = 0usize;
        let mut t: f32 = 0.0;
        let mut u: f32 = 0.0;
        let n = (*ob).num_points as i32;
        let mut j = n - 1;
        let mut i = 0;
        while i < n {
            if avoidance_cb_seg2d_intersect_params(a, b, ob_point(ob, j), ob_point(ob, i), &mut t, &mut u)
                && u >= 0.0 && u <= 1.0 && t >= 0.0 && t <= 1.0
            {
                hits[nhits] = add(scale(t, sub(*b, *a)), *a);
                nhits += 1;
                if nhits == 2 {
                    break;
                }
                if inside == 1 && nhits == 1 {
                    break;
                }
            }
            j = i;
            i += 1;
        }
        if nhits == 2 {
            let d = sub(hits[1], hits[0]);
            return avoidance_cb_vector2_len(&d);
        }
        if nhits == 1 {
            let d = if a_inside { sub(hits[0], *a) } else { sub(hits[0], *b) };
            return avoidance_cb_vector2_len(&d);
        }
        0.0
    }

    /// 0x4aa630 avoid_point_blocked: the x / z point inside a prohibit obstacle of the layer and size (margin 0.05).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_point_blocked(pos: *const vector3, layer: c_int, size: c_int) -> bool {
        count(C_POINT_BLOCKED);
        let p = v2((*pos).x, (*pos).z);
        for i in 0..NUM_OBSTACLES {
            let ob = obstacles_base().add(i);
            let f = (*ob).flags as u8 as u16;
            if f & AVOID_OB_USED != 0 && f & AVOID_OB_PROHIBIT != 0 && (*ob).layer as i32 == layer && (*ob).size as i32 == size
                && rs_avoidance_avoid_prim_test(&p, ob, 0.05)
            {
                return true;
            }
        }
        false
    }

    /// 0x4aa6b0 avoid_area_contains_point (margin -0.25).
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_area_contains_point(pos: *const vector3, layer: c_int, size: c_int, area: c_int) -> bool {
        count(C_AREA_CONTAINS_POINT);
        let p = v2((*pos).x, (*pos).z);
        let aa = areas_base().wrapping_offset(area as isize);
        if (*aa).flags & 1 == 0 {
            return false;
        }
        let mut i = 0;
        while i < (*aa).count as i32 {
            let ob = ob_at(*(addr_of!((*aa).obstacles) as *const i8).wrapping_offset(i as isize) as i32);
            if (*ob).flags & AVOID_OB_USED != 0 && layer == (*ob).layer as i32 && size == (*ob).size as i32
                && rs_avoidance_avoid_prim_test(&p, ob, -0.25)
            {
                return true;
            }
            i += 1;
        }
        false
    }

    /// 0x4aa760 avoid_record_axis_at: &corners[corner].offset.
    #[no_mangle]
    pub unsafe extern "C" fn rs_avoidance_avoid_record_axis_at(sl: *mut avoid_seglist, cn: c_int) -> *mut vector2 {
        count(C_RECORD_AXIS_AT);
        addr_of_mut!((*corner(sl, cn)).offset)
    }
}
