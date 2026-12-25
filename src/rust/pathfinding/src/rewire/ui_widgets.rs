//! The callbacks of modern/rust_ui_widgets.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_ui_widgets`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int ui_widgets_cb_bm_load(const char *name) { return bm_load(name, -1, -1); }`: argument 2 = 4294967295; argument 3 = 4294967295.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_bm_load(a0: *mut u8) -> i32 {
    #[inline(always)]
    unsafe fn rs_bitmaps_load(a0: *mut u8, a1: i32, a2: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(a0.cast_const(), a1, a2) }
    rs_bitmaps_load(a0, -1, -1)
}

/// `int ui_widgets_cb_bm_lock(int bm, ubyte **data) { return bm_lock(bm, data, &bm_lock_format_unused); }`: argument 3 = &bm_lock_format_unused.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_bm_lock(a0: i32, a1: *mut u8) -> i32 {
    extern "C" { static mut bm_lock_format_unused: u8; fn rs_bitmaps_lock(a0: i32, a1: *mut u8, a2: *mut u8) -> i32; }
    rs_bitmaps_lock(a0, a1, &raw mut bm_lock_format_unused)
}

/// `void ui_widgets_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }`: argument 4 = *(&gr_bitmap_wrap_mode).
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_gr_bitmap(a0: i32, a1: i32, a2: i32) {
    extern "C" { static mut gr_bitmap_wrap_mode: u8; fn _Z12ui_gr_bitmapiiiN2gr4ModeE(a0: i32, a1: i32, a2: i32, a3: i32); }
    _Z12ui_gr_bitmapiiiN2gr4ModeE(a0, a1, a2, ((&raw mut gr_bitmap_wrap_mode)).cast::<i32>().read())
}

/// `ui_tooltip *ui_widgets_cb_new_tooltip() { return new ui_tooltip; }`: argument 1 = 312.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_new_tooltip() -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(a0: i64) -> *mut u8 { crate::allocators::rs_allocators_new(a0 as _).cast() }
    rs_allocators_new(312)
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): read against the C++ line in each comment. ----
use crate::object_life::whole::vfn;
use core::ffi::c_char;

/// `return e->send_event(event, value);`: slot 1 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_v_send_event(p: *mut u8, event: i32, value: i32) -> bool {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> bool = core::mem::transmute(vfn(p, 1));
    f(p, event, value)
}

/// `return e->is_disabled();`: slot 4 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_v_is_disabled(p: *mut u8) -> bool {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 4));
    f(p)
}

/// `return g->get_mask_pixel(x, y);`: slot 6 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_v_get_mask_pixel(p: *mut u8, x: i32, y: i32) -> i32 {
    let f: unsafe extern "C" fn(*mut u8, i32, i32) -> i32 = core::mem::transmute(vfn(p, 6));
    f(p, x, y)
}

/// `return w->is_disabled();`: slot 4 of the object's table.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_win_is_disabled(p: *mut u8) -> bool {
    let f: unsafe extern "C" fn(*mut u8) -> bool = core::mem::transmute(vfn(p, 4));
    f(p)
}

/// `gr_string(x, y, s, font, gr_string_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32) {
    extern "C" { static gr_string_mode: i32;  }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn _Z12ui_gr_stringiiPKciN2gr4ModeE(x: i32, y: i32, s: *const u8, font: i32, mode: i32) { crate::features::widescreen::ui_gr_string(x, y, s.cast(), font, mode as _) }
    _Z12ui_gr_stringiiPKciN2gr4ModeE(x, y, s, font, gr_string_mode)
}

/// `gr_rect(x, y, w, h, gr_rect_mode, 1.0f);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_gr_rect(x: i32, y: i32, w: i32, h: i32) {
    extern "C" { static gr_rect_mode: i32; fn _Z10ui_gr_rectiiiiN2gr4ModeEf(x: i32, y: i32, w: i32, h: i32, mode: i32, z: f32); }
    _Z10ui_gr_rectiiiiN2gr4ModeEf(x, y, w, h, gr_rect_mode, 1.0)
}

/// `gr_line(x1, y1, x2, y2, gr_line_mode);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32) {
    extern "C" { static gr_line_mode: i32; fn _Z10ui_gr_lineffffN2gr4ModeE(x1: f32, y1: f32, x2: f32, y2: f32, mode: i32); }
    _Z10ui_gr_lineffffN2gr4ModeE(x1, y1, x2, y2, gr_line_mode)
}

/// `snd_play(handle, 1.0f, 0.0f, 0, 0);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_snd_play(handle: i32) {
    extern "C" { fn _Z8snd_playiffii(handle: i32, volume: f32, pan: f32, a: i32, unused: i32) -> i32; }
    _Z8snd_playiffii(handle, 1.0, 0.0, 0, 0);
}
/// `return isdigit(c);`, which clang wrote out: '0' to '9'.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_isdigit(c: i32) -> i32 {
    ((c.wrapping_sub(0x30) as u32) < 10) as i32
}
/// `delete t;`: nothing for a null pointer.
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_delete_tooltip(t: *mut u8) {
    extern "C" { fn rs_object_life_ui_tooltip_dtor(t: *mut u8);  }
    #[inline(always)]
    unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }
    if !t.is_null() {
        rs_object_life_ui_tooltip_dtor(t);
        rs_allocators_delete(t)
    }
}
/// `char error[256]; sprintf(error, "Could not load in \"%s\"!", name); for (;;) DebugError("...\\vsdk\\ui\\ui_container.cpp", 266, error);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_mask_load_error(name: *const c_char) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    let mut error = [0 as c_char; 256];
    crate::glue::cfmt::sprintf!(error.as_mut_ptr(), c"Could not load in \"%s\"!".as_ptr(), name);
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\ui\\ui_container.cpp".as_ptr(), 266, error.as_ptr());
    }
}
/// `atexit(atexit_nop_52f710);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_register_atexit_nop() {
    extern "C" { fn atexit(f: unsafe extern "C" fn()) -> i32; fn rs_ui_widgets_atexit_nop(); }
    atexit(rs_ui_widgets_atexit_nop);
}

/// `return new ui_button;`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_btn_new() -> *mut u8 {
    crate::object_life::whole::rs_new_ui_button()
}
/// `return isupper(c);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_isupper(c: i32) -> i32 {
    extern "C" { fn isupper(c: i32) -> i32; }
    isupper(c)
}
/// `return islower(c);`
#[no_mangle]
pub unsafe extern "C" fn ui_widgets_cb_islower(c: i32) -> i32 {
    extern "C" { fn islower(c: i32) -> i32; }
    islower(c)
}
