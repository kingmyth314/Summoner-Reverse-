//! The callbacks of modern/rust_saveload.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_saveload`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int saveload_cb_read_thumbnail_file(const char *filename, int unk) { return savegame_state.read_thumbnail_file(filename, unk); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_read_thumbnail_file(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_console_saves_savegame_read_thumbnail_file(a0: *mut u8, a1: *mut u8, a2: i32) -> i32; }
    rs_console_saves_savegame_read_thumbnail_file(&raw mut savegame_state, a0, a1)
}

/// `void saveload_cb_set_pending_load(const char *filename, int slot) { savegame_state.set_pending_load(filename, slot); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_set_pending_load(a0: *mut u8, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_pending_load(a0: *mut u8, a1: *mut u8, a2: i32); }
    rs_ls_core_set_pending_load(&raw mut savegame_state, a0, a1)
}

/// `float saveload_cb_camera_fov() { return camera_fov; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_camera_fov() -> f32 {
    extern "C" { static mut game_camera: u8; }
    (((&raw const game_camera as i64) + 0x19c) as *const f32).read()
}

/// `void *saveload_cb_conversation_save_entry(int index) { return conversation_save_table[index]; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_conversation_save_entry(a0: i32) -> *mut u8 {
    extern "C" { static mut conversation_save_table: u8; }
    ((((&raw const conversation_save_table as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

/// `const char *saveload_cb_level_script_name(int level) { return level_script_table[level].name; }`
#[no_mangle]
pub unsafe extern "C" fn saveload_cb_level_script_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78)) as *const i64).read()) as *mut u8
}
