//! The callbacks of modern/rust_char_harm.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_char_harm`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void char_harm_w_hot_buttons_clear_member(int member) W(hot_buttons_clear_member, savegame_state.hot_buttons_clear_member(member), member)`: argument 1 = &savegame_state; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_hot_buttons_clear_member(a0: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_hot_buttons_clear_member(a0: *mut u8, a1: i32); }
    rs_ls_core_hot_buttons_clear_member(&raw mut savegame_state, a0)
}

/// `bool char_harm_w_move_playing(Character *c, int anim) W(move_playing, c->move_playing(anim, NULL), c, anim)`: argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn char_harm_w_move_playing(a0: *mut u8, a1: i32) -> u8 {
    extern "C" { fn rs_char_motion_move_playing(a0: *mut u8, a1: i32, a2: *mut u8) -> bool; }
    rs_char_motion_move_playing(a0, a1, core::ptr::null_mut()) as u8
}
