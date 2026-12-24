//! The callbacks of modern/rust_tables_levels.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_tables_levels`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int tables_levels_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `int tables_levels_cb_sg_level_item_add(const char *name) { return savegame_state.level_item_add(name); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_level_item_add(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_level_item_add(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ls_core_level_item_add(&raw mut savegame_state, a0)
}

/// `int tables_levels_cb_sg_level_item_has(const char *name) { return savegame_state.level_item_has(name); }`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_level_item_has(a0: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_level_item_has(a0: *mut u8, a1: *mut u8) -> i32; }
    rs_ls_core_level_item_has(&raw mut savegame_state, a0)
}

/// `void tables_levels_cb_sg_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn tables_levels_cb_sg_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_two_stage_get(a0: *mut u8, a1: *mut u8, a2: *mut u8, a3: *mut u8); }
    rs_ls_core_two_stage_get(&raw mut savegame_state, a0, a1, a2)
}
