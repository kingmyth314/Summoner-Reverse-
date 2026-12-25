//! Round 1 of the parallel Rust port (2026-12-13): the level script of the Khosani laboratory
//! (game/level_script_khosani_lab.cpp, Sum.exe 0x4f77c0-0x4f9e4b), the first level script ported. Notes:
//! src/rust/notes/khosani_lab.md.
//!
//! Two parts:
//! - the flipper puzzle's beam path (0x4f77e0-0x4f88c0, plus ls_khosanilab_puzzle_build_grid 0x4f9c40): pure logic
//!   over the unit's grid, turned into avoidance splines. The check mode (--rust-check) compares it with the C++ at
//!   its three entries (build_grid, idle_path, clear_paths; modern/rust_khosani_lab.cpp);
//! - the script hooks and rooms (init, frame, leave, use and everything they call): triggers, doors, dialogue,
//!   cutscenes, XP. They change the world, so they are trace-only: the --rust build runs them in Rust, the check
//!   build runs the C++ only.
//!
//! Each `rs_<name>` export behaves as the C++ function `<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`). The unit's float arithmetic is mostly single operations (the corners, the
//! border tests of emit_segment), which round the same in f32. The two that are not are written in f64 and rounded at
//! the store, as the C++ evaluates them: cell_to_world's `origin - c * k` and puzzle_use's squared distance.
//!
//! Everything stays owned by C++: the unit's globals (the grid, the flippers, the path buffer, the timer) are the C++
//! definitions under their plain names; every call out of the unit goes through an `extern "C"` shim `rs_cb_kl_*` in
//! modern/rust_khosani_lab.cpp. The grid and board indexes are raw pointer arithmetic, as in the C++, so the
//! original's unchecked indexes (choose_turn's neighbour cells off the grid, set_flippers' row 10, a spline slot past
//! 10) write and read the same addresses as the C++ build does; each such event is counted (C_OOB_*).
//!
//! Self-contained on purpose (no `crate::` items): tools/rust-khosani_lab-difftest.mjs compiles this file alone with
//! rustc. `--cfg kl_naive_f32` (that test only) makes cell_to_world and the distance f32: the negative control.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]
#![allow(unexpected_cfgs)]

use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut};

// ---- The C++ layouts (64-bit; the same numbers are static_asserts in include/engine/rust/khosani_lab_rust.h) -----

/// ls_khosanilab_cell: a grid cell or a direction.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct kl_cell {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct vector2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// avoid_spline_def (engine/ai/unnamed_avoidance_0x4a6710.h, D1402): what avoid_spline_create reads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct avoid_spline_def {
    pub count: i32,
    pub cell_x: [i32; 8],
    pub cell_y: [i32; 8],
    pub p0: [vector2; 8],
    pub p1: [vector2; 8],
}

const _: () = {
    assert!(size_of::<kl_cell>() == 8);
    assert!(size_of::<vector2>() == 8 && size_of::<vector3>() == 12);
    assert!(size_of::<avoid_spline_def>() == 0xc4);
    assert!(offset_of!(avoid_spline_def, cell_x) == 0x04 && offset_of!(avoid_spline_def, cell_y) == 0x24);
    assert!(offset_of!(avoid_spline_def, p0) == 0x44 && offset_of!(avoid_spline_def, p1) == 0x84);
};

/// Puzzle grid cell bits (KL_CELL_*).
const KL_CELL_OPEN: i32 = 0x1;
const KL_CELL_SIDES: i32 = 0x1e;
const KL_CELL_FLOOD: i32 = 0x20;
const KL_CELL_VISITED: i32 = 0x40;
const GF_CUTSCENE: i32 = 0x20;

// ---- The C++ globals and the shims -------------------------------------------------------------------------------

/// Opaque Character (only passed back to the shims).
pub type Character = core::ffi::c_void;

