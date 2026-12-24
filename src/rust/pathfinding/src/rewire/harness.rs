//! The callbacks of modern/rust_harness.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_harness`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void harness_add_xp(Character *c, int xp) { c->add_xp(xp, true, false); }`: argument 3 = 1; argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn harness_add_xp(a0: *mut u8, a1: i32) {
    extern "C" { fn rs_char_records_add_xp(a0: *mut u8, a1: i32, a2: bool, a3: bool); }
    rs_char_records_add_xp(a0, a1, true, false)
}

/// `int harness_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn harness_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int harness_knock(Character *c, int ms) { return c->ai.knock_down_local(ms); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn harness_knock(a0: *mut u8, a1: i32) -> i32 {
    extern "C" { fn rs_ai_knock_down_local(a0: *mut u8, a1: i32) -> i32; }
    rs_ai_knock_down_local(a0.wrapping_offset(0x348), a1)
}

/// `void harness_set_pending_load(const char *file) { savegame_state.set_pending_load(file, 0); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn harness_set_pending_load(a0: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_pending_load(a0: *mut u8, a1: *mut u8, a2: i32); }
    rs_ls_core_set_pending_load(&raw mut savegame_state, a0, 0)
}
