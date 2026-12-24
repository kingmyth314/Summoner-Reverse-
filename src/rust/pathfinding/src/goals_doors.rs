//! Round 4 of the parallel Rust port (2026-12-15): the unnamed unit game/unnamed_goals_doors_0x475180.cpp of Sum.exe
//! (0x475180-0x4778ab): the multiplayer handle and player-list helpers, the AI goal slots (evaluate, sort, find,
//! alloc, add, remove, dispatch), the AI service request, the doors and the level object / level record lookups.
//! Notes: src/rust/notes/goals_doors.md.
//!
//! Each `rs_goals_doors_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD, EXPERIMENTAL_BUILD and MODERN_BUILD), read in the clang x64 assembly of
//! the unit (2026-12-15):
//! - matrix3_unpack_orientation: `a = 1 - r0*r0` is rounded to float at its assignment; each `fabsf` argument is
//!   evaluated in f64 and rounded to float; the square roots are float square roots; the sign multiplies are sign
//!   flips (clang's `xorps`), so a NaN changes its sign as `-x` does;
//! - mp_quantize_position / mp_dequantize_position: every expression in f64 (the ranges `max - min` too), `fy`
//!   rounded at its store, the `(short)` conversions are `cvttsd2si` to 32 bits and the low 16 bits; the constants
//!   `1.0f / 65535.0f` and `2048.0f / 65535.0f` are folded in double (1.5259021896696422e-5, 0.031250476844434272);
//! - door_is_open / door_update: `(float)elapsed` is rounded to float, then the quotient is evaluated in f64 and
//!   rounded at the store to t; the easing `t * 4 - (t * t + t * t) - 1` is f64 rounded once; the pose blend is per
//!   component two float products and a float sum (vector3's inline operators round each component);
//! - door_start_move: `(int)(close_delay * -1000.0f)` and `(int)(duration * 1000.0f)` are `cvttsd2si` of the f64
//!   product (glue::cvtt);
//! - door_in_use_range: `dz * dz + dx * dx > 36` in f64; door_find_floor_point's midpoints in f64, rounded once.
//! goal_find is the MODERN_BUILD form (positions within 1/1000). The unit has no FIXED_BUILD or EXPERIMENTAL_BUILD
//! branch.
//!
//! The C++ objects are read through byte offsets; the same numbers are static_asserts in
//! src/decomp/include/engine/rust/goals_doors_rust.h. Calls out of the unit go through `extern "C"` shims
//! `goals_doors_cb_*` (modern/rust_goals_doors.cpp) or straight to the C runtime (`_stricmp`, `_strnicmp`, `strlen`,
//! `qsort`, `bsearch`: the same CRT functions the C++ calls, so a comparator that never returns 0 sorts the same).
//! Calls between the unit's functions are plain Rust calls (each counts, as the C++'s calls through the public names
//! do). Left in C++: `lobj::lobj()` (a constructor) and `mp_handle_new_mon` (it destroys characters).
//!
//! `cargo test` builds the layout tests only (the game part refers to C++ globals and shims).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc)]

// ---- The C++ layouts (64-bit; static_asserts in engine/rust/goals_doors_rust.h) --------------------------------------
pub mod layout {
    // Character (living_entity.h) and obj
    pub const CH_TYPE: usize = 0x18;
    pub const CH_POS: usize = 0x1c;
    pub const CH_HANDLE: usize = 0x90;
    pub const OBJ_NET_HANDLE: usize = 0x9c;
    pub const CH_FLAGS: usize = 0x340;
    pub const CH_AI: usize = 0x348;
    pub const CH_LAYER: usize = 0x6f0;
    pub const CH_FORWARD_SPEED: usize = 0x6fc;
    pub const CH_RUN_SPEED: usize = 0x718;
    // ai_state and ai_goal (ai.h)
    pub const AI_OWNER: usize = 0x50;
    pub const AI_FLAGS: usize = 0x58;
    pub const AI_GOALS: usize = 0x98;
    pub const AI_CUR_GOAL: usize = 0x1b0;
    pub const GOAL_SIZE: usize = 0x38;
    pub const G_TYPE: usize = 0;
    pub const G_FLAGS: usize = 4;
    pub const G_ID: usize = 8;
    pub const G_TIME: usize = 0xc;
    pub const G_PRIORITY: usize = 0x10;
    pub const G_POS: usize = 0x14;
    pub const G_LAYER: usize = 0x20;
    pub const G_SPELL: usize = 0x24;
    pub const G_TARGET: usize = 0x28;
    pub const G_ARG: usize = 0x2c;
    pub const G_PATH: usize = 0x30;
    // Player (player.h)
    pub const PL_HANDLE: usize = 0x14;
    pub const PL_FLAGS: usize = 0x18;
    pub const PL_MP_OWNER: usize = 0x20;
    // mp_player (unnamed_netsession_0x440b40.h / multi.h)
    pub const MP_NEXT: usize = 0;
    pub const MP_ADDR: usize = 0x10;
    pub const MP_FLAGS: usize = 0x18;
    pub const MP_TYPE: usize = 0x1c;
    pub const MP_ID: usize = 0x24;
    pub const MP_NAME: usize = 0x40;
    pub const MPI_SIZE: usize = 0x28;
    pub const MPI_SENT: usize = 0x14;
    // s3d_level (s3d.h)
    pub const LV_NUM_LOBJS: usize = 0x38;
    pub const LV_LOBJS: usize = 0x40;
    pub const LV_NUM_NAVPOINTS: usize = 0x58;
    pub const LV_NAVPOINTS: usize = 0x60;
    pub const LV_NUM_NAMED_PATHS: usize = 0x68;
    pub const LV_NAMED_PATHS: usize = 0x70;
    pub const LV_NUM_VIS: usize = 0x88;
    pub const LV_VIS: usize = 0x90;
    pub const LV_NUM_DOORS: usize = 0xa8;
    pub const LV_DOORS: usize = 0xb0;
    pub const LV_DOOR_NAMES: usize = 0xb8;
    pub const LV_NUM_TEXTURED: usize = 0xc0;
    pub const LV_TEXTURED: usize = 0xc8;
    // lobj (levelrender.h)
    pub const LOBJ_SIZE: usize = 0x90;
    pub const LO_NAME: usize = 0;
    pub const LO_MESH: usize = 8;
    pub const LO_FLAGS: usize = 0x10;
    pub const LO_POS: usize = 0x28;
    pub const LO_ORIENT: usize = 0x34;
    pub const LO_CENTRE: usize = 0x58;
    pub const LO_BBOX_MIN: usize = 0x64;
    pub const LO_BBOX_MAX: usize = 0x70;
    pub const LO_LAYERS: usize = 0x88;
    pub const GEOM_RADIUS: usize = 0x4c;
    // door_info (levelrender.h)
    pub const DOOR_SIZE: usize = 0x98;
    pub const D_LOBJ_INDEX: usize = 0;
    pub const D_NAMED_PATH: usize = 4;
    pub const D_DURATION: usize = 8;
    pub const D_CLOSED_POS: usize = 0xc;
    pub const D_CLOSED_ORIENT: usize = 0x18;
    pub const D_OPEN_POS: usize = 0x28;
    pub const D_OPEN_ORIENT: usize = 0x34;
    pub const D_TIMER: usize = 0x44;
    pub const D_FLOOR: usize = 0x48;
    pub const D_STATE: usize = 0x54;
    pub const D_OPEN_SOUND_HANDLE: usize = 0x68;
    pub const D_CLOSE_SOUND_HANDLE: usize = 0x78;
    // s3d records
    pub const DN_SIZE: usize = 0x10;
    pub const DN_DOOR: usize = 8;
    pub const NP_SIZE: usize = 0x38;
    pub const NP_ORIENT: usize = 8;
    pub const NP_POS: usize = 0x2c;
    pub const VIS_SIZE: usize = 0x18;
    pub const NPATH_SIZE: usize = 0x18;
    pub const TEX_SIZE: usize = 0x28;
    // pathfinding records
    pub const EDGE_SIZE: usize = 0x18;
    pub const E_A: usize = 0;
    pub const E_B: usize = 8;
    pub const E_FLAGS: usize = 0x10;
    pub const E_DOOR: usize = 0x12;
    pub const CELL_NUM_WALLS: usize = 4;
    pub const CELL_WALLS: usize = 8;
    // lobj_ray / lobj_hit
    pub const RAY_SIZE: usize = 0x4c;
    pub const HIT_SIZE: usize = 0x2c;
    pub const MATRIX_SIZE: usize = 0x24;
}

#[cfg(test)]
mod tests {
    use super::layout::*;
    #[test]
    fn layout_numbers_are_consistent() {
        // The goal record ends with its path pointer; the five slots lie inside ai_state before cur_goal.
        assert_eq!(G_PATH + 8, GOAL_SIZE);
        assert!(AI_GOALS + 5 * GOAL_SIZE <= AI_CUR_GOAL);
        // goals[-1].flags (goal_alloc's write with every slot kept) stays inside the ai_state record.
        assert!(AI_GOALS - GOAL_SIZE + G_FLAGS >= AI_FLAGS + 4);
        assert_eq!(D_STATE + 4, 0x58);
        assert_eq!(LO_LAYERS + 4 + 4, LOBJ_SIZE);
    }
    #[test]
    fn exact_division_matches_clang() {
        // The pointer differences (lobj, door_info) as clang computes them: an exact division.
        let lobjs = 0x1000_0000usize as isize;
        for i in [0isize, 1, 7, 1000, -3] {
            assert_eq!(super::div_exact_144(lobjs + i * 144 - lobjs), i);
            assert_eq!(super::div_exact_152(i * 152), i);
        }
    }
}

