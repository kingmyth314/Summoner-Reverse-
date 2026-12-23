//! The features' arithmetic and decisions without the game: what tools/rust-features-difftest.mjs compares with the C++'s formulas
//! (src/rust/pathfinding/src/features/difftest.cpp), with mutants. No call out except the C runtime's sscanf / _stricmp /
//! _strnicmp (the same functions the C++ calls), so the difftest can link this file alone.
//!
//! Floats: the 64-bit build compiles the C++ with `-ffp-eval-method=double` (tools/link-build.mjs): a float expression is evaluated
//! in double and rounded where it is stored, cast or passed; the functions below do the same (`as f64` ... `as f32`).
#![allow(dead_code)]

use core::ffi::{c_char, c_int};

pub const WS_LAYOUT_WIDTH: c_int = 1024;
pub const WS_LAYOUT_HEIGHT: c_int = 768;

// ---- widescreen.cpp ----

/// ws_get_shift's two values for a w x h game: the x shift (w - 1024) / 2 and the y shift h - 768, each 0 unless CenterHud and
/// the screen is larger in that direction.
pub fn ws_shifts(w: c_int, h: c_int, center_hud: bool) -> (c_int, c_int) {
    let x = if center_hud && w > WS_LAYOUT_WIDTH { (w - WS_LAYOUT_WIDTH) / 2 } else { 0 };
    let y = if center_hud && h > WS_LAYOUT_HEIGHT { h - WS_LAYOUT_HEIGHT } else { 0 };
    (x, y)
}

/// The HUD-type screens, shifted call by call: the HUD alone, pickup, the play menu, the conversation, assess.
pub fn ws_call_shift_screen(s: c_int) -> bool {
    s == 0 || s == 4 || s == 9 || s == 13 || s == 20
}

/// The side panels (map, spells, skills, item trade).
pub fn ws_side_panel(s: c_int) -> bool {
    s == 3 || s == 5 || s == 6 || s == 19
}

/// The widescreen state the decisions read. `shift` is ws_shift as the C++ keeps it (-1 until the screen size is known).
#[derive(Clone, Copy, Default)]
pub struct Ws {
    pub shift: c_int,
    pub shift_y: c_int,
    pub center_menus: c_int,
    pub no_shift: c_int,
    pub clip_shifted: c_int,
    pub in_game: bool,
    pub screen: c_int,
}

impl Ws {
    /// ws_any (after ws_get_shift ran: its result is max(shift, 0)).
    pub fn any(&self) -> bool {
        self.shift > 0 || self.shift_y > 0
    }
    pub fn full_panel(&self) -> bool {
        if !self.any() || !self.in_game {
            return false;
        }
        !ws_call_shift_screen(self.screen) && !ws_side_panel(self.screen)
    }
    pub fn placed(&self) -> bool {
        self.any() && self.in_game && !self.full_panel()
    }
    pub fn dx(&self) -> c_int {
        if self.placed() && self.no_shift == 0 { self.shift } else { 0 }
    }
    pub fn dy(&self) -> c_int {
        if self.placed() { self.shift_y } else { 0 }
    }
    /// The x placement (ws_active).
    pub fn active(&self) -> bool {
        self.placed() && self.no_shift == 0 && self.shift > 0
    }
    pub fn draw_dx(&self) -> c_int {
        if self.clip_shifted != 0 { 0 } else { self.dx() }
    }
    pub fn draw_dy(&self) -> c_int {
        if self.clip_shifted != 0 { 0 } else { self.dy() }
    }
    /// ui_gr_screen_width for the real width w.
    pub fn screen_width(&self, w: c_int) -> c_int {
        if self.active() { WS_LAYOUT_WIDTH } else { w }
    }
    /// ui_gr_screen_height's decision for a real height h above 768 (the caller returns h itself at or below 768).
    pub fn screen_height_above(&self, h: c_int) -> c_int {
        if self.shift_y > 0 && self.placed() {
            return WS_LAYOUT_HEIGHT;
        }
        if self.center_menus != 0 && (!self.in_game || self.full_panel()) {
            return WS_LAYOUT_HEIGHT;
        }
        h
    }
}

/// ui_gr_bitmap_float's and ui_gr_line's coordinate: x + (float)d, evaluated in double, passed as a float.
pub fn ws_add_f(x: f32, d: c_int) -> f32 {
    (x as f64 + (d as f32) as f64) as f32
}

// ---- cheats.cpp ----

pub fn cheat_clamp(v: c_int, lo: c_int, hi: c_int) -> c_int {
    if v < lo { lo } else if v > hi { hi } else { v }
}

