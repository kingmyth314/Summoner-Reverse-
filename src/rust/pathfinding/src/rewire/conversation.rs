//! The callbacks of modern/rust_conversation.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_conversation`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_conversation_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `void rs_conversation_cb_ai_goals_clear(Character *c) { c->ai.goals_clear(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_goals_clear(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_goals_clear(a0: *mut u8); }
    rs_goals_doors_goals_clear(a0.wrapping_offset(0x348))
}

/// `bool rs_conversation_cb_ai_is_combat_e_or_sneak_attack(Character *c) { return c->ai.is_combat_e_or_sneak_attack(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_combat_e_or_sneak_attack(a0: *mut u8) -> bool; }
    rs_ai_is_combat_e_or_sneak_attack(a0.wrapping_offset(0x348))
}

/// `bool rs_conversation_cb_ai_is_traveling_sub0(Character *c) { return c->ai.is_traveling_sub0(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_ai_is_traveling_sub0(a0: *mut u8) -> bool {
    extern "C" { fn rs_ai_is_traveling_sub0(a0: *mut u8) -> bool; }
    rs_ai_is_traveling_sub0(a0.wrapping_offset(0x348))
}

/// `void rs_conversation_cb_camera_pop_state() { game_camera.pop_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_pop_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_pop_state(a0: *mut u8); }
    rs_camera_pop_state(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_push_state() { game_camera.push_state(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_push_state() {
    extern "C" { static mut game_camera: u8; fn rs_camera_push_state(a0: *mut u8); }
    rs_camera_push_state(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_resume_follow() { game_camera.resume_follow(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_resume_follow() {
    extern "C" { static mut game_camera: u8; fn rs_camera_resume_follow(a0: *mut u8); }
    rs_camera_resume_follow(&raw mut game_camera)
}

/// `void rs_conversation_cb_camera_set_follow_flags(bool a, bool b) { game_camera.set_follow_flags(a, b); }`: argument 1 = &game_camera; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_camera_set_follow_flags(a0: bool, a1: bool) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_follow_flags(a0: *mut u8, a1: bool, a2: bool); }
    rs_camera_set_follow_flags(&raw mut game_camera, a0, a1)
}

/// `float rs_conversation_cb_distance_between_edges(Character *c, Character *other) { return c->distance_between_edges(other, false, -1); }`: argument 3 = 0; argument 4 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_distance_between_edges(a0: *mut u8, a1: *mut u8) -> f32 {
    extern "C" { fn rs_char_motion_distance_between_edges(a0: *mut u8, a1: *mut u8, a2: bool, a3: i32) -> f32; }
    rs_char_motion_distance_between_edges(a0, a1, false, -1)
}

/// `int rs_conversation_cb_first_visible_line() { return dialogue_text_box.first_visible_line(); }`: argument 1 = &dialogue_text_box.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_first_visible_line() -> i32 {
    extern "C" { static mut dialogue_text_box: u8; fn rs_dialogue_first_visible_line(a0: *mut u8) -> i32; }
    rs_dialogue_first_visible_line(&raw mut dialogue_text_box)
}

/// `int rs_conversation_cb_font_height() { return gr_get_font_height(-1); }`: argument 1 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_font_height() -> i32 {
    extern "C" { fn rs_gr2d_get_font_height(a0: i32) -> i32; }
    rs_gr2d_get_font_height(-1)
}

/// `void rs_conversation_cb_interface_set_screen(int screen) { interface_set_screen(screen, NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_interface_set_screen(a0: i32) {
    extern "C" { fn rs_ui_core_interface_set_screen(a0: i32, a1: *mut u8); }
    rs_ui_core_interface_set_screen(a0, core::ptr::null_mut())
}

/// `int rs_conversation_cb_last_visible_line() { return dialogue_text_box.last_visible_line(); }`: argument 1 = &dialogue_text_box.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_last_visible_line() -> i32 {
    extern "C" { static mut dialogue_text_box: u8; fn rs_dialogue_last_visible_line(a0: *mut u8) -> i32; }
    rs_dialogue_last_visible_line(&raw mut dialogue_text_box)
}

/// `void rs_conversation_cb_print_to_console(const char *msg) { print_to_console(msg, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_print_to_console(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}

/// `bool rs_conversation_cb_sg_has_data(int level, int slot) { return savegame_state.has_conversation_data(level, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_has_data(a0: i32, a1: i32) -> bool {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_has_conversation_data(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ls_core_has_conversation_data(&raw mut savegame_state, a0, a1)
}

/// `void rs_conversation_cb_sg_init_slot(int level, int slot, conversation_speaker *s) { savegame_state.init_conversation_slot(level, slot, s); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_sg_init_slot(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_init_conversation_slot(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_init_conversation_slot(&raw mut savegame_state, a0, a1, a2)
}

/// `float rs_conversation_cb_stopping_distance(Character *c) { return c->stopping_distance(NULL); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_conversation_cb_stopping_distance(a0: *mut u8) -> f32 {
    extern "C" { fn rs_char_motion_stopping_distance(a0: *mut u8, a1: *mut u8) -> f32; }
    rs_char_motion_stopping_distance(a0, core::ptr::null_mut())
}