#[cfg(not(test))]
extern "C" {
    // game/level_script_khosani_lab.cpp
    pub static mut ls_khosanilab_flipper_ids: [i32; 70];
    pub static mut ls_khosanilab_lava_platform_ids: [i32; 70];
    pub static mut ls_khosanilab_ring_of_fire_done: u8;
    pub static mut ls_khosanilab_puzzle_grid: [i32; 40];
    pub static mut ls_khosanilab_path_len: i32;
    pub static mut ls_khosanilab_path: avoid_spline_def;
    pub static mut ls_khosanilab_path_splines: [i32; 10];
    pub static mut ls_khosanilab_path_spline_count: i32;
    pub static mut ls_khosanilab_salstart_done: u8;
    pub static mut ls_khosanilab_flippers: [u8; 70];
    // other units
    pub static mut cur_level_index: i32;
    pub static mut game_flags: i32;
    pub static mut level_music: i32;
    pub static mut level_script_event_active: u8;
    pub static mut localize_strings: [*const u8; 1000];

    // The shims (modern/rust_khosani_lab.cpp).
    fn rs_cb_kl_get_flag(level: i32, name: *const u8) -> i32;
    fn rs_cb_kl_set_flag(level: i32, name: *const u8, value: bool);
    #[link_name = "rs_game_sound_music_play"] fn rs_cb_kl_music_play(index: i32, looped: bool);
    #[link_name = "rs_ls_core_game_stage_set"] fn rs_cb_kl_game_stage_set(stage: i32);
    #[link_name = "rs_goals_doors_door_is_open_by_name"] fn rs_cb_kl_door_is_open_by_name(name: *const u8, fraction: f32) -> bool;
    #[link_name = "rs_goals_doors_lobjs_show_by_prefix"] fn rs_cb_kl_lobjs_show_by_prefix(prefix: *const u8);
    fn rs_cb_kl_timer_invalidate();
    fn rs_cb_kl_timer_elapsed() -> bool;
    fn rs_cb_kl_timer_set_timeout(ms: i32);
    fn rs_cb_kl_object_set_end_mode(index: i32, mode: i32);
    #[link_name = "rs_ls_common_script_party_gain_xp"] fn rs_cb_kl_party_gain_xp(xp: i32);
    fn rs_cb_kl_sal_get(field: i32) -> bool;
    fn rs_cb_kl_sal_set(field: i32, value: bool);
    #[link_name = "rs_avoidance_avoid_spline_free"] fn rs_cb_kl_avoid_spline_free(index: i32);
    fn rs_cb_kl_navpoint_get_position(name: *const u8, pos: *mut vector3) -> bool;
    fn rs_cb_kl_set_level_entry_point(entry: i32);
    #[link_name = "rs_ls_common_level_find_player_starts"] fn rs_cb_kl_level_find_player_starts();
    fn rs_cb_kl_living_sentinel() -> *mut Character;
    fn rs_cb_kl_living_next(c: *mut Character) -> *mut Character;
    fn rs_cb_kl_character_type(c: *mut Character) -> i32;
    fn rs_cb_kl_character_pos(c: *mut Character, out: *mut vector3);
}
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_music_find_by_name(name: *const u8) -> i32 { crate::game_sound::rs_game_sound_music_find_by_name(name.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_door_apply_saved_state(name: *const u8, open: bool) { crate::goals_doors::rs_goals_doors_door_apply_saved_state(name.cast(), open) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_lobjs_hide_by_prefix(prefix: *const u8) { crate::goals_doors::rs_goals_doors_lobjs_hide_by_prefix(prefix.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_npc_set_disabled(name: *const u8, disabled: bool) { crate::ls_common::common::rs_ls_common_script_npc_set_disabled(name.cast(), disabled) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_npc_is_dead(name: *const u8) -> bool { crate::ls_common::common::rs_ls_common_script_npc_is_dead(name.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_npc_send_go(name: *const u8) { crate::ls_common::common::rs_ls_common_script_npc_send_go(name.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_object_find(name: *const u8) -> i32 { crate::ls_common::common::rs_ls_common_script_object_find(name.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_object_say(index: i32, text: *const u8, time: f32) { crate::ls_common::common::rs_ls_common_script_object_say(index, text.cast(), time) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_player_near_navpoint(name: *const u8, dist: f32) -> bool { crate::ls_common::common::rs_ls_common_script_player_near_navpoint(name.cast(), dist) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_party_acquire_item(name: *const u8, count: i32) { crate::ls_common::common::rs_ls_common_script_party_acquire_item(name.cast(), count) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_party_count_item_by_name(name: *const u8) -> i32 { crate::ls_common::common::rs_ls_common_party_count_item_by_name(name.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_play_cutscene(name: *const u8, done: unsafe extern "C" fn()) { crate::ls_common::common::rs_ls_common_script_play_cutscene(name.cast(), core::mem::transmute(done)) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_hud_show_message(text: *const u8) { crate::ui_core::rs_ui_core_hud_show_message(text.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_avoid_spline_create(def: *mut avoid_spline_def) -> i32 { crate::avoidance::rs_avoidance_avoid_spline_create(def.cast()) }
#[cfg(not(test))]
#[inline(always)]
unsafe fn rs_cb_kl_place_at_party_start(c: *mut Character, slot: i32) { crate::char_motion::rs_char_motion_place_at_party_start(c.cast(), slot) }

#[cfg(test)]
pub use test_env::*;

/// The fields of the Giant Salamanka's state (gsal) the script touches, for rs_cb_kl_sal_get / _set.
pub const SAL_COMBAT_ENABLED: i32 = 0;
pub const SAL_STAGE2_REACHED: i32 = 1;
pub const SAL_STAGE2_ACK: i32 = 2;
pub const SAL_STAGE3_REACHED: i32 = 3;
pub const SAL_STAGE3_ACK: i32 = 4;

// ---- The call counters --------------------------------------------------------------------------------------------

/// One slot per ported function (address order; modern/rust_khosani_lab.cpp's names follow it), then the events.
pub const C_PUZZLE_UPDATE: usize = 0;
pub const C_FLUSH_PATH: usize = 1;
pub const C_CLEAR_PATHS: usize = 2;
pub const C_FLOOD_CONNECTED: usize = 3;
pub const C_CELL_OPEN: usize = 4;
pub const C_CELL_VALID: usize = 5;
pub const C_TRACE_BEAM: usize = 6;
pub const C_TURN_DIRS: usize = 7;
pub const C_REFLECT_DIR: usize = 8;
pub const C_CORNER_NN: usize = 9;
pub const C_CORNER_NP: usize = 10;
pub const C_CORNER_PP: usize = 11;
pub const C_CHOOSE_TURN: usize = 12;
pub const C_DIR_TO_SIDE_BIT: usize = 13;
pub const C_EMIT_SEGMENT: usize = 14;
pub const C_CELL_TO_WORLD: usize = 15;
pub const C_ADD_POINT: usize = 16;
pub const C_IDLE_PATH: usize = 17;
pub const C_INIT: usize = 18;
pub const C_APPLY_LAVA: usize = 19;
pub const C_FRAME: usize = 20;
pub const C_ROOM1_FRAME: usize = 21;
pub const C_ROOM1_KILLED: usize = 22;
pub const C_ROOM4_FRAME: usize = 23;
pub const C_ROOM4_CHECK_DONE: usize = 24;
pub const C_RESET_RUNES: usize = 25;
pub const C_ROOM1_INTRO: usize = 26;
pub const C_ROOM2_INTRO: usize = 27;
pub const C_ROOM4_INTRO: usize = 28;
pub const C_ROOM5_INTRO: usize = 29;
pub const C_ROOM7_INTRO: usize = 30;
pub const C_ROOM8: usize = 31;
pub const C_SALAMANKA_FIGHT: usize = 32;
pub const C_SAL_INTRO_END: usize = 33;
pub const C_SAL_DEATH_END: usize = 34;
pub const C_SAL_TRANS1_END: usize = 35;
pub const C_SAL_TRANS2_END: usize = 36;
pub const C_LEAVE: usize = 37;
pub const C_USE: usize = 38;
pub const C_PYLON_USE: usize = 39;
pub const C_ROOM2_DOORS: usize = 40;
pub const C_PUZZLE_USE: usize = 41;
pub const C_BUILD_GRID: usize = 42;
pub const C_SET_FLIPPERS: usize = 43;
pub const C_ROOM7_DOORS: usize = 44;
pub const C_FUNCTIONS: usize = 45;
/// choose_turn wrote a cell off the 8 x 5 grid (the C++ does the same unchecked write).
pub const C_OOB_GRID_WRITE: usize = 45;
/// flush_path stored a spline id at path_splines[10] or beyond.
pub const C_OOB_SPLINE_SLOT: usize = 46;
/// set_flippers read the board outside its 10 x 7 cells (only for flipper number 0 or a negative cell).
pub const C_OOB_BOARD: usize = 47;
/// use: sscanf found no number after "puzzle-flippers" (the original then passes an uninitialised int; the Rust builds
/// pass -1, see the notes).
pub const C_SSCANF_FAILED: usize = 48;
/// puzzle_use: "$badplace" was not found (the original then reads an uninitialised position).
pub const C_NAVPOINT_MISSING: usize = 49;
pub const C_COUNT: usize = 50;

// 16-byte aligned: clang assumes an extern array of 16 bytes or more is, and sums it with movdqa (a crash on 2026-12-13).
rs_counters!(rs_khosani_lab_counters, KlCounters, C_COUNT);

// ---- Helpers ----------------------------------------------------------------------------------------------------

/// The C++'s double evaluation (`-ffp-eval-method=double`); f32 only for the negative control of the difftest.
#[cfg(not(kl_naive_f32))]
type Wide = f64;
#[cfg(kl_naive_f32)]
type Wide = f32;

#[inline(always)]
fn w(x: f32) -> Wide {
    x as Wide
}

/// &ls_khosanilab_puzzle_grid[x][y] (x * 5 + y), unchecked as in the C++.
#[inline(always)]
unsafe fn grid_cell(x: i32, y: i32) -> *mut i32 {
    (addr_of_mut!(ls_khosanilab_puzzle_grid) as *mut i32).wrapping_offset((x as isize) * 5 + y as isize)
}

/// An |= into a grid cell from choose_turn, counting the writes off the grid.
#[inline(always)]
unsafe fn grid_or(n: kl_cell, bits: i32) {
    if !(n.x >= 0 && n.x < 8 && n.y >= 0 && n.y < 5) {
        count(C_OOB_GRID_WRITE);
    }
    *grid_cell(n.x, n.y) |= bits;
}

#[inline(always)]
unsafe fn flipper_id(row: i32, col: i32) -> i32 {
    *(addr_of!(ls_khosanilab_flipper_ids) as *const i32).wrapping_offset((row as isize) * 7 + col as isize)
}
#[inline(always)]
unsafe fn board_cell(row: i32, col: i32) -> *mut u8 {
    (addr_of_mut!(ls_khosanilab_flippers) as *mut u8).wrapping_offset((row as isize) * 7 + col as isize)
}
#[inline(always)]
unsafe fn lava_id(i: usize) -> i32 {
    *(addr_of!(ls_khosanilab_lava_platform_ids) as *const i32).add(i)
}

#[inline(always)]
unsafe fn get_flag(name: &[u8]) -> bool {
    rs_cb_kl_get_flag(cur_level_index, name.as_ptr()) != 0
}
#[inline(always)]
unsafe fn set_flag(name: &[u8], v: bool) {
    rs_cb_kl_set_flag(cur_level_index, name.as_ptr(), v);
}
#[inline(always)]
unsafe fn door(name: &[u8], open: bool) {
    rs_cb_kl_door_apply_saved_state(name.as_ptr(), open);
}
#[inline(always)]
unsafe fn door_open(name: &[u8], fraction: f32) -> bool {
    rs_cb_kl_door_is_open_by_name(name.as_ptr(), fraction)
}
#[inline(always)]
unsafe fn dead(name: &[u8]) -> bool {
    rs_cb_kl_npc_is_dead(name.as_ptr())
}
#[inline(always)]
unsafe fn send_go(name: &[u8]) {
    rs_cb_kl_npc_send_go(name.as_ptr());
}
#[inline(always)]
unsafe fn near(name: &[u8], dist: f32) -> bool {
    rs_cb_kl_player_near_navpoint(name.as_ptr(), dist)
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *const u8 {
    *(addr_of!(localize_strings) as *const *const u8).add(id)
}
/// script_object_say(script_object_find("Ulsadana"), XSTR(.., id), 5.0f)
#[inline(always)]
unsafe fn ulsadana_says(id: usize) {
    let who = rs_cb_kl_object_find(b"Ulsadana\0".as_ptr());
    rs_cb_kl_object_say(who, xstr(id), 5.0);
}

/// sprintf(buf, "<prefix>%02d", v): the prefix, then v in decimal, zero-padded to two characters (a sign counts).
fn format_02d(buf: &mut [u8], prefix: &[u8], v: i32) {
    let mut n = 0;
    for &c in prefix {
        buf[n] = c;
        n += 1;
    }
    let mut digits = [0u8; 12];
    let mut k = 0;
    let neg = v < 0;
    let mut m = (v as i64).unsigned_abs();
    loop {
        digits[k] = b'0' + (m % 10) as u8;
        k += 1;
        m /= 10;
        if m == 0 {
            break;
        }
    }
    let len = k + neg as usize;
    if neg {
        buf[n] = b'-';
        n += 1;
    }
    // zero padding comes after the sign
    for _ in len..2 {
        buf[n] = b'0';
        n += 1;
    }
    while k > 0 {
        k -= 1;
        buf[n] = digits[k];
        n += 1;
    }
    buf[n] = 0;
}

#[inline(always)]
fn ascii_lower(c: u8) -> u8 {
    if c.is_ascii_uppercase() {
        c + 32
    } else {
        c
    }
}

/// _strnicmp(a, b, n) == 0 (C locale: ASCII case folding).
unsafe fn strnieq(a: *const u8, b: &[u8], n: usize) -> bool {
    for i in 0..n {
        let ca = ascii_lower(*a.add(i));
        let cb = ascii_lower(b[i]);
        if ca != cb {
            return false;
        }
        if ca == 0 {
            return true;
        }
    }
    true
}

/// _stricmp(a, b) == 0; `b` ends with its NUL.
unsafe fn strieq(a: *const u8, b: &[u8]) -> bool {
    strnieq(a, b, b.len())
}

/// sscanf(name, "puzzle-flippers%02d", &v): Some(v) when one number was converted. The literal part compares
/// exactly (case-sensitive); %02d skips white space, then reads at most two characters: an optional sign and digits.
unsafe fn scan_flipper(name: *const u8) -> Option<i32> {
    let lit = b"puzzle-flippers";
    for (i, &c) in lit.iter().enumerate() {
        if *name.add(i) != c {
            return None;
        }
    }
    let mut p = name.add(lit.len());
    while matches!(*p, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        p = p.add(1);
    }
    let mut width = 2;
    let mut neg = false;
    if *p == b'-' || *p == b'+' {
        neg = *p == b'-';
        p = p.add(1);
        width -= 1;
    }
    let mut v: i32 = 0;
    let mut digits = 0;
    while width > 0 && (*p).is_ascii_digit() {
        v = v * 10 + (*p - b'0') as i32;
        p = p.add(1);
        width -= 1;
        digits += 1;
    }
    if digits == 0 {
        return None;
    }
    Some(if neg { -v } else { v })
}

// ---- The beam path through the flipper grid ------------------------------------------------------------------------

/// 0x4f77e0 (with its tail 0x4f77fa)
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_puzzle_update() {
    count(C_PUZZLE_UPDATE);
    rs_ls_khosanilab_puzzle_clear_paths();
    if *grid_cell(0, 2) & KL_CELL_OPEN == 0 {
        rs_ls_khosanilab_puzzle_idle_path();
        return;
    }
    let mut c = kl_cell { x: 0, y: 2 };
    trace_beam(&c, 1, true);
    for x in 2..8 {
        for y in 0..5 {
            if *grid_cell(x, y) & KL_CELL_OPEN != 0 {
                continue;
            }
            c.x = x - 1;
            c.y = y;
            if *grid_cell(x - 1, y) & KL_CELL_OPEN != 0 && *grid_cell(x - 1, y) & 4 == 0 && flood_connected(c) {
                c.x = x;
                c.y = y;
                trace_beam(&c, 2, false);
            }
        }
    }
    flush_path();
}

/// 0x4f78a0
unsafe fn flush_path() {
    count(C_FLUSH_PATH);
    if ls_khosanilab_path_len != 0 {
        ls_khosanilab_path_len = 0;
        let spline = rs_cb_kl_avoid_spline_create(addr_of_mut!(ls_khosanilab_path));
        if spline != -1 {
            let n = ls_khosanilab_path_spline_count;
            ls_khosanilab_path_spline_count = n + 1;
            if !(0..10).contains(&n) {
                count(C_OOB_SPLINE_SLOT);
            }
            *(addr_of_mut!(ls_khosanilab_path_splines) as *mut i32).wrapping_offset(n as isize) = spline;
        }
    }
}

/// 0x4f78e0
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_puzzle_clear_paths() {
    count(C_CLEAR_PATHS);
    let mut i = 0;
    while i < ls_khosanilab_path_spline_count {
        rs_cb_kl_avoid_spline_free(*(addr_of!(ls_khosanilab_path_splines) as *const i32).wrapping_offset(i as isize));
        i += 1;
    }
    ls_khosanilab_path_spline_count = 0;
    ls_khosanilab_path_len = 0;
}

/// 0x4f7930
unsafe fn flood_connected(c: kl_cell) -> bool {
    count(C_FLOOD_CONNECTED);
    let cell = grid_cell(c.x, c.y);
    if *cell & KL_CELL_SIDES != 0 {
        return true;
    }
    *cell |= KL_CELL_FLOOD | KL_CELL_VISITED;
    let steps = [(-1, 0), (1, 0), (0, 1), (0, -1)];
    for (dx, dy) in steps {
        let n = kl_cell { x: c.x + dx, y: c.y + dy };
        if cell_open(&n, true) && *grid_cell(n.x, n.y) & KL_CELL_FLOOD == 0 && flood_connected(n) {
            *cell &= !KL_CELL_FLOOD;
            return true;
        }
    }
    *cell &= !KL_CELL_FLOOD;
    false
}

/// 0x4f7ad0
unsafe fn cell_open(c: &kl_cell, state: bool) -> bool {
    count(C_CELL_OPEN);
    if cell_valid(c) {
        let v = *grid_cell(c.x, c.y);
        if state {
            return v & KL_CELL_OPEN != 0;
        }
        return !v & KL_CELL_OPEN != 0;
    }
    false
}

/// 0x4f7b20
unsafe fn cell_valid(c: &kl_cell) -> bool {
    count(C_CELL_VALID);
    c.x >= 0 && c.x < 8 && c.y >= 0 && c.y < 5
}

/// 0x4f7b50
unsafe fn trace_beam(start: &kl_cell, mut dir: i32, state: bool) {
    count(C_TRACE_BEAM);
    // turn_dirs leaves a, b and c as they are for an unknown direction; dir is always 0..3 here.
    let (mut a, mut b, mut c) = (kl_cell::default(), kl_cell::default(), kl_cell::default());
    let (mut fb, mut fc) = (vector2::default(), vector2::default());
    turn_dirs(&mut a, &mut b, &mut c, &mut fb, &mut fc, dir);
    let start_dir = dir;
    let mut cur = *start;
    let mut from = corner_nn(&cur, &fb, &fc, state);
    let mut first = true;
    while cur.x != start.x || cur.y != start.y || dir != start_dir || first {
        first = false;
        let next = kl_cell { x: cur.x + a.x, y: cur.y + a.y };
        if cell_open(&next, state) {
            choose_turn(&cur, dir, 0, state);
            let to = corner_nn(&cur, &fb, &fc, state);
            emit_segment(&from, &to, state);
            dir = reflect_dir(&a);
            if cur.x == start.x && cur.y == start.y && dir == start_dir {
                return;
            }
            turn_dirs(&mut a, &mut b, &mut c, &mut fb, &mut fc, dir);
            from = to;
            cur = next;
            continue;
        }
        let next = kl_cell { x: cur.x + b.x, y: cur.y + b.y };
        if cell_open(&next, state) {
            choose_turn(&cur, dir, 1, state);
            cur = next;
            continue;
        }
        let next = kl_cell { x: cur.x + c.x, y: cur.y + c.y };
        if cell_open(&next, state) {
            choose_turn(&cur, dir, 2, state);
            let to = corner_np(&cur, &fb, &fc, state);
            emit_segment(&from, &to, state);
            dir = reflect_dir(&c);
            if cur.x == start.x && cur.y == start.y && dir == start_dir {
                return;
            }
            turn_dirs(&mut a, &mut b, &mut c, &mut fb, &mut fc, dir);
            from = to;
            cur = next;
            continue;
        }
        // Dead end: two corners in this cell, then back the way the beam came.
        choose_turn(&cur, dir, 3, state);
        let to = corner_np(&cur, &fb, &fc, state);
        emit_segment(&from, &to, state);
        let back_dir = reflect_dir(&c);
        if cur.x == start.x && cur.y == start.y && back_dir == start_dir {
            return;
        }
        from = to;
        let to = corner_pp(&cur, &fb, &fc, state);
        emit_segment(&from, &to, state);
        b.x = -b.x;
        b.y = -b.y;
        dir = reflect_dir(&b);
        turn_dirs(&mut a, &mut b, &mut c, &mut fb, &mut fc, dir);
        from = to;
    }
}

/// 0x4f7ed0
unsafe fn turn_dirs(a: &mut kl_cell, b: &mut kl_cell, c: &mut kl_cell, fb: &mut vector2, fc: &mut vector2, dir: i32) {
    count(C_TURN_DIRS);
    match dir {
        2 => {
            *a = kl_cell { x: -1, y: 0 };
            *b = kl_cell { x: 0, y: 1 };
            *c = kl_cell { x: 1, y: 0 };
        }
        0 => {
            *a = kl_cell { x: 0, y: -1 };
            *b = kl_cell { x: -1, y: 0 };
            *c = kl_cell { x: 0, y: 1 };
        }
        3 => {
            *a = kl_cell { x: 1, y: 0 };
            *b = kl_cell { x: 0, y: -1 };
            *c = kl_cell { x: -1, y: 0 };
        }
        1 => {
            *a = kl_cell { x: 0, y: 1 };
            *b = kl_cell { x: 1, y: 0 };
            *c = kl_cell { x: 0, y: -1 };
        }
        _ => {}
    }
    *fb = vector2 { x: b.x as f32, y: b.y as f32 };
    *fc = vector2 { x: c.x as f32, y: c.y as f32 };
}

/// 0x4f7fb0: the direction code of a unit vector.
unsafe fn reflect_dir(d: &kl_cell) -> i32 {
    count(C_REFLECT_DIR);
    if d.x == 0 {
        if d.y == 1 {
            2
        } else {
            3
        }
    } else if d.x == 1 {
        1
    } else {
        0
    }
}

/// The cell's centre: `cell->x + 0.5f` is evaluated in double (cvtdq2pd / addpd) and rounded once.
#[inline(always)]
fn centre(cell: &kl_cell) -> vector2 {
    vector2 { x: (cell.x as f64 + 0.5) as f32, y: (cell.y as f64 + 0.5) as f32 }
}
#[inline(always)]
fn corner_scale(inner: bool) -> f32 {
    if inner {
        0.3
    } else {
        0.7
    }
}

/// 0x4f7fe0: centre - s * d2 - s * d1 (each step one f32 operation per component, as vector2's operators).
unsafe fn corner_nn(cell: &kl_cell, d1: &vector2, d2: &vector2, inner: bool) -> vector2 {
    count(C_CORNER_NN);
    let mut out = centre(cell);
    let s = corner_scale(inner);
    out = vector2 { x: out.x - s * d2.x, y: out.y - s * d2.y };
    vector2 { x: out.x - s * d1.x, y: out.y - s * d1.y }
}

/// 0x4f8070: centre - s * d2 + s * d1.
unsafe fn corner_np(cell: &kl_cell, d1: &vector2, d2: &vector2, inner: bool) -> vector2 {
    count(C_CORNER_NP);
    let mut out = centre(cell);
    let s = corner_scale(inner);
    out = vector2 { x: out.x - s * d2.x, y: out.y - s * d2.y };
    vector2 { x: out.x + s * d1.x, y: out.y + s * d1.y }
}

/// 0x4f8100: centre + s * d2 + s * d1.
unsafe fn corner_pp(cell: &kl_cell, d1: &vector2, d2: &vector2, inner: bool) -> vector2 {
    count(C_CORNER_PP);
    let mut out = centre(cell);
    let s = corner_scale(inner);
    out = vector2 { x: out.x + s * d2.x, y: s * d2.y + out.y };
    vector2 { x: out.x + s * d1.x, y: out.y + s * d1.y }
}

/// 0x4f8190: marks the sides the beam passes in or next to the cell. kind: 0 turn a, 1 straight, 2 turn c, 3 dead end.
unsafe fn choose_turn(cell: &kl_cell, dir: i32, kind: i32, state: bool) {
    count(C_CHOOSE_TURN);
    let (mut a, mut b, mut c) = (kl_cell::default(), kl_cell::default(), kl_cell::default());
    let (mut fb, mut fc) = (vector2::default(), vector2::default());
    turn_dirs(&mut a, &mut b, &mut c, &mut fb, &mut fc, dir);
    let back = kl_cell { x: -b.x, y: -b.y };
    if state {
        match kind {
            0 => {
                grid_or(kl_cell { x: cell.x - b.x, y: cell.y - b.y }, dir_to_side_bit(&a));
                grid_or(kl_cell { x: cell.x + a.x, y: cell.y + a.y }, dir_to_side_bit(&back));
            }
            1 => grid_or(*cell, dir_to_side_bit(&a)),
            2 | 3 => {
                grid_or(*cell, dir_to_side_bit(&a));
                grid_or(*cell, dir_to_side_bit(&b));
            }
            _ => {}
        }
    } else {
        match kind {
            0 => {
                let n = kl_cell { x: cell.x - b.x + a.x, y: cell.y - b.y + a.y };
                grid_or(n, dir_to_side_bit(&c));
                grid_or(n, dir_to_side_bit(&b));
            }
            1 => grid_or(kl_cell { x: cell.x + a.x, y: cell.y + a.y }, dir_to_side_bit(&c)),
            2 | 3 => {
                grid_or(kl_cell { x: cell.x + a.x, y: cell.y + a.y }, dir_to_side_bit(&c));
                grid_or(kl_cell { x: cell.x + b.x, y: cell.y + b.y }, dir_to_side_bit(&back));
            }
            _ => {}
        }
    }
}

/// 0x4f83d0
unsafe fn dir_to_side_bit(d: &kl_cell) -> i32 {
    count(C_DIR_TO_SIDE_BIT);
    if d.x == 0 {
        return if d.y > 0 { 8 } else { 0x10 };
    }
    if d.x > 0 {
        4
    } else {
        2
    }
}

/// fabsf(v - k) < 0.001f: one f32 subtraction (clang: subss / andps / compare with the float 0.001f).
#[inline(always)]
fn near_f(v: f32, k: f32) -> bool {
    let d = v - k;
    (if d < 0.0 { -d } else { d }) < 0.001
}

/// 0x4f8400: a beam segment in grid coordinates to world point pairs (four border segments bent round fixed points).
unsafe fn emit_segment(p0: &vector2, p1: &vector2, state: bool) {
    count(C_EMIT_SEGMENT);
    let mut a;
    let mut b;
    if near_f(p0.x, 0.2) && near_f(p1.x, 0.2) {
        a = cell_to_world(p0);
        b = vector2 { x: -136.2, y: -38.1 };
        add_point(&a, &b);
        b = cell_to_world(p1);
        a = vector2 { x: -136.2, y: -40.8 };
        add_point(&a, &b);
        return;
    }
    if near_f(p0.x, 7.8) && near_f(p1.x, 7.8) {
        b = vector2 { x: -155.2, y: -38.1 };
        a = cell_to_world(p1);
        add_point(&b, &a);
        b = cell_to_world(p0);
        a = vector2 { x: -155.2, y: -40.8 };
        add_point(&b, &a);
        return;
    }
    if near_f(p0.y, 4.8) && near_f(p1.y, 4.8) && p0.x <= 2.5 && p1.x >= 2.5 {
        if p0.x < 2.0 {
            b = cell_to_world(p0);
            a = cell_to_world(&vector2 { x: 2.2, y: p0.y });
            add_point(&b, &a);
        }
        if p1.x > 3.0 {
            b = cell_to_world(&vector2 { x: 2.8, y: p0.y });
            a = cell_to_world(p1);
            add_point(&b, &a);
        }
        b = cell_to_world(&vector2 { x: 2.2, y: p0.y });
        a = vector2 { x: -140.9, y: -45.9 };
        add_point(&b, &a);
        b = vector2 { x: -143.3, y: -45.7 };
        a = cell_to_world(&vector2 { x: 2.8, y: p0.y });
        add_point(&b, &a);
        return;
    }
    // Only p0's y is tested here.
    if near_f(p0.y, 0.2) && p0.x >= 5.5 && p1.x <= 5.5 {
        if p0.x > 6.0 {
            b = cell_to_world(p0);
            a = cell_to_world(&vector2 { x: 5.8, y: p0.y });
            add_point(&b, &a);
        }
        if p1.x < 5.0 {
            b = cell_to_world(&vector2 { x: 5.2, y: p0.y });
            a = cell_to_world(p1);
            add_point(&b, &a);
        }
        b = cell_to_world(&vector2 { x: 5.8, y: p0.y });
        a = vector2 { x: -150.6, y: -32.1 };
        add_point(&b, &a);
        b = vector2 { x: -148.0, y: -32.1 };
        a = cell_to_world(&vector2 { x: 5.2, y: p0.y });
        add_point(&b, &a);
        return;
    }
    b = cell_to_world(p0);
    a = cell_to_world(p1);
    if state {
        add_point(&b, &a);
    } else {
        add_point(&a, &b);
    }
}

/// 0x4f8810: grid (x, y) to world (x, z): `out->x = -136.284f; out->x -= cell->x * 2.348f;` is one double expression
/// (the stored origin, minus the double product), rounded once.
unsafe fn cell_to_world(cell: &vector2) -> vector2 {
    count(C_CELL_TO_WORLD);
    vector2 {
        x: (w(-136.284f32) - w(cell.x) * w(2.348f32)) as f32,
        y: (w(-34.044f32) - w(cell.y) * w(2.151f32)) as f32,
    }
}

/// 0x4f8850: appends one point pair; eight pending pairs become a spline.
unsafe fn add_point(a: &vector2, b: &vector2) {
    count(C_ADD_POINT);
    let n = ls_khosanilab_path_len as isize;
    let path = addr_of_mut!(ls_khosanilab_path);
    *(addr_of_mut!((*path).p0) as *mut vector2).wrapping_offset(n) = *a;
    *(addr_of_mut!((*path).p1) as *mut vector2).wrapping_offset(n) = *b;
    *(addr_of_mut!((*path).cell_x) as *mut i32).wrapping_offset(n) = 1;
    *(addr_of_mut!((*path).cell_y) as *mut i32).wrapping_offset(n) = 2;
    let n = n as i32 + 1;
    ls_khosanilab_path_len = n;
    (*path).count = n;
    if n == 8 {
        flush_path();
        ls_khosanilab_path_len = 0;
    }
}

/// 0x4f88c0: the short path shown while the start cell is closed.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_puzzle_idle_path() {
    count(C_IDLE_PATH);
    let g1 = vector2 { x: -0.1, y: 1.9 };
    let g0 = vector2 { x: -0.1, y: 3.1 };
    let w0 = cell_to_world(&g0);
    let w1 = cell_to_world(&g1);
    add_point(&w0, &w1);
    flush_path();
}

// ---- Level script hooks and rooms (trace-only) ---------------------------------------------------------------------

/// 0x4f8920: level_script_table init.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_init() {
    count(C_INIT);
    level_music = rs_cb_kl_music_find_by_name(b"KhosaniLab\0".as_ptr());
    rs_cb_kl_game_stage_set(5);
    door(b"Gate-Room2\0", true);
    door(b"BOSS-GateA-Door01\0", true);
    rs_cb_kl_timer_invalidate();
    ls_khosanilab_salstart_done = 0;
    ls_khosanilab_ring_of_fire_done = 0;
    ls_khosanilab_path_len = 0;
    ls_khosanilab_path_spline_count = 0;
    core::ptr::write_bytes(addr_of_mut!(ls_khosanilab_flippers) as *mut u8, 0, 70);
    apply_lava_platforms();
    rs_ls_khosanilab_puzzle_idle_path();
    if get_flag(b"sal_killed\0") {
        rs_cb_kl_npc_set_disabled(b"Giant Salamanka\0".as_ptr(), true);
    }
}

/// 0x4f89c0
unsafe fn apply_lava_platforms() {
    count(C_APPLY_LAVA);
    let mut name = [0u8; 16];
    for i in 0..70 {
        format_02d(&mut name, b"lavaplatform", lava_id(i));
        if *(addr_of!(ls_khosanilab_flippers) as *const u8).add(i) != 0 {
            rs_cb_kl_lobjs_show_by_prefix(name.as_ptr());
        } else {
            rs_cb_kl_lobjs_hide_by_prefix(name.as_ptr());
        }
    }
}

/// 0x4f8a30: level_script_table frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_frame() {
    count(C_FRAME);
    room1_intro();
    if !get_flag(b"room1_stepped\0") {
        room1_frame();
    } else if !get_flag(b"room1_killed\0") {
        room1_killed();
    }
    room2_intro();
    if !get_flag(b"room2_killed\0")
        && dead(b"Onyx Golem#1\0")
        && dead(b"Onyx Golem#2\0")
        && dead(b"Onyx Golem#3\0")
        && dead(b"Onyx Golem#4\0")
    {
        door(b"LAB-Rm3-DoorPylon01\0", true);
        door(b"LAB-Rm3-DoorPylon02\0", true);
        door(b"LAB-Rm3-DoorPylon03\0", true);
        door(b"LAB-Rm3-DoorPylon04\0", true);
        door(b"LAB-Rm3-DoorPylon05\0", true);
        door(b"LAB-Rm3-DoorPylon06\0", true);
        set_flag(b"room2_killed\0", true);
    }
    room4_intro();
    if !get_flag(b"room4_started\0") {
        room4_frame();
    } else if !get_flag(b"room4_finished\0") {
        room4_check_done();
    }
    room5_intro();
    room7_intro();
    if rs_cb_kl_timer_elapsed() {
        reset_runes();
        rs_cb_kl_timer_invalidate();
    }
    if !get_flag(b"room7_killed\0")
        && dead(b"Steel Golem#1\0")
        && dead(b"Steel Golem#2\0")
        && dead(b"Steel Golem#3\0")
        && dead(b"Steel Golem#4\0")
    {
        door(b"LAB-Rm4-Door04\0", true);
        set_flag(b"room7_killed\0", true);
        set_flag(b"room7_finished\0", true);
    }
    room8();
    salamanka_fight();
}

/// 0x4f8c60: stepping on the symbol.
unsafe fn room1_frame() {
    count(C_ROOM1_FRAME);
    if near(b"$symbol\0", 5.0) {
        set_flag(b"room1_stepped\0", true);
        door(b"Gate-Room2\0", false);
        door(b"LAB-Rm1-SDoor01\0", true);
        door(b"LAB-Rm1-SDoor02\0", true);
        door(b"LAB-Rm1-SDoor03\0", true);
        door(b"LAB-Rm1-SDoor04\0", true);
        send_go(b"Iron Golem#1\0");
        send_go(b"Iron Golem#2\0");
        send_go(b"Iron Golem#3\0");
        send_go(b"Iron Golem#4\0");
    }
}

/// 0x4f8d00
unsafe fn room1_killed() {
    count(C_ROOM1_KILLED);
    if dead(b"Iron Golem#1\0") && dead(b"Iron Golem#2\0") && dead(b"Iron Golem#3\0") && dead(b"Iron Golem#4\0") {
        set_flag(b"room1_killed\0", true);
        door(b"Gate-Room2\0", true);
    }
}

/// 0x4f8d70: on the platform of room 4.
unsafe fn room4_frame() {
    count(C_ROOM4_FRAME);
    if near(b"$platform\0", 3.0) {
        set_flag(b"room4_started\0", true);
        door(b"prisonlid01\0", true);
        door(b"prisonlid02\0", true);
        door(b"prisonlid03\0", true);
        door(b"prisonlid04\0", true);
        door(b"prisonlid05\0", true);
        door(b"prisonlid06\0", true);
        door(b"prisonlid07\0", true);
        door(b"prisonlid08\0", true);
        for name in [b"Khosani Prisoner#1\0", b"Khosani Prisoner#2\0", b"Khosani Prisoner#3\0", b"Khosani Prisoner#4\0"] {
            send_go(name);
            // script_objects[script_object_find(name)].end_mode = 1 (not checked for -1, as the C++)
            rs_cb_kl_object_set_end_mode(rs_cb_kl_object_find(name.as_ptr()), 1);
        }
    }
}

/// 0x4f8eb0
unsafe fn room4_check_done() {
    count(C_ROOM4_CHECK_DONE);
    if dead(b"Khosani Prisoner#1\0")
        && dead(b"Khosani Prisoner#2\0")
        && dead(b"Khosani Prisoner#3\0")
        && dead(b"Khosani Prisoner#4\0")
    {
        rs_cb_kl_party_gain_xp(1000);
        door(b"LAB-Rm4-door01\0", true);
        set_flag(b"room4_finished\0", true);
    }
}

/// 0x4f8f30
unsafe fn reset_runes() {
    count(C_RESET_RUNES);
    door(b"Lab-Rm7-Runenumber01\0", false);
    door(b"Lab-Rm7-Runenumber02\0", false);
    door(b"Lab-Rm7-Runenumber03\0", false);
    door(b"Lab-Rm7-Runenumber04\0", false);
    door(b"Lab-Rm7-Runenumber05\0", false);
    door(b"Lab-Rm7-Runenumber06\0", false);
}

/// 0x4f8f80
unsafe fn room1_intro() {
    count(C_ROOM1_INTRO);
    if !get_flag(b"room1\0") && near(b"$rm1\0", 3.0) {
        ulsadana_says(492);
        set_flag(b"room1\0", true);
    }
}

/// 0x4f8ff0
unsafe fn room2_intro() {
    count(C_ROOM2_INTRO);
    if !get_flag(b"room2\0") && door_open(b"Gate-Room2\0", 0.001) && near(b"$rm2\0", 3.0) {
        ulsadana_says(493);
        set_flag(b"room2\0", true);
        if !get_flag(b"room1_stepped\0") {
            rs_cb_kl_party_gain_xp(1000);
        }
    }
}

/// 0x4f90a0
unsafe fn room4_intro() {
    count(C_ROOM4_INTRO);
    if !get_flag(b"room4\0") && near(b"$rm4\0", 3.0) {
        ulsadana_says(494);
        set_flag(b"room4\0", true);
        if !get_flag(b"room2_door4\0") {
            rs_cb_kl_party_gain_xp(1200);
        }
    }
}

/// 0x4f9130
unsafe fn room5_intro() {
    count(C_ROOM5_INTRO);
    if !get_flag(b"room5\0") && near(b"$rm5\0", 3.0) {
        ulsadana_says(495);
        set_flag(b"room5\0", true);
    }
}

/// 0x4f91a0
unsafe fn room7_intro() {
    count(C_ROOM7_INTRO);
    if !get_flag(b"room7\0") && near(b"$rm7\0", 3.0) {
        ulsadana_says(496);
        set_flag(b"room7\0", true);
    }
}

/// 0x4f9210
unsafe fn room8() {
    count(C_ROOM8);
    if !get_flag(b"room8\0") && near(b"$rm8\0", 3.0) {
        ulsadana_says(497);
        set_flag(b"room8\0", true);
        if !get_flag(b"room7_killed\0") {
            rs_cb_kl_party_gain_xp(2000);
        }
    }
}

/// 0x4f92a0: the Giant Salamanka.
unsafe fn salamanka_fight() {
    count(C_SALAMANKA_FIGHT);
    if !get_flag(b"salstart\0") {
        if near(b"$salstart\0", 4.0) {
            set_flag(b"salstart\0", true);
            door(b"BOSS-GateA-Door01\0", false);
            rs_cb_kl_play_cutscene(b"GiantSalamanka-Intro\0".as_ptr(), rs_ls_khosanilab_salamanka_intro_cs_end);
        }
    } else {
        if !get_flag(b"sal_trans1\0") && rs_cb_kl_sal_get(SAL_STAGE2_REACHED) {
            set_flag(b"sal_trans1\0", true);
            rs_cb_kl_play_cutscene(b"GiantSalamanka-Trans1\0".as_ptr(), rs_ls_khosanilab_salamanka_trans1_cs_end);
        }
        if !get_flag(b"sal_trans2\0") && rs_cb_kl_sal_get(SAL_STAGE3_REACHED) {
            set_flag(b"sal_trans2\0", true);
            rs_cb_kl_play_cutscene(b"GiantSalamanka-Trans2\0".as_ptr(), rs_ls_khosanilab_salamanka_trans2_cs_end);
        }
    }
    if ls_khosanilab_salstart_done == 0 && get_flag(b"salstart\0") && game_flags & GF_CUTSCENE == 0 {
        ls_khosanilab_salstart_done = 1;
        let music = rs_cb_kl_music_find_by_name(b"Salamanka\0".as_ptr());
        rs_cb_kl_music_play(music, true);
    }
    if !get_flag(b"sal_killed\0") && dead(b"Giant Salamanka\0") {
        set_flag(b"sal_killed\0", true);
        rs_cb_kl_play_cutscene(b"GiantSalamanka-Death\0".as_ptr(), rs_ls_khosanilab_salamanka_death_cs_end);
    }
    if !get_flag(b"got_ring_of_fire\0")
        && rs_cb_kl_party_count_item_by_name(b"Ring of Fire\0".as_ptr()) != 0
        && get_flag(b"sal_killed\0")
    {
        set_flag(b"got_ring_of_fire\0", true);
        rs_cb_kl_hud_show_message(xstr(498));
        door(b"BOSS-GateB-Door01\0", true);
        ulsadana_says(499);
    }
    if ls_khosanilab_ring_of_fire_done == 0 && get_flag(b"got_ring_of_fire\0") && game_flags & GF_CUTSCENE == 0 {
        ls_khosanilab_ring_of_fire_done = 1;
        rs_cb_kl_music_play(level_music, true);
    }
}

/// 0x4f9520: end of GiantSalamanka-Intro.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_salamanka_intro_cs_end() {
    count(C_SAL_INTRO_END);
    rs_cb_kl_sal_set(SAL_COMBAT_ENABLED, true);
    level_script_event_active = 1;
    rs_cb_kl_party_acquire_item(b"Ring of Fire\0".as_ptr(), 1);
}

/// 0x4f9540: end of GiantSalamanka-Death.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_salamanka_death_cs_end() {
    count(C_SAL_DEATH_END);
    rs_cb_kl_sal_set(SAL_COMBAT_ENABLED, false);
    level_script_event_active = 0;
    rs_cb_kl_npc_set_disabled(b"Giant Salamanka\0".as_ptr(), true);
}

/// 0x4f9560: end of GiantSalamanka-Trans1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_salamanka_trans1_cs_end() {
    count(C_SAL_TRANS1_END);
    rs_cb_kl_sal_set(SAL_STAGE2_ACK, true);
}

/// 0x4f9570: end of GiantSalamanka-Trans2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_salamanka_trans2_cs_end() {
    count(C_SAL_TRANS2_END);
    rs_cb_kl_sal_set(SAL_STAGE3_ACK, true);
}

/// 0x4f9580: level_script_table leave.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_leave() {
    count(C_LEAVE);
    rs_ls_khosanilab_puzzle_clear_paths();
    ls_khosanilab_path_len = 0;
    ls_khosanilab_path_spline_count = 0;
}

/// 0x4f95a0: level_script_table use.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_use(name: *const u8) -> u8 {
    count(C_USE);
    pylon_use(name);
    if strnieq(name, b"puzzle-flippers", 14) {
        // The original passes an uninitialised int when sscanf converts nothing; the Rust builds use -1 (no flipper:
        // puzzle_use returns at once), as the C++ does under RUST_KHOSANI_LAB.
        let flipper = match scan_flipper(name) {
            Some(v) => v,
            None => {
                count(C_SSCANF_FAILED);
                -1
            }
        };
        puzzle_use(flipper);
        apply_lava_platforms();
    }
    let runes: [(&[u8], &[u8]); 4] = [
        (b"Lab-Rm7-Runenumber02\0", b"Lab-Rm7-Runenumber01\0"),
        (b"Lab-Rm7-Runenumber03\0", b"Lab-Rm7-Runenumber02\0"),
        (b"Lab-Rm7-Runenumber04\0", b"Lab-Rm7-Runenumber03\0"),
        (b"Lab-Rm7-Runenumber05\0", b"Lab-Rm7-Runenumber04\0"),
    ];
    for (rune, before) in runes {
        if strieq(name, rune) && !door_open(before, 0.01) {
            room7_doors();
        }
    }
    if strieq(name, b"Lab-Rm7-Runenumber06\0") {
        if door_open(b"Lab-Rm7-Runenumber05\0", 0.01) {
            door(b"LAB-Rm4-Door04\0", true);
            set_flag(b"room7_finished\0", true);
            return 0;
        }
        room7_doors();
    }
    0
}

/// 0x4f96f0: room 3's pylon triggers. `open_when_closed`: the door moves to open when closed (else a golem comes),
/// or to closed when open.
unsafe fn pylon_use(name: *const u8) {
    count(C_PYLON_USE);
    // (trigger, door, true: "if open -> golem, else open"; false: "if closed -> golem, else close")
    let table: [(&[u8], &[u8], bool); 12] = [
        (b"LeftPylonTrigger-06\0", b"LAB-Rm3-DoorPylon01\0", true),
        (b"LeftPylonTrigger-05\0", b"LAB-Rm3-DoorPylon02\0", true),
        (b"LeftPylonTrigger-04\0", b"LAB-Rm3-DoorPylon03\0", false),
        (b"LeftPylonTrigger-03\0", b"LAB-Rm3-DoorPylon04\0", false),
        (b"LeftPylonTrigger-02\0", b"LAB-Rm3-DoorPylon05\0", true),
        (b"LeftPylonTrigger-01\0", b"LAB-Rm3-DoorPylon06\0", false),
        (b"RightPylonTrigger-06\0", b"LAB-Rm3-DoorPylon01\0", false),
        (b"RightPylonTrigger-05\0", b"LAB-Rm3-DoorPylon02\0", false),
        (b"RightPylonTrigger-04\0", b"LAB-Rm3-DoorPylon03\0", true),
        (b"RightPylonTrigger-03\0", b"LAB-Rm3-DoorPylon04\0", true),
        (b"RightPylonTrigger-02\0", b"LAB-Rm3-DoorPylon05\0", false),
        (b"RightPylonTrigger-01\0", b"LAB-Rm3-DoorPylon06\0", true),
    ];
    for (trigger, d, opens) in table {
        if strieq(name, trigger) {
            let is_open = door_open(d, 0.01);
            if opens {
                if is_open {
                    room2_doors();
                } else {
                    door(d, true);
                }
            } else if !is_open {
                room2_doors();
            } else {
                door(d, false);
            }
        }
    }
}

/// 0x4f99e0: the next closed onyx golem door opens and its golem attacks (door 3: the golem is sent first).
unsafe fn room2_doors() {
    count(C_ROOM2_DOORS);
    if !get_flag(b"room2_door1\0") {
        door(b"LAB-Rm2-SDoor01\0", true);
        send_go(b"Onyx Golem#1\0");
        set_flag(b"room2_door1\0", true);
    } else if !get_flag(b"room2_door2\0") {
        door(b"LAB-Rm2-SDoor02\0", true);
        send_go(b"Onyx Golem#2\0");
        set_flag(b"room2_door2\0", true);
    } else if !get_flag(b"room2_door3\0") {
        send_go(b"Onyx Golem#3\0");
        door(b"LAB-Rm2-SDoor03\0", true);
        set_flag(b"room2_door3\0", true);
    } else if !get_flag(b"room2_door4\0") {
        door(b"LAB-Rm2-SDoor04\0", true);
        send_go(b"Onyx Golem#4\0");
        set_flag(b"room2_door4\0", true);
    }
}

/// 0x4f9b10: a used flipper toggles itself and its four neighbours, the grid is rebuilt, and the party members within
/// 9 units of $badplace go back to player start 3.
unsafe fn puzzle_use(flipper: i32) {
    count(C_PUZZLE_USE);
    let mut row: i32 = -1;
    let mut col: i32 = -1;
    // As the C++: both breaks leave the inner loop only, so once col is set every later row stops at its first cell
    // (which can still match: flipper 0 ends on row 9, column 0).
    for i in 0..10 {
        for j in 0..7 {
            if flipper_id(i, j) == flipper {
                row = i;
                col = j;
                break;
            }
            if col > -1 {
                break;
            }
        }
    }
    if col < 0 {
        return;
    }
    let f = board_cell(row, col);
    *f = (*f == 0) as u8;
    set_flippers(row - 1, col);
    set_flippers(row + 1, col);
    set_flippers(row, col - 1);
    set_flippers(row, col + 1);
    rs_ls_khosanilab_puzzle_build_grid();
    let mut pos = vector3::default();
    if !rs_cb_kl_navpoint_get_position(b"$badplace\0".as_ptr(), &mut pos) {
        // the original keeps the uninitialised stack value; the Rust builds keep (0, 0, 0) (see the notes)
        count(C_NAVPOINT_MISSING);
    }
    rs_cb_kl_set_level_entry_point(3);
    rs_cb_kl_level_find_player_starts();
    let mut slot = 0;
    let sentinel = rs_cb_kl_living_sentinel();
    let mut c = rs_cb_kl_living_next(sentinel);
    while c != sentinel {
        if rs_cb_kl_character_type(c) == 7 {
            let mut p = vector3::default();
            rs_cb_kl_character_pos(c, &mut p);
            let dx = p.x - pos.x;
            let dy = p.y - pos.y;
            let dz = p.z - pos.z;
            if w(dx) * w(dx) + w(dy) * w(dy) + w(dz) * w(dz) < 81.0 {
                rs_cb_kl_place_at_party_start(c, slot);
                slot += 1;
            }
        }
        c = rs_cb_kl_living_next(c);
    }
}

/// 0x4f9c40: board rows 1..8, columns 1..5 to grid[8 - row][5 - col], then the beam.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_khosanilab_puzzle_build_grid() {
    count(C_BUILD_GRID);
    core::ptr::write_bytes(addr_of_mut!(ls_khosanilab_puzzle_grid) as *mut i32, 0, 40);
    for i in 1..9 {
        for j in 1..6 {
            if *board_cell(i, j) == 1 {
                *grid_cell(8 - i, 5 - j) |= KL_CELL_OPEN;
            }
        }
    }
    rs_ls_khosanilab_puzzle_update();
}

/// 0x4f9ca0: toggles one board cell when it holds a flipper and moves its door. No bounds check, as the C++.
unsafe fn set_flippers(row: i32, col: i32) {
    count(C_SET_FLIPPERS);
    if !(0..10).contains(&row) || !(0..7).contains(&col) {
        count(C_OOB_BOARD);
    }
    let id = flipper_id(row, col);
    if id > 0 {
        let f = board_cell(row, col);
        *f = (*f == 0) as u8;
        let mut name = [0u8; 24];
        format_02d(&mut name, b"puzzle-flippers", id);
        rs_cb_kl_door_apply_saved_state(name.as_ptr(), *f != 0);
    }
}

/// 0x4f9d10: a wrong rune: the runes reset after 2 s and the next steel golem door opens.
unsafe fn room7_doors() {
    count(C_ROOM7_DOORS);
    rs_cb_kl_timer_set_timeout(2000);
    if !get_flag(b"room7_door1\0") {
        send_go(b"Steel Golem#1\0");
        door(b"LAB-Rm2-SDoor05\0", true);
        set_flag(b"room7_door1\0", true);
    } else if !get_flag(b"room7_door2\0") {
        send_go(b"Steel Golem#4\0");
        door(b"LAB-Rm2-SDoor06\0", true);
        set_flag(b"room7_door2\0", true);
    } else if !get_flag(b"room7_door3\0") {
        send_go(b"Steel Golem#3\0");
        door(b"LAB-Rm2-SDoor07\0", true);
        set_flag(b"room7_door3\0", true);
    } else if !get_flag(b"room7_door4\0") {
        send_go(b"Steel Golem#2\0");
        door(b"LAB-Rm2-SDoor08\0", true);
        set_flag(b"room7_door4\0", true);
    }
}

// ---- Host test environment (cargo test) -------------------------------------------------------------------------

#[cfg(test)]
mod tests;

#[cfg(test)]
mod test_env {
    use super::*;
    use core::cell::RefCell;
    extern crate std;
    use std::vec::Vec;

    pub static mut ls_khosanilab_flipper_ids: [i32; 70] = [
        0, 0, 0, 0, 0, 0, 0, //
        0, 0, 0, 1, 0, 0, 0, //
        0, 6, 5, 4, 3, 2, 0, //
        0, 7, 8, 9, 10, 11, 0, //
        0, 32, 15, 14, 13, 12, 0, //
        0, 31, 16, 17, 18, 19, 0, //
        0, 30, 25, 24, 23, 20, 0, //
        0, 29, 26, 27, 22, 21, 0, //
        0, 0, 0, 28, 0, 0, 0, //
        0, 0, 0, 0, 0, 0, 0,
    ];
    pub static mut ls_khosanilab_lava_platform_ids: [i32; 70] = [0; 70];
    pub static mut ls_khosanilab_ring_of_fire_done: u8 = 0;
    pub static mut ls_khosanilab_puzzle_grid: [i32; 40] = [0; 40];
    pub static mut ls_khosanilab_path_len: i32 = 0;
    pub static mut ls_khosanilab_path: avoid_spline_def =
        avoid_spline_def { count: 0, cell_x: [0; 8], cell_y: [0; 8], p0: [vector2 { x: 0.0, y: 0.0 }; 8], p1: [vector2 { x: 0.0, y: 0.0 }; 8] };
    pub static mut ls_khosanilab_path_splines: [i32; 10] = [0; 10];
    pub static mut ls_khosanilab_path_spline_count: i32 = 0;
    pub static mut ls_khosanilab_salstart_done: u8 = 0;
    pub static mut ls_khosanilab_flippers: [u8; 70] = [0; 70];
    pub static mut cur_level_index: i32 = 14;
    pub static mut game_flags: i32 = 0;
    pub static mut level_music: i32 = 0;
    pub static mut level_script_event_active: u8 = 0;
    pub static mut localize_strings: [*const u8; 1000] = [core::ptr::null(); 1000];

    std::thread_local! {
        /// Every spline the code created (its points, copied) and every free, in order.
        pub static SPLINES: RefCell<Vec<Vec<(vector2, vector2)>>> = RefCell::new(Vec::new());
        pub static FREES: RefCell<Vec<i32>> = RefCell::new(Vec::new());
        pub static DOORS: RefCell<Vec<(std::string::String, bool)>> = RefCell::new(Vec::new());
    }

    unsafe fn cstr(p: *const u8) -> std::string::String {
        let mut s = std::string::String::new();
        let mut i = 0;
        while *p.add(i) != 0 {
            s.push(*p.add(i) as char);
            i += 1;
        }
        s
    }

    pub unsafe fn rs_cb_kl_get_flag(_: i32, _: *const u8) -> i32 {
        0
    }
    pub unsafe fn rs_cb_kl_set_flag(_: i32, _: *const u8, _: bool) {}
    pub unsafe fn rs_cb_kl_music_find_by_name(_: *const u8) -> i32 {
        3
    }
    pub unsafe fn rs_cb_kl_music_play(_: i32, _: bool) {}
    pub unsafe fn rs_cb_kl_game_stage_set(_: i32) {}
    pub unsafe fn rs_cb_kl_door_apply_saved_state(name: *const u8, open: bool) {
        let n = cstr(name);
        DOORS.with(|d| d.borrow_mut().push((n, open)));
    }
    pub unsafe fn rs_cb_kl_door_is_open_by_name(_: *const u8, _: f32) -> bool {
        false
    }
    pub unsafe fn rs_cb_kl_lobjs_show_by_prefix(_: *const u8) {}
    pub unsafe fn rs_cb_kl_lobjs_hide_by_prefix(_: *const u8) {}
    pub unsafe fn rs_cb_kl_timer_invalidate() {}
    pub unsafe fn rs_cb_kl_timer_elapsed() -> bool {
        false
    }
    pub unsafe fn rs_cb_kl_timer_set_timeout(_: i32) {}
    pub unsafe fn rs_cb_kl_npc_set_disabled(_: *const u8, _: bool) {}
    pub unsafe fn rs_cb_kl_npc_is_dead(_: *const u8) -> bool {
        false
    }
    pub unsafe fn rs_cb_kl_npc_send_go(_: *const u8) {}
    pub unsafe fn rs_cb_kl_object_find(_: *const u8) -> i32 {
        0
    }
    pub unsafe fn rs_cb_kl_object_set_end_mode(_: i32, _: i32) {}
    pub unsafe fn rs_cb_kl_object_say(_: i32, _: *const u8, _: f32) {}
    pub unsafe fn rs_cb_kl_player_near_navpoint(_: *const u8, _: f32) -> bool {
        false
    }
    pub unsafe fn rs_cb_kl_party_gain_xp(_: i32) {}
    pub unsafe fn rs_cb_kl_party_acquire_item(_: *const u8, _: i32) {}
    pub unsafe fn rs_cb_kl_party_count_item_by_name(_: *const u8) -> i32 {
        0
    }
    pub unsafe fn rs_cb_kl_play_cutscene(_: *const u8, _: unsafe extern "C" fn()) {}
    pub unsafe fn rs_cb_kl_hud_show_message(_: *const u8) {}
    pub unsafe fn rs_cb_kl_sal_get(_: i32) -> bool {
        false
    }
    pub unsafe fn rs_cb_kl_sal_set(_: i32, _: bool) {}
    pub unsafe fn rs_cb_kl_avoid_spline_create(def: *mut avoid_spline_def) -> i32 {
        let d = &*def;
        let pts: Vec<(vector2, vector2)> = (0..d.count as usize).map(|i| (d.p0[i], d.p1[i])).collect();
        SPLINES.with(|s| {
            let mut s = s.borrow_mut();
            s.push(pts);
            (s.len() - 1) as i32
        })
    }
    pub unsafe fn rs_cb_kl_avoid_spline_free(index: i32) {
        FREES.with(|f| f.borrow_mut().push(index));
    }
    pub unsafe fn rs_cb_kl_navpoint_get_position(_: *const u8, pos: *mut vector3) -> bool {
        *pos = vector3 { x: 0.0, y: 0.0, z: 0.0 };
        true
    }
    pub unsafe fn rs_cb_kl_set_level_entry_point(_: i32) {}
    pub unsafe fn rs_cb_kl_level_find_player_starts() {}
    pub unsafe fn rs_cb_kl_living_sentinel() -> *mut Character {
        addr_of_mut!(cur_level_index) as *mut Character
    }
    pub unsafe fn rs_cb_kl_living_next(_: *mut Character) -> *mut Character {
        addr_of_mut!(cur_level_index) as *mut Character
    }
    pub unsafe fn rs_cb_kl_character_type(_: *mut Character) -> i32 {
        0
    }
    pub unsafe fn rs_cb_kl_character_pos(_: *mut Character, _: *mut vector3) {}
    pub unsafe fn rs_cb_kl_place_at_party_start(_: *mut Character, _: i32) {}
}
