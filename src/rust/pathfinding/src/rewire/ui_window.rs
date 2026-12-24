//! The callbacks of modern/rust_ui_window.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ui_window`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ui_window_cb_game_pause() { game_pause(0, 0); }`: argument 1 = 0; argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_game_pause() {
    extern "C" { fn rs_level_load_game_pause(a0: i32, a1: i32); }
    rs_level_load_game_pause(0, 0)
}

/// `void ui_window_cb_gr_set_color_text() { gr_set_color_ptr(&ui_color_text); }`: argument 1 = &ui_color_text.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gr_set_color_text() {
    extern "C" { static mut ui_color_text: u8; fn rs_gr2d_set_color_ptr(a0: *mut u8); }
    rs_gr2d_set_color_ptr(&raw mut ui_color_text)
}

/// `void ui_window_cb_interface_close_to_play() { interface_set_screen(0, 0); }`: argument 1 = 0; argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_interface_close_to_play() {
    extern "C" { fn rs_ui_core_interface_set_screen(a0: i32, a1: *mut u8); }
    rs_ui_core_interface_set_screen(0, core::ptr::null_mut())
}

/// `void ui_window_cb_item_display_name(char *buf, item_obj *it) { item_get_display_name(buf, it->item->type); }`: argument 2 = *(*(argument 2 + 0xa8) + 0x8).
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_item_display_name(a0: *mut u8, a1: *mut u8) {
    extern "C" { fn rs_item_get_display_name(a0: *mut u8, a1: *mut u8); }
    rs_item_get_display_name(a0, ((a1.wrapping_offset(0xa8)).cast::<*mut u8>().read().wrapping_offset(0x8)).cast::<*mut u8>().read())
}

/// `void ui_window_cb_party_inventory_sort() { party_inventory_sort(party_inventory, party_inventory_count); }`: argument 1 = &party_inventory; argument 2 = *(&party_inventory_count).
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_party_inventory_sort() {
    extern "C" { static mut party_inventory: u8; static mut party_inventory_count: u8; fn rs_party_inventory_sort(a0: *mut u8, a1: i32); }
    rs_party_inventory_sort(&raw mut party_inventory, ((&raw mut party_inventory_count)).cast::<i32>().read())
}

/// `void ui_window_cb_ui_bitmap_scaled(int bm, int x, int y) { ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn rs_ui_core_ui_bitmap_scaled(a0: i32, a1: i32, a2: i32, a3: i32); }
    rs_ui_core_ui_bitmap_scaled(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}
