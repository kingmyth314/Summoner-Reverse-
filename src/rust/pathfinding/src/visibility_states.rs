//! Round 5 of the parallel Rust port (2026-12-15; src/rust/notes/visibility_states.md): two units in one module.
//!
//! - game/pathfinding_visibility.cpp, the point visibility of the pathfinding graphs (a rotational sweep: the graph
//!   points sorted by direction round the query point, the cell edges below it as the initial edge lists, then each
//!   point tested against the nearest edge of its layer while its two wall edges are swapped in or out). All 11
//!   functions. Only `determine_point_visibility` is called from outside, by the pathfinding search's
//!   `pf_compute_endpoint_visibility` when the console's `precalc_vis_method` is on (off by default).
//! - game/unnamed_states_0x431870.cpp, the boot (1), title (2) and load-game (8) states of the game sequence, the
//!   build stamp screen, `game_change_level` and the `us_open_demo` console command. 14 functions; the static
//!   initialisers, constructors and destructors stay C++.
//!
//! The arithmetic follows the 64-bit build (`-ffp-eval-method=double`: every expression in f64, rounded to f32 at
//! stores, arguments and returns), with the round-5 fixes D27213-D27215 (the values the binary keeps on the x87 stack:
//! the sort's other-point differences, float_lerp_range's unrounded result and the d < 0 test of the initial edge
//! lists, the BSP side value). See `maths`.
//!
//! All data stays C++'s: the pathvis_* globals, pf_graphs and the selected size and layer, the states unit's flags
//! and screen objects, level_info, game_flags, the console's globals. The records are `#[repr(C)]` mirrors with size
//! and offset asserts (the same numbers are static_asserts in engine/rust/visibility_states_rust.h). Every call out of
//! the module goes through an `extern "C"` shim `rs_visibility_states_cb_*` (modern/rust_visibility_states.cpp),
//! except strcpy and _stricmp, called in the C runtime directly. Calls between the module's own functions are plain
//! Rust calls, each counted, in the C++'s order.
//!
//! Undefined behaviour of the original, and what the Rust does:
//! - determine_point_visibility stores a 51st and later point of one sweep ray past its `pending[50]` (the C++ writes
//!   over its stack frame). The Rust keeps 1024 entries, counts each store past 50 (C_EV_PENDING_OVER) and drops
//!   stores past 1024 (C_EV_PENDING_DROP).
//! - pathvis_bsp_contains loops for ever on a node of an unknown type (as the C++); counted (C_EV_BSP_TYPE) once.
//! - An exhausted edge pool (100 edges) calls DebugError for ever (VSDK_ERROR's `for (;;)`), as the C++.
//!
//! `cargo test` builds only `maths` and its tests: the game part refers to C++ globals and shims that a host test
//! does not link.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

