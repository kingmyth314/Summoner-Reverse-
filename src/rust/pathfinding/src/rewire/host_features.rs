//! The callbacks of modern/rust_host_features.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_features`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ft_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn ft_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}
