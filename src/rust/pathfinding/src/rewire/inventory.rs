//! The callbacks of modern/rust_inventory.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_inventory`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int inventory_cb_add_cast_spell(Character *c, int spell, int priority) { return AI_GOAL_M(c)->add_cast_spell(spell, priority); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { fn rs_ai_add_cast_spell(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_add_cast_spell(a0.wrapping_offset(0x348), a1, a2)
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;
extern "C" {
    fn rs_inventory_confirm_destroy_cb(button: i32);
}
/// `void (*const inventory_cb_ptr_confirm_destroy_cb)(int) = inventory_confirm_destroy_cb;`
#[no_mangle]
pub static inventory_cb_ptr_confirm_destroy_cb: unsafe extern "C" fn(i32) = rs_inventory_confirm_destroy_cb;
/// `const int inventory_plant_flags = 0` (the planted faults are scratch builds of the C++ glue only)
#[no_mangle]
pub static inventory_plant_flags: i32 = 0;

/// `void inventory_cb_new_icam_load(void *table, const char *name) { new_icam_load(table, name); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_new_icam_load(table: *mut u8, name: *const c_char) {
    extern "C" { fn rs_path_assets_new_icam_load(table: *mut u8, name: *const c_char); }
    rs_path_assets_new_icam_load(table, name)
}

/// `void inventory_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `void inventory_cb_mp_send_equip_item(Character *c, int slot, int type) { mp_send_equip_item(c, slot, type); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_mp_send_equip_item(c: *mut u8, slot: i32, ty: i32) {
    extern "C" { #[link_name = "_Z18mp_send_equip_itemP9Characterii"] fn mp_send_equip_item(c: *mut u8, slot: i32, ty: i32); }
    mp_send_equip_item(c, slot, ty)
}

/// `void inventory_cb_mp_send_unequip_item(Character *c, int slot) { mp_send_unequip_item(c, slot); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_mp_send_unequip_item(c: *mut u8, slot: i32) {
    extern "C" { #[link_name = "_Z20mp_send_unequip_itemP9Characteri"] fn mp_send_unequip_item(c: *mut u8, slot: i32); }
    mp_send_unequip_item(c, slot)
}

/// `int inventory_cb_sprintf_d(char *out, int v) { return sprintf(out, "%d", v); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_sprintf_d(out: *mut c_char, v: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, c"%d".as_ptr(), v)
}

/// `void inventory_cb_light_construct(void *light) { new (light) gr_light_desc(); }`
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_light_construct(light: *mut u8) {
    extern "C" { #[link_name = "rs_object_life_gr_light_desc_ctor"] fn gr_light_desc(p: *mut u8); }
    gr_light_desc(light)
}

/// `const char *inventory_cb_hero_model_prefix(Character *c) { return CHAR_M(c)->hero_model_prefix(); }` (the public name widens the Rust's int:
/// `(const char *)(intptr_t)rs_char_records_model_prefix(this)`)
#[no_mangle]
pub unsafe extern "C" fn inventory_cb_hero_model_prefix(c: *mut u8) -> *const c_char {
    extern "C" { fn rs_char_records_model_prefix(c: *mut u8) -> i32; }
    rs_char_records_model_prefix(c) as isize as *const c_char
}
