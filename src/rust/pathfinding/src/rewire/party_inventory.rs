//! The callbacks of modern/rust_party_inventory.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_party_inventory`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_cb_pi_level_item_remove(const char *name) { return savegame_state.level_item_remove(name); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pi_level_item_remove(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_level_item_remove(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ls_core_level_item_remove(&raw mut savegame_state, a0)
}
