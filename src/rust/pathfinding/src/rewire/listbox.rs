//! The callbacks of modern/rust_listbox.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_listbox`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void listbox_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_gr_bitmap(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn _Z12ui_gr_bitmapiiiN2gr4ModeE(a0: i32, a1: i32, a2: i32, a3: i32); }
    _Z12ui_gr_bitmapiiiN2gr4ModeE(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;

/// `return l->is_disabled();`: slot 4 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_v_is_disabled(p: *mut u8) -> bool {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 4));
    f(p)
}

/// `return l->send_event(event, value);`: slot 1 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_v_send_event(p: *mut u8, event: i32, value: i32) -> bool {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> bool = core::mem::transmute(vfn(p, 1));
    f(p, event, value)
}

/// `e->set_text(s);`: slot 0 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_v_set_text(p: *mut u8, s: *const u8) {
    let f: unsafe extern "C" fn(*mut u8, *const u8) = core::mem::transmute(vfn(p, 0));
    f(p, s)
}

/// `preallocated`: ui_listbox_entry's destructor, else ui_listbox_text_entry's (empty, over the same base); then operator delete.
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_delete_entry(e: *mut u8, _preallocated: bool) {
    crate::object_life::whole::rs_delete_ui_listbox_entry(e)
}

/// `gr_string(x, y, s, font, gr_string_mode);`
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32) {
    extern "C" { static gr_string_mode: i32;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn _Z12ui_gr_stringiiPKciN2gr4ModeE(x: i32, y: i32, s: *const u8, font: i32, mode: i32) { crate::features::widescreen::ui_gr_string(x, y, s.cast(), font, mode as _) }
    _Z12ui_gr_stringiiPKciN2gr4ModeE(x, y, s, font, gr_string_mode)
}

/// `return new ui_slider;`
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_sl_new() -> *mut u8 {
    crate::object_life::whole::rs_new_ui_slider()
}
/// `return preallocated ? new ui_listbox_entry : new ui_listbox_text_entry;`
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_new_entry(preallocated: bool) -> *mut u8 {
    crate::object_life::whole::rs_new_ui_listbox_entry(preallocated)
}
/// `delete e;` (a ui_listbox_entry *; its caller has a pointer)
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_delete_base(e: *mut u8) {
    crate::object_life::whole::rs_delete_ui_listbox_entry(e)
}
/// `return tolower(c);`
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_tolower(c: i32) -> i32 {
    extern "C" { fn tolower(c: i32) -> i32; }
    tolower(c)
}
/// `return stricmp(a, b);`
#[no_mangle]
pub unsafe extern "C" fn listbox_cb_stricmp(a: *const u8, b: *const u8) -> i32 {
    extern "C" { fn _stricmp(a: *const u8, b: *const u8) -> i32; }
    _stricmp(a, b)
}
