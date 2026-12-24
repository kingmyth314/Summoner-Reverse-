//! The callbacks of modern/rust_khosani_lab.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_khosani_lab`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" int rs_cb_kl_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" void rs_cb_kl_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" bool rs_cb_kl_timer_elapsed() { return ls_khosanilab_timer.elapsed(); }`: argument 1 = &ls_khosanilab_timer.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_elapsed() -> bool {
    extern "C" { static mut ls_khosanilab_timer: u8; fn rs_mem_time_gt_elapsed(a0: *mut u8) -> bool; }
    rs_mem_time_gt_elapsed(&raw mut ls_khosanilab_timer)
}

/// `extern "C" void rs_cb_kl_timer_invalidate() { ls_khosanilab_timer.invalidate(); }`: argument 1 = &ls_khosanilab_timer.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_invalidate() {
    extern "C" { static mut ls_khosanilab_timer: u8; fn rs_mem_time_gt_invalidate(a0: *mut u8); }
    rs_mem_time_gt_invalidate(&raw mut ls_khosanilab_timer)
}

/// `extern "C" void rs_cb_kl_timer_set_timeout(int ms) { ls_khosanilab_timer.SetTimeout(ms); }`: argument 1 = &ls_khosanilab_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_kl_timer_set_timeout(a0: i32) {
    extern "C" { static mut ls_khosanilab_timer: u8; fn rs_mem_time_gt_SetTimeout(a0: *mut u8, a1: i32); }
    rs_mem_time_gt_SetTimeout(&raw mut ls_khosanilab_timer, a0)
}
