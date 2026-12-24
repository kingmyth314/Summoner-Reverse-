//! The callbacks of modern/rust_mainmenu.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_mainmenu`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `const char *rs_mainmenu_cb_level_name(int index) { return level_script_table[index].name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_cb_level_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78)) as *const i64).read()) as *mut u8
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

extern "C" {
    fn rs_mainmenu_check_network_cb(button: i32);
    fn rs_mainmenu_check_network_cb2(button: i32);
}
/// `void (*const rs_mainmenu_cb_network_cb)(int) = mainmenu_check_network_cb;`
#[no_mangle]
pub static rs_mainmenu_cb_network_cb: unsafe extern "C" fn(i32) = rs_mainmenu_check_network_cb;
/// `void (*const rs_mainmenu_cb_network_cb2)(int) = mainmenu_check_network_cb2;`
#[no_mangle]
pub static rs_mainmenu_cb_network_cb2: unsafe extern "C" fn(i32) = rs_mainmenu_check_network_cb2;

/// `void rs_mainmenu_cb_movie_play(const char *name) { movie_play(name); }`
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_cb_movie_play(name: *const u8) {
    extern "C" { fn rs_movie_play(name: *const u8); }
    rs_movie_play(name)
}

/// `void rs_mainmenu_cb_empty_frame_hook() { empty_frame_hook_40acc0(); }`
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_cb_empty_frame_hook() {
    extern "C" { #[link_name = "_Z23empty_frame_hook_40acc0v"] fn empty_frame_hook_40acc0(); }
    empty_frame_hook_40acc0()
}
