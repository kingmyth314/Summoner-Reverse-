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
