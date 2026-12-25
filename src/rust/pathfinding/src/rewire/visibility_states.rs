//! modern/rust_visibility_states.cpp in Rust, for the builds that retire the module (`retired_visibility_states`; round 15, 2026-12-23): the callbacks that shift or set
//! arguments, read a field or do a little themselves before they reach another module's Rust. The whole C++ file is empty then; these have the same
//! symbols, so the module's declarations stay as they are. The kinds adjust, field and abi were written by tools/glue-rewire.mjs --apply, the rest by
//! hand (stage 2). The offsets are the machine code's; the comment is the C++ line.
use core::ffi::c_char;
use core::ptr::null_mut;
use crate::glue::cfmt;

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

/// `void rs_visibility_states_cb_button_set_font(void *b, int font) { ((ui_button *)b)->font = font; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_button_set_font(b: *mut u8, font: i32) {
    b.wrapping_offset(0x3c8).cast::<i32>().write(font)
}

/// `const char *rs_visibility_states_cb_entry_text(void *e) { return ((ui_listbox_entry *)e)->text; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_entry_text(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x40) as *const i64).read()) as *mut u8
}

/// `void rs_visibility_states_cb_exit(int code) { exit(code); }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_exit(code: i32) {
    extern "C" { fn exit(code: i32) -> !; }
    exit(code)
}

/// `void rs_visibility_states_cb_file_node_delete(file_find_list *node) { delete (file_find_node *)node; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_file_node_delete(node: *mut u8) {
    #[inline(always)]
    unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }
    if !node.is_null() {
        rs_allocators_delete(node);
    }
}

/// `const char *rs_visibility_states_cb_file_node_name(file_find_list *node) { return ((file_find_node *)node)->name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_file_node_name(a0: *mut u8) -> *mut u8 {
    ((a0 as i64) + 0x10) as *mut u8
}

/// `const rs_vs_globals *rs_visibility_states_cb_globals() { static rs_vs_globals g; g.prev_filename = level_prev_filename; g.filename = level_filename; g.script_name = level_script_name; g.entry_point = &level_entry_point; g.entered_by_load = &level_entered_by_load; g.string_buf = string_buffer; return &g; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_globals() -> *const [*mut u8; 6] {
    extern "C" { static mut level_info: u8; static mut level_entered_by_load: u8; static mut string_buffer: u8; }
    // rs_vs_globals, six addresses: level_prev_filename, level_filename, level_script_name, &level_entry_point (fields of level_info),
    // &level_entered_by_load, string_buffer
    static mut G: [*mut u8; 6] = [null_mut(); 6];
    let info = &raw mut level_info;
    G = [info.wrapping_offset(0x40), info, info.wrapping_offset(0x20), info.wrapping_offset(0x88), &raw mut level_entered_by_load, &raw mut string_buffer];
    &raw const G
}

/// `void rs_visibility_states_cb_gr_set_vsync(bool on) { gr_set_vsync(on); }`: argument 1: zeroext i1 to zeroext i8.
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_gr_set_vsync(a0: bool) {
    extern "C" { fn rs_gr2d_set_vsync(a0: u8); }
    rs_gr2d_set_vsync(a0 as u8)
}

/// `void rs_visibility_states_cb_gr_string(int x, int y, const char *s, int font) { gr_string(x, y, s, font, gr_string_mode); }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_gr_string(x: i32, y: i32, s: *mut u8, font: i32) {
    extern "C" { static mut gr_string_mode: u32; fn rs_gr2d_string(x: i32, y: i32, s: *mut u8, font: i32, mode: u32); }
    rs_gr2d_string(x, y, s, font, gr_string_mode)
}

/// `const char *rs_visibility_states_cb_level_script_table_name(int i) { return level_script_table[i].name; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_level_script_table_name(a0: i32) -> *mut u8 {
    extern "C" { static mut level_script_table: u8; }
    ((((&raw const level_script_table as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x78)) as *const i64).read()) as *mut u8
}

/// `void rs_visibility_states_cb_listbox_set_margins(void *l, int margin, int v_margin) { ((ui_listbox *)l)->margin = margin; ((ui_listbox *)l)->v_margin = v_margin; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_listbox_set_margins(l: *mut u8, margin: i32, v_margin: i32) {
    l.wrapping_offset(0x2fc).cast::<i32>().write(margin);
    l.wrapping_offset(0x300).cast::<i32>().write(v_margin)
}

/// `void *rs_visibility_states_cb_object(int which) { switch (which) { case 0: return &loadgame_window; case 1: return &loadgame_level_listbox; case 2: return &loadgame_save_listbox; case 3: return &loadgame_title_static; case 4: return &loadgame_load_button; case 5: return &loadgame_cancel_button; } return NULL; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_object(which: i32) -> *mut u8 {
    extern "C" {
        static mut loadgame_window: u8;
        static mut loadgame_level_listbox: u8;
        static mut loadgame_save_listbox: u8;
        static mut loadgame_title_static: u8;
        static mut loadgame_load_button: u8;
        static mut loadgame_cancel_button: u8;
    }
    match which {
        0 => &raw mut loadgame_window,
        1 => &raw mut loadgame_level_listbox,
        2 => &raw mut loadgame_save_listbox,
        3 => &raw mut loadgame_title_static,
        4 => &raw mut loadgame_load_button,
        5 => &raw mut loadgame_cancel_button,
        _ => null_mut(),
    }
}

/// `void rs_visibility_states_cb_set_callback(void *g, int which) { bool (*cb)(int, int) = which == 0 ? loadgame_load_cb : which == 1 ? loadgame_level_list_cb : loadgame_list_dblclick_cb; ui_element *e = (g == &loadgame_load_button || g == &loadgame_cancel_button) ? (ui_element *)(ui_button *)g : (ui_element *)(ui_listbox *)g; e->callback = cb; }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_set_callback(g: *mut u8, which: i32) {
    extern "C" {
        fn rs_visibility_states_loadgame_load_cb(event: i32, value: i32) -> bool;
        fn rs_visibility_states_loadgame_level_list_cb(event: i32, value: i32) -> bool;
        fn rs_visibility_states_loadgame_list_dblclick_cb(event: i32, value: i32) -> bool;
    }
    let cb: unsafe extern "C" fn(i32, i32) -> bool = match which {
        0 => rs_visibility_states_loadgame_load_cb,
        1 => rs_visibility_states_loadgame_level_list_cb,
        _ => rs_visibility_states_loadgame_list_dblclick_cb,
    };
    // ui_element::callback = +0x260; the ui_element is at offset 0 of a ui_button and of a ui_listbox alike
    g.wrapping_offset(0x260).cast::<unsafe extern "C" fn(i32, i32) -> bool>().write(cb)
}

/// `void rs_visibility_states_cb_sprintf_d(const char *fmt, double v) { sprintf(string_buffer, fmt, v); }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_sprintf_d(fmt: *const c_char, v: f64) {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), fmt, v);
}

/// `void rs_visibility_states_cb_sprintf_i(const char *fmt, int v) { sprintf(string_buffer, fmt, v); }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_sprintf_i(fmt: *const c_char, v: i32) {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), fmt, v);
}

/// `void rs_visibility_states_cb_sprintf_ss(const char *fmt, const char *a, const char *b) { sprintf(string_buffer, fmt, a, b); }`
#[no_mangle]
pub unsafe extern "C" fn rs_visibility_states_cb_sprintf_ss(fmt: *const c_char, a: *const c_char, b: *const c_char) {
    extern "C" { static mut string_buffer: u8; }
    cfmt::sprintf!((&raw mut string_buffer).cast::<c_char>(), fmt, a, b);
}
