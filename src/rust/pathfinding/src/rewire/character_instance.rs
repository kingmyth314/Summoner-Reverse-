//! The callbacks of modern/rust_character_instance.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_character_instance`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void rs_cb_ci_page_in(int bm) { gr_page_in(bm, 0); }`: argument 2 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_page_in(a0: i32) {
    extern "C" { fn rs_gr2d_page_in(a0: i32, a1: i32); }
    rs_gr2d_page_in(a0, 0)
}

/// `void rs_cb_ci_progress() { progress_update(0); }`: argument 1 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_cb_ci_progress() {
    extern "C" { fn rs_ui_gadget_progress_update(a0: i32) -> bool; }
    rs_ui_gadget_progress_update(0);
}