/// XpMultiplier's value from atof's: outside 0.1 to 100, 1.
pub fn cheat_xp_mult(atof_value: f64) -> f32 {
    let m = atof_value as f32;
    if (m as f64) < (0.1f32 as f64) || (m as f64) > (100.0f32 as f64) { 1.0 } else { m }
}

/// exp_cheat_scale_xp.
pub fn cheat_scale_xp(xp: c_int, mult: f32, fault_truncate: bool) -> c_int {
    if mult == 1.0 {
        return xp;
    }
    let v = (((xp as f32) as f64) * (mult as f64)) as f32;
    let r = if fault_truncate {
        v as f64 // planted fault 3 (features.rs): no rounding
    } else if v as f64 >= 0.0 {
        v as f64 + 0.5
    } else {
        v as f64 - 0.5
    };
    cvt_i32(r)
}

/// (int) of a double as the 64-bit C++ converts it (cvttsd2si): NaN and values out of range give INT_MIN (Rust's `as` saturates).
pub fn cvt_i32(d: f64) -> c_int {
    if d.is_nan() || d >= 2147483648.0 || d <= -2147483649.0 {
        c_int::MIN
    } else {
        d as c_int
    }
}

// ---- gameopts.cpp ----

/// CameraZoomMax: used above 0.3.
pub fn gameopts_zoom_ok(v: f32) -> bool {
    v as f64 > 0.3f32 as f64
}

/// ContainerRange squared, as stored.
pub fn gameopts_range_sq(v: f32) -> f32 {
    ((v as f64) * (v as f64)) as f32
}

// ---- autosave.cpp ----

pub const AUTOSAVE_MAX_SLOTS: usize = 10;
pub const AUTOSAVE_MAX_SAVES: c_int = 32;
pub const AUTOSAVE_SETTLE_SECONDS: f32 = 2.0;

/// AutosaveMinutes clamped to 0-600, and the interval in seconds.
pub fn autosave_minutes(m: c_int) -> (c_int, f32) {
    let m = if m < 0 { 0 } else if m > 600 { 600 } else { m };
    (m, ((m as f64) * (60.0f32 as f64)) as f32)
}

/// AutosaveSlots clamped to 1-10.
pub fn autosave_slots(s: c_int) -> c_int {
    if s < 1 { 1 } else if s > AUTOSAVE_MAX_SLOTS as c_int { AUTOSAVE_MAX_SLOTS as c_int } else { s }
}

/// A float clock's step: a + b in double, stored.
pub fn add_f(a: f32, b: f32) -> f32 {
    ((a as f64) + (b as f64)) as f32
}

extern "C" {
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
}

/// The slot of a file named exactly "autosave<n>.sav" (any case) with 1 <= n <= slots, else 0.
pub unsafe fn autosave_name_slot(name: *const c_char, slots: c_int) -> c_int {
    let mut n: c_int = 0;
    let mut tail = [0 as c_char; 8];
    if _strnicmp(name, b"autosave\0".as_ptr() as *const c_char, 8) == 0
        && sscanf(name.add(8), b"%d%7s\0".as_ptr() as *const c_char, &mut n as *mut c_int, tail.as_mut_ptr()) == 2
        && _stricmp(tail.as_ptr(), b".sav\0".as_ptr() as *const c_char) == 0
        && n >= 1
        && n <= slots
    {
        return n;
    }
    0
}

/// autosave_pick_slot's choice from what the folder holds (index 1..=slots): the first missing slot (exists false), else the one
/// with the oldest time (the first of equal times).
pub fn autosave_pick(found: &[bool; AUTOSAVE_MAX_SLOTS + 1], times: &[i64; AUTOSAVE_MAX_SLOTS + 1], slots: c_int) -> (c_int, bool) {
    let mut i = 1;
    while i <= slots as usize {
        if !found[i] {
            return (i as c_int, false);
        }
        i += 1;
    }
    let mut slot = 1usize;
    let mut i = 2;
    while i <= slots as usize {
        if times[i] < times[slot] {
            slot = i;
        }
        i += 1;
    }
    (slot as c_int, true)
}

/// The 12-hour clock of the description: (hour 1-12, pm).
pub fn autosave_hour(tm_hour: c_int) -> (c_int, bool) {
    let mut h = tm_hour % 12;
    if h == 0 {
        h = 12;
    }
    (h, !(tm_hour < 12))
}

// ---- levelreverb.cpp ----

pub const EAX_LISTENER_FLAGS_ALL: u32 = 0x3f;

