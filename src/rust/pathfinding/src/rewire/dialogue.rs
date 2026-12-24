//! The callbacks of modern/rust_dialogue.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_dialogue`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void dialogue_cb_choose_topic(conversation_topic *t) { DRY_RETURN(); conversation_active.choose_topic(t); }`: argument 1 = &conversation_active; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn dialogue_cb_choose_topic(a0: *mut u8) {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_choose_topic(a0: *mut u8, a1: *mut u8); }
    rs_conversation_choose_topic(&raw mut conversation_active, a0)
}

/// `void dialogue_cb_end_cleanup(bool open_shop) { DRY_RETURN(); conversation_active.end_cleanup(open_shop); }`: argument 1 = &conversation_active; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn dialogue_cb_end_cleanup(a0: bool) {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_end_cleanup(a0: *mut u8, a1: bool); }
    rs_conversation_end_cleanup(&raw mut conversation_active, a0)
}

/// `void dialogue_cb_request_end() { DRY_RETURN(); conversation_active.request_end(); }`: argument 1 = &conversation_active.
#[no_mangle]
pub unsafe extern "C" fn dialogue_cb_request_end() {
    extern "C" { static mut conversation_active: u8; fn rs_conversation_request_end(a0: *mut u8); }
    rs_conversation_request_end(&raw mut conversation_active)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----

/// `return stricmp(a, b);`
#[no_mangle]
pub unsafe extern "C" fn dialogue_cb_stricmp(a: *const u8, b: *const u8) -> i32 {
    extern "C" { fn _stricmp(a: *const u8, b: *const u8) -> i32; }
    _stricmp(a, b)
}
