//! The callbacks of modern/rust_automap.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_automap`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int automap_cb_sg_get_bit(int level, int index) { return savegame_state.get_bit(level, index); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_get_bit(a0: i32, a1: i32) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_bit(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ls_core_get_bit(&raw mut savegame_state, a0, a1)
}

/// `int automap_cb_sg_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_get_flag(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_get_flag(a0: *mut u8, a1: i32, a2: *mut u8) -> i32; }
    rs_ls_core_get_flag(&raw mut savegame_state, a0, a1)
}

/// `void automap_cb_sg_label_add(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_add(level, script, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_add(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_add(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_automap_label_add(&raw mut savegame_state, a0, a1, a2)
}

/// `int automap_cb_sg_label_count() { return SAVEGAME_AUTOMAP.automap_label_count(); }`: argument 1 = &savegame_state.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_count() -> i32 {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_count(a0: *mut u8) -> i32; }
    rs_ls_core_automap_label_count(&raw mut savegame_state)
}

/// `void automap_cb_sg_label_remove(int level, int script, automap_label *l) { SAVEGAME_AUTOMAP.automap_label_remove(level, script, l); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_label_remove(a0: i32, a1: i32, a2: *mut u8) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_label_remove(a0: *mut u8, a1: i32, a2: i32, a3: *mut u8); }
    rs_ls_core_automap_label_remove(&raw mut savegame_state, a0, a1, a2)
}

/// `void automap_cb_sg_labels_reset_level(int level, int script) { SAVEGAME_AUTOMAP.automap_labels_reset_level(level, script); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_labels_reset_level(a0: i32, a1: i32) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_automap_labels_reset_level(a0: *mut u8, a1: i32, a2: i32); }
    rs_ls_core_automap_labels_reset_level(&raw mut savegame_state, a0, a1)
}

/// `void automap_cb_sg_set_bit(int level, int index, bool value) { savegame_state.set_bit(level, index, value); }`: argument 1 = &savegame_state; argument 2 = argument 1; argument 3 = argument 2; argument 4 = argument 3.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sg_set_bit(a0: i32, a1: i32, a2: bool) {
    extern "C" { static mut savegame_state: u8; fn rs_ls_core_set_bit(a0: *mut u8, a1: i32, a2: i32, a3: bool); }
    rs_ls_core_set_bit(&raw mut savegame_state, a0, a1, a2)
}

/// `bool automap_cb_timer_elapsed() { return automap_label_blink_timer.elapsed(); }`: argument 1 = &automap_label_blink_timer.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_timer_elapsed() -> bool {
    extern "C" { static mut automap_label_blink_timer: u8;  }
    #[inline(always)]
    unsafe fn rs_mem_time_rt_elapsed(a0: *mut u8) -> bool { crate::mem_time::rs_mem_time_rt_elapsed(a0.cast_const().cast()) }
    rs_mem_time_rt_elapsed(&raw mut automap_label_blink_timer)
}

/// `void automap_cb_timer_set_timeout(int ms) { automap_label_blink_timer.SetTimeout(ms); }`: argument 1 = &automap_label_blink_timer; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_timer_set_timeout(a0: i32) {
    extern "C" { static mut automap_label_blink_timer: u8;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_mem_time_rt_SetTimeout(a0: *mut u8, a1: i32) { crate::mem_time::rs_mem_time_rt_SetTimeout(a0.cast(), a1) }
    rs_mem_time_rt_SetTimeout(&raw mut automap_label_blink_timer, a0)
}

/// `int automap_cb_ui_poll_and_process() { return ui_poll_and_process(NULL, true); }`: argument 1 = 0; argument 2 = 1.
#[no_mangle]
pub unsafe extern "C" fn automap_cb_ui_poll_and_process() -> i32 {
    extern "C" { fn rs_level_load_ui_poll_and_process(a0: *mut u8, a1: bool) -> i32; }
    rs_level_load_ui_poll_and_process(core::ptr::null_mut(), true)
}

/// `float automap_cb_camera_heading() { return game_camera_heading; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_camera_heading() -> f32 {
    extern "C" { static mut game_camera: u8; }
    (((&raw const game_camera as i64) + 0x190) as *const f32).read()
}

/// `unsigned automap_cb_char_flags(void *c) { return C(c)->flags; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_char_flags(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x340) as *const u32).read() as i64) as i32
}

/// `int automap_cb_char_layer(void *c) { return C(c)->layer; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_char_layer(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x6f0) as *const u32).read() as i64) as i32
}

