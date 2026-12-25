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
    extern "C" { static mut ui_color_text: u8;  }
    #[inline(always)]
    unsafe fn rs_gr2d_set_color_ptr(a0: *mut u8) { crate::gr2d::rs_gr2d_set_color_ptr(a0.cast_const().cast()) }
    rs_gr2d_set_color_ptr(&raw mut ui_color_text)
}

/// `void ui_window_cb_interface_close_to_play() { interface_set_screen(0, 0); }`: argument 1 = 0; argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_interface_close_to_play() {
    #[inline(always)]
    unsafe fn rs_ui_core_interface_set_screen(a0: i32, a1: *mut u8) { crate::ui_core::rs_ui_core_interface_set_screen(a0, a1.cast()) }
    rs_ui_core_interface_set_screen(0, core::ptr::null_mut())
}

/// `void ui_window_cb_item_display_name(char *buf, item_obj *it) { item_get_display_name(buf, it->item->type); }`: argument 2 = *(*(argument 2 + 0xa8) + 0x8).
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_item_display_name(a0: *mut u8, a1: *mut u8) {
    #[inline(always)]
    unsafe fn rs_item_get_display_name(a0: *mut u8, a1: *mut u8) { crate::items::rs_item_get_display_name(a0.cast(), a1) }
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

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;
use core::ffi::c_char;

/// `return g->process(key);`: slot 5 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_v_gadget_process(p: *mut u8, key: i32) -> i32 {
    let f: unsafe extern "C" fn(*mut u8, i32) -> i32 = core::mem::transmute(vfn(p, 5));
    f(p, key)
}

/// `return g->send_event(event, value);`: slot 1 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_v_gadget_send_event(p: *mut u8, event: i32, value: i32) -> u8 {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> bool = core::mem::transmute(vfn(p, 1));
    f(p, event, value) as u8
}

/// `g->draw();`: slot 7 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_v_gadget_draw(p: *mut u8) {
    let f: unsafe extern "C" fn(*mut u8) = core::mem::transmute(vfn(p, 7));
    f(p)
}

/// `return g->is_selectable();`: slot 8 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_v_gadget_is_selectable(p: *mut u8) -> u8 {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 8));
    f(p) as u8
}

/// `g->dtor();`: slot 0 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_v_gadget_dtor(p: *mut u8) {
    let f: unsafe extern "C" fn(*mut u8) = core::mem::transmute(vfn(p, 0));
    f(p)
}

/// `switch (dir) { case 0: g->find_nearest_up(x, y); case 1: _down; case 2: _left; default: _right }`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gadget_find_nearest(dir: i32, g: *mut u8, x: i32, y: i32) {
    extern "C" {
        fn rs_ui_gadget_find_nearest_up(g: *mut u8, x: i32, y: i32);
        fn rs_ui_gadget_find_nearest_down(g: *mut u8, x: i32, y: i32);
        fn rs_ui_gadget_find_nearest_left(g: *mut u8, x: i32, y: i32);
        fn rs_ui_gadget_find_nearest_right(g: *mut u8, x: i32, y: i32);
    }
    match dir {
        0 => rs_ui_gadget_find_nearest_up(g, x, y),
        1 => rs_ui_gadget_find_nearest_down(g, x, y),
        2 => rs_ui_gadget_find_nearest_left(g, x, y),
        _ => rs_ui_gadget_find_nearest_right(g, x, y),
    }
}
/// `gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, gr_bitmap_wrap_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32) {
    extern "C" { static gr_bitmap_wrap_mode: i32; fn _Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: i32); }
    _Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE(bm, x, y, w, h, sx, sy, sw, sh, gr_bitmap_wrap_mode)
}

/// `gr_rect(x, y, w, h, gr_rect_mode, 1.0f);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gr_rect(x: i32, y: i32, w: i32, h: i32) {
    extern "C" { static gr_rect_mode: i32; fn _Z10ui_gr_rectiiiiN2gr4ModeEf(x: i32, y: i32, w: i32, h: i32, mode: i32, z: f32); }
    _Z10ui_gr_rectiiiiN2gr4ModeEf(x, y, w, h, gr_rect_mode, 1.0)
}

/// `gr_string(x, y, s, -1, gr_string_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gr_string(x: i32, y: i32, s: *const u8) {
    extern "C" { static gr_string_mode: i32;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn _Z12ui_gr_stringiiPKciN2gr4ModeE(x: i32, y: i32, s: *const u8, font: i32, mode: i32) { crate::features::widescreen::ui_gr_string(x, y, s.cast(), font, mode as _) }
    _Z12ui_gr_stringiiPKciN2gr4ModeE(x, y, s, -1, gr_string_mode)
}
/// `gr_get_string_size(w, h, s, -1, -1);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const u8) {
    #[inline(always)]
    unsafe fn rs_gr2d_get_string_size(w: *mut i32, h: *mut i32, s: *const u8, len: i32, font: i32) { crate::gr2d::rs_gr2d_get_string_size(w, h, s.cast(), len, font) }
    rs_gr2d_get_string_size(w, h, s, -1, -1)
}
/// `game_play_sound(handle, 1.0f, 0, 0, 0);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_game_play_sound(handle: i32) {
    extern "C" { fn rs_game_sound_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32; }
    rs_game_sound_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
