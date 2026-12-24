//! The callbacks of modern/rust_ls_world.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_world`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ls_world_cb_char_extract_angles(Character *c, float *p, float *b, float *h) { c->orient.extract_angles(p, b, h); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_char_extract_angles(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8) {
    extern "C" { fn rs_matrix_extract_angles(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_matrix_extract_angles(a0.wrapping_offset(0x48), a1, a2, a3)
}

/// `bool ls_world_cb_conv_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_conv_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `int ls_world_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `float ls_world_cb_get_float(int level, const char *name) { return savegame_state.get_float(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_float(a0: i32, a1: *mut u8) -> f32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_float(a0: *mut u8, a1: i32, a2: *mut u8) -> f32; }
    rs_ls_core_get_float(&raw mut savegame_state, a0, a1)
}

/// `int ls_world_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `void ls_world_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_world_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_world_cb_set_topic_available(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `bool ls_world_cb_wm_timer_elapsed() { return ls_worldmap1_encounter_timer.elapsed(); }`: argument 1 = &ls_worldmap1_encounter_timer.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_wm_timer_elapsed() -> bool {
    extern "C" { static mut ls_worldmap1_encounter_timer: u8; fn rs_mem_time_gt_elapsed(a0: *mut u8) -> bool; }
    rs_mem_time_gt_elapsed(&raw mut ls_worldmap1_encounter_timer)
}

/// `void ls_world_cb_wm_timer_set_timeout(int ms) { ls_worldmap1_encounter_timer.SetTimeout(ms); }`: argument 1 = &ls_worldmap1_encounter_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_world_cb_wm_timer_set_timeout(a0: i32) {
    extern "C" { static mut ls_worldmap1_encounter_timer: u8; fn rs_mem_time_gt_SetTimeout(a0: *mut u8, a1: i32); }
    rs_mem_time_gt_SetTimeout(&raw mut ls_worldmap1_encounter_timer, a0)
}
