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

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_party_inventory.cpp is empty under
// `retired_party_inventory`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `void rs_cb_pi_deinit(item_obj *it) { it->deinit(); }`
/// Table slot 0 (obj::deinit).
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pi_deinit(it: *mut u8) {
    let vt = *(it as *const *const unsafe extern "C" fn(*mut u8));
    (*vt)(it)
}

/// `const char *rs_cb_pi_level_item_name(int i) { return level_items[i].name; }`
/// name is the entry's first field; an entry is 0x80 bytes.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_pi_level_item_name(i: i32) -> *const u8 {
    extern "C" { static mut level_items: u8; }
    (&raw const level_items).wrapping_offset(i as isize * 0x80)
}
