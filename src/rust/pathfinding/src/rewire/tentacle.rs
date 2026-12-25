//! modern/rust_tentacle.cpp in Rust, for the builds that retire the module (`retired_tentacle`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;

/// `void rs_tentacle_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8;  }
    #[inline(always)]
    unsafe fn rs_camera_set_target(a0: *mut u8, a1: *mut u8) { crate::camera::rs_camera_set_target(a0.cast(), a1.cast()) }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void rs_tentacle_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_camera_snap_to_target(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `bool rs_tentacle_cb_combat_is_busy(Character *c) { return c->combat.is_busy(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_combat_is_busy(c: *mut u8) -> bool {
    extern "C" { fn rs_combat_is_busy(c: *mut u8) -> bool; }
    rs_combat_is_busy(c.wrapping_offset(0x5a8))
}

/// `bool rs_tentacle_cb_combat_resolve_hit_vs(living_combat *a, living_combat *b) { return living_combat_resolve_hit_vs(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_combat_resolve_hit_vs(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_resolve_hit_vs(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_resolve_hit_vs(a, b)
}

/// `void rs_tentacle_cb_combat_set_owner(Character *c, Character *owner) { c->combat.set_owner(owner); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_combat_set_owner(c: *mut u8, o: *mut u8) {
    extern "C" { fn rs_combat_set_owner(c: *mut u8, o: *mut u8); }
    rs_combat_set_owner(c.wrapping_offset(0x5a8), o)
}

/// `bool rs_tentacle_cb_combat_test_defense(living_combat *a, living_combat *b) { return living_combat_test_defense(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_combat_test_defense(a: *mut u8, b: *mut u8) -> bool {
    extern "C" { fn rs_combat_test_defense(c: *mut u8, opp: *mut u8) -> bool; }
    rs_combat_test_defense(a, b)
}

/// `bool rs_tentacle_cb_combat_update(Character *c, int move_id) { return c->combat.update(move_id); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_combat_update(c: *mut u8, m: i32) -> bool {
    extern "C" { fn rs_combat_update(c: *mut u8, m: i32) -> bool; }
    rs_combat_update(c.wrapping_offset(0x5a8), m)
}

/// `void rs_tentacle_cb_log(const char *fmt, ...) { char line[1024]; va_list ap; if (rust_side_quiet) return; va_start(ap, fmt); _vsnprintf(line, sizeof line - 1, fmt, ap); va_end(ap); line[sizeof line - 1] = 0; exp_log("%s", line); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_log(_fmt: *const c_char, text: *const c_char) {
    extern "C" { fn rs_ft_log_line(line: *const c_char); }
    // The Rust calls it with the format "%s" and a text of at most 1,023 bytes (tentacle.rs, grab_log!), so it takes no variable arguments.
    rs_ft_log_line(text)
}

/// `bool rs_tentacle_cb_mp_is_host() { return MP_IS_HOST() ? true : false; }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_mp_is_host() -> bool {
    super::world::mp_is_host()
}

/// `void rs_tentacle_cb_mp_send_obj_update(Character *c, int a) { mp_send_obj_update(c, a); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_mp_send_obj_update(c: *mut u8, a: i32) {
    extern "C" { #[link_name = "_Z18mp_send_obj_updateP9Characteri"] fn target(c: *mut u8, a: i32); }
    target(c, a)
}

/// `void rs_tentacle_cb_mp_send_swi_boss(Character *c, int mode, int sub) { mp_send_swi_boss(c, mode, sub); }`
#[no_mangle]
pub unsafe extern "C" fn rs_tentacle_cb_mp_send_swi_boss(c: *mut u8, mode: i32, sub: i32) {
    extern "C" { #[link_name = "_Z16mp_send_swi_bossP9Characterii"] fn target(c: *mut u8, mode: i32, sub: i32); }
    target(c, mode, sub)
}
