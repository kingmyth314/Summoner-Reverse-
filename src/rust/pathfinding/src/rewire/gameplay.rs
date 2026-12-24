//! The callbacks of modern/rust_gameplay.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_gameplay`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_gameplay_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool rs_gameplay_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void rs_gameplay_cb_ai_process_goals(Character *c) { c->ai.process_goals(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_process_goals(a0: *mut u8) {
    extern "C" { fn rs_goals_doors_process_goals(a0: *mut u8); }
    rs_goals_doors_process_goals(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_reset_party_member(Character *c) { c->ai.reset_party_member(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_reset_party_member(a0: *mut u8) {
    extern "C" { fn rs_ai_reset_party_member(a0: *mut u8); }
    rs_ai_reset_party_member(a0.wrapping_offset(0x348))
}

/// `void rs_gameplay_cb_ai_set_combat_mode_goal(Character *c, bool on, int priority) { c->ai.set_combat_mode_goal(on, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) {
    extern "C" { fn rs_ai_set_combat_mode_goal(a0: *mut u8, a1: bool, a2: i32) -> i32; }
    rs_ai_set_combat_mode_goal(a0.wrapping_offset(0x348), a1, a2);
}

/// `void rs_gameplay_cb_camera_reset_default() { game_camera.reset_default(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_reset_default() {
    extern "C" { static mut game_camera: u8; fn rs_camera_reset_default(a0: *mut u8); }
    rs_camera_reset_default(&raw mut game_camera)
}

/// `void rs_gameplay_cb_camera_resume_follow() { game_camera.resume_follow(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_resume_follow() {
    extern "C" { static mut game_camera: u8; fn rs_camera_resume_follow(a0: *mut u8); }
    rs_camera_resume_follow(&raw mut game_camera)
}

/// `void rs_gameplay_cb_camera_set_target(Character *c) { game_camera.set_target(c); }`: argument 1 = &game_camera; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_set_target(a0: *mut u8) {
    extern "C" { static mut game_camera: u8; fn rs_camera_set_target(a0: *mut u8, a1: *mut u8); }
    rs_camera_set_target(&raw mut game_camera, a0)
}

/// `void rs_gameplay_cb_camera_sync_yaw_to_target() { game_camera.sync_yaw_to_target(); }`: argument 1 = &game_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_camera_sync_yaw_to_target() {
    extern "C" { static mut game_camera: u8; fn rs_camera_sync_yaw_to_target(a0: *mut u8); }
    rs_camera_sync_yaw_to_target(&raw mut game_camera)
}

/// `void rs_gameplay_cb_conversation_db_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_db_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `void rs_gameplay_cb_conversation_load_for_level(const char *level, const char *script) { conversation_active.load_for_level(level, script); }`: argument 1 = &conversation_active; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_load_for_level(a0: *mut u8, a1: *mut u8) {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_load_for_level(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    rs_conversation_load_for_level(&raw mut conversation_active, a0, a1);
}

/// `void rs_gameplay_cb_conversation_reset_state() { conversation_active.reset_state(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_conversation_reset_state() {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_reset_state(a0: *mut u8); }
    rs_conversation_reset_state(&raw mut conversation_active)
}

/// `void rs_gameplay_cb_gr_set_color_loading_bar() { gr_set_color_ptr(&ui_color_loading_bar); }`: argument 1 = &ui_color_loading_bar.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_gr_set_color_loading_bar() {
    extern "C" { static mut ui_color_loading_bar: u8; fn rs_gr2d_set_color_ptr(a0: *mut u8); }
    rs_gr2d_set_color_ptr(&raw mut ui_color_loading_bar)
}

/// `void rs_gameplay_cb_inc_visit_count(int level) { savegame_state.inc_visit_count(level); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_inc_visit_count(a0: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_inc_visit_count(a0: *mut u8, a1: i32); }
    rs_ls_core_inc_visit_count(&raw mut savegame_state, a0)
}

/// `void rs_gameplay_cb_level_free_s3d() { level_free_s3d(&level_s3d); }`: argument 1 = &level_s3d.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_level_free_s3d() {
    extern "C" { static mut level_s3d: u8; fn rs_level_load_level_free_s3d(a0: *mut u8); }
    rs_level_load_level_free_s3d(&raw mut level_s3d)
}

/// `int rs_gameplay_cb_load_pending() { return savegame_state.load_pending(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_load_pending() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_load_pending(a0: *mut u8) -> i32; }
    rs_ls_core_load_pending(&raw mut savegame_state)
}

/// `int rs_gameplay_cb_pending_load_length() { return savegame_state.pending_load_length(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_pending_load_length() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_pending_load_length(a0: *mut u8) -> i32; }
    rs_ls_core_pending_load_length(&raw mut savegame_state)
}

/// `void rs_gameplay_cb_read_automap_labels() { savegame_state.read_automap_labels(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_read_automap_labels() {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_read_automap_labels(a0: *mut u8) -> i32; }
    rs_ls_core_read_automap_labels(&raw mut savegame_state);
}

/// `void rs_gameplay_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_set_flag(a0: i32, a1: *mut u8, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_flag(a0: *mut u8, a1: i32, a2: *mut u8, a3: bool); }
    rs_ls_core_set_flag(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_set_int(a0: i32, a1: *mut u8, a2: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_int(a0: *mut u8, a1: i32, a2: *mut u8, a3: i32); }
    rs_ls_core_set_int(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_two_stage_set(bool open, bool locked, lobj *l) { savegame_state.two_stage_set(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_two_stage_set(a0: bool, a1: bool, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_set(a0: *mut u8, a1: bool, a2: bool, a3: *mut u8); }
    rs_ls_core_two_stage_set(&raw mut savegame_state, a0, a1, a2)
}

/// `void rs_gameplay_cb_ui_bitmap_scaled(int bm, int x, int y) { ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn rs_ui_core_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_ui_core_ui_bitmap_scaled(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

/// `void rs_gameplay_cb_ui_poll_and_process_help(bool flag) { ui_poll_and_process(state_help_key_handler, flag); }`: argument 1 = &_Z22state_help_key_handleri; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_gameplay_cb_ui_poll_and_process_help(a0: bool) {
    extern "C" { static mut _Z22state_help_key_handleri: u8; fn rs_level_load_ui_poll_and_process(a0: *mut u8, a1: bool) -> i32; }
    rs_level_load_ui_poll_and_process(&raw mut _Z22state_help_key_handleri, a0);
}
