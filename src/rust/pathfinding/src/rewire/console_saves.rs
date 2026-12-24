//! The callbacks of modern/rust_console_saves.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_console_saves`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void console_saves_cb_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `int console_saves_cb_set_mode(void *c, int mode, int sub) { return ((Character *)c)->ai.set_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_set_mode(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { fn rs_ai_set_mode(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_set_mode(a0.wrapping_offset(0x348), a1, a2)
}
