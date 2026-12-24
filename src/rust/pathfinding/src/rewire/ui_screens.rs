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

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;
extern "C" {
    fn rs_ui_screens_mainmenu_confirm_new_game_cb(button: i32);
    fn rs_ui_screens_mainmenu_confirm_quit_cb(button: i32);
}
/// `void (*const ui_screens_cb_ptr_confirm_new_game_cb)(int) = mainmenu_confirm_new_game_cb;`
#[no_mangle]
pub static ui_screens_cb_ptr_confirm_new_game_cb: unsafe extern "C" fn(i32) = rs_ui_screens_mainmenu_confirm_new_game_cb;
/// `void (*const ui_screens_cb_ptr_confirm_quit_cb)(int) = mainmenu_confirm_quit_cb;`
#[no_mangle]
pub static ui_screens_cb_ptr_confirm_quit_cb: unsafe extern "C" fn(i32) = rs_ui_screens_mainmenu_confirm_quit_cb;

/// `void ui_screens_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `int ui_screens_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_stricmp(a: *const c_char, b: *const c_char) -> i32 {
    extern "C" { fn _stricmp(a: *const c_char, b: *const c_char) -> i32; }
    _stricmp(a, b)
}

/// `int ui_screens_cb_sprintf_str(char *out, const char *fmt, const char *s) { return sprintf(out, fmt, s); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_sprintf_str(out: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, fmt, s)
}

/// `int ui_screens_cb_sprintf_2i(char *out, const char *fmt, int a, int b) { return sprintf(out, fmt, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_sprintf_2i(out: *mut c_char, fmt: *const c_char, a: i32, b: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, fmt, a, b)
}

/// `void ui_screens_cb_character_xp_death_penalty(void *c) { character_xp_death_penalty((Character *)c); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_character_xp_death_penalty(c: *mut u8) {
    extern "C" { #[link_name = "_Z26character_xp_death_penaltyP9Character"] fn character_xp_death_penalty(c: *mut u8); }
    character_xp_death_penalty(c)
}

/// `void ui_screens_cb_mp_player_disconnected(int reason, bool quit) { mp_player_disconnected(reason, quit); }`
#[no_mangle]
pub unsafe extern "C" fn ui_screens_cb_mp_player_disconnected(reason: i32, quit: bool) {
    extern "C" { #[link_name = "_Z22mp_player_disconnectedib"] fn mp_player_disconnected(reason: i32, quit: bool); }
    mp_player_disconnected(reason, quit)
}
