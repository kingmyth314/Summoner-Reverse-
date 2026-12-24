//! The callbacks of modern/rust_visibility_states.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_visibility_states`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_visibility_states_cb_pending_load_length() { return savegame_state.pending_load_length(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_pending_load_length() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_pending_load_length(a0: *mut u8) -> i32; }
    rs_ls_core_pending_load_length(&raw mut savegame_state)
}

/// `void rs_visibility_states_cb_ui_draw() { ui_draw(NULL); }`: argument 1 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_ui_draw() {
    extern "C" { fn rs_ui_widgets_ui_draw(a0: *mut u8); }
    rs_ui_widgets_ui_draw(core::ptr::null_mut())
}
