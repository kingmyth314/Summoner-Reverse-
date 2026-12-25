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
    #[inline(always)]
    unsafe fn rs_allocators_new(a0: i64) -> *mut u8 { crate::allocators::rs_allocators_new(a0 as _).cast() }
    rs_allocators_new(312)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;

/// `return g->process(key);`: slot 5 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_process(p: *mut u8, key: i32) -> i32 {
    let f: unsafe extern "C" fn(*mut u8, i32) -> i32 = core::mem::transmute(vfn(p, 5));
    f(p, key)
}

/// `return e->send_event(event, value);`: slot 1 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_send_event(p: *mut u8, event: i32, value: i32) -> bool {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> bool = core::mem::transmute(vfn(p, 1));
    f(p, event, value)
}

/// `g->draw();`: slot 7 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_draw(p: *mut u8) {
    let f: unsafe extern "C" fn(*mut u8) = core::mem::transmute(vfn(p, 7));
    f(p)
}

/// `return g->is_selectable();`: slot 8 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_is_selectable(p: *mut u8) -> bool {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 8));
    f(p)
}

/// `return e->is_disabled();`: slot 4 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_is_disabled(p: *mut u8) -> bool {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 4));
    f(p)
}

/// `return g->get_mask_pixel(x, y);`: slot 6 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_v_get_mask_pixel(p: *mut u8, x: i32, y: i32) -> i32 {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> i32 = core::mem::transmute(vfn(p, 6));
    f(p, x, y)
}

/// `gr_string(x, y, s, font, gr_string_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32) {
    extern "C" { static gr_string_mode: i32;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn _Z12ui_gr_stringiiPKciN2gr4ModeE(x: i32, y: i32, s: *const u8, font: i32, mode: i32) { crate::features::widescreen::ui_gr_string(x, y, s.cast(), font, mode as _) }
    _Z12ui_gr_stringiiPKciN2gr4ModeE(x, y, s, font, gr_string_mode)
}

/// `gr_rect(x, y, w, h, gr_rect_mode, 1.0f);`
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_gr_rect(x: i32, y: i32, w: i32, h: i32) {
    extern "C" { static gr_rect_mode: i32; fn _Z10ui_gr_rectiiiiN2gr4ModeEf(x: i32, y: i32, w: i32, h: i32, mode: i32, z: f32); }
    _Z10ui_gr_rectiiiiN2gr4ModeEf(x, y, w, h, gr_rect_mode, 1.0)
}

/// `gr_line(x1, y1, x2, y2, gr_line_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_gadget_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32) {
    extern "C" { static gr_line_mode: i32; fn _Z10ui_gr_lineffffN2gr4ModeE(x1: f32, y1: f32, x2: f32, y2: f32, mode: i32); }
    _Z10ui_gr_lineffffN2gr4ModeE(x1, y1, x2, y2, gr_line_mode)
}
