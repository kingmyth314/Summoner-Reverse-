//! The callbacks of modern/rust_ls_lenele.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_lenele`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ls_lenele_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_target(a0: *mut u8, a1: *mut u8); }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void ls_lenele_camera_snap(bool update_target, bool full) { game_camera.snap_to_target(update_target, full); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_camera_snap(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_snap_to_target(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_snap_to_target(&raw mut game_camera, a0, a1)
}

/// `bool ls_lenele_conversation_idle() { return conversation_active.is_idle(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_conversation_idle() -> bool {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_is_idle(a0: *mut u8) -> bool; }
    rs_conversation_is_idle(&raw mut conversation_active)
}

/// `void ls_lenele_door_orient_to_lobj(door_info *door, lobj *l) { door->open_orient.to_matrix_b(&l->orient); }`: argument 1 = argument 1 + 0x34; argument 2 = argument 2 + 0x34.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_door_orient_to_lobj(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_vq_q_to_matrix_b(a0: *mut u8, a1: *mut u8); }
    rs_vq_q_to_matrix_b(a0.wrapping_offset(0x34), a1.wrapping_offset(0x34))
}

/// `int ls_lenele_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void ls_lenele_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_lenele_set_topic(const char *speaker, const char *topic, bool available) { conversation_db.set_topic_available(speaker, topic, available); }`: argument 1 = &conversation_db; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_set_topic(a0: *mut u8, a1: *mut u8, a2: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, a0, a1, a2);
}

/// `void ls_lenele_show_line(const char *text, int kind) { dialogue_show_line(text, kind, NULL); }`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_show_line(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, a1, core::ptr::null_mut())
}

/// `void ls_lenele_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void ls_lenele_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn ls_lenele_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}
