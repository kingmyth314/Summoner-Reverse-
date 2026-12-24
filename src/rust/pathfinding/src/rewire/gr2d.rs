//! The callbacks of modern/rust_gr2d.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_gr2d`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void gr2d_cb_print_to_console(const char *text) { print_to_console(text, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn gr2d_cb_print_to_console(a0: *mut u8) {
    extern "C" { fn rs_engine_misc_print_to_console(a0: *mut u8, a1: i32); }
    rs_engine_misc_print_to_console(a0, 0)
}