/// The float arithmetic of the visibility unit, as the 64-bit build (with D27213-D27215) evaluates it.
pub mod maths {
    /// float_lerp_range's expression in double, without its return's rounding (D27214).
    #[inline(always)]
    pub fn lerp_range_wide(x: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f64 {
        (y1 as f64 - y0 as f64) / (x1 as f64 - x0 as f64) * (x as f64 - x0 as f64) + y0 as f64
    }
    /// The BSP split by a line (pathvis_bsp_contains, type 2): the side of p against the edge a-b, unrounded (D27215).
    #[inline(always)]
    pub fn bsp_side(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f64 {
        let nx = by as f64 - ay as f64;
        let ny = ax as f64 - bx as f64;
        (py as f64 - ay as f64) * ny + (px as f64 - ax as f64) * nx
    }
    /// The midpoint coordinate of do_single_vis_check: `(b + a) * 0.5f` in double, rounded.
    #[inline(always)]
    pub fn mid(a: f32, b: f32) -> f32 {
        ((b as f64 + a as f64) * 0.5) as f32
    }
    /// sort_points_clockwise's tie break: the new point (dx, dy: stored floats) nearer than the listed one, whose
    /// differences stay unrounded (D27213).
    #[inline(always)]
    pub fn nearer(dx: f32, dy: f32, px: f32, py: f32, ptx: f32, pty: f32) -> bool {
        let pdx = px as f64 - ptx as f64;
        let pdy = py as f64 - pty as f64;
        (dy as f64) * (dy as f64) + (dx as f64) * (dx as f64) < pdy * pdy + pdx * pdx
    }
    /// add_or_remove_edge's parallel test: `sdx * rdy - sdy * rdx != 0` in double.
    #[inline(always)]
    pub fn not_parallel(sdx: f32, sdy: f32, rdx: f32, rdy: f32) -> bool {
        (sdx as f64) * (rdy as f64) - (sdy as f64) * (rdx as f64) != 0.0
    }
    /// A dot product of two float pairs, rounded to the float local (dotn, dotp).
    #[inline(always)]
    pub fn dot(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        ((ax as f64) * (bx as f64) + (ay as f64) * (by as f64)) as f32
    }
    /// `(a - b) / dist` with the difference unrounded (make_initial_edge_tree's dx / dy).
    #[inline(always)]
    pub fn div_diff(a: f32, b: f32, dist: f32) -> f32 {
        ((a as f64 - b as f64) / dist as f64) as f32
    }
    /// `(float)sqrt(x * x + y * y)`.
    #[inline(always)]
    pub fn length(x: f32, y: f32) -> f32 {
        crate::glue::sqrt_f64((x as f64) * (x as f64) + (y as f64) * (y as f64)) as f32
    }
    /// The timing report's `cycles * 100.0f / total` (double, for %.1f).
    #[inline(always)]
    pub fn percent(cycles: i32, total: f32) -> f64 {
        cycles as f64 * 100.0 / total as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn lerp_unrounded() {
            // float_lerp_range(0.3, 0, 0, 1, 0.7) = 0.21 exactly in double; the float return would round it.
            let w = lerp_range_wide(0.3, 0.0, 0.0, 1.0, 0.7);
            assert_eq!(w, (0.7f32 as f64) * (0.3f32 as f64));
            assert_ne!(w, (w as f32) as f64);
        }
        #[test]
        fn side_keeps_the_normal_unrounded() {
            // b.y - a.y = 1000.25 - 0.0001 is not a float: the rounded normal gives another side value.
            let s = bsp_side(1.0, 1.0, 0.0001, 0.0001, 3.0, 1000.25);
            let nx = (1000.25f32 - 0.0001f32) as f64;
            let ny = (0.0001f32 - 3.0f32) as f64;
            let rounded = (1.0f32 as f64 - 0.0001f32 as f64) * ny + (1.0f32 as f64 - 0.0001f32 as f64) * nx;
            assert_ne!(s, rounded);
        }
        #[test]
        fn mid_and_dot() {
            assert_eq!(mid(1.0, 2.0), 1.5);
            assert_eq!(dot(1.0, 2.0, 3.0, 4.0), 11.0);
            assert!(not_parallel(1.0, 0.0, 0.0, 1.0));
            assert!(!not_parallel(2.0, 2.0, 1.0, 1.0));
            assert_eq!(length(3.0, 4.0), 5.0);
            assert_eq!(div_diff(3.0, 1.0, 4.0), 0.5);
            assert!(nearer(1.0, 0.0, 2.0, 0.0, 0.0, 0.0));
            assert!(!nearer(2.0, 0.0, 2.0, 0.0, 0.0, 0.0));
            assert_eq!(percent(50, 200.0), 25.0);
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths;
    use core::ffi::{c_char, c_void};
    use core::mem::{size_of, zeroed};
    use core::ptr::{addr_of_mut, null, null_mut};

    // ---- The counters (the glue's F_* order), then the events ----
    pub const C_SORT_POINTS_CLOCKWISE: usize = 0;
    pub const C_MAKE_INITIAL_EDGE_TREE: usize = 1;
    pub const C_ADD_EDGE_NODE: usize = 2;
    pub const C_EDGE_POOL_INIT: usize = 3;
    pub const C_INSERT_SORTED: usize = 4;
    pub const C_ADD_OR_REMOVE_EDGE: usize = 5;
    pub const C_FREE_EDGE_NODE: usize = 6;
    pub const C_INSERT_BY_SIDE: usize = 7;
    pub const C_DO_SINGLE_VIS_CHECK: usize = 8;
    pub const C_DETERMINE_POINT_VISIBILITY: usize = 9;
    pub const C_BSP_CONTAINS: usize = 10;
    pub const C_GAME_CHANGE_LEVEL: usize = 11;
    pub const C_CMD_US_OPEN_DEMO: usize = 12;
    pub const C_STATE_BOOT_ENTER: usize = 13;
    pub const C_BUILD_STAMP_SHOW: usize = 14;
    pub const C_STATE_BOOT_LEAVE: usize = 15;
    pub const C_STATE_BOOT_FRAME: usize = 16;
    pub const C_STATE_TITLE_ENTER: usize = 17;
    pub const C_STATE_TITLE_FRAME: usize = 18;
    pub const C_STATE_LOADGAME_ENTER: usize = 19;
    pub const C_LOADGAME_LEVEL_LIST_CB: usize = 20;
    pub const C_LOADGAME_LIST_DBLCLICK_CB: usize = 21;
    pub const C_LOADGAME_LOAD_CB: usize = 22;
    pub const C_STATE_LOADGAME_FRAME: usize = 23;
    pub const C_STATE_LOADGAME_LEAVE: usize = 24;
    pub const C_EV_PENDING_OVER: usize = 25;
    pub const C_EV_PENDING_DROP: usize = 26;
    pub const C_EV_BSP_TYPE: usize = 27;
    pub const C_COUNT: usize = 28;
    rs_counters!(rs_visibility_states_counters, VisibilityStatesCounters, C_COUNT);

    // ---- Mirrors (64-bit layouts; engine/rust/visibility_states_rust.h asserts the same) ----
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct vector2 {
        pub x: f32,
        pub y: f32,
    }
    #[repr(C)]
    pub struct seg2d {
        pub a: *mut vector2,
        pub b: *mut vector2,
    }
    #[repr(C)]
    pub struct pf_edge {
        pub a: *mut vector2,
        pub b: *mut vector2,
        pub flags: u16,
        pub door: u8,
        pub pad0b: u8,
        pub search_id: i32,
    }
    #[repr(C)]
    pub struct pf_vis_node {
        pub pos: *mut vector2,
        pub flags: u16,
        pub layer: i16,
        pub num_links: i16,
        pub pad0a: i16,
        pub links: *mut *mut pf_vis_node,
        pub edges: [*mut pf_edge; 2],
        pub next_open: *mut pf_vis_node,
        pub parent: *mut pf_vis_node,
        pub g: f32,
        pub f: f32,
    }
    #[repr(C)]
    pub struct pf_cell {
        pub num_edges: i32,
        pub edges: *mut pf_edge,
        pub unk08: i32,
        pub bounds: [f32; 4],
        pub next: *mut pf_cell,
    }
    #[repr(C)]
    pub struct pf_bsp {
        pub type_: i32,
        pub data: *mut c_void,
        pub front: *mut pf_bsp,
        pub back: *mut pf_bsp,
    }
    #[repr(C)]
    pub struct pf_graph {
        pub count: i32,
        pub count_b: i32,
        pub unk08: i32,
        pub num_bsp: i32,
        pub points: *mut pf_vis_node,
        pub points_b: *mut pf_vis_node,
        pub unk18: i32,
        pub bsp: *mut pf_bsp,
        pub cells: *mut pf_cell,
        pub rest: [u64; 9],
    }
    #[repr(C)]
    pub struct pathvis_edge {
        pub a: *mut vector2,
        pub b: *mut vector2,
        pub unk08: i32,
        pub unk0c: i32,
        pub dist: f32,
        pub dx: f32,
        pub dy: f32,
        pub tag: i32,
        pub prev: *mut pathvis_edge,
        pub next: *mut pathvis_edge,
    }
    /// file_find_list / the head of file_find_node (vsdk/vfile/file.h).
    #[repr(C)]
    pub struct file_find_list {
        pub next: *mut file_find_list,
        pub prev: *mut file_find_list,
    }
    const _: () = {
        assert!(size_of::<vector2>() == 8 && size_of::<seg2d>() == 0x10 && size_of::<pf_edge>() == 0x18);
        assert!(core::mem::offset_of!(pf_edge, flags) == 0x10 && core::mem::offset_of!(pf_edge, search_id) == 0x14);
        assert!(size_of::<pf_vis_node>() == 0x40);
        assert!(core::mem::offset_of!(pf_vis_node, flags) == 8 && core::mem::offset_of!(pf_vis_node, layer) == 0xa);
        assert!(core::mem::offset_of!(pf_vis_node, links) == 0x10 && core::mem::offset_of!(pf_vis_node, edges) == 0x18);
        assert!(core::mem::offset_of!(pf_vis_node, next_open) == 0x28 && core::mem::offset_of!(pf_vis_node, parent) == 0x30);
        assert!(core::mem::offset_of!(pf_vis_node, g) == 0x38 && core::mem::offset_of!(pf_vis_node, f) == 0x3c);
        assert!(size_of::<pf_cell>() == 0x30 && core::mem::offset_of!(pf_cell, edges) == 8);
        assert!(core::mem::offset_of!(pf_cell, bounds) == 0x14 && core::mem::offset_of!(pf_cell, next) == 0x28);
        assert!(size_of::<pf_bsp>() == 0x20 && core::mem::offset_of!(pf_bsp, data) == 8);
        assert!(core::mem::offset_of!(pf_bsp, front) == 0x10 && core::mem::offset_of!(pf_bsp, back) == 0x18);
        assert!(size_of::<pf_graph>() == 0x80 && core::mem::offset_of!(pf_graph, points) == 0x10);
        assert!(core::mem::offset_of!(pf_graph, bsp) == 0x28 && core::mem::offset_of!(pf_graph, cells) == 0x30);
        assert!(size_of::<pathvis_edge>() == 0x38 && core::mem::offset_of!(pathvis_edge, dist) == 0x18);
        assert!(core::mem::offset_of!(pathvis_edge, dx) == 0x1c && core::mem::offset_of!(pathvis_edge, dy) == 0x20);
        assert!(core::mem::offset_of!(pathvis_edge, tag) == 0x24 && core::mem::offset_of!(pathvis_edge, prev) == 0x28);
        assert!(core::mem::offset_of!(pathvis_edge, next) == 0x30);
        assert!(size_of::<file_find_list>() == 0x10);
    };

    const PF_MAX_LAYERS: i32 = 20;
    const PATHVIS_MAX_EDGES: usize = 100;
    const PATHVIS_MAX_PENDING: i32 = 50;
    /// The Rust's room for points on one sweep ray (the C++ has 50 and writes past them).
    const PENDING_ROOM: usize = 1024;
    const PFN_VISIBLE: u16 = 0x0001;
    const PFN_COLLINEAR: u16 = 0x0002;
    const PFN_NO_EDGES: u16 = 0x0080;
    const PATHVIS_EPSILON: f32 = 0.0001;
    const VIS_FILE: &[u8] = b"D:\\projects\\Summoner\\pccode\\Engine\\ai\\pathfinding_visibility.cpp\0";

    // The states unit.
    const STATE_BOOT: i32 = 1;
    const STATE_GAME: i32 = 4;
    const STATE_MP_SCREEN_18: i32 = 14;
    const SCREEN_MAIN_MENU: i32 = 14;
    const LEVEL_SCRIPTS_PER_LEVEL: i32 = 7;
    const LEVEL_MASAD: i32 = 3;
    const BUILD_STAMP_NONE: i32 = 3;
    const NUM_LEVEL_SCRIPTS: i32 = 51;
    const GF_SINGLE_PLAYER: i32 = 1;
    const GF_MULTIPLAYER: i32 = 2;
    const GR_CENTER_X: i32 = 0x8000;
    const ARG_NONE: i32 = 0x01;
    const ARG_TRUE: u32 = 0x40;
    const ARG_FALSE: u32 = 0x80;
    const KEY_ESC: i32 = 0x01;
    const KEY_ENTER: i32 = 0x1c;
    const UI_EVENT_PRESSED: i32 = 0x0c;
    const UI_EVENT_LIST_SELECT: i32 = 0x18;
    const UI_EVENT_LIST_DBLCLICK: i32 = 0x19;
    const UI_WINDOW_ALLOW_WRAP: i32 = 0x08;
    // rs_visibility_states_cb_set_callback's selector.
    const CB_LOAD: i32 = 0;
    const CB_LEVEL_LIST: i32 = 1;
    const CB_LIST_DBLCLICK: i32 = 2;
    // The states unit's objects (rs_visibility_states_cb_object's selector).
    const O_WINDOW: i32 = 0;
    const O_LEVEL_LIST: i32 = 1;
    const O_SAVE_LIST: i32 = 2;
    const O_TITLE_STATIC: i32 = 3;
    const O_LOAD_BUTTON: i32 = 4;
    const O_CANCEL_BUTTON: i32 = 5;

    /// Pointers to the level_info members and the other C++ globals the states unit writes or reads
    /// (rs_visibility_states_cb_globals; level_info's members are macros in the C++).
    #[repr(C)]
    pub struct vs_globals {
        pub level_prev_filename: *mut c_char,
        pub level_filename: *mut c_char,
        pub level_script_name: *mut c_char,
        pub level_entry_point: *mut i32,
        pub level_entered_by_load: *mut u8,
        pub string_buffer: *mut c_char,
    }

    extern "C" {
        // The visibility unit's .bss.
        static mut pathvis_edge_lists: [pathvis_edge; 20];
        static mut pathvis_edge_cycles: i32;
        static mut pathvis_ray_clear: u8;
        static mut pathvis_pending_edge: *mut pathvis_edge;
        static mut pathvis_tree_cycles: i32;
        static mut pathvis_edge_tag: i32;
        static mut pathvis_edge_pool: [pathvis_edge; PATHVIS_MAX_EDGES];
        static mut pathvis_sort_cycles: i32;
        static mut pathvis_origin: *mut vector2;
        static mut pathvis_target: *mut vector2;
        static mut pathvis_segment_cycles: i32;
        static mut pathvis_free_edges: pathvis_edge;
        static mut pathvis_alt_mode: u8;
        static mut pathvis_edge_pool_inited: i32;
        // The graphs (unnamed_pfgeom_0x4a4ee0.cpp).
        static mut pf_graphs: [[pf_graph; 20]; 3];
        static mut pf_cur_size: i32;
        static mut pf_cur_layer: i32;

        // The states unit's data and the globals it uses.
        static mut build_stamp_pending: i32;
        static mut game_change_level_early: u8;
        static mut US_open_demo: u8;
        static mut game_flags: i32;
        static mut cursor_visible: u8;
        static mut cursor_walk_bm: i32;
        static mut font_small: i32;
        static mut path_models_levels: i32;
        static mut calling_a_command_function: i32;
        static mut doing_help_for_comand: i32;
        static mut checking_status_for_command: i32;
        static mut arg_type: u32;
        static mut conversation_save_table: [*mut c_char; 357 * 4];

        // The C runtime.
        fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;

        // ---- The shims (modern/rust_visibility_states.cpp) ----
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_mem_time_read_tsc")] fn rs_visibility_states_cb_read_tsc() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_mem_time_timer_get")] fn rs_visibility_states_cb_timer_get(scale: i32) -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_seg2d_segment_intersect")] fn rs_visibility_states_cb_seg2d_segment_intersect(a: *const seg2d, b: *const seg2d, out: *mut vector2) -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_seg2d_point_left_of")] fn rs_visibility_states_cb_seg2d_point_left_of(p: *const vector2, s: *const seg2d, flags: i32) -> bool;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_mem_time_DebugError")] fn rs_visibility_states_cb_debug_error(file: *const c_char, line: i32, msg: *const c_char);
        fn rs_visibility_states_cb_sprintf_i(fmt: *const c_char, v: i32);
        fn rs_visibility_states_cb_sprintf_d(fmt: *const c_char, v: f64);
        fn rs_visibility_states_cb_sprintf_ss(fmt: *const c_char, a: *const c_char, b: *const c_char);

        fn rs_visibility_states_cb_globals() -> *const vs_globals;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ls_core_level_script_find")] fn rs_visibility_states_cb_level_script_find(name: *const c_char) -> i32;
        fn rs_visibility_states_cb_level_script_table_name(i: i32) -> *const c_char;
        fn rs_visibility_states_cb_pending_load_length() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_game_misc_gameseq_set_state")] fn rs_visibility_states_cb_gameseq_set_state(state: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_game_misc_gameseq_get_state")] fn rs_visibility_states_cb_gameseq_get_state() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_game_misc_gameseq_get_prev_state")] fn rs_visibility_states_cb_gameseq_get_prev_state() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_console_saves_process_command")] fn rs_visibility_states_cb_process_command(arg_types: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_engine_misc_print_to_console")] fn rs_visibility_states_cb_print_to_console(text: *const c_char, flags: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_level_load_cursor_set_type")] fn rs_visibility_states_cb_cursor_set_type(bm: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_level_load_input_flush")] fn rs_visibility_states_cb_input_flush();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_core_interface_set_screen")] fn rs_visibility_states_cb_interface_set_screen(id: i32, arg: *mut c_void);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_core_interface_frame")] fn rs_visibility_states_cb_interface_frame(key: i32) -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_core_interface_draw")] fn rs_visibility_states_cb_interface_draw();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_level_load_PollInputEvents")] fn rs_visibility_states_cb_poll_input_events() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_files_build_stamp_check")] fn rs_visibility_states_cb_build_stamp_check() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_files_build_stamp_get_name")] fn rs_visibility_states_cb_build_stamp_get_name(out: *mut c_char, size: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gr2d_clear")] fn rs_visibility_states_cb_gr_clear();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gr2d_set_color")] fn rs_visibility_states_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
        fn rs_visibility_states_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gr2d_flip")] fn rs_visibility_states_cb_gr_flip();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_input_os_key_inkey")] fn rs_visibility_states_cb_key_inkey() -> i32;
        fn rs_visibility_states_cb_exit(code: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_game_sound_music_find_by_name")] fn rs_visibility_states_cb_music_find_by_name(name: *const c_char) -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_game_sound_music_play")] fn rs_visibility_states_cb_music_play(index: i32, looping: bool);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_objects_reset")] fn rs_visibility_states_cb_objects_reset();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_party_inventory_reset")] fn rs_visibility_states_cb_party_inventory_reset();
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gameplay_items_reset_for_new_game")] fn rs_visibility_states_cb_items_reset_for_new_game();
        fn rs_visibility_states_cb_gr_set_vsync(on: bool);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gr2d_screen_width")] fn rs_visibility_states_cb_gr_screen_width() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_gr2d_screen_height")] fn rs_visibility_states_cb_gr_screen_height() -> i32;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_widgets_ui_process")] fn rs_visibility_states_cb_ui_process(key: i32, clear_clicks: bool) -> i32;
        fn rs_visibility_states_cb_ui_draw();
        // The load-game screen's objects and their members.
        fn rs_visibility_states_cb_object(which: i32) -> *mut c_void;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_window_init")] fn rs_visibility_states_cb_window_init(w: *mut c_void, x: i32, y: i32, wd: i32, h: i32, id: i32, flags: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_window_dtor")] fn rs_visibility_states_cb_window_dtor(w: *mut c_void);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_gadget_button_create")] fn rs_visibility_states_cb_button_create(b: *mut c_void, win: *mut c_void, x: i32, y: i32, w: i32, h: i32, id: i32,
                                                 flags: i32, owned: bool);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_gadget_button_set_text")] fn rs_visibility_states_cb_button_set_text(b: *mut c_void, text: *const c_char);
        fn rs_visibility_states_cb_button_set_font(b: *mut c_void, font: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_gadget_button_press")] fn rs_visibility_states_cb_button_press(b: *mut c_void);
        fn rs_visibility_states_cb_set_callback(gadget: *mut c_void, which: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_create")] fn rs_visibility_states_cb_listbox_create(l: *mut c_void, win: *mut c_void, x: i32, y: i32, w: i32, h: i32,
                                                  cw: i32, ch: i32, id: i32, flags: i32, owned: bool);
        fn rs_visibility_states_cb_listbox_set_margins(l: *mut c_void, margin: i32, v_margin: i32);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_gadget_set_focus")] fn rs_visibility_states_cb_set_focus(g: *mut c_void);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_add_entry")] fn rs_visibility_states_cb_listbox_add_entry(l: *mut c_void, text: *const c_char, font: i32, indent: i32,
                                                     wrap_indent: i32, spacing: i32) -> *mut c_void;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_select_entry")] fn rs_visibility_states_cb_listbox_select_entry(l: *mut c_void, e: *mut c_void, scroll: bool);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_select_by_text")] fn rs_visibility_states_cb_listbox_select_by_text(l: *mut c_void, text: *const c_char, scroll: bool) -> bool;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_find_by_text")] fn rs_visibility_states_cb_listbox_find_by_text(l: *mut c_void, text: *const c_char) -> *mut c_void;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_get_selected")] fn rs_visibility_states_cb_listbox_get_selected(l: *mut c_void) -> *mut c_void;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_listbox_clear")] fn rs_visibility_states_cb_listbox_clear(l: *mut c_void);
        fn rs_visibility_states_cb_entry_text(e: *mut c_void) -> *const c_char;
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_ui_gadget_static_create")] fn rs_visibility_states_cb_static_create(s: *mut c_void, win: *mut c_void, x: i32, y: i32, w: i32, h: i32, id: i32,
                                                 owned: bool);
        #[cfg_attr(feature = "retired_visibility_states", link_name = "rs_vfile_file_find_files")] fn rs_visibility_states_cb_file_find_files(list: *mut file_find_list, path_id: i32, pattern: *const c_char,
                                                   flags: i32, callback: *mut c_void);
        fn rs_visibility_states_cb_file_node_name(node: *mut file_find_list) -> *const c_char;
        fn rs_visibility_states_cb_file_node_delete(node: *mut file_find_list);
    }

    macro_rules! cs {
        ($s:expr) => {
            concat!($s, "\0").as_ptr() as *const c_char
        };
    }

    // =================================================================================================================
    // pathfinding_visibility.cpp
    // =================================================================================================================

    #[inline(always)]
    unsafe fn graph_at(size: i32, layer: i32) -> *mut pf_graph {
        // pf_graphs[size][layer], unbounded as the C++.
        (addr_of_mut!(pf_graphs) as *mut pf_graph).offset(size as isize * PF_MAX_LAYERS as isize + layer as isize)
    }
    #[inline(always)]
    unsafe fn list_head(layer: i32) -> *mut pathvis_edge {
        (addr_of_mut!(pathvis_edge_lists) as *mut pathvis_edge).offset(layer as isize)
    }
    #[inline(always)]
    unsafe fn free_head() -> *mut pathvis_edge {
        addr_of_mut!(pathvis_free_edges)
    }
    // vsdk.h's list macros and the unit's two insertions, in their store order.
    #[inline(always)]
    unsafe fn list_init(h: *mut pathvis_edge) {
        (*h).next = h;
        (*h).prev = h;
    }
    #[inline(always)]
    unsafe fn list_append(h: *mut pathvis_edge, e: *mut pathvis_edge) {
        (*e).prev = (*h).prev;
        (*e).next = h;
        (*(*h).prev).next = e;
        (*h).prev = e;
    }
    #[inline(always)]
    unsafe fn list_remove(e: *mut pathvis_edge) {
        (*(*e).prev).next = (*e).next;
        (*(*e).next).prev = (*e).prev;
        (*e).next = null_mut();
        (*e).prev = null_mut();
    }
    #[inline(always)]
    unsafe fn insert_before(pos: *mut pathvis_edge, e: *mut pathvis_edge) {
        (*(*pos).prev).next = e;
        (*e).prev = (*pos).prev;
        (*pos).prev = e;
        (*e).next = pos;
    }
    #[inline(always)]
    unsafe fn insert_after(pos: *mut pathvis_edge, e: *mut pathvis_edge) {
        (*(*pos).next).prev = e;
        (*e).next = (*pos).next;
        (*e).prev = pos;
        (*pos).next = e;
    }

    /// 0x4b77f0
    unsafe fn sort_points_clockwise(pt: *const vector2) -> *mut pf_vis_node {
        count(C_SORT_POINTS_CLOCKWISE);
        // The four quadrant heads (only next_open and f are read).
        let mut quad0: pf_vis_node = zeroed();
        let mut quad1: pf_vis_node = zeroed();
        let mut quad2: pf_vis_node = zeroed();
        let mut quad3: pf_vis_node = zeroed();
        let q0: *mut pf_vis_node = &mut quad0;
        let q1: *mut pf_vis_node = &mut quad1;
        let q2: *mut pf_vis_node = &mut quad2;
        let q3: *mut pf_vis_node = &mut quad3;

        pathvis_sort_cycles = rs_visibility_states_cb_read_tsc();
        for layer in 0..PF_MAX_LAYERS {
            if layer != pf_cur_layer {
                continue;
            }
            let mut i = (*graph_at(pf_cur_size, layer)).count;
            loop {
                let c = i;
                i = i.wrapping_sub(1);
                if c == 0 {
                    break;
                }
                // The graph is re-read every pass (the node stores may alias it, as in the C++).
                let n = (*graph_at(pf_cur_size, layer)).points.offset(i as isize);
                (*n).flags &= !PFN_COLLINEAR;
                if (*n).pos as *const vector2 == pt {
                    continue;
                }
                let dx: f32 = (*(*n).pos).x - (*pt).x;
                let dy: f32 = (*(*n).pos).y - (*pt).y;
                if dx == 0.0 && dy == 0.0 {
                    continue;
                }
                let mut prev: *mut pf_vis_node;
                if dx > 0.0 && dy <= 0.0 {
                    (*n).f = -(dy / dx);
                    prev = q1;
                } else if dx <= 0.0 && dy < 0.0 {
                    (*n).f = dx / dy;
                    prev = q0;
                } else if dx < 0.0 && dy >= 0.0 {
                    (*n).f = -(dy / dx);
                    prev = q3;
                } else {
                    (*n).f = dx / dy;
                    prev = q2;
                }

                if !(*prev).next_open.is_null() {
                    (*(*prev).next_open).flags &= !PFN_COLLINEAR;
                }
                loop {
                    let p = (*prev).next_open;
                    if p.is_null() {
                        break;
                    }
                    if (*p).f > (*n).f {
                        break;
                    }
                    if (*p).f == (*n).f && maths::nearer(dx, dy, (*(*p).pos).x, (*(*p).pos).y, (*pt).x, (*pt).y) {
                        break;
                    }
                    prev = (*prev).next_open;
                }
                (*n).next_open = (*prev).next_open;
                (*prev).next_open = n;
                if (*prev).f == (*n).f {
                    (*n).flags |= PFN_COLLINEAR;
                }
                if !(*n).next_open.is_null() && (*(*n).next_open).f == (*n).f {
                    (*(*n).next_open).flags |= PFN_COLLINEAR;
                }
            }
        }

        for q in [q1, q0, q3, q2] {
            if !(*q).next_open.is_null() {
                (*(*q).next_open).flags &= !PFN_COLLINEAR;
            }
        }
        let mut tail = q0;
        while !(*tail).next_open.is_null() {
            tail = (*tail).next_open;
        }
        (*tail).next_open = (*q3).next_open;
        while !(*tail).next_open.is_null() {
            tail = (*tail).next_open;
        }
        (*tail).next_open = (*q2).next_open;
        while !(*tail).next_open.is_null() {
            tail = (*tail).next_open;
        }
        (*tail).next_open = (*q1).next_open;
        pathvis_sort_cycles = rs_visibility_states_cb_read_tsc().wrapping_sub(pathvis_sort_cycles);
        (*q0).next_open
    }

    /// 0x4b7af0
    unsafe fn make_initial_edge_tree(pt: *const vector2) {
        count(C_MAKE_INITIAL_EDGE_TREE);
        let mut e: *mut pf_edge = null_mut();
        let mut i: i32 = 0;
        pathvis_tree_cycles = rs_visibility_states_cb_read_tsc();
        for layer in 0..PF_MAX_LAYERS {
            let head = list_head(layer);
            list_init(head);
            let mut cell = (*graph_at(pf_cur_size, layer)).cells;
            while !cell.is_null() {
                if pathvis_alt_mode != 0 {
                    e = (*cell).edges;
                } else {
                    i = 0;
                }
                loop {
                    if pathvis_alt_mode != 0 {
                        if e.is_null() {
                            break;
                        }
                    } else {
                        if i >= (*cell).num_edges {
                            break;
                        }
                        e = (*cell).edges.offset(i as isize);
                    }

                    let (mut a_left, mut a_right) = (false, false);
                    if (*(*e).a).x <= (*pt).x {
                        a_left = true;
                    } else {
                        a_right = true;
                    }
                    let skip = if (*(*e).b).x <= (*pt).x { !a_right } else { !a_left };
                    if !skip && (*(*e).a).x != (*(*e).b).x {
                        let dw = maths::lerp_range_wide((*pt).x, (*(*e).a).x, (*(*e).a).y, (*(*e).b).x, (*(*e).b).y)
                            - (*pt).y as f64;
                        let d = dw as f32;
                        if dw < 0.0 {
                            let n = pathvis_add_edge_node();
                            if (*(*e).a).x > (*(*e).b).x {
                                (*n).a = (*e).a;
                                (*n).b = (*e).b;
                            } else {
                                (*n).a = (*e).b;
                                (*n).b = (*e).a;
                            }
                            (*n).tag = pathvis_edge_tag;
                            (*n).dist = -d;
                            (*n).dx = maths::div_diff((*(*n).a).x, (*(*n).b).x, (*n).dist);
                            (*n).dy = maths::div_diff((*(*n).a).y, (*(*n).b).y, (*n).dist);
                            pathvis_insert_sorted(n, layer);
                        }
                    }

                    if pathvis_alt_mode != 0 {
                        // The never-taken list walk through +0x14 (as the C++'s 64-bit read: 8 unaligned bytes).
                        e = core::ptr::read_unaligned((e as *const u8).add(0x14) as *const *mut pf_edge);
                    } else {
                        i += 1;
                    }
                }
                cell = (*cell).next;
            }
        }
        pathvis_tree_cycles = rs_visibility_states_cb_read_tsc().wrapping_sub(pathvis_tree_cycles);
    }

    /// 0x4b7d30
    unsafe fn pathvis_add_edge_node() -> *mut pathvis_edge {
        count(C_ADD_EDGE_NODE);
        if pathvis_edge_pool_inited == 0 {
            pathvis_edge_pool_init();
        }
        let e = (*free_head()).next;
        if e == free_head() {
            let g = rs_visibility_states_cb_globals();
            rs_visibility_states_cb_sprintf_i(cs!("Edge tree node limit of %d reached"), PATHVIS_MAX_EDGES as i32);
            loop {
                rs_visibility_states_cb_debug_error(VIS_FILE.as_ptr() as *const c_char, 296, (*g).string_buffer);
            }
        }
        list_remove(e);
        e
    }

    /// 0x4b7da0
    unsafe fn pathvis_edge_pool_init() {
        count(C_EDGE_POOL_INIT);
        if pathvis_edge_pool_inited != 0 {
            return;
        }
        let head = free_head();
        (*head).next = head;
        let mut tail = head;
        let pool = addr_of_mut!(pathvis_edge_pool) as *mut pathvis_edge;
        for i in 0..PATHVIS_MAX_EDGES {
            let p = pool.add(i);
            (*p).prev = tail;
            (*p).next = head;
            (*tail).next = p;
            tail = p;
        }
        (*head).prev = tail;
        pathvis_edge_pool_inited = 1;
    }

    /// 0x4b7df0
    unsafe fn pathvis_insert_sorted(e: *mut pathvis_edge, layer: i32) {
        count(C_INSERT_SORTED);
        let head = list_head(layer);
        if (*head).next == head {
            list_append(head, e);
            return;
        }
        let mut p = (*head).next;
        while p != head {
            if (*e).dist <= (*p).dist {
                insert_before(p, e);
                return;
            }
            p = (*p).next;
        }
        list_append(head, e);
    }

    /// 0x4b7e80
    unsafe fn add_or_remove_edge(edge: *mut pf_edge, layer: i32, pos: *mut vector2) {
        count(C_ADD_OR_REMOVE_EDGE);
        let head = list_head(layer);
        let mut e = (*head).next;
        while e != head {
            if ((*e).a == (*edge).a && (*e).b == (*edge).b) || ((*e).a == (*edge).b && (*e).b == (*edge).a) {
                list_remove(e);
                pathvis_free_edge_node(e);
                return;
            }
            e = (*e).next;
        }

        let mut sdx: f32 = (*(*edge).a).x - (*(*edge).b).x;
        let mut sdy: f32 = (*(*edge).a).y - (*(*edge).b).y;
        let rdx: f32 = (*pathvis_origin).x - (*pathvis_target).x;
        let rdy: f32 = (*pathvis_origin).y - (*pathvis_target).y;
        if maths::not_parallel(sdx, sdy, rdx, rdy) {
            let e = pathvis_add_edge_node();
            if (*edge).a == pos {
                (*e).a = (*edge).a;
                (*e).b = (*edge).b;
            } else {
                (*e).a = (*edge).b;
                (*e).b = (*edge).a;
                sdx = -sdx;
                sdy = -sdy;
            }
            (*e).dist = maths::length(sdx, sdy);
            (*e).dx = sdx / (*e).dist;
            (*e).dy = sdy / (*e).dist;

            let pe = pathvis_pending_edge;
            if !pe.is_null() {
                let dotn = maths::dot(rdx, rdy, (*e).dx, (*e).dy);
                let dotp = maths::dot(rdx, rdy, (*pe).dx, (*pe).dy);
                if dotn < dotp {
                    insert_before(pe, e);
                } else {
                    insert_after(pe, e);
                }
                pathvis_pending_edge = null_mut();
            } else {
                pathvis_insert_by_side(e, layer);
                pathvis_pending_edge = e;
            }
        }
    }

    /// 0x4b8150
    unsafe fn pathvis_free_edge_node(e: *mut pathvis_edge) {
        count(C_FREE_EDGE_NODE);
        if pathvis_edge_pool_inited == 0 {
            pathvis_edge_pool_init();
        }
        list_append(free_head(), e);
    }

    /// 0x4b8190
    unsafe fn pathvis_insert_by_side(e: *mut pathvis_edge, layer: i32) {
        count(C_INSERT_BY_SIDE);
        let head = list_head(layer);
        if (*head).next == head {
            list_append(head, e);
            return;
        }
        let mut p = (*head).next;
        while p != head {
            if rs_visibility_states_cb_seg2d_point_left_of((*e).a, p as *const seg2d, 0) {
                insert_before(p, e);
                return;
            }
            p = (*p).next;
        }
        list_append(head, e);
    }

    /// 0x4b8230: 1 = blocked.
    unsafe fn do_single_vis_check(from: *mut pf_vis_node, to: *mut pf_vis_node, all: bool) -> i32 {
        count(C_DO_SINGLE_VIS_CHECK);
        if pathvis_ray_clear == 0 {
            return 1;
        }
        let layer = (*from).layer as i32;
        let mut a: vector2 = *(*from).pos;
        let mut b: vector2 = *(*to).pos;
        // The C++'s pf_edge local has only a and b set; seg2d_segment_intersect reads only them.
        let seg = pf_edge { a: &mut a, b: &mut b, flags: 0, door: 0, pad0b: 0, search_id: 0 };
        let mid = vector2 { x: maths::mid(a.x, b.x), y: maths::mid(a.y, b.y) };
        if pathvis_bsp_contains(&mid, (*graph_at(pf_cur_size, layer)).bsp) {
            return 1;
        }
        let head = list_head(layer);
        let mut e = (*head).next;
        while e != head {
            if rs_visibility_states_cb_seg2d_segment_intersect(&seg as *const pf_edge as *const seg2d, e as *const seg2d,
                                                               null_mut()) == 1 {
                return 1;
            }
            if !all {
                break;
            }
            e = (*e).next;
        }
        0
    }

    /// 0x4b8350
    unsafe fn determine_point_visibility(pt: *const vector2, layer: i32) {
        count(C_DETERMINE_POINT_VISIBILITY);
        let mut num_pending: i32 = 0;
        let mut pending: [*mut pf_vis_node; PENDING_ROOM] = [null_mut(); PENDING_ROOM];

        let start_ms = rs_visibility_states_cb_timer_get(1000);
        let start_tsc = rs_visibility_states_cb_read_tsc();
        pathvis_origin = pt as *mut vector2;
        let mut origin: pf_vis_node = zeroed();
        origin.pos = pt as *mut vector2;
        origin.layer = layer as i16;
        let origin_p: *mut pf_vis_node = &mut origin;
        let mut last = origin_p;
        pathvis_edge_cycles = 0;
        pathvis_segment_cycles = 0;
        let mut n = sort_points_clockwise(pt);
        make_initial_edge_tree(pt);

        while !n.is_null() {
            let n_layer = (*n).layer as i32;
            let group;
            if (*n).flags & PFN_COLLINEAR == 0 {
                pathvis_ray_clear = 1;
                last = origin_p;
                group = !(*n).next_open.is_null() && (*(*n).next_open).flags & PFN_COLLINEAR != 0;
            } else {
                group = true;
            }

            pathvis_target = (*n).pos;
            let t = rs_visibility_states_cb_read_tsc();
            let blocked = do_single_vis_check(last, n, group);
            pathvis_segment_cycles =
                pathvis_segment_cycles.wrapping_add(rs_visibility_states_cb_read_tsc().wrapping_sub(t));
            if blocked == 0 {
                (*n).flags |= PFN_VISIBLE;
            } else {
                (*n).flags &= !PFN_VISIBLE;
            }

            let t2 = rs_visibility_states_cb_read_tsc();
            if (*n).flags & PFN_NO_EDGES == 0 {
                if !group {
                    pathvis_pending_edge = null_mut();
                    add_or_remove_edge((*n).edges[0], n_layer, (*n).pos);
                    add_or_remove_edge((*n).edges[1], n_layer, (*n).pos);
                } else {
                    if num_pending == PATHVIS_MAX_PENDING {
                        if pathvis_alt_mode != 0 {
                            loop {
                                rs_visibility_states_cb_debug_error(VIS_FILE.as_ptr() as *const c_char, 970,
                                                                    cs!("Too many points on same sweep line.  Get DaveA"));
                            }
                        }
                        pathvis_pending_edge = null_mut();
                        add_or_remove_edge((*n).edges[0], n_layer, (*n).pos);
                        add_or_remove_edge((*n).edges[1], n_layer, (*n).pos);
                    }
                    // pending[num_pending++] = n: past 50 the C++ writes over its frame (counted; see the module notes).
                    if num_pending >= PATHVIS_MAX_PENDING {
                        count(C_EV_PENDING_OVER);
                    }
                    if (num_pending as usize) < PENDING_ROOM {
                        pending[num_pending as usize] = n;
                    } else {
                        count(C_EV_PENDING_DROP);
                    }
                    num_pending += 1;
                }
            }
            pathvis_edge_cycles = pathvis_edge_cycles.wrapping_add(rs_visibility_states_cb_read_tsc().wrapping_sub(t2));
            if blocked == 0 {
                pathvis_ray_clear = 1;
                last = n;
            } else {
                pathvis_ray_clear = 0;
            }

            n = (*n).next_open;
            if group {
                if n.is_null() {
                    break;
                }
                if (*n).flags & PFN_COLLINEAR == 0 {
                    let k = if (num_pending as usize) < PENDING_ROOM { num_pending as usize } else { PENDING_ROOM };
                    for i in 0..k {
                        let p = pending[i];
                        pathvis_pending_edge = null_mut();
                        add_or_remove_edge((*p).edges[0], (*p).layer as i32, (*p).pos);
                        add_or_remove_edge((*p).edges[1], (*p).layer as i32, (*p).pos);
                        pending[i] = null_mut();
                    }
                    num_pending = 0;
                }
            }
        }

        for i in 0..PF_MAX_LAYERS {
            let head = list_head(i);
            while (*head).next != head {
                let e = (*head).next;
                list_remove(e);
                pathvis_free_edge_node(e);
            }
        }

        let cycles = rs_visibility_states_cb_read_tsc().wrapping_sub(start_tsc);
        let ms = rs_visibility_states_cb_timer_get(1000).wrapping_sub(start_ms);
        rs_visibility_states_cb_sprintf_i(cs!("determine_point_visibility() took %d ms.\n"), ms);
        let total = cycles as f32;
        rs_visibility_states_cb_sprintf_d(cs!("   sort_points_clockwise() = %.1f%%\n"),
                                          maths::percent(pathvis_sort_cycles, total));
        rs_visibility_states_cb_sprintf_d(cs!("   make_initial_edge_tree() = %.1f%%\n"),
                                          maths::percent(pathvis_tree_cycles, total));
        rs_visibility_states_cb_sprintf_d(cs!("   do_single_vis_check() = %.1f%%\n"),
                                          maths::percent(pathvis_segment_cycles, total));
        rs_visibility_states_cb_sprintf_d(cs!("   add_or_remove_edge() = %.1f%%\n"),
                                          maths::percent(pathvis_edge_cycles, total));
    }

    /// 0x4b86e0
    unsafe fn pathvis_bsp_contains(pt: *const vector2, node: *mut pf_bsp) -> bool {
        count(C_BSP_CONTAINS);
        bsp_contains_walk(pt, node)
    }
    // The C++'s own recursion stays inside its renamed body (not counted as a call of the public name); so here.
    unsafe fn bsp_contains_walk(pt: *const vector2, mut node: *mut pf_bsp) -> bool {
        let eps = PATHVIS_EPSILON as f64;
        let mut warned = false;
        while !node.is_null() {
            let both;
            match (*node).type_ {
                2 => {
                    let split = (*node).data as *const pf_edge;
                    let (a, b) = (*(*split).a, *(*split).b);
                    let side = maths::bsp_side((*pt).x, (*pt).y, a.x, a.y, b.x, b.y);
                    if side > -eps && side < eps {
                        both = true;
                    } else if side <= 0.0 {
                        node = (*node).front;
                        both = false;
                    } else {
                        node = (*node).back;
                        both = false;
                    }
                }
                1 => {
                    let p = (*node).data as *const vector2;
                    let d = (*pt).x as f64 - (*p).x as f64;
                    if d > -eps && d < eps {
                        both = true;
                    } else if (*pt).x < (*p).x {
                        node = (*node).front;
                        both = false;
                    } else {
                        node = (*node).back;
                        both = false;
                    }
                }
                3 => return false,
                _ => {
                    // An unknown type: the C++ loops for ever on the same node.
                    if !warned {
                        warned = true;
                        count(C_EV_BSP_TYPE);
                    }
                    continue;
                }
            }
            if both {
                if !bsp_contains_walk(pt, (*node).front) {
                    return false;
                }
                node = (*node).back;
            }
        }
        true
    }

    // ---- The exports (the glue's public names forward here) ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_sort_points_clockwise(pt: *const vector2) -> *mut pf_vis_node {
        sort_points_clockwise(pt)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_make_initial_edge_tree(pt: *const vector2) {
        make_initial_edge_tree(pt)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_add_edge_node() -> *mut pathvis_edge {
        pathvis_add_edge_node()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_edge_pool_init() {
        pathvis_edge_pool_init()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_insert_sorted(e: *mut pathvis_edge, layer: i32) {
        pathvis_insert_sorted(e, layer)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_add_or_remove_edge(edge: *mut pf_edge, layer: i32, pos: *mut vector2) {
        add_or_remove_edge(edge, layer, pos)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_free_edge_node(e: *mut pathvis_edge) {
        pathvis_free_edge_node(e)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_insert_by_side(e: *mut pathvis_edge, layer: i32) {
        pathvis_insert_by_side(e, layer)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_do_single_vis_check(from: *mut pf_vis_node, to: *mut pf_vis_node,
                                                                     all: bool) -> i32 {
        do_single_vis_check(from, to, all)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_determine_point_visibility(pt: *const vector2, layer: i32) {
        determine_point_visibility(pt, layer)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_pathvis_bsp_contains(pt: *const vector2, node: *mut pf_bsp) -> bool {
        pathvis_bsp_contains(pt, node)
    }

    // =================================================================================================================
    // unnamed_states_0x431870.cpp
    // =================================================================================================================

    #[inline(always)]
    unsafe fn slot_name(level: i32, slot: i32) -> *mut c_char {
        // LEVEL_SCRIPT_SLOT_NAME: the first pointer of the (level, slot) record of conversation_save_table.
        let t = addr_of_mut!(conversation_save_table) as *mut *mut c_char;
        *t.offset(((level as isize) * LEVEL_SCRIPTS_PER_LEVEL as isize + slot as isize) * 4)
    }

    /// The inline loadgame_fill_save_list: the level's save slots into the second list box, the first one selected.
    unsafe fn fill_save_list(e: *mut c_void) {
        let level = rs_visibility_states_cb_level_script_find(rs_visibility_states_cb_entry_text(e));
        let save = rs_visibility_states_cb_object(O_SAVE_LIST);
        rs_visibility_states_cb_listbox_clear(save);
        if level == -1 {
            return;
        }
        for i in 0..LEVEL_SCRIPTS_PER_LEVEL {
            if slot_name(level, i).is_null() {
                break;
            }
            rs_visibility_states_cb_listbox_add_entry(save, slot_name(level, i), font_small, 0, 0, 0);
            if i == 0 {
                rs_visibility_states_cb_listbox_select_by_text(save, slot_name(level, i), true);
            }
        }
    }

    /// 0x431a40
    unsafe fn game_change_level(filename: *const c_char, arg: *mut c_void) {
        count(C_GAME_CHANGE_LEVEL);
        let g = rs_visibility_states_cb_globals();
        let script = arg as *const c_char;
        let level = rs_visibility_states_cb_level_script_find(filename);

        *(*g).level_prev_filename = 0;
        *(*g).level_entry_point = 1;
        strcpy((*g).level_filename, filename);
        if !script.is_null() {
            strcpy((*g).level_script_name, script);
        } else if level != -1 {
            let mut i = 0;
            while i < LEVEL_SCRIPTS_PER_LEVEL {
                if !slot_name(level, i).is_null() {
                    break;
                }
                i += 1;
            }
            if i < LEVEL_SCRIPTS_PER_LEVEL {
                strcpy((*g).level_script_name, slot_name(level, i));
            } else {
                strcpy((*g).level_script_name, (*g).level_filename);
            }
        } else {
            strcpy((*g).level_script_name, (*g).level_filename);
        }

        if rs_visibility_states_cb_pending_load_length() != 0
            || (level == LEVEL_MASAD && _stricmp((*g).level_script_name, cs!("masad")) == 0)
        {
            *(*g).level_entered_by_load = 1;
        } else {
            *(*g).level_entered_by_load = 0;
        }
        rs_visibility_states_cb_gameseq_set_state(2);
        if rs_visibility_states_cb_gameseq_get_state() == 0 {
            game_change_level_early = 1;
        }
    }

    /// 0x431ba0
    unsafe fn cmd_us_open_demo() {
        count(C_CMD_US_OPEN_DEMO);
        let g = rs_visibility_states_cb_globals();
        if calling_a_command_function != 0 {
            rs_visibility_states_cb_process_command(ARG_TRUE as i32 | ARG_FALSE as i32 | ARG_NONE); console_stop!();
            if arg_type & ARG_TRUE != 0 {
                US_open_demo = 1;
            } else if arg_type & ARG_FALSE != 0 {
                US_open_demo = 0;
            } else if arg_type & ARG_NONE as u32 != 0 {
                US_open_demo = (US_open_demo != 0) as u8 ^ 1;
            }
        }
        if doing_help_for_comand != 0 {
            rs_visibility_states_cb_sprintf_ss(
                cs!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n"),
                cs!("us_open_demo"), cs!("US_open_demo"));
            rs_visibility_states_cb_print_to_console((*g).string_buffer, 0);
        }
        if checking_status_for_command != 0 {
            rs_visibility_states_cb_sprintf_ss(cs!("%s is %s\n"), cs!("us_open_demo"),
                                               if US_open_demo != 0 { cs!("TRUE") } else { cs!("FALSE") });
            rs_visibility_states_cb_print_to_console((*g).string_buffer, 0);
        }
    }

    /// 0x431c60
    unsafe fn state_boot_enter() {
        count(C_STATE_BOOT_ENTER);
        let g = rs_visibility_states_cb_globals();
        rs_visibility_states_cb_gameseq_get_prev_state(); // result unused
        game_flags = GF_SINGLE_PLAYER;
        build_stamp_show();
        rs_visibility_states_cb_cursor_set_type(cursor_walk_bm);
        rs_visibility_states_cb_input_flush();
        *(*g).level_prev_filename = 0;
        *(*g).level_entry_point = 1;
        rs_visibility_states_cb_interface_set_screen(SCREEN_MAIN_MENU, null_mut());
    }

    /// 0x431cb0
    unsafe fn build_stamp_show() {
        count(C_BUILD_STAMP_SHOW);
        let mut name = [0 as c_char; 512];
        if build_stamp_pending == 0 {
            return;
        }
        let status = rs_visibility_states_cb_build_stamp_check();
        if status != BUILD_STAMP_NONE {
            rs_visibility_states_cb_build_stamp_get_name(name.as_mut_ptr(), 512);
            loop {
                rs_visibility_states_cb_gr_clear();
                rs_visibility_states_cb_gr_set_color(255, 255, 255, 127);
                if status == 0 {
                    rs_visibility_states_cb_gr_string(GR_CENTER_X, 100, cs!("This version of Summoner has been built for:"),
                                                      font_small);
                    rs_visibility_states_cb_gr_string(GR_CENTER_X, 150, name.as_ptr(), font_small);
                    rs_visibility_states_cb_gr_string(GR_CENTER_X, 400, cs!("Press any key to continue."), font_small);
                } else {
                    rs_visibility_states_cb_gr_string(GR_CENTER_X, 150, cs!("This version of Summoner has expired."),
                                                      font_small);
                    rs_visibility_states_cb_gr_string(GR_CENTER_X, 400, cs!("Press any key to exit the game."), font_small);
                }
                rs_visibility_states_cb_gr_flip();
                if rs_visibility_states_cb_key_inkey() != 0 {
                    break;
                }
            }
            if status != 0 {
                rs_visibility_states_cb_exit(1);
            }
        }
        build_stamp_pending = 0;
    }

    /// 0x431df0
    unsafe fn state_boot_leave() {
        count(C_STATE_BOOT_LEAVE);
        cursor_visible = 0;
    }

    /// 0x431e00
    unsafe fn state_boot_frame() {
        count(C_STATE_BOOT_FRAME);
        cursor_visible = 1;
        rs_visibility_states_cb_interface_frame(rs_visibility_states_cb_poll_input_events());
        rs_visibility_states_cb_interface_draw();
    }

    /// 0x431e20
    unsafe fn state_title_enter() {
        count(C_STATE_TITLE_ENTER);
        let prev = rs_visibility_states_cb_gameseq_get_prev_state();
        rs_visibility_states_cb_music_play(rs_visibility_states_cb_music_find_by_name(cs!("Title")), true);
        rs_visibility_states_cb_objects_reset();
        rs_visibility_states_cb_party_inventory_reset();
        rs_visibility_states_cb_items_reset_for_new_game();
        game_flags = (game_flags & 0x1c) | if prev == STATE_MP_SCREEN_18 { GF_MULTIPLAYER } else { GF_SINGLE_PLAYER };
    }

    /// 0x431e70
    unsafe fn state_title_frame() {
        count(C_STATE_TITLE_FRAME);
        rs_visibility_states_cb_gameseq_set_state(STATE_GAME);
    }

    /// 0x431e80 (state 8, never entered in v1.40)
    unsafe fn state_loadgame_enter() {
        count(C_STATE_LOADGAME_ENTER);
        let win = rs_visibility_states_cb_object(O_WINDOW);
        let load = rs_visibility_states_cb_object(O_LOAD_BUTTON);
        let cancel = rs_visibility_states_cb_object(O_CANCEL_BUTTON);
        let levels = rs_visibility_states_cb_object(O_LEVEL_LIST);
        let saves = rs_visibility_states_cb_object(O_SAVE_LIST);
        let title = rs_visibility_states_cb_object(O_TITLE_STATIC);

        let sw = rs_visibility_states_cb_gr_screen_width();
        let sh = rs_visibility_states_cb_gr_screen_height();
        rs_visibility_states_cb_window_init(win, 0, 0, sw, sh, -1, UI_WINDOW_ALLOW_WRAP);
        rs_visibility_states_cb_button_create(load, win, 240, 420, 50, 25, 0, 0, false);
        rs_visibility_states_cb_button_set_text(load, cs!("Load"));
        rs_visibility_states_cb_set_callback(load, CB_LOAD);
        rs_visibility_states_cb_button_set_font(load, font_small);
        rs_visibility_states_cb_button_create(cancel, win, 350, 420, 50, 25, 1, 0, false);
        rs_visibility_states_cb_button_set_text(cancel, cs!("Cancel"));
        rs_visibility_states_cb_button_set_font(cancel, font_small);
        rs_visibility_states_cb_set_callback(cancel, CB_LOAD);
        rs_visibility_states_cb_listbox_create(levels, win, 170, 70, 200, 300, 200, 0, 0, 0x42, false);
        rs_visibility_states_cb_listbox_set_margins(levels, 2, 2);
        rs_visibility_states_cb_set_callback(levels, CB_LEVEL_LIST);
        rs_visibility_states_cb_set_focus(levels);
        rs_visibility_states_cb_listbox_create(saves, win, 400, 70, 150, 100, 150, 0, 0, 0x42, false);
        rs_visibility_states_cb_listbox_set_margins(saves, 2, 2);
        rs_visibility_states_cb_set_callback(saves, CB_LIST_DBLCLICK);
        rs_visibility_states_cb_static_create(title, win, 220, 390, 300, 30, -1, false);

        // The C++'s head is a whole file_find_node (0x48 bytes in the 64-bit build); file_find_files is given the
        // same room.
        #[repr(C)]
        struct node_head {
            l: file_find_list,
            rest: [u64; 8],
        }
        let mut list = node_head { l: file_find_list { next: null_mut(), prev: null_mut() }, rest: [0; 8] };
        let head: *mut file_find_list = &mut list.l;
        rs_visibility_states_cb_file_find_files(head, path_models_levels, cs!("*.s3d"), 1, null_mut());
        let mut count_ = 0;
        let mut node = (*head).next;
        while node != head {
            let e = rs_visibility_states_cb_listbox_add_entry(levels, rs_visibility_states_cb_file_node_name(node),
                                                              font_small, 0, 0, 0);
            if count_ == 0 {
                rs_visibility_states_cb_listbox_select_entry(levels, e, true);
                fill_save_list(e);
            }
            count_ += 1;
            node = (*node).next;
        }
        while (*head).next != head {
            (*head).prev = (*head).next;
            (*head).next = (*(*head).next).next;
            rs_visibility_states_cb_file_node_delete((*head).prev);
        }
        (*head).next = head;
        (*head).prev = head;

        if count_ == 0 {
            for i in 0..NUM_LEVEL_SCRIPTS {
                rs_visibility_states_cb_listbox_add_entry(levels, rs_visibility_states_cb_level_script_table_name(i),
                                                          font_small, 0, 0, 0);
            }
            let e = rs_visibility_states_cb_listbox_find_by_text(levels, cs!("catacombs"));
            if !e.is_null() {
                rs_visibility_states_cb_listbox_select_entry(levels, e, true);
                fill_save_list(e);
            }
        }
        cursor_visible = 1;
    }

    /// 0x432200
    unsafe fn loadgame_level_list_cb(event: i32, _value: i32) -> bool {
        count(C_LOADGAME_LEVEL_LIST_CB);
        if event == UI_EVENT_LIST_SELECT {
            let e = rs_visibility_states_cb_listbox_get_selected(rs_visibility_states_cb_object(O_LEVEL_LIST));
            // The C++ checks e for the (empty) debug hook only and refills through it unchecked (a game bug of the
            // never-entered state 8): the shim reads e's text as the C++ does.
            fill_save_list(e);
            return true;
        }
        if event == UI_EVENT_LIST_DBLCLICK {
            rs_visibility_states_cb_button_press(rs_visibility_states_cb_object(O_LOAD_BUTTON));
            return true;
        }
        false
    }

    /// 0x4322c0
    unsafe fn loadgame_list_dblclick_cb(event: i32, _value: i32) -> bool {
        count(C_LOADGAME_LIST_DBLCLICK_CB);
        if event == UI_EVENT_LIST_DBLCLICK {
            rs_visibility_states_cb_button_press(rs_visibility_states_cb_object(O_LOAD_BUTTON));
            return true;
        }
        false
    }

    /// 0x4322e0
    unsafe fn loadgame_load_cb(event: i32, value: i32) -> bool {
        count(C_LOADGAME_LOAD_CB);
        if event == UI_EVENT_PRESSED {
            if value == 0 {
                let level = rs_visibility_states_cb_listbox_get_selected(rs_visibility_states_cb_object(O_LEVEL_LIST));
                let save = rs_visibility_states_cb_listbox_get_selected(rs_visibility_states_cb_object(O_SAVE_LIST));
                if !level.is_null() {
                    rs_visibility_states_cb_gr_set_vsync(false);
                    let s = if save.is_null() { null() } else { rs_visibility_states_cb_entry_text(save) };
                    game_change_level(rs_visibility_states_cb_entry_text(level), s as *mut c_void);
                }
            } else if value == 1 {
                rs_visibility_states_cb_gameseq_set_state(STATE_BOOT);
            }
            return true;
        }
        false
    }

    /// 0x432370
    unsafe fn state_loadgame_frame() {
        count(C_STATE_LOADGAME_FRAME);
        let key = rs_visibility_states_cb_poll_input_events();
        if key == KEY_ESC {
            rs_visibility_states_cb_gameseq_set_state(STATE_BOOT);
        } else if key == KEY_ENTER {
            rs_visibility_states_cb_button_press(rs_visibility_states_cb_object(O_LOAD_BUTTON));
        } else {
            rs_visibility_states_cb_ui_process(key, true);
        }
        rs_visibility_states_cb_gr_clear();
        rs_visibility_states_cb_ui_draw();
    }

    /// 0x4323d0
    unsafe fn state_loadgame_leave() {
        count(C_STATE_LOADGAME_LEAVE);
        rs_visibility_states_cb_window_dtor(rs_visibility_states_cb_object(O_WINDOW));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_game_change_level(filename: *const c_char, arg: *mut c_void) {
        game_change_level(filename, arg)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_cmd_us_open_demo() {
        cmd_us_open_demo()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_boot_enter() {
        state_boot_enter()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_build_stamp_show() {
        build_stamp_show()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_boot_leave() {
        state_boot_leave()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_boot_frame() {
        state_boot_frame()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_title_enter() {
        state_title_enter()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_title_frame() {
        state_title_frame()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_loadgame_enter() {
        state_loadgame_enter()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_loadgame_level_list_cb(event: i32, value: i32) -> bool {
        loadgame_level_list_cb(event, value)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_loadgame_list_dblclick_cb(event: i32, value: i32) -> bool {
        loadgame_list_dblclick_cb(event, value)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_loadgame_load_cb(event: i32, value: i32) -> bool {
        loadgame_load_cb(event, value)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_loadgame_frame() {
        state_loadgame_frame()
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_visibility_states_state_loadgame_leave() {
        state_loadgame_leave()
    }
}
