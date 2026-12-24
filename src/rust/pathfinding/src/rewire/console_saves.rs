//! The callbacks of modern/rust_console_saves.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_console_saves`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void console_saves_cb_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `int console_saves_cb_set_mode(void *c, int mode, int sub) { return ((Character *)c)->ai.set_mode(mode, sub); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_set_mode(a0: *mut u8, a1: i32, a2: i32) -> i32 {
    extern "C" { fn rs_ai_set_mode(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_ai_set_mode(a0.wrapping_offset(0x348), a1, a2)
}

/// `int console_saves_cb_char_species(void *c) { return ((Character *)c)->info->species; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_char_species(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x20) as *const u32).read() as i64) as i32
}

/// `const char *console_saves_cb_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `const char *console_saves_cb_level_script_name() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_level_script_name() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `const char *console_saves_cb_level_script_name_buf() { return level_script_name; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_level_script_name_buf() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    ((&raw const level_info as i64) + 0x20) as *mut u8
}

/// `void *console_saves_cb_living_head() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_living_head() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `void *console_saves_cb_living_next(void *c) { return ((Character *)c)->live_next; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_living_next(a0: *mut u8) -> *mut u8 {
    ((((a0 as i64) + 0x330) as *const i64).read()) as *mut u8
}

/// `int console_saves_cb_num_target_points(void *c) { return ((Character *)c)->info->num_target_points; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_num_target_points(a0: *mut u8) -> i32 {
    (((((((a0 as i64) + 0x788) as *const i64).read()) + 0x220) as *const i16).read() as i32 as u32 as i64) as i32
}

/// `char *console_saves_cb_xstr(int id) { return localize_strings[id]; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_xstr(a0: i32) -> *mut u8 {
    extern "C" { static mut localize_strings: u8; }
    ((((&raw const localize_strings as i64) + ((a0 as u32 as i64) as i32 as i64) * 8) as *const i64).read()) as *mut u8
}

// ---- By hand (round 15 stage 2, 2026-12-23) ----

use crate::console_saves::{rs_console_saves_ecl_begin, rs_console_saves_ecl_run};
use core::ffi::{c_char, c_int, c_void};

/// execute_command_line (0x50a210): `char buf[256]; if (rs_console_saves_ecl_begin(line, buf) != 0) return -1; need_cv();
/// if (setjmp(*cv.error_jmp) != 0) return -1; return rs_console_saves_ecl_run();`
/// The setjmp is gone: process_command marks a wrong argument (rs_console_saves_arg_error), the command that called it returns
/// (glue.rs, console_stop!), and ecl_run answers -1.
#[export_name = "_Z20execute_command_linePKc"]
pub unsafe extern "C" fn execute_command_line(line: *const c_char) -> c_int {
    let mut buf = core::mem::MaybeUninit::<[c_char; 256]>::uninit();
    let buf = buf.as_mut_ptr() as *mut c_char;
    if rs_console_saves_ecl_begin(line, buf) != 0 {
        return -1;
    }
    rs_console_saves_ecl_run()
}

extern "C" {
    #[link_name = "vsdk_console$_ZL19command_line_cursor"]
    static mut command_line_cursor: u8;
    #[link_name = "vsdk_console$_ZL5token"]
    static mut token: u8;
    #[link_name = "vsdk_console$_ZL15token_write_ptr"]
    static mut token_write_ptr: u8;
    #[link_name = "vsdk_console$_ZL10token_type"]
    static mut token_type: u8;
    #[link_name = "vsdk_console$_ZL10char_types"]
    static mut char_types: u8;
    #[link_name = "vsdk_console$_ZL12current_char"]
    static mut current_char: u8;
    #[link_name = "vsdk_console$_ZL15lowercase_token"]
    static mut lowercase_token: u8;
    #[link_name = "vsdk_console$_ZL22char_types_initialized"]
    static mut char_types_initialized: u8;
    #[link_name = "vsdk_console$_ZL17console_error_jmp"]
    static mut console_error_jmp: u8;
    static mut console_font: u8;
}

/// vsdk/console.cpp's console_saves_console_statics: the addresses of the tokenizer's file statics, in the order of
/// console_saves_console_vars (cursor, token, write pointer, type, character types, current character, lower-case token, jump buffer).
#[no_mangle]
pub unsafe extern "C" fn console_saves_console_statics(v: *mut [*mut u8; 8]) {
    *v = [
        &raw mut command_line_cursor, &raw mut token, &raw mut token_write_ptr, &raw mut token_type, &raw mut char_types, &raw mut current_char,
        &raw mut lowercase_token, &raw mut console_error_jmp,
    ];
}

/// vsdk/console.cpp's engine_misc_console_statics: the same for the module engine_misc (engine_misc_console_vars: the first seven, then
/// char_types_initialized and console_font).
#[no_mangle]
pub unsafe extern "C" fn engine_misc_console_statics(v: *mut [*mut u8; 9]) {
    *v = [
        &raw mut command_line_cursor, &raw mut token, &raw mut token_write_ptr, &raw mut token_type, &raw mut char_types, &raw mut current_char,
        &raw mut lowercase_token, &raw mut char_types_initialized, &raw mut console_font,
    ];
}

