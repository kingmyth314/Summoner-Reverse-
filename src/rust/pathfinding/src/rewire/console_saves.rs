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
