//! The crate root of tools/rust-features-difftest.mjs: the features' pure module alone (rustc, no cargo), with C exports the C++
//! driver (features/difftest.cpp) compares with the C++'s formulas. Not part of the game's library (lib.rs does not name it).
#![no_std]
#![allow(clippy::missing_safety_doc)]

// The shared helpers (cfmt, the formatter), first, as in lib.rs.
#[macro_use]
#[path = "../glue.rs"]
pub mod glue;
#[path = "pure.rs"]
pub mod pure;

use core::ffi::{c_char, c_int};
use pure::Ws;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

/// out: any, full_panel, placed, dx, dy, active, draw_dx, draw_dy, screen_width(w), screen_height(h) (h itself at or below 768).
#[no_mangle]
pub unsafe extern "C" fn rs_dt_ws(shift: c_int, shift_y: c_int, center_menus: c_int, no_shift: c_int, clip_shifted: c_int, in_game: c_int,
                                  screen: c_int, w: c_int, h: c_int, out: *mut c_int) {
    let s = Ws { shift, shift_y, center_menus, no_shift, clip_shifted, in_game: in_game != 0, screen };
    let o = core::slice::from_raw_parts_mut(out, 10);
    o[0] = s.any() as c_int;
    o[1] = s.full_panel() as c_int;
    o[2] = s.placed() as c_int;
    o[3] = s.dx();
    o[4] = s.dy();
    o[5] = s.active() as c_int;
    o[6] = s.draw_dx();
    o[7] = s.draw_dy();
    o[8] = s.screen_width(w);
    o[9] = if h <= pure::WS_LAYOUT_HEIGHT { h } else { s.screen_height_above(h) };
}

#[no_mangle]
pub extern "C" fn rs_dt_ws_shifts(w: c_int, h: c_int, on: c_int, out: *mut c_int) {
    let (x, y) = pure::ws_shifts(w, h, on != 0);
    unsafe {
        *out = x;
        *out.add(1) = y;
    }
}

#[no_mangle]
pub extern "C" fn rs_dt_ws_add_f(x: f32, d: c_int) -> f32 {
    pure::ws_add_f(x, d)
}

#[no_mangle]
pub extern "C" fn rs_dt_cheat_clamp(v: c_int, lo: c_int, hi: c_int) -> c_int {
    pure::cheat_clamp(v, lo, hi)
}

#[no_mangle]
pub extern "C" fn rs_dt_cheat_xp_mult(a: f64) -> f32 {
    pure::cheat_xp_mult(a)
}

#[no_mangle]
pub extern "C" fn rs_dt_cheat_scale_xp(xp: c_int, mult: f32) -> c_int {
    pure::cheat_scale_xp(xp, mult, false)
}

#[no_mangle]
pub extern "C" fn rs_dt_gameopts(v: f32, out_sq: *mut f32) -> c_int {
    unsafe { *out_sq = pure::gameopts_range_sq(v) };
    pure::gameopts_zoom_ok(v) as c_int
}

#[no_mangle]
pub extern "C" fn rs_dt_autosave_minutes(m: c_int, out_interval: *mut f32) -> c_int {
    let (m, i) = pure::autosave_minutes(m);
    unsafe { *out_interval = i };
    m
}

#[no_mangle]
pub extern "C" fn rs_dt_autosave_slots(s: c_int) -> c_int {
    pure::autosave_slots(s)
}

#[no_mangle]
pub extern "C" fn rs_dt_add_f(a: f32, b: f32) -> f32 {
    pure::add_f(a, b)
}

#[no_mangle]
pub unsafe extern "C" fn rs_dt_autosave_name_slot(name: *const c_char, slots: c_int) -> c_int {
    pure::autosave_name_slot(name, slots)
}

/// found / times: 11 entries each (index 0 unused); out: slot, exists.
#[no_mangle]
pub unsafe extern "C" fn rs_dt_autosave_pick(found: *const c_int, times: *const i64, slots: c_int, out: *mut c_int) {
    let mut f = [false; pure::AUTOSAVE_MAX_SLOTS + 1];
    let mut t = [0i64; pure::AUTOSAVE_MAX_SLOTS + 1];
    for i in 0..=pure::AUTOSAVE_MAX_SLOTS {
        f[i] = *found.add(i) != 0;
        t[i] = *times.add(i);
    }
    let (s, e) = pure::autosave_pick(&f, &t, slots);
    *out = s;
    *out.add(1) = e as c_int;
}

#[no_mangle]
pub extern "C" fn rs_dt_autosave_hour(h: c_int, pm: *mut c_int) -> c_int {
    let (hh, p) = pure::autosave_hour(h);
    unsafe { *pm = p as c_int };
    hh
}

#[no_mangle]
pub extern "C" fn rs_dt_reverb_flags(f: u32) -> u32 {
    pure::reverb_flags(f)
}

#[no_mangle]
pub unsafe extern "C" fn rs_dt_reverb_parse(text: *const c_char, v: *mut u32) -> c_int {
    pure::reverb_parse(text, v as *mut [u32; 14])
}

#[no_mangle]
pub extern "C" fn rs_dt_display_cap(cap: c_int, dt: *mut f32) -> c_int {
    let (c, d) = pure::display_cap(cap);
    unsafe { *dt = d };
    c
}

#[no_mangle]
pub extern "C" fn rs_dt_display_fov_clamp(f: f32) -> f32 {
    pure::display_fov_clamp(f)
}

extern "C" {
    fn tan(x: f64) -> f64;
    fn atan(x: f64) -> f64;
}

#[no_mangle]
pub extern "C" fn rs_dt_display_fov(game: f32, fov: f32) -> f32 {
    pure::display_fov(game, fov, tan, atan)
}

/// ok, w, h.
#[no_mangle]
pub unsafe extern "C" fn rs_dt_hires_header(kind: c_int, hdr: *const u8, out: *mut c_int) -> c_int {
    let mut h = [0u8; 20];
    for i in 0..20 {
        h[i] = *hdr.add(i);
    }
    match pure::hires_header_size(kind, &h) {
        Some((w, hh)) => {
            *out = w;
            *out.add(1) = hh;
            1
        }
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn rs_dt_hires_upscale(nw: c_int, nh: c_int, w: c_int, h: c_int) -> c_int {
    pure::hires_is_upscale(nw, nh, w, h) as c_int
}

#[no_mangle]
pub extern "C" fn rs_dt_hires_font_ok(w: c_int, h: c_int, bw: c_int, bh: c_int) -> c_int {
    pure::hires_font_ok(w, h, bw, bh) as c_int
}

#[no_mangle]
pub extern "C" fn rs_dt_hires_scale(v: c_int, real: c_int, nominal: c_int) -> c_int {
    pure::hires_scale(v, real, nominal)
}
