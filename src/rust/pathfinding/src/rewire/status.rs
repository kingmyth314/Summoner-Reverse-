//! The callbacks of modern/rust_status.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_status`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int status_cb_ai_get_combat_style(void *c) { return AI_M(C(c))->get_combat_style(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn status_cb_ai_get_combat_style(a0: *mut u8) -> i32 {
    extern "C" { fn rs_ai_get_combat_style(a0: *mut u8) -> i32; }
    rs_ai_get_combat_style(a0.wrapping_offset(0x348))
}

/// `void status_cb_ai_set_18(void *c, int style) { AI_M(C(c))->set_18(style); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn status_cb_ai_set_18(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_ai_set_18(a0: *mut u8, a1: i32); }
    rs_ai_set_18(a0.wrapping_offset(0x348), a1)
}

/// `bool status_cb_timer_elapsed() { return status_button_timer.elapsed(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_elapsed() -> bool {
    extern "C" { static mut status_button_timer: u8; fn rs_mem_time_rt_elapsed(a0: *mut u8) -> bool; }
    rs_mem_time_rt_elapsed(&raw mut status_button_timer)
}

/// `void status_cb_timer_invalidate() { status_button_timer.invalidate(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_invalidate() {
    extern "C" { static mut status_button_timer: u8; fn rs_mem_time_rt_invalidate(a0: *mut u8); }
    rs_mem_time_rt_invalidate(&raw mut status_button_timer)
}

/// `void status_cb_timer_set_timeout(int ms) { status_button_timer.SetTimeout(ms); }`: argument 1 = &status_button_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_set_timeout(a0: i32) {
    extern "C" { static mut status_button_timer: u8; fn rs_mem_time_rt_SetTimeout(a0: *mut u8, a1: i32); }
    rs_mem_time_rt_SetTimeout(&raw mut status_button_timer, a0)
}

/// `bool status_cb_timer_valid() { return status_button_timer.valid(); }`: argument 1 = &status_button_timer.
#[no_mangle]
pub unsafe extern "C" fn status_cb_timer_valid() -> bool {
    extern "C" { static mut status_button_timer: u8; fn rs_mem_time_rt_valid(a0: *mut u8) -> bool; }
    rs_mem_time_rt_valid(&raw mut status_button_timer)
}
