//! The callbacks of modern/rust_ls_temples.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_temples`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" void ls_temples_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_target(a0: *mut u8, a1: *mut u8); }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `extern "C" void ls_temples_cb_char_instance_process(Character *c, float t, bool a, int b) { c->instance->process(t, a, b); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_instance_process(a0: *mut u8, a1: f32, a2: bool, a3: i32) {
    extern "C" { fn rs_ci_process(a0: *mut u8, a1: f32, a2: bool, a3: i32); }
    rs_ci_process((a0.wrapping_offset(0x328)).cast::<*mut u8>().read(), a1, a2, a3)
}

/// `extern "C" void ls_temples_cb_char_orient_from_angles(Character *c, float p, float b, float h) { c->orient.set_from_angles(p, b, h); }`: argument 1 = argument 1 + 0x48.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_orient_from_angles(a0: *mut u8, a1: f32, a2: f32, a3: f32) {
    extern "C" { fn rs_matrix_set_from_angles(a0: *mut u8, a1: f32, a2: f32, a3: f32); }
    rs_matrix_set_from_angles(a0.wrapping_offset(0x48), a1, a2, a3)
}

/// `extern "C" void ls_temples_cb_char_predict_owner_position(Character *c, vector3 *out, float seconds) { c->ai.predict_owner_position(out, seconds); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_char_predict_owner_position(a0: *mut u8, a1: *mut u8, a2: f32) {
    extern "C" { fn rs_late_bosses_predict_owner_position(a0: *mut u8, a1: *mut u8, a2: f32); }
    rs_late_bosses_predict_owner_position(a0.wrapping_offset(0x348), a1, a2)
}

/// `extern "C" bool ls_temples_cb_conversation_is_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_conversation_is_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `extern "C" void ls_temples_cb_dialogue_show_line(const char *text) { dialogue_show_line(text, 1, NULL); }`: argument 2 = 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_dialogue_show_line(a0: *mut u8) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, 1, core::ptr::null_mut())
}

/// `extern "C" int ls_temples_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" int ls_temples_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_get_int(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_int(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_int(&raw mut savegame_state, a0, a1)
}

/// `extern "C" void ls_temples_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" void ls_temples_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" void ls_temples_cb_set_topic_available(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_temples_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}