/// `void *automap_cb_char_live_next(void *c) { return C(c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_char_live_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `vector3 *automap_cb_char_pos(void *c) { return &C(c)->pos; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_char_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x1c) as *mut u8
}

/// `void *automap_cb_char_start_nav(void *c) { return C(c)->start_navpoint; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_char_start_nav(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `void *automap_cb_cur_character() { return cur_character; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_cur_character() -> *mut u8 {
    extern "C" { static mut cur_character: u8; }
    ((((&raw const cur_character as i64)) as *const i64).read()) as *mut u8
}

/// `int automap_cb_level_automap_layers(int level) { return level_script_table[level].automap_layers; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_level_automap_layers(a0: i32) -> i32 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78) + 0x58) as *const u32).read() as i64) as i32
}

/// `int automap_cb_level_num_layers() { return level_num_layers; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_level_num_layers() -> i32 {
    extern "C" { static mut level_info: u8; }
    ((((&raw const level_info as i64) + 0x8c) as *const u32).read() as i64) as i32
}

/// `const char *automap_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `void *automap_cb_living_list_head() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_living_list_head() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `unsigned automap_cb_mode_automap_masked() { gr::Mode m = GR_MODE_AUTOMAP_MASKED; unsigned bits; memcpy(&bits, &m, sizeof bits); return bits; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_mode_automap_masked() -> i32 {
    67274785 as i32
}

/// `int automap_cb_nav_layer(void *nav) { return ((navpoint *)nav)->layer; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_nav_layer(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x20) as *const u32).read() as i64) as i32
}

/// `vector3 *automap_cb_nav_pos(void *nav) { return &((navpoint *)nav)->pos; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_nav_pos(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x14) as *mut u8
}

/// `void *automap_cb_party_head() { return &party_list; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_party_head() -> *mut u8 {
    extern "C" { static mut party_list: u8; }
    (&raw const party_list as i64) as *mut u8
}

/// `int automap_cb_player_handle(void *p) { return ((Player *)p)->handle; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_player_handle(a0: *mut u8) -> i32 {
    ((((a0 as i64) + 0x14) as *const u32).read() as i64) as i32
}

/// `void *automap_cb_player_next(void *p) { return ((Player *)p)->next; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_player_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64)) as *const i64).read()) as *mut u8
}

/// `const char *automap_cb_shopkeeper_name(int i) { return level_shopkeepers[i].name; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_shopkeeper_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_shopkeepers: u8; }
    ((((&raw const level_shopkeepers as i64) + (((a0 as u32 as i64) as i32 as i64) + ((a0 as u32 as i64) as i32 as i64) * 4) * 8) as *const i64).read()) as *mut u8
}

/// `const char *automap_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use core::ffi::c_char;

/// `const int *automap_cb_level_layer_maps() { return level_layer_maps; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_level_layer_maps() -> *const i32 {
    extern "C" { static level_info: u8; }
    (&raw const level_info).add(0x90) as *const i32
}

/// `const int *automap_cb_level_layer_automap_index() { return level_layer_automap_index; }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_level_layer_automap_index() -> *const i32 {
    extern "C" { static level_info: u8; }
    (&raw const level_info).add(0xb8) as *const i32
}

/// `void automap_cb_empty_frame_hook() { empty_frame_hook_40acc0(); }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_empty_frame_hook() {
    extern "C" { #[link_name = "_Z23empty_frame_hook_40acc0v"] fn empty_frame_hook_40acc0(); }
    empty_frame_hook_40acc0()
}

/// `int automap_cb_sprintf_s(char *out, const char *f, const char *a) { return sprintf(out, f, a); }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sprintf_s(out: *mut c_char, f: *const c_char, a: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a)
}

/// `int automap_cb_sprintf_ss(char *out, const char *f, const char *a, const char *b) { return sprintf(out, f, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sprintf_ss(out: *mut c_char, f: *const c_char, a: *const c_char, b: *const c_char) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b)
}

/// `int automap_cb_sprintf_ii(char *out, const char *f, int a, int b) { return sprintf(out, f, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_sprintf_ii(out: *mut c_char, f: *const c_char, a: i32, b: i32) -> i32 {
    crate::glue::cfmt::sprintf!(out, f, a, b)
}

/// `void automap_cb_puts(const char *s) { puts(s); }`
#[no_mangle]
pub unsafe extern "C" fn automap_cb_puts(s: *const c_char) {
    crate::glue::cfmt::puts(s);
}