/// The flags line of a <level>.eax: bits outside the six scale and clip flags (the files' K261 bug) become EAX 2's default.
pub fn reverb_flags(file_flags: u32) -> u32 {
    if file_flags & !EAX_LISTENER_FLAGS_ALL != 0 { EAX_LISTENER_FLAGS_ALL } else { file_flags }
}

/// The 14 values of a <level>.eax text in eax_load_props's order, through the C runtime's sscanf as the C++. Returns how many it read.
pub unsafe fn reverb_parse(text: *const c_char, v: *mut [u32; 14]) -> c_int {
    let p = v as *mut u32;
    sscanf(text, b"%d %d %f %f %f %d %f %d %f %d %f %f %f %d\0".as_ptr() as *const c_char, p, p.add(1), p.add(2), p.add(3), p.add(4),
           p.add(5), p.add(6), p.add(7), p.add(8), p.add(9), p.add(10), p.add(11), p.add(12), p.add(13))
}

// ---- display.cpp ----

pub const DISPLAY_GAME_FOV: f32 = 73.74;
pub const DISPLAY_FOV_MIN: f32 = 40.0;
pub const DISPLAY_FOV_MAX: f32 = 110.0;
pub const DISPLAY_CAP_MIN: c_int = 30;
pub const DISPLAY_CAP_MAX: c_int = 240;

/// FrameRateCap clamped (a value above 0) and the frame time floor 1 / cap.
pub fn display_cap(cap: c_int) -> (c_int, f32) {
    let c = if cap < DISPLAY_CAP_MIN { DISPLAY_CAP_MIN } else if cap > DISPLAY_CAP_MAX { DISPLAY_CAP_MAX } else { cap };
    (c, (1.0f64 / ((c as f32) as f64)) as f32)
}

/// FieldOfView clamped to 40-110 (a value above 0).
pub fn display_fov_clamp(fov: f32) -> f32 {
    if (fov as f64) < DISPLAY_FOV_MIN as f64 {
        DISPLAY_FOV_MIN
    } else if (fov as f64) > DISPLAY_FOV_MAX as f64 {
        DISPLAY_FOV_MAX
    } else {
        fov
    }
}

/// The scaled vertical fov: 2 atan(tan(v / 2) tan(F / 2) / tan(73.74 / 2)), in degrees, through the C runtime's tan and atan.
pub fn display_fov(game: f32, fov: f32, tan: unsafe extern "C" fn(f64) -> f64, atan: unsafe extern "C" fn(f64) -> f64) -> f32 {
    let rad = 3.14159265358979f64 / 180.0;
    unsafe {
        (2.0 * atan(tan(game as f64 * rad / 2.0) * tan(fov as f64 * rad / 2.0) / tan(DISPLAY_GAME_FOV as f64 * rad / 2.0)) / rad) as f32
    }
}

// ---- hires.cpp ----

/// The width and height in a picture file's first 20 bytes, by its extension's kind (1 .tga, 2 .vbm).
pub fn hires_header_size(kind: c_int, hdr: &[u8; 20]) -> Option<(c_int, c_int)> {
    match kind {
        1 => Some(((hdr[12] as c_int) | ((hdr[13] as c_int) << 8), (hdr[14] as c_int) | ((hdr[15] as c_int) << 8))),
        2 => Some((
            (hdr[8] as c_int) | ((hdr[9] as c_int) << 8) | ((hdr[10] as c_int) << 16) | ((hdr[11] as c_int) << 24),
            (hdr[12] as c_int) | ((hdr[13] as c_int) << 8) | ((hdr[14] as c_int) << 16) | ((hdr[15] as c_int) << 24),
        )),
        _ => None,
    }
}

/// A true upscale: larger in both directions, by the same factor.
pub fn hires_is_upscale(nw: c_int, nh: c_int, w: c_int, h: c_int) -> bool {
    !(nw <= 0 || nh <= 0 || w <= nw || h <= nh || w.wrapping_mul(nh) != h.wrapping_mul(nw))
}

/// A font's -hires.tga: 2x or 4x its atlas.
pub fn hires_font_ok(w: c_int, h: c_int, bw: c_int, bh: c_int) -> bool {
    (w == bw.wrapping_mul(2) && h == bh.wrapping_mul(2)) || (w == bw.wrapping_mul(4) && h == bh.wrapping_mul(4))
}

/// exp_bm_real_point's scaling of one coordinate: v * real / nominal.
pub fn hires_scale(v: c_int, real: c_int, nominal: c_int) -> c_int {
    if nominal == 0 {
        return 0;
    }
    v.wrapping_mul(real).wrapping_div(nominal)
}
