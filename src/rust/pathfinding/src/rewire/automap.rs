//! The callbacks of modern/rust_automap.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_automap`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int automap_cb_sg_get_bit(int level, int index) { return savegame_state.get_bit(level, index); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_get_bit(a0: i32, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_bit(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ls_core_get_bit(&raw mut savegame_state, a0, a1)
}

/// `int automap_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void automap_cb_sg_label_add(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_add(level, script, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_add(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_add(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_automap_label_add(&raw mut savegame_state, a0, a1, a2)
}

/// `int automap_cb_sg_label_count() { return SAVEGAME_AUTOMAP.automap_label_count(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_count() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_count(a0: *mut u8) -> i32; }
    rs_ls_core_automap_label_count(&raw mut savegame_state)
}

/// `void automap_cb_sg_label_remove(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_remove(level, script, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_remove(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_remove(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_automap_label_remove(&raw mut savegame_state, a0, a1, a2)
}

/// `void automap_cb_sg_labels_reset_level(int level, int script) { SAVEGAME_AUTOMAP.automap_labels_reset_level(level, script); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_labels_reset_level(a0: i32, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_labels_reset_level(a0: *mut u8, a1: i32, a2: i32); }
    rs_ls_core_automap_labels_reset_level(&raw mut savegame_state, a0, a1)
}

/// `void automap_cb_sg_set_bit(int level, int index, bool value) { savegame_state.set_bit(level, index, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_set_bit(a0: i32, a1: i32, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_bit(a0: *mut u8, a1: i32, a2: i32, a3: bool); }
    rs_ls_core_set_bit(&raw mut savegame_state, a0, a1, a2)
}

/// `bool automap_cb_timer_elapsed() { return automap_label_blink_timer.elapsed(); }`: argument 1 = &automap_label_blink_timer.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_timer_elapsed() -> bool {
    extern "C" { static mut automap_label_blink_timer: u8; fn rs_mem_time_rt_elapsed(a0: *mut u8) -> bool; }
    rs_mem_time_rt_elapsed(&raw mut automap_label_blink_timer)
}

/// `void automap_cb_timer_set_timeout(int ms) { automap_label_blink_timer.SetTimeout(ms); }`: argument 1 = &automap_label_blink_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_timer_set_timeout(a0: i32) {
    extern "C" { static mut automap_label_blink_timer: u8; fn rs_mem_time_rt_SetTimeout(a0: *mut u8, a1: i32); }
    rs_mem_time_rt_SetTimeout(&raw mut automap_label_blink_timer, a0)
}

/// `int automap_cb_ui_poll_and_process() { return ui_poll_and_process(NULL, true); }`: argument 1 = 0; argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_ui_poll_and_process() -> i32 {
    extern "C" { fn rs_level_load_ui_poll_and_process(a0: *mut u8, a1: bool) -> i32; }
    rs_level_load_ui_poll_and_process(core::ptr::null_mut(), true)
}
