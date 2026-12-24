//! The callbacks of modern/rust_characters.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_characters`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `extern "C" void rs_cb_characters_ai_reset(Character *c) { c->ai.reset(); }`: argument 1 = argument 1 + 0x348.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_characters_ai_reset(a0: *mut u8) {
    extern "C" { fn rs_ai_reset(a0: *mut u8); }
    rs_ai_reset(a0.wrapping_offset(0x348))
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use core::ffi::c_char;

/// `c->init(type, info_index, pos, orient, a, level);`: Character::init does not use `a`, and the Rust has no such parameter.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_characters_init(c: *mut u8, type_: i32, info_index: i32, pos: *const u8, orient: *const u8, _a: bool, level: i32) {
    extern "C" { fn rs_char_records_init(c: *mut u8, type_: i32, info_index: i32, pos: *const u8, orient: *const u8, level: i32); }
    rs_char_records_init(c, type_, info_index, pos, orient, level)
}

/// `DebugError("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp", 8424, ...);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_characters_error_full() {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp".as_ptr(), 8424, c"No more space for living entities.  Please increase MAX_LIVING_ENTIITES in living_entity.cpp".as_ptr())
}

/// `vector3_to_string_buf(dest, size, *pos, precision);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_characters_pos_to_string(dest: *mut c_char, size: i32, pos: *const u8, precision: i32) {
    extern "C" { fn rs_parse_strings_vector3_to_string_buf(dest: *mut c_char, size: i32, pos: *const u8, precision: i32) -> *mut c_char; }
    rs_parse_strings_vector3_to_string_buf(dest, size, pos, precision);
}