/// `(p - base) / sizeof(lobj)` as clang compiles a pointer difference (an exact division: arithmetic shift by 4, then
/// the inverse of 9 modulo 2^64). Equals the true quotient when the difference is a multiple of 0x90.
#[inline(always)]
pub fn div_exact_144(diff: isize) -> isize {
    ((diff >> 4) as i64).wrapping_mul(0x8E38_E38E_38E3_8E39u64 as i64) as isize
}
/// `(p - base) / sizeof(door_info)` (0x98 = 8 * 19): shift by 3, the inverse of 19 modulo 2^64.
#[inline(always)]
pub fn div_exact_152(diff: isize) -> isize {
    ((diff >> 3) as i64).wrapping_mul(0x86BC_A1AF_286B_CA1Bu64 as i64) as isize
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::layout::*;
    use super::{div_exact_144, div_exact_152};
    use crate::glue::{cvtt, fabsf, sqrt_f64};
    use core::ffi::{c_char, c_void};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (address order; the glue's names follow it) -------------------------------------------------
    pub const C_MP_PLAYER_FIND_BY_ADDR: usize = 0;
    pub const C_MP_PLAYER_FIND_BY_ID: usize = 1;
    pub const C_MP_PLAYER_FIND_BY_NAME: usize = 2;
    pub const C_MP_OBJ_FROM_NET_HANDLE: usize = 3;
    pub const C_MP_LOCAL_HANDLE_FROM_NET: usize = 4;
    pub const C_MP_HANDLE_TO_NET: usize = 5;
    pub const C_MP_MAP_NET_HANDLE: usize = 6;
    pub const C_MP_ALL_PLAYERS_HAVE_STATUS: usize = 7;
    pub const C_PACK_ORIENTATION: usize = 8;
    pub const C_UNPACK_ORIENTATION: usize = 9;
    pub const C_BROADCAST_PACKET_3E: usize = 10;
    pub const C_QUANTIZE: usize = 11;
    pub const C_DEQUANTIZE: usize = 12;
    pub const C_LOCALLY_CONTROLLED: usize = 13;
    pub const C_GOAL_EVALUATE: usize = 14;
    pub const C_GOAL_COMPARE: usize = 15;
    pub const C_GOALS_SORT: usize = 16;
    pub const C_REMOVE_TYPE9: usize = 17;
    pub const C_REMOVE_TYPE1: usize = 18;
    pub const C_REMOVE_TYPES_3_5: usize = 19;
    pub const C_GOAL_FIND: usize = 20;
    pub const C_TYPE_FIELDS: usize = 21;
    pub const C_GOAL_ALLOC: usize = 22;
    pub const C_GOAL_ADD: usize = 23;
    pub const C_GOAL_REMOVE: usize = 24;
    pub const C_GOALS_CLEAR: usize = 25;
    pub const C_PROCESS_GOALS: usize = 26;
    pub const C_GOALS_VALIDATE: usize = 27;
    pub const C_HAS_GOAL_WITHOUT_FLAG20: usize = 28;
    pub const C_GOALS_MARK_KEEP: usize = 29;
    pub const C_REMOVE_UNMARKED: usize = 30;
    pub const C_SERVICE_REQUEST: usize = 31;
    pub const C_HANDLE_SRV_REQ: usize = 32;
    pub const C_LOBJ_INDEX_COMPARE: usize = 33;
    pub const C_NAME_PTR_COMPARE: usize = 34;
    pub const C_DOOR_FROM_LOBJ: usize = 35;
    pub const C_DOOR_IS_OPEN: usize = 36;
    pub const C_LOBJ_DOOR_IS_OPEN: usize = 37;
    pub const C_DOOR_IN_USE_RANGE: usize = 38;
    pub const C_DOOR_FIND_FLOOR_POINT: usize = 39;
    pub const C_DOOR_SET_OPEN: usize = 40;
    pub const C_DOOR_SET_CLOSED: usize = 41;
    pub const C_DOOR_TOGGLE_STATE: usize = 42;
    pub const C_DOOR_START_MOVE: usize = 43;
    pub const C_DOOR_UPDATE: usize = 44;
    pub const C_DOOR_FIND_BY_NAME: usize = 45;
    pub const C_LOBJ_IS_DOOR: usize = 46;
    pub const C_DOOR_APPLY_SAVED_STATE: usize = 47;
    pub const C_DOOR_IS_OPEN_BY_NAME: usize = 48;
    pub const C_LOBJ_FIND_TEXTURED_RECORD: usize = 49;
    pub const C_LEVEL_MARKER_FIND: usize = 50;
    pub const C_LEVEL_VIS_RECORD_FIND: usize = 51;
    pub const C_LEVEL_TRIGGER_RECORD_FIND: usize = 52;
    pub const C_LOBJ_GET_LAYER: usize = 53;
    pub const C_GET_LAYER_N: usize = 54;
    pub const C_PICK_LAYER: usize = 55;
    pub const C_SET_LAYER_N: usize = 56;
    pub const C_LOBJ_INDEX_OUT_OF_RANGE: usize = 57;
    pub const C_LOBJ_GET_BBOX: usize = 58;
    pub const C_LOBJ_GET_BOUNDING_SPHERE: usize = 59;
    pub const C_LOBJ_GET_COUNT: usize = 60;
    pub const C_LOBJ_FROM_INDEX: usize = 61;
    pub const C_LOBJ_FIND_BY_NAME: usize = 62;
    pub const C_LOBJS_HIDE_BY_PREFIX: usize = 63;
    pub const C_LOBJS_SHOW_BY_PREFIX: usize = 64;
    pub const C_FUNCS: usize = 65;
    /// Event: door_find_floor_point found more than four door edges (the C++'s `edges[4]` overflows its stack there;
    /// the Rust keeps up to 64 and counts this).
    pub const E_FLOOR_EDGES_OVER_4: usize = 65;
    /// Event: goal_alloc with every slot kept wrote `goals[-1].flags |= 0x100` (the original does too).
    pub const E_ALLOC_SLOT_MINUS1: usize = 66;
    pub const C_COUNT: usize = 67;

    rs_counters!(rs_goals_doors_counters, GoalsDoorsCounters, C_COUNT);

    type P = *mut u8;

    #[inline(always)]
    unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        (p.add(off) as *const T).read()
    }
    #[inline(always)]
    unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        (p.add(off) as *mut T).write(v)
    }
    #[inline(always)]
    fn w(x: f32) -> f64 {
        x as f64
    }

    // ---- The C++ data (64-bit names; C++ globals are not mangled) -----------------------------------------------
    extern "C" {
        static mut mp_player_list: u8;
        static mut mp_local_player: P;
        static mut game_flags: i32;
        static mut mp_net_handle_map: [i32; 1000];
        static mut mp_packet_table: u8;
        static mut cur_character: P;
        static mut pf_bounds: [f32; 4];
        static mut level_s3d: u8;
        static mut ai_goal_next_id: i32;
        static mut pf_edge_count: i32;
        static mut pf_edges: P;
        static mut pf_grid_cell_results: [P; 100];
    }

    // ---- The C runtime -------------------------------------------------------------------------------------------
    type Cmp = unsafe extern "C" fn(*const c_void, *const c_void) -> i32;
    extern "C" {
        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32;
        fn strlen(s: *const c_char) -> usize;
        fn qsort(base: *mut c_void, n: usize, size: usize, cmp: Cmp);
        fn bsearch(key: *const c_void, base: *const c_void, n: usize, size: usize, cmp: Cmp) -> *mut c_void;
    }

    // ---- The shims (modern/rust_goals_doors.cpp) ----------------------------------------------------------------
    extern "C" {
        fn goals_doors_cb_nw_addr_equal(a: *const u8, b: *const c_void, check_port: bool) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_handle_to_index")] fn goals_doors_cb_handle_to_index(h: i32) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_obj_from_handle")] fn goals_doors_cb_obj_from_handle(h: i32) -> P;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_player_from_handle")] fn goals_doors_cb_player_from_handle(h: i32) -> P;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_player_is_leader")] fn goals_doors_cb_player_is_leader(p: P) -> bool;
        fn goals_doors_cb_mp_broadcast_packet(data: *mut u8, len: i32, skip_flagged: bool);
        fn goals_doors_cb_multi_send_packet(data: *mut u8, len: i32, to: P, flush: bool);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_is_mode")] fn goals_doors_cb_is_mode(ai: P, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_is_casting")] fn goals_doors_cb_is_casting(ai: P) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_is_combat_e_or_sneak_attack")] fn goals_doors_cb_is_combat_e_or_sneak_attack(ai: P) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_path_get_destination")] fn goals_doors_cb_path_get_destination(ai: P, out: *mut f32) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_can_backstab_target")] fn goals_doors_cb_can_backstab_target(ai: P, t: P) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_living_from_handle")] fn goals_doors_cb_living_from_handle(h: i32) -> P;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_game_misc_cutscene_script_is_active")] fn goals_doors_cb_cutscene_script_is_active() -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_records_get_team")] fn goals_doors_cb_get_team(c: P) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_harm_has_status")] fn goals_doors_cb_has_status(c: P, id: i32) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_obj_is_dead_type")] fn goals_doors_cb_is_dead_type(c: P) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_is_rider")] fn goals_doors_cb_is_rider(c: P) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_get_mount")] fn goals_doors_cb_get_mount(c: P) -> P;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_set_6ac")] fn goals_doors_cb_set_6ac(c: P, v: f32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_set_locomotion_speed")] fn goals_doors_cb_set_locomotion_speed(c: P, v: f32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_find_ground")] fn goals_doors_cb_find_ground(c: P);
        fn goals_doors_cb_session_time() -> f32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_ai_path_free")] fn goals_doors_cb_ai_path_free(path: P);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_char_motion_set_speed_scale")] fn goals_doors_cb_set_speed_scale(c: P, speed: f32, now: bool);
        fn goals_doors_cb_goal_do_attack(ai: P, target: i32, flags: u32);
        fn goals_doors_cb_goal_do_follow(ai: P, target: i32);
        fn goals_doors_cb_goal_do_approach_party(ai: P, target: i32);
        fn goals_doors_cb_goal_do_cast_spell(ai: P, spell: i32);
        fn goals_doors_cb_goal_do_cast_at_target(ai: P, spell: i32, target: i32);
        fn goals_doors_cb_goal_do_cast_at_point(ai: P, spell: i32, pos: *mut f32, layer: i32);
        fn goals_doors_cb_goal_do_combat_mode(ai: P);
        fn goals_doors_cb_goal_do_travel(ai: P, pos: *mut f32, layer: i32, priority: i32, flags: u32);
        fn goals_doors_cb_goal_do_nothing(ai: P);
        fn goals_doors_cb_goal_do_move_to(ai: P, pos: *mut f32, layer: i32, walk: bool, path: P);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_goal_do_move_to_timed")] fn goals_doors_cb_goal_do_move_to_timed(ai: P, pos: *mut f32, layer: i32, arg: f32, walk: bool);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_goal_do_hide")] fn goals_doors_cb_goal_do_hide(ai: P);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_goal_do_sneak")] fn goals_doors_cb_goal_do_sneak(ai: P);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_goal_do_special_attack")] fn goals_doors_cb_goal_do_special_attack(ai: P, target: i32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_goal_do_pickup")] fn goals_doors_cb_goal_do_pickup(ai: P, target: i32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_level_load_game_pause")] fn goals_doors_cb_game_pause(a: i32, b: i32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_level_load_game_unpause")] fn goals_doors_cb_game_unpause();
        fn goals_doors_cb_container_take_gold_server(a: i32, b: i32);
        fn goals_doors_cb_container_request_open(a: i32, b: i32);
        fn goals_doors_cb_container_lockpick(a: i32, b: i32);
        fn goals_doors_cb_door_find_by_mesh(a: i32, b: i32, open: i32);
        fn goals_doors_cb_door_pick_by_mesh(a: i32, b: i32);
        fn goals_doors_cb_srv_req_unknown(ty: i32);
        fn goals_doors_cb_two_stage_get(open: *mut bool, locked: *mut bool, l: P);
        fn goals_doors_cb_two_stage_set(open: bool, locked: bool, l: P);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_mem_time_gt_GetElapsedTime")] fn goals_doors_cb_timer_elapsed_time(t: P) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_mem_time_gt_SetTimeout")] fn goals_doors_cb_timer_set(t: P, ms: i32);
        fn goals_doors_cb_sound_play_3d_at(handle: i32, pos: *const f32);
        fn goals_doors_cb_level_script_use(name: *const c_char);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_pf_cells_in_box")] fn goals_doors_cb_pf_cells_in_box(layer: i32, size: i32, pt: *const f32, half: f32) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_game_misc_lobj_raycast")] fn goals_doors_cb_lobj_raycast(index: i32, ray: *mut u8, hit: *mut u8, clear: bool);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_pf_point_is_navigable")] fn goals_doors_cb_pf_point_is_navigable(pos: *const f32, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_pf_layer_from_edges")] fn goals_doors_cb_pf_layer_from_edges(a: i32, b: i32, pos: *const f32) -> i32;
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_vq_q_slerp")] fn goals_doors_cb_quaternion_slerp(out: *mut u8, a: *const u8, b: *const u8, t: f32);
        #[cfg_attr(feature = "retired_goals_doors", link_name = "rs_vq_q_to_matrix_b")] fn goals_doors_cb_quaternion_to_matrix_b(q: *const u8, out: *mut u8);
    }

    // ---- Small helpers -----------------------------------------------------------------------------------------------
    #[inline(always)]
    unsafe fn lv() -> *mut u8 {
        addr_of_mut!(level_s3d)
    }
    #[inline(always)]
    unsafe fn num_lobjs() -> i32 {
        rd(lv(), LV_NUM_LOBJS)
    }
    #[inline(always)]
    unsafe fn lobjs() -> P {
        rd(lv(), LV_LOBJS)
    }
    #[inline(always)]
    unsafe fn num_doors() -> i32 {
        rd(lv(), LV_NUM_DOORS)
    }
    #[inline(always)]
    unsafe fn doors() -> P {
        rd(lv(), LV_DOORS)
    }
    #[inline(always)]
    unsafe fn lobj_at(i: i32) -> P {
        lobjs().offset(i as isize * LOBJ_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn goal(ai: P, i: isize) -> P {
        ai.add(AI_GOALS).offset(i * GOAL_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn owner(ai: P) -> P {
        rd(ai, AI_OWNER)
    }
    #[inline(always)]
    unsafe fn cur_goal(ai: P) -> i32 {
        rd(ai, AI_CUR_GOAL)
    }
    /// MP_IS_HOST(): multiplayer, a local player, and its host flag.
    #[inline(always)]
    unsafe fn mp_is_host() -> bool {
        (game_flags & 2) != 0 && !mp_local_player.is_null() && (rd::<u32>(mp_local_player, MP_FLAGS) & 1) != 0
    }
    #[inline(always)]
    unsafe fn mp_is_client() -> bool {
        (game_flags & 2) != 0 && !mp_local_player.is_null() && (rd::<u32>(mp_local_player, MP_FLAGS) & 1) == 0
    }
    #[inline(always)]
    unsafe fn sent_inc(ty: usize) {
        let p = addr_of_mut!(mp_packet_table).add(ty * MPI_SIZE + MPI_SENT) as *mut i32;
        *p = (*p).wrapping_add(1);
    }
    /// A read the C++ makes through a pointer that may be NULL (it faults there as the C++ does).
    #[inline(always)]
    unsafe fn rd_volatile_i32(p: P, off: usize) -> i32 {
        core::ptr::read_volatile((p as usize).wrapping_add(off) as *const i32)
    }
    #[inline(always)]
    unsafe fn door_state(d: P) -> u32 {
        rd(d, D_STATE)
    }
    #[inline(always)]
    unsafe fn set_door_state(d: P, v: u32) {
        wr(d, D_STATE, v)
    }
    #[inline(always)]
    fn sqrtf(x: f32) -> f32 {
        // A float square root (sqrtss): the double square root of the float, rounded, is the same value.
        sqrt_f64(x as f64) as f32
    }

    // ---- multiplayer helpers -----------------------------------------------------------------------------------------
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_player_find_by_addr(addr: *const c_void, check_port: bool) -> P {
        count(C_MP_PLAYER_FIND_BY_ADDR);
        let head = addr_of_mut!(mp_player_list);
        let mut p: P = rd(head, MP_NEXT);
        while p != head {
            if goals_doors_cb_nw_addr_equal(p.add(MP_ADDR), addr, check_port) == 0 {
                return p;
            }
            p = rd(p, MP_NEXT);
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_player_find_by_id(id: i32) -> P {
        count(C_MP_PLAYER_FIND_BY_ID);
        let head = addr_of_mut!(mp_player_list);
        let mut p: P = rd(head, MP_NEXT);
        while p != head {
            if rd::<i32>(p, MP_ID) == id {
                return p;
            }
            p = rd(p, MP_NEXT);
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_player_find_by_name(name: *const c_char) -> P {
        count(C_MP_PLAYER_FIND_BY_NAME);
        if !name.is_null() {
            let head = addr_of_mut!(mp_player_list);
            let mut p: P = rd(head, MP_NEXT);
            while p != head {
                if _stricmp(p.add(MP_NAME) as *const c_char, name) == 0 {
                    return p;
                }
                p = rd(p, MP_NEXT);
            }
        }
        null_mut()
    }

    #[inline(always)]
    unsafe fn net_map(index: i32) -> i32 {
        // Unchecked, as the C++ (handle_to_index's result indexes the 1000-entry map).
        (addr_of!(mp_net_handle_map) as *const i32).offset(index as isize).read()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_obj_from_net_handle(mut net_handle: i32) -> P {
        count(C_MP_OBJ_FROM_NET_HANDLE);
        if net_handle == -1 {
            return null_mut();
        }
        if !mp_is_host() {
            net_handle = net_map(goals_doors_cb_handle_to_index(net_handle));
        }
        goals_doors_cb_obj_from_handle(net_handle)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_local_handle_from_net(mut net_handle: i32) -> i32 {
        count(C_MP_LOCAL_HANDLE_FROM_NET);
        if net_handle == -1 {
            return net_handle;
        }
        if !mp_is_host() {
            net_handle = net_map(goals_doors_cb_handle_to_index(net_handle));
        }
        net_handle
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_handle_to_net(handle: i32) -> i32 {
        count(C_MP_HANDLE_TO_NET);
        if mp_is_host() {
            return handle;
        }
        let o = goals_doors_cb_obj_from_handle(handle);
        if !o.is_null() {
            return rd(o, OBJ_NET_HANDLE);
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_map_net_handle(net_handle: i32, handle: i32) {
        count(C_MP_MAP_NET_HANDLE);
        if net_handle < 0 || handle < 0 {
            return;
        }
        let index = goals_doors_cb_handle_to_index(net_handle);
        if !(0..1000).contains(&index) {
            return;
        }
        (*addr_of_mut!(mp_net_handle_map))[index as usize] = handle;
        let o = goals_doors_cb_obj_from_handle(handle);
        if !o.is_null() {
            wr(o, OBJ_NET_HANDLE, net_handle);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_all_players_have_status(status: i32) -> bool {
        count(C_MP_ALL_PLAYERS_HAVE_STATUS);
        let head = addr_of_mut!(mp_player_list);
        let mut p: P = rd(head, MP_NEXT);
        while p != head {
            if rd::<i32>(p, MP_TYPE) != status {
                return false;
            }
            p = rd(p, MP_NEXT);
        }
        true
    }

    /// The original's packer: the up row's pair is the right row's again (a game bug, NOTES).
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_matrix3_pack_orientation(out: P, m: *const f32) {
        count(C_PACK_ORIENTATION);
        let mut signs: u8 = 0;
        if *m.add(2) < 0.0 {
            signs = 1;
        }
        if *m.add(5) < 0.0 {
            signs |= 2;
        }
        if *m.add(8) < 0.0 {
            signs |= 4;
        }
        if *m.add(6) < 0.0 {
            signs |= 8;
        }
        if *m.add(7) < 0.0 {
            signs |= 0x10;
        }
        wr(out, 0x10, signs);
        let (a0, a1) = (*m, *m.add(1));
        wr(out, 0, a0);
        wr(out, 4, a1);
        wr(out, 8, a0);
        wr(out, 0xc, a1);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_matrix3_unpack_orientation(inp: *const u8, out: *mut f32) {
        count(C_UNPACK_ORIENTATION);
        let r0: f32 = rd(inp, 0);
        let r1: f32 = rd(inp, 4);
        let u0: f32 = rd(inp, 8);
        let u1: f32 = rd(inp, 0xc);
        let signs: u8 = rd(inp, 0x10);
        *out = r0;
        *out.add(1) = r1;
        *out.add(3) = u0;
        *out.add(4) = u1;
        let a = (1.0 - w(r0) * w(r0)) as f32;
        let rz = sqrtf(fabsf((w(a) - w(r1) * w(r1)) as f32));
        let uz = sqrtf(fabsf((1.0 - w(u0) * w(u0) - w(u1) * w(u1)) as f32));
        let fz = sqrtf(fabsf((1.0 - w(rz) * w(rz) - w(uz) * w(uz)) as f32));
        let fx = sqrtf(fabsf((w(a) - w(u0) * w(u0)) as f32));
        let fy = sqrtf(fabsf((1.0 - w(r1) * w(r1) - w(u1) * w(u1)) as f32));
        let sg = |x: f32, bit: u8| if signs & bit != 0 { -x } else { x };
        *out.add(2) = sg(rz, 1);
        *out.add(5) = sg(uz, 2);
        *out.add(8) = sg(fz, 4);
        *out.add(6) = sg(fx, 8);
        *out.add(7) = sg(fy, 0x10);
    }

    /// NEW_MON (0x3e): an empty packet to everybody.
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_broadcast_packet_3e() {
        count(C_BROADCAST_PACKET_3E);
        let mut data = [0u8; 0x200];
        data[0] = 0x3e;
        sent_inc(0x3e);
        data[1] = 0;
        data[2] = 0;
        goals_doors_cb_mp_broadcast_packet(data.as_mut_ptr(), 3, true);
    }

    /// The position by pointer (the C++ takes a vector3 by value).
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_quantize_position(x: *mut i16, y: *mut i16, z: *mut i16, pos: *const f32) {
        count(C_QUANTIZE);
        let b = *addr_of!(pf_bounds); // max_z, min_z, min_x, max_x
        let dz = b[0] - b[1];
        *x = cvtt((w(*pos) - w(b[2])) / (w(b[3]) - w(b[2])) * 65535.0) as i16;
        let fy = ((w(*pos.add(1)) + 1024.0) * (1.0 / 2048.0)) as f32;
        *y = cvtt(w(fy) * 65535.0) as i16;
        *z = cvtt((w(*pos.add(2)) - w(b[1])) / w(dz) * 65535.0) as i16;
    }

    /// The result through a pointer (the C++ returns a vector3).
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_dequantize_position(out: *mut f32, x: u16, y: u16, z: u16) {
        count(C_DEQUANTIZE);
        let b = *addr_of!(pf_bounds);
        let fx = x as f32;
        let fz = z as f32;
        *out = ((w(b[3]) - w(b[2])) * w(fx) * (1.0 / 65535.0) + w(b[2])) as f32;
        *out.add(1) = (y as f64 * (2048.0 / 65535.0) - 1024.0) as f32;
        *out.add(2) = ((w(b[0]) - w(b[1])) * w(fz) * (1.0 / 65535.0) + w(b[1])) as f32;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_character_is_locally_controlled(c: P) -> bool {
        count(C_LOCALLY_CONTROLLED);
        let ty: i32 = rd(c, CH_TYPE);
        if game_flags & 2 == 0 {
            return matches!(ty, 4 | 5 | 7 | 9);
        }
        if c == cur_character {
            return true;
        }
        if ty == 7 {
            let p = goals_doors_cb_player_from_handle(rd(c, CH_HANDLE));
            if !p.is_null() && rd::<P>(p, PL_MP_OWNER) == mp_local_player {
                return true;
            }
        }
        if mp_is_host() && ty >= 4 && (ty <= 5 || ty == 9) {
            return true;
        }
        false
    }

    // ---- goals -------------------------------------------------------------------------------------------------------
    const KEEP: i32 = 0;
    const LOST: i32 = 1;
    const DONE: i32 = 2;
    const SUSPEND: i32 = 3;
    const CF_COMBAT_READY: u32 = 1;
    const CF_HIDDEN: u32 = 8;
    const CF_DEAD: u32 = 0x80;
    const AI_NO_SPELL: i32 = 0x6c;

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_goal_evaluate(ai: P, goal: P) -> i32 {
        count(C_GOAL_EVALUATE);
        if goals_doors_cb_is_mode(ai, 8, -1) {
            return SUSPEND;
        }
        let mut result = KEEP;
        let gtype: i32 = rd(goal, G_TYPE);
        let gid: i32 = rd(goal, G_ID);
        let mut dest = [0f32; 3];
        match gtype {
            1 => {
                if goals_doors_cb_is_casting(ai) {
                    result = SUSPEND;
                } else if rd::<u32>(owner(ai), CH_FLAGS) & CF_COMBAT_READY != 0 {
                    let t = goals_doors_cb_living_from_handle(rd(goal, G_TARGET));
                    if t.is_null() {
                        return LOST;
                    }
                    if rd::<u32>(t, CH_FLAGS) & CF_HIDDEN != 0
                        || (goals_doors_cb_cutscene_script_is_active() && rd::<i32>(t, CH_TYPE) == 7)
                    {
                        result = SUSPEND;
                    }
                    if rd::<u32>(t, CH_FLAGS) & CF_DEAD != 0 {
                        result = DONE;
                    }
                    if goals_doors_cb_get_team(owner(ai)) == 0
                        && goals_doors_cb_get_team(t) == 0
                        && !goals_doors_cb_has_status(t, 0x10)
                    {
                        return DONE;
                    }
                }
            }
            2 | 8 => {
                let t = goals_doors_cb_living_from_handle(rd(goal, G_TARGET));
                if t.is_null() {
                    return LOST;
                }
                if goals_doors_cb_is_dead_type(t) {
                    result = DONE;
                }
                if gtype == 2 {
                    let o = owner(ai);
                    if rd::<i32>(o, CH_TYPE) == 7 {
                        let p = goals_doors_cb_player_from_handle(rd(o, CH_HANDLE));
                        if rd_volatile_i32(p, PL_FLAGS) & 4 != 0 {
                            return SUSPEND;
                        }
                        if goals_doors_cb_cutscene_script_is_active() {
                            return SUSPEND;
                        }
                    }
                }
            }
            3 | 4 | 5 => {
                if gid == cur_goal(ai) {
                    if !goals_doors_cb_is_mode(ai, 4, -1) {
                        result = DONE;
                    }
                } else if gtype == 4 {
                    let t = goals_doors_cb_living_from_handle(rd(goal, G_TARGET));
                    if t.is_null() {
                        result = LOST;
                    }
                    // A NULL target is read here when a cutscene runs (the original's bug, NOTES): it faults.
                    if goals_doors_cb_cutscene_script_is_active() && rd_volatile_i32(t, CH_TYPE) == 7 {
                        return SUSPEND;
                    }
                }
            }
            6 => {
                if gid == cur_goal(ai) {
                    let f: u32 = rd(owner(ai), CH_FLAGS);
                    if f & CF_COMBAT_READY != 0 && f & 0x400 != 0 {
                        result = SUSPEND;
                    } else if !goals_doors_cb_is_combat_e_or_sneak_attack(ai) {
                        result = DONE;
                    }
                } else if goals_doors_cb_is_casting(ai) || goals_doors_cb_is_mode(ai, 10, -1) {
                    result = SUSPEND;
                }
            }
            16 => {
                if gid == cur_goal(ai) {
                    if !goals_doors_cb_is_mode(ai, 9, -1) && rd::<u32>(owner(ai), CH_FLAGS) & CF_COMBAT_READY == 0 {
                        result = SUSPEND;
                    }
                } else if rd::<f32>(owner(ai), CH_FORWARD_SPEED) > 0.0 || goals_doors_cb_is_casting(ai) {
                    result = SUSPEND;
                }
            }
            15 => {
                if gid == cur_goal(ai) {
                    if goals_doors_cb_is_mode(ai, 10, -1) {
                        return result;
                    }
                    return if rd::<u32>(owner(ai), CH_FLAGS) & CF_COMBAT_READY != 0 { DONE } else { SUSPEND };
                }
                if rd::<f32>(owner(ai), CH_FORWARD_SPEED) > 0.0
                    || goals_doors_cb_is_casting(ai)
                    || goals_doors_cb_is_combat_e_or_sneak_attack(ai)
                {
                    return SUSPEND;
                }
            }
            9 => {
                if goals_doors_cb_is_rider(owner(ai)) {
                    let mount = goals_doors_cb_get_mount(owner(ai));
                    if mount.is_null() || gid != cur_goal(ai) {
                        return result;
                    }
                    if !goals_doors_cb_path_get_destination(mount.add(CH_AI), dest.as_mut_ptr()) {
                        return DONE;
                    }
                    return result;
                }
                if gid != cur_goal(ai) {
                    return result;
                }
                if !goals_doors_cb_path_get_destination(ai, dest.as_mut_ptr()) {
                    return DONE;
                }
            }
            12 => {
                if gid != cur_goal(ai) {
                    return result;
                }
                if goals_doors_cb_path_get_destination(ai, dest.as_mut_ptr()) {
                    return result;
                }
                // The path is gone: the owner is put on the point.
                let o = owner(ai);
                let pos: [f32; 3] = rd(goal, G_POS);
                wr(o, CH_POS, pos);
                wr::<i32>(o, CH_LAYER, rd(goal, G_LAYER));
                goals_doors_cb_set_6ac(owner(ai), 0.0);
                goals_doors_cb_set_locomotion_speed(owner(ai), 0.0);
                goals_doors_cb_find_ground(owner(ai));
                result = DONE;
            }
            14 => {
                let t = goals_doors_cb_living_from_handle(rd(goal, G_TARGET));
                if t.is_null() {
                    return LOST;
                }
                if rd::<u32>(owner(ai), CH_FLAGS) & 0x400 != 0 {
                    return result;
                }
                if gid == cur_goal(ai) {
                    if !goals_doors_cb_is_mode(ai, 3, 0x11) {
                        return DONE;
                    }
                    return result;
                }
                if !goals_doors_cb_can_backstab_target(ai, t) {
                    return LOST;
                }
                if rd::<f32>(owner(ai), CH_FORWARD_SPEED) > 0.0
                    || goals_doors_cb_is_combat_e_or_sneak_attack(ai)
                    || goals_doors_cb_is_casting(ai)
                {
                    return SUSPEND;
                }
            }
            10 | 11 | 13 | 17 => result = KEEP,
            _ => {}
        }
        result
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_goal_compare(pa: *const c_void, pb: *const c_void) -> i32 {
        count(C_GOAL_COMPARE);
        let (a, b) = (pa as *const u8, pb as *const u8);
        let (af, bf): (u32, u32) = (rd(a, G_FLAGS), rd(b, G_FLAGS));
        if af & 0x40 == 0 || bf & 0x40 != 0 {
            if af & 0x40 == 0 && bf & 0x40 != 0 {
                return -1;
            }
            if af & 8 != 0 && bf & 8 == 0 {
                return 1;
            }
            if af & 8 == 0 && bf & 8 != 0 {
                return -1;
            }
            let (at, bt): (i32, i32) = (rd(a, G_TYPE), rd(b, G_TYPE));
            if at == 6 || at == 15 {
                return -1;
            }
            if bt == 6 || bt == 15 {
                return 1;
            }
            let (ap, bp): (i32, i32) = (rd(a, G_PRIORITY), rd(b, G_PRIORITY));
            if ap > bp {
                return -1;
            }
            if ap < bp {
                return 1;
            }
            if rd::<f32>(a, G_TIME) > rd::<f32>(b, G_TIME) {
                return -1;
            }
            return 1;
        }
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_goals_sort(goals: P) {
        count(C_GOALS_SORT);
        qsort(goals as *mut c_void, 5, GOAL_SIZE, rs_goals_doors_ai_goal_compare);
    }

    unsafe fn remove_all_of(ai: P, ty: i32) {
        loop {
            let i = rs_goals_doors_goal_find(ai, 1, ty, 0, 0, -1, null_mut(), 0, AI_NO_SPELL);
            if i == -1 {
                return;
            }
            rs_goals_doors_goal_remove(ai, i);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_remove_type9(ai: P) {
        count(C_REMOVE_TYPE9);
        remove_all_of(ai, 9);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_remove_type1(ai: P) {
        count(C_REMOVE_TYPE1);
        remove_all_of(ai, 1);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_remove_types_3_5(ai: P) {
        count(C_REMOVE_TYPES_3_5);
        remove_all_of(ai, 3);
        remove_all_of(ai, 4);
        remove_all_of(ai, 5);
    }

    /// The MODERN_BUILD form: positions match within 1/1000 (the unit's comment, 2026-11-05).
    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_goals_doors_goal_find(
        ai: P,
        mask: i32,
        ty: i32,
        _a: i32,
        b: i32,
        c: i32,
        d: *const f32,
        e: i32,
        f: i32,
    ) -> i32 {
        count(C_GOAL_FIND);
        let flags = (b as u32) & !0x30e;
        let mut i: isize = 0;
        loop {
            let g = goal(ai, i);
            let mut matched = true;
            let m = (rs_goals_doors_ai_goal_type_fields(ty) | 1 | 2 | 0x40) & mask as u32;
            'next: {
                if m & 1 != 0 && rd::<i32>(g, G_TYPE) != ty {
                    break 'next;
                }
                if m & 2 != 0 && (rd::<u32>(g, G_FLAGS) & !0x30e) != flags {
                    break 'next;
                }
                if ty != 2 && m & 4 != 0 && rd::<i32>(g, G_TARGET) != c {
                    break 'next;
                }
                if m & 8 != 0 {
                    let gp: [f32; 3] = rd(g, G_POS);
                    if fabsf(gp[0] - *d) > 0.001 || fabsf(gp[1] - *d.add(1)) > 0.001 || fabsf(gp[2] - *d.add(2)) > 0.001 {
                        matched = false;
                    }
                    if rd::<i32>(g, G_LAYER) != e || !matched {
                        break 'next;
                    }
                }
                if m & 0x10 != 0 && rd::<i32>(g, G_SPELL) != f {
                    break 'next;
                }
                if !matched {
                    break 'next;
                }
                if m & 0x40 == 0 || rd::<i32>(g, G_ID) != cur_goal(ai) {
                    return i as i32;
                }
            }
            i += 1;
            if i >= 5 {
                break;
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_goal_type_fields(ty: i32) -> u32 {
        count(C_TYPE_FIELDS);
        let mut fields: u32 = match ty {
            1 | 2 | 4 | 8 | 14 | 17 => 4,
            9 | 10 | 12 => 8,
            13 => 8 | 0x20,
            _ => 0,
        };
        match ty {
            5 => fields |= 8 | 0x10,
            3 | 4 => fields |= 0x10,
            _ => {}
        }
        fields
    }

    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_goals_doors_goal_alloc(
        ai: P,
        ty: i32,
        priority: i32,
        mut flags: u32,
        target: i32,
        pos: *const f32,
        layer: i32,
        spell: i32,
    ) -> i32 {
        count(C_GOAL_ALLOC);
        let mut best: isize = -1;
        flags |= 2;
        for i in 0..5isize {
            if rd::<u32>(goal(ai, i), G_FLAGS) & 1 != 0 {
                continue;
            }
            if best < 0 || rd::<i32>(goal(ai, i), G_PRIORITY) < rd::<i32>(goal(ai, best), G_PRIORITY) {
                best = i;
            }
        }
        if best >= 0 && (flags & 1 != 0 || priority > rd::<i32>(goal(ai, best), G_PRIORITY)) {
            let g = goal(ai, best);
            wr(g, G_TYPE, ty);
            wr(g, G_PRIORITY, priority);
            wr(g, G_FLAGS, flags);
            wr(g, G_ID, ai_goal_next_id);
            ai_goal_next_id = ai_goal_next_id.wrapping_add(1);
            wr(g, G_TIME, goals_doors_cb_session_time());
            wr::<P>(g, G_PATH, null_mut());
            wr(g, G_TARGET, target);
            if !pos.is_null() {
                wr::<[f32; 3]>(g, G_POS, *(pos as *const [f32; 3]));
            }
            wr(g, G_LAYER, layer);
            wr(g, G_SPELL, spell);
        }
        let o = owner(ai);
        if rd::<i32>(o, CH_TYPE) == 7 {
            let p = goals_doors_cb_player_from_handle(rd(o, CH_HANDLE));
            if !p.is_null() && goals_doors_cb_player_is_leader(p) {
                if game_flags & 0x100 == 0 {
                    wr(p, PL_FLAGS, rd::<u32>(p, PL_FLAGS) & !4);
                }
                if best < 0 {
                    count(E_ALLOC_SLOT_MINUS1);
                }
                // goals[best].flags |= 0x100, also for best == -1 (inside ai_state, as the C++).
                let g = goal(ai, best);
                wr(g, G_FLAGS, rd::<u32>(g, G_FLAGS) | 0x100);
            }
        }
        best as i32
    }

    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn rs_goals_doors_goal_add(
        ai: P,
        ty: i32,
        priority: i32,
        flags: u32,
        target: i32,
        pos: *const f32,
        layer: i32,
        spell: i32,
        arg: f32,
    ) -> i32 {
        count(C_GOAL_ADD);
        if ty == 1 {
            rs_goals_doors_goals_remove_type1(ai);
            remove_all_of(ai, 14);
        } else if ty == 9 {
            rs_goals_doors_goals_remove_type9(ai);
        } else if ty == 3 || ty == 4 || ty == 5 {
            rs_goals_doors_goals_remove_types_3_5(ai);
        }
        if rd::<u32>(ai, AI_FLAGS) & 1 != 0 && (ty == 9 || ty == 1) {
            rs_goals_doors_goals_remove_type9(ai);
            rs_goals_doors_goals_remove_type1(ai);
        }
        let i = rs_goals_doors_goal_find(ai, 0x1f, ty, priority, flags as i32, target, pos, 0, AI_NO_SPELL);
        if i >= 0 {
            let g = goal(ai, i as isize);
            wr(g, G_PRIORITY, priority);
            if ty == 2 {
                wr(g, G_TARGET, target);
            }
            return i;
        }
        let i = rs_goals_doors_goal_alloc(ai, ty, priority, flags, -1, core::ptr::null(), 0, AI_NO_SPELL);
        if i >= 0 {
            let g = goal(ai, i as isize);
            let fields = rs_goals_doors_ai_goal_type_fields(ty);
            if fields & 4 != 0 {
                wr(g, G_TARGET, target);
            }
            if fields & 8 != 0 {
                wr::<[f32; 3]>(g, G_POS, *(pos as *const [f32; 3]));
                wr(g, G_LAYER, layer);
            }
            if fields & 0x10 != 0 {
                wr(g, G_SPELL, spell);
            }
            if fields & 0x20 != 0 {
                wr(g, G_ARG, arg);
            }
        }
        i
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goal_remove(ai: P, slot: i32) -> bool {
        count(C_GOAL_REMOVE);
        if !(0..5).contains(&slot) {
            return false;
        }
        let g = goal(ai, slot as isize);
        wr(g, G_TYPE, 0i32);
        wr(g, G_PRIORITY, -1i32);
        wr(g, G_FLAGS, 0u32);
        goals_doors_cb_ai_path_free(rd(g, G_PATH));
        wr::<P>(g, G_PATH, null_mut());
        if rd::<i32>(g, G_ID) == cur_goal(ai) {
            wr(ai, AI_CUR_GOAL, -1i32);
        }
        true
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_clear(ai: P) {
        count(C_GOALS_CLEAR);
        for i in 0..5 {
            rs_goals_doors_goal_remove(ai, i);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_process_goals(ai: P) {
        count(C_PROCESS_GOALS);
        if goals_doors_cb_is_mode(ai, 6, -1) {
            return;
        }
        rs_goals_doors_ai_goals_validate(ai);
        rs_goals_doors_ai_goals_sort(ai.add(AI_GOALS));
        let g = goal(ai, 0);
        if rd::<i32>(g, G_TYPE) == 0 {
            return;
        }
        if rd::<u32>(g, G_FLAGS) & 8 != 0 {
            return;
        }
        if rd::<i32>(g, G_ID) == cur_goal(ai) && !goals_doors_cb_is_mode(ai, 1, -1) {
            return;
        }
        wr(ai, AI_CUR_GOAL, rd::<i32>(g, G_ID));
        let o = owner(ai);
        if rd::<u32>(o, CH_FLAGS) & 0x200 == 0 {
            goals_doors_cb_set_speed_scale(o, rd(o, CH_RUN_SPEED), false);
        }
        let target: i32 = rd(g, G_TARGET);
        let spell: i32 = rd(g, G_SPELL);
        let layer: i32 = rd(g, G_LAYER);
        let pos = g.add(G_POS) as *mut f32;
        match rd::<i32>(g, G_TYPE) {
            1 => goals_doors_cb_goal_do_attack(ai, target, rd(g, G_FLAGS)),
            2 => goals_doors_cb_goal_do_follow(ai, target),
            8 => goals_doors_cb_goal_do_approach_party(ai, target),
            3 => goals_doors_cb_goal_do_cast_spell(ai, spell),
            4 => goals_doors_cb_goal_do_cast_at_target(ai, spell, target),
            5 => goals_doors_cb_goal_do_cast_at_point(ai, spell, pos, layer),
            6 | 7 => goals_doors_cb_goal_do_combat_mode(ai),
            9 => goals_doors_cb_goal_do_travel(ai, pos, layer, rd(g, G_PRIORITY), rd(g, G_FLAGS)),
            11 => goals_doors_cb_goal_do_nothing(ai),
            12 => {
                let walk = rd::<u32>(g, G_FLAGS) & 0x10 != 0;
                goals_doors_cb_goal_do_move_to(ai, pos, layer, walk, rd(g, G_PATH));
                wr::<P>(g, G_PATH, null_mut());
            }
            13 => {
                let walk = rd::<u32>(g, G_FLAGS) & 0x10 != 0;
                goals_doors_cb_goal_do_move_to_timed(ai, pos, layer, rd(g, G_ARG), walk);
            }
            16 => goals_doors_cb_goal_do_hide(ai),
            15 => goals_doors_cb_goal_do_sneak(ai),
            14 => goals_doors_cb_goal_do_special_attack(ai, target),
            17 => goals_doors_cb_goal_do_pickup(ai, target),
            _ => {}
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_goals_validate(ai: P) {
        count(C_GOALS_VALIDATE);
        for i in 0..5 {
            let g = goal(ai, i);
            if rd::<i32>(g, G_TYPE) != 0 {
                let r = rs_goals_doors_ai_goal_evaluate(ai, g);
                if r == LOST || r == DONE {
                    rs_goals_doors_goal_remove(ai, i as i32);
                }
                if r == KEEP {
                    if rd::<u32>(g, G_FLAGS) & 8 != 0 {
                        wr(g, G_FLAGS, rd::<u32>(g, G_FLAGS) & !8);
                    }
                } else if r == SUSPEND {
                    wr(g, G_FLAGS, rd::<u32>(g, G_FLAGS) | 8);
                }
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_has_goal_without_flag20(ai: P) -> bool {
        count(C_HAS_GOAL_WITHOUT_FLAG20);
        for i in 0..5 {
            let g = goal(ai, i);
            if rd::<i32>(g, G_TYPE) != 0 && rd::<u32>(g, G_FLAGS) & 0x20 == 0 {
                return true;
            }
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_mark_keep(ai: P) {
        count(C_GOALS_MARK_KEEP);
        for i in 0..5 {
            let g = goal(ai, i);
            if rd::<i32>(g, G_TYPE) != 0 {
                wr(g, G_FLAGS, rd::<u32>(g, G_FLAGS) | 0x40);
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_goals_remove_unmarked(ai: P) {
        count(C_REMOVE_UNMARKED);
        for i in 0..5 {
            let g = goal(ai, i as isize);
            if rd::<i32>(g, G_TYPE) != 0 && rd::<u32>(g, G_FLAGS) & 0x40 == 0 {
                rs_goals_doors_goal_remove(ai, i);
            }
        }
    }

    // ---- service requests --------------------------------------------------------------------------------------------
    /// SRV_REQ (0x3f) from a client: (type, own id, argument); types 0 / 1 carry no id.
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_ai_service_request(req: *const i32) {
        count(C_SERVICE_REQUEST);
        if !mp_is_client() {
            return;
        }
        let ty = *req;
        let mut data = [0u8; 0x200];
        let mut size: usize = 3;
        data[0] = 0x3f;
        sent_inc(0x3f);
        let mut add = |v: i32, size: &mut usize| {
            data[*size..*size + 4].copy_from_slice(&v.to_le_bytes());
            *size += 4;
        };
        add(ty, &mut size);
        match ty {
            2 | 3 | 6 => {
                add(rd(mp_local_player, MP_ID), &mut size);
                add(*req.add(1), &mut size);
            }
            4 | 5 | 7 => {
                add(rd(mp_local_player, MP_ID), &mut size);
                add(*req.add(2), &mut size);
            }
            _ => {}
        }
        let n = (size - 3) as u16;
        data[1..3].copy_from_slice(&n.to_le_bytes());
        goals_doors_cb_multi_send_packet(data.as_mut_ptr(), size as i32, null_mut(), true);
    }

    /// SRV_REQ on the host: (type, player id, argument).
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_mp_handle_srv_req(data: *const u8, _from: *mut c_void) {
        count(C_HANDLE_SRV_REQ);
        if !mp_is_host() {
            return;
        }
        let ty = (data as *const i32).read_unaligned();
        let a = || (data.add(4) as *const i32).read_unaligned();
        let b = || (data.add(8) as *const i32).read_unaligned();
        match ty {
            0 => goals_doors_cb_game_pause(0, 1),
            1 => goals_doors_cb_game_unpause(),
            2 => goals_doors_cb_container_take_gold_server(a(), b()),
            3 => goals_doors_cb_container_request_open(a(), b()),
            6 => goals_doors_cb_container_lockpick(a(), b()),
            4 => goals_doors_cb_door_find_by_mesh(a(), b(), 1),
            5 => goals_doors_cb_door_find_by_mesh(a(), b(), 0),
            7 => goals_doors_cb_door_pick_by_mesh(a(), b()),
            _ => goals_doors_cb_srv_req_unknown(ty),
        }
    }

    // ---- doors and level objects -------------------------------------------------------------------------------------
    const LOBJ_FLAG_TEXTURED: u32 = 0x20;
    const LOBJ_FLAG_HIDDEN: u32 = 0x80;
    const LOBJ_FLAG_DOOR: u32 = 0x100;

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_index_compare(a: *const c_void, b: *const c_void) -> i32 {
        count(C_LOBJ_INDEX_COMPARE);
        (*(a as *const i32)).wrapping_sub(*(b as *const i32))
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_name_ptr_stricmp_compare(a: *const c_void, b: *const c_void) -> i32 {
        count(C_NAME_PTR_COMPARE);
        _stricmp(*(a as *const *const c_char), *(b as *const *const c_char))
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_from_lobj(l: P) -> P {
        count(C_DOOR_FROM_LOBJ);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return null_mut();
        }
        // The key is a whole door record in the C++; the comparator reads its first int only.
        let key: i32 = div_exact_144(l as isize - lobjs() as isize) as i32;
        bsearch(
            &key as *const i32 as *const c_void,
            doors() as *const c_void,
            num_doors() as usize,
            DOOR_SIZE,
            rs_goals_doors_lobj_index_compare,
        ) as P
    }

    /// The eased progress toward open (smoothstep in two halves), f64 rounded once.
    #[inline(always)]
    fn ease(t: f32) -> f32 {
        if t > 0.5 {
            (w(t) * 4.0 - (w(t) * w(t) + w(t) * w(t)) - 1.0) as f32
        } else {
            (w(t) * w(t) + w(t) * w(t)) as f32
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_is_open(d: P, fraction: f32) -> bool {
        count(C_DOOR_IS_OPEN);
        let mut open = false;
        let mut locked = false;
        goals_doors_cb_two_stage_get(&mut open, &mut locked, lobj_at(rd(d, D_LOBJ_INDEX)));
        let st = door_state(d);
        if st & 1 != 0 {
            let el = goals_doors_cb_timer_elapsed_time(d.add(D_TIMER));
            let mut t = (w(el as f32) * w(0.001f32) / w(rd::<f32>(d, D_DURATION))) as f32;
            if st & 2 == 0 {
                t = 1.0 - t;
            }
            let t = ease(t);
            if t > fraction {
                return true;
            }
        } else if open {
            return true;
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_door_is_open(l: P, fraction: f32) -> bool {
        count(C_LOBJ_DOOR_IS_OPEN);
        if !rs_goals_doors_lobj_is_door(l) {
            return false;
        }
        let d = rs_goals_doors_door_from_lobj(l);
        if d.is_null() {
            return false;
        }
        rs_goals_doors_door_is_open(d, fraction)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_in_use_range(c: P, door: P) -> bool {
        count(C_DOOR_IN_USE_RANGE);
        if rd::<u32>(door, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return false;
        }
        if c.is_null() {
            return false;
        }
        let dx = rd::<f32>(door, LO_POS) - rd::<f32>(c, CH_POS);
        let dz = rd::<f32>(door, LO_POS + 8) - rd::<f32>(c, CH_POS + 8);
        if w(dz) * w(dz) + w(dx) * w(dx) > 36.0 {
            return false;
        }
        let d = rs_goals_doors_door_from_lobj(door);
        if (rd_volatile_i32(d, D_NAMED_PATH) as i16) < 0 {
            return true;
        }
        fabsf(rd::<f32>(d, D_FLOOR + 4) - rd::<f32>(c, CH_POS + 4)) < 0.5
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_find_floor_point(l: P) {
        count(C_DOOR_FIND_FLOOR_POINT);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return;
        }
        let d = rs_goals_doors_door_from_lobj(l);
        if (rd_volatile_i32(d, D_NAMED_PATH) as i16) < 0 {
            wr::<[f32; 3]>(d, D_FLOOR, rd(l, LO_POS));
            return;
        }
        let door_index = div_exact_152(d as isize - doors() as isize) as i32;
        let mut edges: [P; 64] = [null_mut(); 64];
        let mut num_edges: usize = 0;
        let mut i = pf_edge_count - 1;
        while i >= 0 {
            let e = pf_edges.offset(i as isize * EDGE_SIZE as isize);
            if rd::<u16>(e, E_FLAGS) & 2 != 0 && rd::<u8>(e, E_DOOR) as i32 == door_index {
                if num_edges == 4 {
                    count(E_FLOOR_EDGES_OVER_4);
                }
                if num_edges < 64 {
                    edges[num_edges] = e;
                }
                num_edges += 1;
            }
            i -= 1;
        }
        let num_edges = num_edges.min(64);
        if num_edges == 0 {
            return;
        }
        let va = |e: P| rd::<P>(e, E_A) as *const f32;
        let vb = |e: P| rd::<P>(e, E_B) as *const f32;
        let mut found: Option<(i32, i32, usize)> = None;
        'search: for size in 1..3 {
            for layer in 0..20 {
                let (a, b) = (va(edges[0]), vb(edges[0]));
                let mid = [((w(*b) + w(*a)) * 0.5) as f32, ((w(*a.add(1)) + w(*b.add(1))) * 0.5) as f32];
                let n = goals_doors_cb_pf_cells_in_box(layer, size, mid.as_ptr(), 0.1);
                for c in 0..n {
                    let cell = (addr_of!(pf_grid_cell_results) as *const P).offset(c as isize).read();
                    let nw: u16 = rd(cell, CELL_NUM_WALLS);
                    let walls: *const P = rd(cell, CELL_WALLS);
                    for k in 0..nw as isize {
                        let wall = *walls.offset(k);
                        for (j, e) in edges.iter().enumerate().take(num_edges) {
                            if wall == *e {
                                found = Some((size, layer, j));
                                break 'search;
                            }
                        }
                    }
                }
            }
        }
        let Some((size, layer, j)) = found else { return };
        let (a, b) = (va(edges[j]), vb(edges[j]));
        let point = [((w(*b) + w(*a)) * 0.5) as f32, 0.0f32, ((w(*b.add(1)) + w(*a.add(1))) * 0.5) as f32];
        let mut i = 0;
        while i < num_lobjs() {
            let o = lobj_at(i);
            if rs_goals_doors_pick_layer(o, point.as_ptr(), size) == layer {
                let mut ray = [0u8; RAY_SIZE];
                let mut hit = [0u8; HIT_SIZE];
                let r = ray.as_mut_ptr();
                wr::<[f32; 3]>(r, 0, [point[0], rd::<f32>(o, LO_CENTRE + 4) + 50.0, point[2]]);
                wr::<[f32; 3]>(r, 0xc, [0.0, -100.0, 0.0]);
                wr(r, 0x18, 0.0f32);
                wr(r, 0x1c, 0i32);
                wr(r, 0x20, 0x40u32);
                wr(r, 0x24, 0u32);
                wr(r, 0x28, 0.0f32);
                wr(r, 0x2c, 0i32);
                wr(r, 0x30, 0.0f32);
                goals_doors_cb_lobj_raycast(i, r, hit.as_mut_ptr(), true);
                if rd::<i32>(hit.as_ptr(), 0) > 0 {
                    let t: f32 = rd(hit.as_ptr(), 4);
                    let s: [f32; 3] = rd(r, 0);
                    let dir: [f32; 3] = rd(r, 0xc);
                    let fp = [s[0] + dir[0] * t, s[1] + dir[1] * t, s[2] + dir[2] * t];
                    wr::<[f32; 3]>(d, D_FLOOR, fp);
                    return;
                }
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_set_open(l: P, close_delay: f32, force: bool, sound: bool) -> bool {
        count(C_DOOR_SET_OPEN);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return false;
        }
        let d = rs_goals_doors_door_from_lobj(l);
        if d.is_null() {
            return false;
        }
        let mut open = false;
        let mut locked = false;
        goals_doors_cb_two_stage_get(&mut open, &mut locked, l);
        let st = door_state(d);
        if open || (st & 1 != 0 && st & 2 != 0) {
            return true;
        }
        rs_goals_doors_door_start_move(l, close_delay, force, sound)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_set_closed(l: P) {
        count(C_DOOR_SET_CLOSED);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return;
        }
        let d = rs_goals_doors_door_from_lobj(l);
        if d.is_null() {
            return;
        }
        let mut open = false;
        let mut locked = false;
        goals_doors_cb_two_stage_get(&mut open, &mut locked, l);
        if !open {
            return;
        }
        let st = door_state(d);
        if st & 1 != 0 && st & 2 == 0 {
            return;
        }
        rs_goals_doors_door_start_move(l, -1.0, true, true);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_toggle_state(l: P, force: bool) -> bool {
        count(C_DOOR_TOGGLE_STATE);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return false;
        }
        if rs_goals_doors_door_from_lobj(l).is_null() {
            return false;
        }
        let moved = rs_goals_doors_door_start_move(l, -1.0, force, true);
        if moved {
            goals_doors_cb_level_script_use(rd(l, LO_NAME));
        }
        moved
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_start_move(l: P, close_delay: f32, force: bool, sound: bool) -> bool {
        count(C_DOOR_START_MOVE);
        let d = rs_goals_doors_door_from_lobj(l);
        if d.is_null() {
            return false;
        }
        let mut open = false;
        let mut locked = false;
        goals_doors_cb_two_stage_get(&mut open, &mut locked, l);
        if !force && locked {
            return false;
        }
        set_door_state(d, door_state(d) & !4);
        let delay: u32 = if close_delay >= 0.0 { 1i32.wrapping_sub(cvtt(w(close_delay) * -1000.0)) as u32 } else { 0 };
        set_door_state(d, (door_state(d) & 0xf) | (delay << 4));
        let duration = cvtt(w(rd::<f32>(d, D_DURATION)) * 1000.0);
        let mut elapsed: i32 = 0;
        goals_doors_cb_two_stage_set(!open, locked, l);
        let st = door_state(d);
        if st & 1 != 0 && st & 4 == 0 {
            // opening = 1 - opening (a one-bit field)
            set_door_state(d, st ^ 2);
            elapsed = goals_doors_cb_timer_elapsed_time(d.add(D_TIMER));
        } else {
            let st = (st & !2) | if open { 0 } else { 2 };
            set_door_state(d, st | 1);
        }
        if sound {
            if door_state(d) & 2 != 0 {
                let h: i32 = rd(d, D_OPEN_SOUND_HANDLE);
                if h >= 0 {
                    goals_doors_cb_sound_play_3d_at(h, l.add(LO_POS) as *const f32);
                }
            } else {
                let h: i32 = rd(d, D_CLOSE_SOUND_HANDLE);
                if h >= 0 {
                    goals_doors_cb_sound_play_3d_at(h, l.add(LO_POS) as *const f32);
                }
            }
        }
        if elapsed > duration {
            elapsed = duration;
        }
        if elapsed != 0 {
            elapsed = duration.wrapping_sub(elapsed);
        }
        goals_doors_cb_timer_set(d.add(D_TIMER), elapsed.wrapping_neg());
        true
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_update(l: P) {
        count(C_DOOR_UPDATE);
        if rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR == 0 {
            return;
        }
        let d = rs_goals_doors_door_from_lobj(l);
        if d.is_null() {
            return;
        }
        if door_state(d) & 4 != 0
            && goals_doors_cb_timer_elapsed_time(d.add(D_TIMER)) >= ((door_state(d) >> 4) as i32).wrapping_sub(1)
        {
            rs_goals_doors_door_start_move(l, -1.0, true, true);
        }
        let mut open = false;
        let mut locked = false;
        goals_doors_cb_two_stage_get(&mut open, &mut locked, l);
        if door_state(d) & 1 != 0 {
            let el = goals_doors_cb_timer_elapsed_time(d.add(D_TIMER));
            let mut t = (w(el as f32) / (w(rd::<f32>(d, D_DURATION)) * 1000.0)) as f32;
            if t >= 1.0 {
                t = 1.0;
                set_door_state(d, door_state(d) & !1);
                if door_state(d) & 0xffff_fff0 != 0 {
                    set_door_state(d, door_state(d) | 4);
                    goals_doors_cb_timer_set(d.add(D_TIMER), 0);
                }
            }
            if door_state(d) & 2 != 0 {
                t = 1.0 - t;
            }
            let e = ease(t);
            let cp: [f32; 3] = rd(d, D_CLOSED_POS);
            let op: [f32; 3] = rd(d, D_OPEN_POS);
            let ne = 1.0 - e;
            let pos = [cp[0] * e + op[0] * ne, cp[1] * e + op[1] * ne, cp[2] * e + op[2] * ne];
            wr::<[f32; 3]>(l, LO_POS, pos);
            let mut q = [0u8; 16];
            goals_doors_cb_quaternion_slerp(q.as_mut_ptr(), d.add(D_OPEN_ORIENT), d.add(D_CLOSED_ORIENT), e);
            goals_doors_cb_quaternion_to_matrix_b(q.as_ptr(), l.add(LO_ORIENT));
            return;
        }
        if open {
            wr::<[f32; 3]>(l, LO_POS, rd(d, D_OPEN_POS));
            goals_doors_cb_quaternion_to_matrix_b(d.add(D_OPEN_ORIENT), l.add(LO_ORIENT));
        } else {
            wr::<[f32; 3]>(l, LO_POS, rd(d, D_CLOSED_POS));
            goals_doors_cb_quaternion_to_matrix_b(d.add(D_CLOSED_ORIENT), l.add(LO_ORIENT));
        }
    }

    /// 0 found, -1 not (the outputs are then not written, or only the door).
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_find_by_name(name: *const c_char, out_lobj: *mut P, out_door: *mut P) -> i32 {
        count(C_DOOR_FIND_BY_NAME);
        // The key is a whole {name, door} record in the C++; the comparator reads its name only.
        let key: *const c_char = name;
        let e = bsearch(
            &key as *const *const c_char as *const c_void,
            rd::<P>(lv(), LV_DOOR_NAMES) as *const c_void,
            num_doors() as usize,
            DN_SIZE,
            rs_goals_doors_name_ptr_stricmp_compare,
        ) as P;
        if !e.is_null() {
            let di: i32 = rd(e, DN_DOOR);
            if di >= 0 && di < num_doors() {
                let d = doors().offset(di as isize * DOOR_SIZE as isize);
                *out_door = d;
                let li: i32 = rd(d, D_LOBJ_INDEX);
                if li >= 0 && li < num_lobjs() {
                    *out_lobj = lobj_at(li);
                    return 0;
                }
            }
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_is_door(l: P) -> bool {
        count(C_LOBJ_IS_DOOR);
        rd::<u32>(l, LO_FLAGS) & LOBJ_FLAG_DOOR != 0
            && (rd_volatile_i32(rs_goals_doors_door_from_lobj(l), D_NAMED_PATH) as i16) >= 0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_apply_saved_state(name: *const c_char, open: bool) {
        count(C_DOOR_APPLY_SAVED_STATE);
        let mut i = 0;
        while i < num_doors() {
            let mut cur = false;
            let mut locked = false;
            let l = lobj_at(rd(doors().offset(i as isize * DOOR_SIZE as isize), D_LOBJ_INDEX));
            goals_doors_cb_two_stage_get(&mut cur, &mut locked, l);
            if _stricmp(rd(l, LO_NAME), name) == 0 && open != cur {
                rs_goals_doors_door_start_move(l, -1.0, true, true);
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_door_is_open_by_name(name: *const c_char, fraction: f32) -> bool {
        count(C_DOOR_IS_OPEN_BY_NAME);
        let mut i = 0;
        while i < num_doors() {
            let l = lobj_at(rd(doors().offset(i as isize * DOOR_SIZE as isize), D_LOBJ_INDEX));
            if _stricmp(rd(l, LO_NAME), name) == 0 {
                let d = rs_goals_doors_door_from_lobj(l);
                if d.is_null() {
                    return false;
                }
                return rs_goals_doors_door_is_open(d, fraction);
            }
            i += 1;
        }
        false
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_find_textured_record(lobj_index: i32) -> P {
        count(C_LOBJ_FIND_TEXTURED_RECORD);
        if rd::<u32>(lobj_at(lobj_index), LO_FLAGS) & LOBJ_FLAG_TEXTURED == 0 {
            return null_mut();
        }
        let key: i32 = lobj_index;
        bsearch(
            &key as *const i32 as *const c_void,
            rd::<P>(lv(), LV_TEXTURED) as *const c_void,
            rd::<i32>(lv(), LV_NUM_TEXTURED) as usize,
            TEX_SIZE,
            rs_goals_doors_lobj_index_compare,
        ) as P
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_level_marker_find(name: *const c_char, pos: *mut f32, orient: *mut f32) -> bool {
        count(C_LEVEL_MARKER_FIND);
        if !name.is_null() {
            let n: i32 = rd(lv(), LV_NUM_NAVPOINTS);
            let mut np: P = rd(lv(), LV_NAVPOINTS);
            let mut i = 0;
            while i < n {
                if _stricmp(rd(np, 0), name) == 0 {
                    (pos as *mut [f32; 3]).write(rd(np, NP_POS));
                    (orient as *mut [f32; 9]).write(rd(np, NP_ORIENT));
                    return true;
                }
                np = np.add(NP_SIZE);
                i += 1;
            }
        }
        false
    }

    unsafe fn find_named(count_off: usize, array_off: usize, size: usize, name: *const c_char) -> P {
        let n: i32 = rd(lv(), count_off);
        let mut v: P = rd(lv(), array_off);
        let mut i = 0;
        while i < n {
            if _stricmp(rd(v, 0), name) == 0 {
                return v;
            }
            v = v.add(size);
            i += 1;
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_level_vis_record_find(name: *const c_char) -> P {
        count(C_LEVEL_VIS_RECORD_FIND);
        find_named(LV_NUM_VIS, LV_VIS, VIS_SIZE, name)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_level_trigger_record_find(name: *const c_char) -> P {
        count(C_LEVEL_TRIGGER_RECORD_FIND);
        find_named(LV_NUM_NAMED_PATHS, LV_NAMED_PATHS, NPATH_SIZE, name)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_get_layer(lobj_index: i32) -> i32 {
        count(C_LOBJ_GET_LAYER);
        rs_goals_doors_get_layer_n(lobj_at(lobj_index), 0)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_get_layer_n(l: P, n: i32) -> i32 {
        count(C_GET_LAYER_N);
        *(l.add(LO_LAYERS) as *const i8).offset(n as isize) as i32
    }

    /// Two navigable layers: the layer-transition edges decide.
    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_pick_layer(l: P, pos: *const f32, r: i32) -> i32 {
        count(C_PICK_LAYER);
        let layers = l.add(LO_LAYERS) as *const i8;
        if *layers.add(1) == -1 {
            return *layers as i32;
        }
        let mut found = [-1i32, 0];
        let mut n = 0;
        for i in 0..2 {
            let layer = *layers.add(i) as i32;
            if goals_doors_cb_pf_point_is_navigable(pos, r, layer) {
                found[n] = layer;
                n += 1;
            }
        }
        if n == 1 {
            return found[0];
        }
        if n == 2 {
            return goals_doors_cb_pf_layer_from_edges(found[0], found[1], pos);
        }
        *layers.add(1) as i32
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_set_layer_n(l: P, n: i32, layer: i32) {
        count(C_SET_LAYER_N);
        *(l.add(LO_LAYERS) as *mut i8).offset(n as isize) = layer as i8;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_index_out_of_range(index: i32) -> bool {
        count(C_LOBJ_INDEX_OUT_OF_RANGE);
        index >= num_lobjs()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_get_bbox(index: i32, mins: *mut f32, maxs: *mut f32) {
        count(C_LOBJ_GET_BBOX);
        let l = lobj_at(index);
        (mins as *mut [f32; 3]).write(rd(l, LO_BBOX_MIN));
        (maxs as *mut [f32; 3]).write(rd(l, LO_BBOX_MAX));
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_get_bounding_sphere(index: i32, centre: *mut f32, radius: *mut f32) {
        count(C_LOBJ_GET_BOUNDING_SPHERE);
        let l = lobj_at(index);
        (centre as *mut [f32; 3]).write(rd(l, LO_CENTRE));
        *radius = rd(rd::<P>(l, LO_MESH), GEOM_RADIUS);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_get_count() -> i32 {
        count(C_LOBJ_GET_COUNT);
        num_lobjs()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_from_index(index: i32) -> P {
        count(C_LOBJ_FROM_INDEX);
        lobj_at(index)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobj_find_by_name(name: *const c_char) -> i32 {
        count(C_LOBJ_FIND_BY_NAME);
        let mut i = 0;
        while i < num_lobjs() {
            if _stricmp(name, rd(lobj_at(i), LO_NAME)) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    unsafe fn flag_by_prefix(prefix: *const c_char, set: bool) {
        // `int len = strlen(prefix)`, passed back as size_t (sign-extended).
        let len = strlen(prefix) as i32;
        let mut i = 0;
        while i < num_lobjs() {
            let l = lobj_at(i);
            if _strnicmp(prefix, rd(l, LO_NAME), len as isize as usize) == 0 {
                let f: u32 = rd(l, LO_FLAGS);
                wr(l, LO_FLAGS, if set { f | LOBJ_FLAG_HIDDEN } else { f & !LOBJ_FLAG_HIDDEN });
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobjs_hide_by_prefix(prefix: *const c_char) {
        count(C_LOBJS_HIDE_BY_PREFIX);
        flag_by_prefix(prefix, true);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_goals_doors_lobjs_show_by_prefix(prefix: *const c_char) {
        count(C_LOBJS_SHOW_BY_PREFIX);
        flag_by_prefix(prefix, false);
    }
}
