//! The callbacks of modern/rust_ls_iona.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_iona`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" void ls_iona_cb_camera_set_mode(int mode) { game_camera.set_mode(mode); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_set_mode(a0: i32) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_mode(a0: *mut u8, a1: i32); }
    rs_camera_set_mode(&raw mut game_camera, a0)
}

/// `extern "C" void ls_iona_cb_camera_set_target_cur_character() { game_camera.set_target(cur_character); }`: argument 1 = &game_camera; argument 2 = *(&cur_character).
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_set_target_cur_character() {
    extern "C" { static mut game_camera: u8; static mut cur_character: u8; fn rs_camera_set_target(a0: *mut u8, a1: *mut u8); }
    rs_camera_set_target(&raw mut game_camera, ((&raw mut cur_character)).cast::<*mut u8>().read())
}

/// `extern "C" void ls_iona_cb_camera_snap_to_target(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_camera_snap_to_target(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `extern "C" void ls_iona_cb_character_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_character_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `extern "C" int ls_iona_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `extern "C" Character *ls_iona_cb_player_character(Player *p) { return living_from_handle(p->handle); }`: argument 1 = *(argument 1 + 0x14).
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_player_character(a0: *mut u8) -> *mut u8 {
    extern "C" { fn rs_living_from_handle(a0: i32) -> *mut u8; }
    rs_living_from_handle((a0.wrapping_offset(0x14)).cast::<i32>().read())
}

/// `extern "C" void ls_iona_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `extern "C" int ls_iona_cb_set_topic_available(const char *speaker, const char *topic, bool available) { return conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_set_topic_available(a0: *mut u8, a1: *mut u8, a2: bool) -> i32 {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2)
}

/// `extern "C" void ls_iona_cb_trigger_trip_cur_character(int *out_id, int *out_index) { level_trigger_trip(cur_character, out_id, out_index); }`: argument 1 = *(&cur_character); argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_trigger_trip_cur_character(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut cur_character: u8; fn rs_ls_common_level_trigger_trip(a0: *mut u8, a1: *mut u8, a2: *mut u8); }
    rs_ls_common_level_trigger_trip(((&raw mut cur_character)).cast::<*mut u8>().read(), a0, a1)
}

/// `extern "C" void ls_iona_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_iona_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}
