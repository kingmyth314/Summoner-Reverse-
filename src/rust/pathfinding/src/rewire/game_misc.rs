//! The callbacks of modern/rust_game_misc.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_game_misc`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void game_misc_cb_ai_attack_target(Character *a, Character *t) { a->ai.attack_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_attack_target(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_attack_target(a0: *mut u8, a1: *mut u8); }
    rs_ai_attack_target(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_ai_attack_target_sub10(Character *a, Character *t) { a->ai.attack_target_sub10(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_attack_target_sub10(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_attack_target_sub10(a0: *mut u8, a1: *mut u8); }
    rs_ai_attack_target_sub10(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_go_idle(a0: *mut u8) {
    extern "C" { fn rs_ai_go_idle(a0: *mut u8); }
    rs_ai_go_idle(a0.wrapping_offset(0x348))
}

/// `bool game_misc_cb_ai_is_mode(Character *c, int mode, int sub) { return c->ai.is_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool {
    extern "C" { fn rs_ai_is_mode(a0: *mut u8, a1: i32, a2: i32) -> bool; }
    rs_ai_is_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `void game_misc_cb_ai_net_attack_target(Character *a, Character *t) { a->ai.net_attack_target(t); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_ai_net_attack_target(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_ai_net_attack_target(a0: *mut u8, a1: *mut u8); }
    rs_ai_net_attack_target(a0.wrapping_offset(0x348), a1)
}

/// `void game_misc_cb_char_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

/// `void game_misc_cb_char_clear_action_anims(Character *c) { c->instance->clear_action_anims(); }`: argument 1 = *(argument 1 + 0x328).
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_char_clear_action_anims(a0: *mut u8) {
    extern "C" { fn rs_ci_clear_action_anims(a0: *mut u8); }
    rs_ci_clear_action_anims((a0.wrapping_offset(0x328)).cast::<*mut u8>().read())
}

/// `item_info *game_misc_cb_character_unequip_slot(Character *c, int slot) { return character_unequip_slot(c, slot, 1); }`: argument 3 = 1.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_character_unequip_slot(a0: *mut u8, a1: i32) -> *mut u8 {
    extern "C" { fn rs_character_unequip_slot(a0: *mut u8, a1: i32, a2: bool) -> *mut u8; }
    rs_character_unequip_slot(a0, a1, true)
}

/// `void game_misc_cb_cutscene_stringpool_reset() { cutscene_script_stringpool.Reset(); }`: argument 1 = &cutscene_script_stringpool.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_cutscene_stringpool_reset() {
    extern "C" { static mut cutscene_script_stringpool: u8; fn rs_files_sp_reset(a0: *mut u8); }
    rs_files_sp_reset(&raw mut cutscene_script_stringpool)
}

/// `int game_misc_cb_file_async_status() { return effect_stream_file.get_async_status(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_async_status() -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_get_async_status(a0: *mut u8) -> i32; }
    rs_vfile_File_get_async_status(&raw mut effect_stream_file)
}

/// `int game_misc_cb_file_close() { return effect_stream_file.close(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_close() -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_close(a0: *mut u8) -> i32; }
    rs_vfile_File_close(&raw mut effect_stream_file)
}

/// `bool game_misc_cb_file_is_open() { return effect_stream_file.is_open(); }`: argument 1 = &effect_stream_file.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_is_open() -> bool {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_is_open(a0: *mut u8) -> bool; }
    rs_vfile_File_is_open(&raw mut effect_stream_file)
}

/// `int game_misc_cb_file_open(const char *name, int mode, int path) { return effect_stream_file.open(name, mode, path); }`: argument 1 = &effect_stream_file; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_open(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_open(a0: *mut u8, a1: *mut u8, a2: i32, a3: i32) -> i32; }
    rs_vfile_File_open(&raw mut effect_stream_file, a0, a1, a2)
}

/// `int game_misc_cb_file_seek(int pos, int origin) { return effect_stream_file.seek(pos, origin); }`: argument 1 = &effect_stream_file; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_seek(a0: i32, a1: i32) -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_seek(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_seek(&raw mut effect_stream_file, a0, a1)
}

/// `int game_misc_cb_file_size() { return effect_stream_file.size(NULL, PATH_ANY); }`: argument 1 = &effect_stream_file; argument 2 = 0; argument 3 = 9999999.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_file_size() -> i32 {
    extern "C" { static mut effect_stream_file: u8; fn rs_vfile_File_size(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_vfile_File_size(&raw mut effect_stream_file, core::ptr::null_mut(), 9999999)
}

/// `int game_misc_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void game_misc_cb_mouse_get_pos() { #ifdef FIXED_BUILD exp_ws_mouse_tick(&game_mouse_x, &game_mouse_y, &game_mouse_z); #else mouse_get_pos(&game_mouse_x, &game_mouse_y, &game_mouse_z); #endif }`: argument 1 = &game_mouse_x; argument 2 = &game_mouse_y; argument 3 = &game_mouse_z.
#[no_mangle]
pub unsafe extern "C" fn game_misc_cb_mouse_get_pos() {
    extern "C" { static mut game_mouse_x: u8; static mut game_mouse_y: u8; static mut game_mouse_z: u8; fn _Z17exp_ws_mouse_tickPiS_S_(a0: *mut u8, a1: *mut u8, a2: *mut u8) -> i32; }
    _Z17exp_ws_mouse_tickPiS_S_(&raw mut game_mouse_x, &raw mut game_mouse_y, &raw mut game_mouse_z);
}
