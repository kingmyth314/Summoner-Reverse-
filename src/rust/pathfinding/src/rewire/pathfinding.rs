//! modern/rust_pathfinding.cpp in Rust, for the builds that retire the module (`retired_pathfinding`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt;

/// `extern "C" bool rs_cb_door_is_open(int door, float fraction) { if (pfr_depth) { bool open; if (door_memo_find(door, fraction, &open)) return open; open = door_is_open(&doors[door], fraction); door_memo_add(door, fraction, open); return open; } return door_is_open(&doors[door], fraction); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_door_is_open(door: i32, fraction: f32) -> bool {
    extern "C" { static mut level_s3d: u8; fn rs_goals_doors_door_is_open(d: *mut u8, fraction: f32) -> bool; }
    // doors = level_s3d + 0xb0; sizeof(door_info) = 0x98
    let doors = (&raw mut level_s3d).wrapping_offset(0xb0).cast::<*mut u8>().read();
    rs_goals_doors_door_is_open(doors.wrapping_offset(door as isize * 0x98), fraction)
}

/// `extern "C" int rs_cb_num_doors() { return num_doors; }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_num_doors() -> i32 {
    extern "C" { static mut level_s3d: u8; }
    ((((&raw const level_s3d as i64) + 0xa8) as *const u32).read() as i64) as i32
}

/// `extern "C" void rs_cb_path_pool_empty() { sprintf(string_buffer, "Out of ai path nodes -- current max is %d.  Find DaveA or Allender", AI_PATH_MAX_NODES); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_path_pool_empty() {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), c"Out of ai path nodes -- current max is %d.  Find DaveA or Allender".as_ptr(), 1000i32);
}

/// `extern "C" void rs_cb_pf_debug_search_step(float sx, float sy, float gx, float gy, pf_vis_node *to, pf_vis_node *from, int unused, float range) { pf_debug_search_step(sx, sy, gx, gy, to, from, unused,`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pf_debug_search_step(_a0: f32, _a1: f32, _a2: f32, _a3: f32, _a4: *mut u8, _a5: *mut u8, _a6: i32, _a7: f32) {
    extern "C" { fn rs_scene_effects_pf_debug_search_step(); }
    rs_scene_effects_pf_debug_search_step()
}

/// `extern "C" bool rs_cb_rect2d_overlap(const rect2d *a, const rect2d *b) { return rect2d_overlap(*a, *b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_rect2d_overlap(a: *const [f32; 4], b: *const [f32; 4]) -> bool {
    extern "C" { fn rs_avoidance_rect2d_overlap(a: *mut [f32; 4], b: *mut [f32; 4]) -> bool; }
    // rect2d by value: the caller's copies, passed by their address
    let (mut a, mut b) = (*a, *b);
    rs_avoidance_rect2d_overlap(&mut a, &mut b)
}
