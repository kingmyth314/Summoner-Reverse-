//! The callbacks of modern/rust_shops.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_shops`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `unsigned shops_cb_char_flags(void *c) { return ((Character *)c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int shops_cb_char_handle(void *c) { return ((Character *)c)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x90) as *const u32).read() as i64) as i32
}

/// `void *shops_cb_char_live_next(void *c) { return ((Character *)c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `const char *shops_cb_char_name(void *c) { return ((Character *)c)->name; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_name(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x308) as *mut u8
}

/// `int shops_cb_char_species(void *c) { return ((Character *)c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `int shops_cb_char_type(void *c) { return ((Character *)c)->type; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_char_type(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x18) as *const u32).read() as i64) as i32
}

/// `int shops_cb_player_handle(void *p) { return ((Player *)p)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *shops_cb_player_next(void *p) { return ((Player *)p)->next; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `int shops_cb_vim_num_textures(vim *v) { return v->num_textures; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_vim_num_textures(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x28) as *const u32).read() as i64) as i32
}

/// `int shops_cb_vim_texture(vim *v, int i) { return v->textures[i]; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_vim_texture(a0: *mut u8, a1: i32) -> i32 {
    ((((a0 as i64) + ((a1 as u32 as i64) as i32 as i64) * 4 + 0x10) as *const u32).read() as i64) as i32
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;
/// `const int shops_plant_state = 0;` (the planted faults are scratch builds of the C++ glue only)
#[no_mangle]
pub static shops_plant_state: i32 = 0;
/// `const int shops_plant_draw = 0;`
#[no_mangle]
pub static shops_plant_draw: i32 = 0;

/// `void shops_cb_new_icam_load(void *table, const char *name) { new_icam_load(table, name); }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_new_icam_load(table: *mut u8, name: *const c_char) {
    extern "C" { fn rs_path_assets_new_icam_load(table: *mut u8, name: *const c_char); }
    rs_path_assets_new_icam_load(table, name)
}

/// `void shops_cb_ui_screen_stop_player() { ui_screen_stop_player(); }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_ui_screen_stop_player() {
    extern "C" { #[link_name = "_Z21ui_screen_stop_playerv"] fn ui_screen_stop_player(); }
    ui_screen_stop_player()
}

/// `int shops_cb_sprintf_d(char *out, int v) { return sprintf(out, "%d", v); }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_sprintf_d(out: *mut c_char, v: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, c"%d".as_ptr(), v)
}

/// `void shops_cb_gr_offset_get(int *x, int *y) { *x = gr_screen.offset_x; *y = gr_screen.offset_y; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_gr_offset_get(x: *mut i32, y: *mut i32) {
    extern "C" { static mut gr_screen: u8; }
    *x = *((&raw const gr_screen).add(0x2c) as *const i32);
    *y = *((&raw const gr_screen).add(0x30) as *const i32);
}

/// `void shops_cb_gr_offset_set(int x, int y) { gr_screen.offset_x = x; gr_screen.offset_y = y; }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_gr_offset_set(x: i32, y: i32) {
    extern "C" { static mut gr_screen: u8; }
    *((&raw mut gr_screen).add(0x2c) as *mut i32) = x;
    *((&raw mut gr_screen).add(0x30) as *mut i32) = y;
}

/// `void shops_cb_light_desc_construct(void *light) { new (light) gr_light_desc(); }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_light_desc_construct(light: *mut u8) {
    extern "C" { #[link_name = "rs_object_life_gr_light_desc_ctor"] fn gr_light_desc(p: *mut u8); }
    gr_light_desc(light)
}

/// `void shops_cb_printf(const char *s) { printf("%s", s); }`
#[no_mangle]
pub unsafe extern "C" fn shops_cb_printf(s: *const c_char) {
    crate::glue::cfmt::printf!(c"%s".as_ptr(), s);
}