/// vsdk/cmdline.cpp: `CmdLineParam *console_saves_cmdline_head() { return &cmdline_params; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cmdline_head() -> *mut u8 {
    extern "C" {
        #[link_name = "vsdk_cmdline$_ZL14cmdline_params"]
        static mut cmdline_params: u8;
    }
    &raw mut cmdline_params
}

/// vsdk/cmdline.cpp: `bool *console_saves_cmdline_initialized() { return &cmdline_params_initialized; }`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cmdline_initialized() -> *mut u8 {
    extern "C" {
        #[link_name = "vsdk_cmdline$_ZL26cmdline_params_initialized"]
        static mut cmdline_params_initialized: u8;
    }
    &raw mut cmdline_params_initialized
}

/// `time_t t = time(NULL); struct tm *tm = localtime(&t); return asctime(tm);`
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_date_text() -> *const c_char {
    extern "C" {
        fn _time64(t: *mut i64) -> i64;
        fn _localtime64(t: *const i64) -> *const c_void;
        fn asctime(tm: *const c_void) -> *const c_char;
    }
    let t = _time64(core::ptr::null_mut());
    asctime(_localtime64(&t))
}

/// `*name = species_table[i].name; return species_table[i].species;` ({ const char *name; int species; }, 0x10 bytes)
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_species_entry(i: c_int, name: *mut *const c_char) -> c_int {
    extern "C" { static species_table: u8; }
    let e = (&raw const species_table).wrapping_offset(i as isize * 0x10);
    *name = *(e as *const *const c_char);
    *(e.wrapping_add(8) as *const c_int)
}

/// console_saves_cb_sg_member's switch: 0 to 14 answer the member's result, 15 to 29 answer 0, as anything else.
#[no_mangle]
pub unsafe extern "C" fn console_saves_cb_sg_member(sg: *mut u8, which: c_int) -> c_int {
    extern "C" {
        fn rs_ls_core_chunk_stub(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_items(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_inventory(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_living(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_camera(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_item_objects(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_level_items(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_two_stage(sg: *mut u8) -> c_int;
        fn rs_ls_core_read_automap_labels(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_thumbnail(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_items(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_inventory(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_living(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_camera(sg: *mut u8) -> c_int;
        fn rs_ls_core_write_item_objects(sg: *mut u8) -> c_int;
        fn rs_ls_core_clear_buffer(sg: *mut u8);
        fn rs_ls_core_layout_header(sg: *mut u8);
        fn rs_ls_core_layout_thumbnail(sg: *mut u8);
        fn rs_ls_core_layout_level_data(sg: *mut u8);
        fn rs_ls_core_layout_inventory(sg: *mut u8);
        fn rs_ls_core_layout_conversation(sg: *mut u8);
        fn rs_ls_core_layout_items(sg: *mut u8);
        fn rs_ls_core_layout_living(sg: *mut u8);
        fn rs_ls_core_layout_camera(sg: *mut u8);
        fn rs_ls_core_layout_item_objects(sg: *mut u8);
        fn rs_ls_core_layout_quest_flags(sg: *mut u8);
        fn rs_ls_core_layout_level_items(sg: *mut u8);
        fn rs_ls_core_layout_two_stage(sg: *mut u8);
        fn rs_ls_core_layout_automap_labels(sg: *mut u8);
        fn rs_ls_core_layout_hot_buttons(sg: *mut u8);
    }
    match which {
        0 => return rs_ls_core_chunk_stub(sg),
        1 => return rs_ls_core_read_items(sg),
        2 => return rs_ls_core_read_inventory(sg),
        3 => return rs_ls_core_read_living(sg),
        4 => return rs_ls_core_read_camera(sg),
        5 => return rs_ls_core_read_item_objects(sg),
        6 => return rs_ls_core_read_level_items(sg),
        7 => return rs_ls_core_read_two_stage(sg),
        8 => return rs_ls_core_read_automap_labels(sg),
        9 => return rs_ls_core_write_thumbnail(sg),
        10 => return rs_ls_core_write_items(sg),
        11 => return rs_ls_core_write_inventory(sg),
        12 => return rs_ls_core_write_living(sg),
        13 => return rs_ls_core_write_camera(sg),
        14 => return rs_ls_core_write_item_objects(sg),
        15 => rs_ls_core_clear_buffer(sg),
        16 => rs_ls_core_layout_header(sg),
        17 => rs_ls_core_layout_thumbnail(sg),
        18 => rs_ls_core_layout_level_data(sg),
        19 => rs_ls_core_layout_inventory(sg),
        20 => rs_ls_core_layout_conversation(sg),
        21 => rs_ls_core_layout_items(sg),
        22 => rs_ls_core_layout_living(sg),
        23 => rs_ls_core_layout_camera(sg),
        24 => rs_ls_core_layout_item_objects(sg),
        25 => rs_ls_core_layout_quest_flags(sg),
        26 => rs_ls_core_layout_level_items(sg),
        27 => rs_ls_core_layout_two_stage(sg),
        28 => rs_ls_core_layout_automap_labels(sg),
        29 => rs_ls_core_layout_hot_buttons(sg),
        _ => {}
    }
    0
}
