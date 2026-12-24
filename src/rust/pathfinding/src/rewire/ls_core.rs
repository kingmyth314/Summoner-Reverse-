//! The callbacks of modern/rust_ls_core.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ls_core`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_ls_core_cb_cam_get_state(uint *st) { game_camera.get_state(st); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cam_get_state(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_get_state(a0: *mut u8, a1: *mut u8); }
    rs_camera_get_state(&raw mut game_camera, a0)
}

/// `void rs_ls_core_cb_cam_reset_default() { game_camera.reset_default(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_cam_reset_default() {
    extern "C" { static mut game_camera: u8; fn rs_camera_reset_default(a0: *mut u8); }
    rs_camera_reset_default(&raw mut game_camera)
}

/// `void rs_ls_core_cb_char_add_xp(Character *c, int xp) { c->add_xp(xp, 0, 0); }`: argument 3 = 0; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_add_xp(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_char_records_add_xp(a0: *mut u8, a1: i32, a2: bool, a3: bool); }
    rs_char_records_add_xp(a0, a1, false, false)
}

/// `void rs_ls_core_cb_char_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `void rs_ls_core_cb_char_ai_goals_clear(Character *c) { c->ai.goals_clear(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_goals_clear(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_clear(a0: *mut u8); }
    rs_goals_doors_goals_clear(a0.wrapping_offset(0x348))
}

/// `bool rs_ls_core_cb_char_ai_is_mode(Character *c, int mode) { return c->ai.is_mode(mode, -1); }`: argument 1 = argument 1 + 0x348; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_is_mode(a0: *mut u8, a1: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, -1)
}

/// `void rs_ls_core_cb_char_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void rs_ls_core_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_char_clear_action_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_action_anims(a0: *mut u8); }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `void rs_ls_core_cb_dialogue_show_line(const char *buf) { dialogue_show_line(buf, 1, 0); }`: argument 2 = 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_dialogue_show_line(a0: *mut u8) {
    extern "C" { fn rs_dialogue_show_line(a0: *mut u8, a1: i32, a2: *mut u8); }
    rs_dialogue_show_line(a0, 1, core::ptr::null_mut())
}

/// `void rs_ls_core_cb_hud_quest_updated() { hud_show_message(XSTR("Quest Journal Updated", 476)); }`: argument 1 = *(&localize_strings + 0xee0).
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_hud_quest_updated() {
    extern "C" { static mut localize_strings: u8; fn rs_ui_core_hud_show_message(a0: *mut u8); }
    rs_ui_core_hud_show_message(((&raw mut localize_strings).wrapping_offset(0xee0)).cast::<*mut u8>().read())
}

/// `void rs_ls_core_cb_inv_add_type(int t, int count, int charges) { party_inventory_add_type(t, count, charges, 1); }`: argument 4 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_add_type(a0: i32, a1: i32, a2: i32) {
    extern "C" { fn rs_party_inventory_add_type(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_party_inventory_add_type(a0, a1, a2, 1)
}

/// `void rs_ls_core_cb_inv_remove(int slot) { party_inventory_remove(slot, 1, 1); }`: argument 2 = 1; argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_inv_remove(a0: i32) {
    extern "C" { fn rs_party_inventory_remove(a0: i32, a1: bool, a2: i32); }
    rs_party_inventory_remove(a0, true, 1)
}

/// `void rs_ls_core_cb_party_acquire_item(const char *name) { script_party_acquire_item(name, 1); }`: argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_party_acquire_item(a0: *mut u8) {
    extern "C" { fn rs_ls_common_script_party_acquire_item(a0: *mut u8, a1: i32); }
    rs_ls_common_script_party_acquire_item(a0, 1)
}

/// `void rs_ls_core_cb_print_to_console(const char *s) { print_to_console(s, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_print_to_console(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `int rs_ls_core_cb_savegame_read(const char *filename, int slot) { return savegame_state.read(filename, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_savegame_read(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_read(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_console_saves_savegame_read(&raw mut savegame_state, a0, a1)
}

/// `int rs_ls_core_cb_savegame_write(const char *filename, const char *desc) { return savegame_state.write(filename, 0, desc); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = 0; argument 4 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_savegame_write(a0: *mut u8, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_write(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8) -> i32; }
    rs_console_saves_savegame_write(&raw mut savegame_state, a0, 0, a1)
}

/// `void rs_ls_core_cb_set_topic_available(const char *topic, bool on) { conversation_db.set_topic_available(conversation_db.speaker->name, topic, on); }`: argument 1 = &conversation_db; argument 2 = *(*(&conversation_db + 0x408) + 0x10); argument 3 = argument 1; argument 4 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ls_core_cb_set_topic_available(a0: *mut u8, a1: bool) {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_set_topic_available(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: bool) -> i32; }
    rs_conversation_set_topic_available(&raw mut conversation_db, (((&raw mut conversation_db).wrapping_offset(0x408)).cast::<*mut u8>().read().wrapping_offset(0x10)).cast::<*mut u8>().read(), a0, a1);
}
