//! The callbacks of modern/rust_tables_game.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_tables_game`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_tables_game_cb_tf_parse_int_list(TextFile *tf, int *list, int max) { return tf->ParseIntList(list, max, 0); }`: argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_tf_parse_int_list(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 {
    extern "C" { fn rs_parse_strings_ParseIntList(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8) -> i32; }
    rs_parse_strings_ParseIntList(a0, a1, a2, core::ptr::null_mut())
}