/// `sound_play_2d(sound, 1.0f);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_sound_play_2d(sound: i32) {
    extern "C" { fn rs_game_sound_sound_play_2d(sound: i32, volume: f32) -> i32; }
    rs_game_sound_sound_play_2d(sound, 1.0);
}
/// `mp_send_container_close(c->handle, num_taken, num_items, items, selected);` (no multiplayer in this exe: mp_stub's function logs once; handle: +0x90 of every obj)
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_mp_send_container_close(c: *mut u8, num_taken: i32, num_items: i32, items: *mut *mut u8, selected: *mut bool) {
    extern "C" { fn _Z23mp_send_container_closeiiiPP8item_objPb(handle: i32, num_taken: i32, num_items: i32, items: *mut *mut core::ffi::c_void, selected: *mut bool); }
    _Z23mp_send_container_closeiiiPP8item_objPb(c.add(0x90).cast::<i32>().read(), num_taken, num_items, items.cast(), selected)
}
/// `return c->num_items;`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_container_num_items(c: *mut u8) -> i32 {
    (c.add(0x128) as *const i32).read()
}
/// `return it->count;`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_item_count(it: *mut u8) -> i32 {
    (it.add(0xb0) as *const i32).read()
}
/// `char msg[128]; sprintf(msg, "%s", XSTR("1 item picked up", 700)); hud_show_message(msg);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_message_one() {
    extern "C" { static mut localize_strings: [*const c_char; 0]; fn rs_ui_core_hud_show_message(text: *const c_char); }
    let mut msg = [0 as c_char; 128];
    crate::glue::cfmt::sprintf!(msg.as_mut_ptr(), c"%s".as_ptr(), (&raw const localize_strings as *const *const c_char).add(700).read());
    rs_ui_core_hud_show_message(msg.as_ptr())
}
/// `char msg[128]; sprintf(msg, XSTR("%d items picked up", 701), picked); hud_show_message(msg);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_message_many(picked: i32) {
    extern "C" { static mut localize_strings: [*const c_char; 0]; fn rs_ui_core_hud_show_message(text: *const c_char); }
    let mut msg = [0 as c_char; 128];
    crate::glue::cfmt::sprintf!(msg.as_mut_ptr(), (&raw const localize_strings as *const *const c_char).add(701).read(), picked);
    rs_ui_core_hud_show_message(msg.as_ptr())
}

/// `delete g;`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gadget_delete(g: *mut u8) {
    crate::object_life::whole::rs_delete_ui_gadget(g)
}
/// `return g->is_owned();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_gadget_is_owned(g: *mut u8) -> u8 {
    extern "C" { fn rs_ui_gadget_is_owned(g: *mut u8) -> bool; }
    rs_ui_gadget_is_owned(g) as u8
}
/// `return e->ui_element::is_hidden();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_element_is_hidden(e: *mut u8) -> u8 {
    extern "C" { fn rs_ui_widgets_el_is_hidden(e: *mut u8) -> bool; }
    rs_ui_widgets_el_is_hidden(e) as u8
}
/// `return e->ui_element::is_disabled();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_element_is_disabled(e: *mut u8) -> u8 {
    extern "C" { fn rs_ui_widgets_el_is_disabled(e: *mut u8) -> bool; }
    rs_ui_widgets_el_is_disabled(e) as u8
}
/// `progress_update(flags);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_progress_update(flags: i32) {
    extern "C" { fn rs_ui_gadget_progress_update(flags: i32) -> bool; }
    rs_ui_gadget_progress_update(flags);
}
/// `return mouse_is_down(button);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_mouse_is_down(button: i32) -> u8 {
    extern "C" { fn rs_input_os_mouse_is_down(button: i32) -> bool; }
    rs_input_os_mouse_is_down(button) as u8
}
/// `return mouse_was_pressed(button);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_mouse_was_pressed(button: i32) -> u8 {
    extern "C" { fn rs_input_os_mouse_was_pressed(button: i32) -> bool; }
    rs_input_os_mouse_was_pressed(button) as u8
}
/// `return point_in_rect(px, py, x, y, w, h);`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> u8 {
    extern "C" { fn rs_ui_core_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool; }
    rs_ui_core_point_in_rect(px, py, x, y, w, h) as u8
}
/// `return t->valid();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_timer_valid(t: *const i32) -> u8 {
    extern "C" { fn rs_mem_time_rt_valid(t: *const i32) -> bool; }
    rs_mem_time_rt_valid(t) as u8
}
/// `return t->elapsed();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_timer_elapsed(t: *const i32) -> u8 {
    extern "C" { fn rs_mem_time_rt_elapsed(t: *const i32) -> bool; }
    rs_mem_time_rt_elapsed(t) as u8
}
/// `return game_is_paused();`
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_game_is_paused() -> u8 {
    extern "C" { fn rs_level_load_game_is_paused() -> bool; }
    rs_level_load_game_is_paused() as u8
}
/// `ui_screen_stop_player();` (no multiplayer in this exe: mp_stub's function logs once)
#[no_mangle]
pub unsafe extern "C" fn ui_window_cb_ui_screen_stop_player() {
    extern "C" { fn _Z21ui_screen_stop_playerv(); }
    _Z21ui_screen_stop_playerv()
}
