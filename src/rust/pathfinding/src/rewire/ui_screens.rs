//! The callbacks of modern/rust_ui_screens.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ui_screens`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `unsigned ui_screens_cb_cur_character_flags() { return cur_character->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_cur_character_flags() -> i32 {
    extern "C" { static mut cur_character: u8; }
    (((((((&raw const cur_character as i64)) as *const i64).read()) + 0x340) as *const u32).read() as i64) as i32
}

/// `int ui_screens_cb_local_player_handle() { return mp_local_player->object->handle; }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_local_player_handle() -> i32 {
    extern "C" { static mut mp_local_player: u8; }
    ((((((((((&raw const mp_local_player as i64)) as *const i64).read()) + 0x30) as *const i64).read()) + 0x14) as *const u32).read() as i64) as i32
}

/// `unsigned ui_screens_cb_mp_player_flags(void *p) { return ((mp_player *)p)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_mp_player_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}
