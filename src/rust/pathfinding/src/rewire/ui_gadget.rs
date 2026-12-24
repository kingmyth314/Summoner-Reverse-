//! The callbacks of modern/rust_ui_gadget.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ui_gadget`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ui_gadget_cb_fill_inset(ui_gadget *g, const Color *c, int inset) { g->fill_inset(*c, inset); }`: argument 2 = *(argument 2).
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_fill_inset(a0: *mut u8, a1: *mut u8, a2: i32) {
    extern "C" { fn rs_ui_widgets_g_fill_inset(a0: *mut u8, a1: i32, a2: i32); }
    rs_ui_widgets_g_fill_inset(a0, (a1).cast::<i32>().read(), a2)
}

/// `void ui_gadget_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_gr_bitmap(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn _Z12ui_gr_bitmapiiiN2gr4ModeE(a0: i32, a1: i32, a2: i32, a3: i32); }
    _Z12ui_gr_bitmapiiiN2gr4ModeE(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

/// `ui_tooltip *ui_gadget_cb_new_tooltip() { return new ui_tooltip; }`: argument 1 = 312.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_new_tooltip() -> *mut u8 {
    extern "C" { fn rs_allocators_new(a0: i64) -> *mut u8; }
    rs_allocators_new(312)
}
