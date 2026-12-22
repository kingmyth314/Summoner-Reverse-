//! The screen trace in Rust (modern/screen_trace.cpp, format 4; the reference stays compiled as
//! cpp_modern_screen_trace_frame): one line per game frame with a hash of the interface's state, "D" lines with the
//! readable fields whenever it changed, and with ScreenTraceDraws the 2D draws of the widescreen wrappers. Same keys,
//! same file, same lines; under RustTraces=2 the file has ".rs" before the extension.
#![allow(static_mut_refs)]

use core::ffi::c_char;

use super::fields::*;
use super::out::{self, fold32, Fixed, Fnv, Sink, FNV_BASIS};
use super::sys::{self, Out};

const DRAWS_MAX: usize = 400;

#[derive(Clone, Copy)]
struct Draw {
    kind: u8,
    v: [i32; 10],
    nv: i32,
    f: [f32; 4],
    nf: i32,
    mode: u32,
    rgba: u32,
    text: [u8; 72],
    tn: usize,
}
const DRAW0: Draw = Draw { kind: 0, v: [0; 10], nv: 0, f: [0.0; 4], nf: 0, mode: 0, rgba: 0, text: [0; 72], tn: 0 };

struct Screen {
    on: i32, // -1: the keys not read yet
    save_times: i32,
    file: Out,
    every: i32,
    from: i32,
    to: i32,
    last: i32,
    before_epoch: i32,
    draws_skip: i32,
    epoch_seen: i32,
    epoch_frames: i32,
    prev_hash: u64,
    prev_draw_hash: u64,
    have_prev: bool,
    draws_on: bool,
    draws: [Draw; DRAWS_MAX],
    draw_count: i32,
    draw_hash: Fnv,
    fault: i32,
}

static mut S: Screen = Screen {
    on: -1,
    save_times: 0,
    file: Out::none(),
    every: 0,
    from: 0,
    to: 0,
    last: 0,
    before_epoch: 0,
    draws_skip: 0,
    epoch_seen: -1,
    epoch_frames: 0,
    prev_hash: 0,
    prev_draw_hash: 0,
    have_prev: false,
    draws_on: false,
    draws: [DRAW0; DRAWS_MAX],
    draw_count: 0,
    draw_hash: Fnv { h: FNV_BASIS },
    fault: 0,
};

// ---- the line writer ----
/// A chain of conversions into the file (`w(f).s(b"D ").d(frame)...`).
struct W<'a>(&'a mut Out);
impl<'a> W<'a> {
    #[inline]
    fn s(self, b: &[u8]) -> Self {
        self.0.put(b);
        self
    }
    #[inline]
    fn d(self, v: i32) -> Self {
        out::d(self.0, v as i64);
        self
    }
    #[inline]
    fn ll(self, v: i64) -> Self {
        out::d(self.0, v);
        self
    }
    /// %x
    #[inline]
    fn x(self, v: u32) -> Self {
        out::x(self.0, v as u64, 0);
        self
    }
    /// %08x
    #[inline]
    fn x8(self, v: u32) -> Self {
        out::x(self.0, v as u64, 8);
        self
    }
    /// %016llx
    #[inline]
    fn x16(self, v: u64) -> Self {
        out::x(self.0, v, 16);
        self
    }
    /// st_word(buf[cap], t, max): printable, no spaces, "~" when empty.
    unsafe fn word(self, t: *const u8, cap: usize, max: usize) -> Self {
        word(self.0, t, cap, max);
        self
    }
    fn nl(self) {
        self.0.put(b"\n");
    }
}
#[inline]
fn w(f: &mut Out) -> W<'_> {
    W(f)
}

unsafe fn word<O: Sink + ?Sized>(o: &mut O, t: *const u8, cap: usize, max: usize) {
    let mut b = [0u8; 0x140];
    let mut k = 0;
    if !t.is_null() {
        let mut j = 0;
        while *t.add(j) != 0 && j < max && k + 1 < cap {
            let c = *t.add(j);
            b[k] = if c <= b' ' || c >= 0x7f { b'_' } else { c };
            k += 1;
            j += 1;
        }
    }
    if k == 0 && k + 1 < cap {
        b[k] = b'~';
        k += 1;
    }
    o.put(&b[..k]);
}

/// bm_name: "-" out of range, "?" without a name.
unsafe fn bm_name(bm: i32) -> *const u8 {
    if bm < 0 || bm as i64 >= v(K_MAX_BITMAPS) {
        return b"-\0".as_ptr();
    }
    let n = sys::ta_bm_filename(bm) as *const u8;
    if n.is_null() {
        b"?\0".as_ptr()
    } else {
        n
    }
}

// ---- small readers ----
#[inline]
unsafe fn b01(i: usize) -> i32 {
    gt(i) as i32
}
/// A button record array global: record k.
#[inline]
unsafe fn button(i: usize, k: usize) -> *const u8 {
    rec(ga(i), S_BUTTON, k)
}

unsafe fn hash_buttons(x: &mut Fnv, i: usize, n: usize) {
    for k in 0..n {
        let b = button(i, k);
        x.i(ri(b, BT_FLAGS));
        x.s_max(bm_name(ri(b, BT_BITMAP)), 64);
        x.i(ri(b, BT_X));
        x.i(ri(b, BT_Y));
        x.i(ri(b, BT_W));
        x.i(ri(b, BT_H));
    }
}

unsafe fn dump_buttons(f: &mut Out, frame: i32, screen: i32, i: usize, n: usize) {
    for k in 0..n {
        let b = button(i, k);
        w(f).s(b"D ").d(frame).s(b" B").d(screen).s(b" ").d(k as i32).s(b" flags ").x(ri(b, BT_FLAGS) as u32)
            .s(b" bm ").word(bm_name(ri(b, BT_BITMAP)), 80, 64).s(b" rect ").d(ri(b, BT_X)).s(b",").d(ri(b, BT_Y))
            .s(b",").d(ri(b, BT_W)).s(b",").d(ri(b, BT_H)).nl();
    }
}

/// Comma-separated ints of an int array global (st_ints, one word).
unsafe fn ints(f: &mut Out, i: usize, n: usize) {
    for j in 0..n {
        if j != 0 {
            f.put(b",");
        }
        out::d(f, gai(i, j) as i64);
    }
}

/// Screen 13: one of the two conversation boxes (the scroll as its bits; the timer left out).
unsafe fn hash_box(x: &mut Fnv, b: *const u8) {
    x.i(ri(b, DB_X));
    x.i(ri(b, DB_Y));
    x.i(ri(b, DB_W));
    x.i(ri(b, DB_LINES));
    x.u32b(rb(b, DB_SCROLL));
    x.i(ri(b, DB_SCROLL_TARGET));
    x.i(ri(b, DB_TEXT_HEIGHT));
    x.i(ri(b, DB_FIRST));
    x.i(ri(b, DB_COUNT));
}

unsafe fn pickup_items() -> i32 {
    let c = gp(PU_CONTAINER);
    if c.is_null() {
        -1
    } else {
        ri(c, CO_NUM_ITEMS)
    }
}

unsafe fn shop_name() -> *const u8 {
    let s = gp(BS_SHOP);
    if !s.is_null() {
        let n = rp(s, SHK_NAME);
        if !n.is_null() {
            return n;
        }
    }
    b"-\0".as_ptr()
}

unsafe fn popup_item_name() -> *const u8 {
    let it = gp(IP_ITEM);
    if !it.is_null() {
        let ty = rp(it, II_TYPE);
        if !ty.is_null() {
            let n = rp(ty, IT_NAME);
            if !n.is_null() {
                return n;
            }
        }
    }
    b"-\0".as_ptr()
}

/// A quest by its index into quest_table (never the pointer).
unsafe fn quest_index(i: usize) -> i32 {
    let q = gp(i);
    if q.is_null() {
        return -1;
    }
    ((q as isize - ga(G_QUEST_TABLE) as isize) / v(S_QUEST) as isize) as i32
}

unsafe fn tutorial_index() -> i32 {
    let t = gp(TU_CURRENT);
    if t.is_null() {
        return -1;
    }
    ((t as isize - ga(TU_ENTRIES) as isize) / v(S_TUTORIAL) as isize) as i32
}

unsafe fn saveload_rows() -> usize {
    let n = gi(SL_NUM_SAVES);
    (if n < 0 { 0 } else if n > 32 { 32 } else { n }) as usize
}

unsafe fn automap_labels() -> usize {
    let n = gi(AM_NUM_LABELS);
    let max = v(K_AUTOMAP_MAX_LABELS) as i32;
    (if n < 0 { 0 } else if n > max { max } else { n }) as usize
}

unsafe fn status_rows() -> usize {
    let n = gi(ST_NUM_SKILLS);
    (if n < 0 { 0 } else if n > 35 { 35 } else { n }) as usize
}

/// The credits text: the first credits_line_count strings of credits_lines, as one 32-bit fold of its own FNV hash.
unsafe fn credits_text_hash() -> i32 {
    let mut x = Fnv::new();
    let base = gp(CR_LINES);
    let end = if base.is_null() { base } else { base.add(0x2000) };
    let mut p = base as *const u8;
    let count = gi(CR_LINE_COUNT);
    let mut k = 0;
    while !p.is_null() && k < count && p < end {
        let room = end as usize - p as usize;
        let mut n = 0;
        while n < room && *p.add(n) != 0 {
            n += 1;
        }
        x.i(n as i32);
        x.raw(p, n);
        p = p.add(n + 1);
        k += 1;
    }
    fold32(x.h) as i32
}

unsafe fn hash_options(x: &mut Fnv, o: *const u8) {
    x.u32b(rb(o, SO_SFX));
    x.u32b(rb(o, SO_MUSIC));
    for i in [SO_EAX, SO_INVERT, SO_U0A, SO_U0B, SO_COMBAT, SO_SOLO, SO_DCAM, SO_D14, SO_D18, SO_TEX, SO_LMOFF, SO_C21,
              SO_D24, SO_FOG, SO_AA] {
        x.i(ri(o, i));
    }
    x.u32b(rb(o, SO_GAMMA));
    x.i(ri(o, SO_C34));
    x.u32b(rb(o, SO_CAMSPEED));
    x.i(ri(o, SO_C3C));
}

unsafe fn wm_location(k: usize) -> *const u8 {
    rec(ga(WM_LOCATIONS), S_WM_LOCATION, k)
}

unsafe fn hash_worldmap(x: &mut Fnv) {
    x.i(0x4d0);
    x.u32b(gb(WM_CENTER_X));
    x.u32b(gb(WM_CENTER_Y));
    x.i(b01(WM_SHOW));
    x.s_max(bm_name(gi(WM_OVERLAY_BM)), 64);
    for k in 0..v(K_WORLDMAP_LOCATIONS) as usize {
        let l = wm_location(k);
        x.i(ri(l, WL_FLAGS));
        x.i(!rp(l, WL_NAV).is_null() as i32);
        for i in [WL_SCALE, WL_ANGLE, WL_X, WL_Y, WL_LABEL_X, WL_LABEL_Y] {
            x.u32b(rb(l, i));
        }
        x.i(ri(l, WL_LABEL_W));
        x.i(ri(l, WL_LABEL_H));
        let n = rp(l, WL_NAME);
        x.s_max(if n.is_null() { b"\0".as_ptr() } else { n }, 64);
    }
}

unsafe fn dump_worldmap(f: &mut Out, frame: i32) {
    w(f).s(b"D ").d(frame).s(b" WM center ").x8(gb(WM_CENTER_X)).s(b",").x8(gb(WM_CENTER_Y)).s(b" show ")
        .d(b01(WM_SHOW)).nl();
    for k in 0..v(K_WORLDMAP_LOCATIONS) as usize {
        let l = wm_location(k);
        w(f).s(b"D ").d(frame).s(b" WL ").d(k as i32).s(b" flags ").x(ri(l, WL_FLAGS) as u32).s(b" nav ")
            .d(!rp(l, WL_NAV).is_null() as i32).s(b" scale ").x8(rb(l, WL_SCALE)).s(b" angle ").x8(rb(l, WL_ANGLE))
            .s(b" at ").x8(rb(l, WL_X)).s(b",").x8(rb(l, WL_Y)).s(b" label ").x8(rb(l, WL_LABEL_X)).s(b",")
            .x8(rb(l, WL_LABEL_Y)).s(b",").d(ri(l, WL_LABEL_W)).s(b",").d(ri(l, WL_LABEL_H)).s(b" name ")
            .word(rp(l, WL_NAME), 80, 64).nl();
    }
}

unsafe fn screen_hash(x: &mut Fnv) {
    match gi(G_SCREEN) {
        3 => {
            for i in [AM_MOUSE_MODE, AM_PRESSED, AM_SCROLL_X, AM_SCROLL_Y, AM_SAVED_X, AM_SAVED_Y, AM_LAYER, AM_LAYER_W,
                      AM_LAYER_H] {
                x.i(gi(i));
            }
            x.i(b01(AM_CENTERED));
            x.i(b01(AM_ON_PLAYER_LAYER));
            x.u32b(gb(AM_SCALE_X));
            x.u32b(gb(AM_SCALE_Y));
            x.i(gi(AM_SELECTED));
            x.i(gi(AM_HOVER));
            x.i(gi(AM_EDIT_MODE));
            x.i(b01(AM_EDITING));
            x.s_max(ga(AM_TEXT), size(AM_TEXT));
            x.i(b01(AM_CURSOR));
            for i in [AM_DRAG_MX, AM_DRAG_MY, AM_DRAG_SX, AM_DRAG_SY] {
                x.i(gi(i));
            }
            x.i(b01(AM_MAP_MASK));
            x.i(b01(AM_MAP_GRID));
            x.i(b01(AM_SHOW_COORDS));
            for i in [AM_LABEL_W, AM_LABEL_H, AM_BOX_X, AM_BOX_Y] {
                x.i(gi(i));
            }
            let n = automap_labels();
            x.i(n as i32);
            for k in 0..n {
                let l = rec(ga(AM_LABELS), S_AM_LABEL, k);
                x.i(ri(l, AL_TYPE));
                x.u32b(rb(l, AL_X));
                x.u32b(rb(l, AL_Z));
                x.i(ri(l, AL_LAYER));
                x.s_max(at(l, AL_TEXT), size(AL_TEXT));
                x.i(gai(AM_SCREEN_POS, k * 2));
                x.i(gai(AM_SCREEN_POS, k * 2 + 1));
            }
            hash_buttons(x, AM_BUTTONS, 9);
        }
        8 => {
            x.i(b01(SL_SAVE_MODE));
            x.i(gi(SL_FLAGS));
            for i in [SL_MOUSE_MODE, SL_PRESSED, SL_SCROLL, SL_SELECTED, SL_HOVER, SL_NUM_SAVES] {
                x.i(gi(i));
            }
            x.i(b01(SL_EDITING));
            x.i(b01(SL_LIST_PRESSED));
            x.i(b01(SL_SB_VISIBLE));
            x.i(b01(SL_CURSOR));
            for i in [SL_THUMB_X, SL_THUMB_Y, SL_THUMB_W, SL_THUMB_H] {
                x.i(gi(i));
            }
            x.i((gi(SL_THUMB_BM) >= 0) as i32);
            x.s_max(ga(SL_INPUT), size(SL_INPUT));
            for k in 0..saveload_rows() {
                let e = rec(ga(SL_ENTRIES), S_SL_ENTRY, k);
                x.s_max(at(e, SE_FILENAME), size(SE_FILENAME));
                x.i(ri(e, SE_LEVEL));
                x.i(ri(e, SE_SCRIPT));
                x.u32b(rb(e, SE_LEVEL_TIME));
                x.s_max(at(e, SE_NAME), size(SE_NAME));
                if ri(e, SE_LEVEL) == -1 || S.save_times != 0 {
                    x.raw(at(e, SE_TIME), size(SE_TIME));
                }
            }
            hash_buttons(x, SL_BUTTONS, 23);
        }
        10 => {
            x.i(gi(JO_MOUSE_MODE));
            x.i(gi(JO_PRESSED));
            x.i(gi(JO_DRAG_INDEX));
            x.i(quest_index(JO_SELECTED));
            x.i(quest_index(JO_HOVER));
            for i in [JO_DESC_FIRST, JO_DESC_COUNT, JO_DSB_X, JO_DSB_Y, JO_DSB_W, JO_DSB_H] {
                x.i(gi(i));
            }
            x.i(b01(JO_DSB_VISIBLE));
            x.i(gi(JO_LEAVE));
            for k in 0..2 {
                x.i(gai(JO_LIST_COUNT, k));
                x.i(gai(JO_LIST_SCROLL, k));
                x.i(gat(JO_LIST_SB_VISIBLE, k) as i32);
                x.i(gai(JO_THUMB_POS, k * 2));
                x.i(gai(JO_THUMB_POS, k * 2 + 1));
                x.i(gai(JO_LIST_SB_SIZE, k * 2));
                x.i(gai(JO_LIST_SB_SIZE, k * 2 + 1));
            }
            hash_buttons(x, JO_BUTTONS, 19);
        }
        12 => {
            x.i(gi(OP_FLAGS));
            x.i(gi(OP_MOUSE_MODE));
            x.i(gi(OP_PRESSED));
            hash_options(x, ga(OP_EDIT));
            hash_options(x, ga(OP_APPLIED));
            x.i(gi(OP_PXO_FLAGS));
            x.u32b(gb(OP_GAMMA));
            hash_buttons(x, OP_BUTTONS, 75);
        }
        20 => {
            x.i(gi(AS_PAUSED));
            x.i(gi(AS_MOUSE_MODE));
            x.i(gi(AS_PRESSED));
            x.i(gi(AS_SCROLL));
            x.i(gi(AS_LINES));
            x.i(b01(AS_SB_VISIBLE));
            for i in [AS_SB_X, AS_SB_Y, AS_SB_W, AS_SB_H] {
                x.i(gi(i));
            }
            x.s_max(ga(AS_TEXT), size(AS_TEXT));
            hash_buttons(x, AS_BUTTONS, 7);
        }
        21 => {
            x.u32b(gb(CR_SCROLL_Y));
            x.i(gi(CR_LINE_COUNT));
            x.i(gi(CR_LEFT_ALIGN));
            x.i(sys::ta_credits_timer_valid());
            x.s_max(bm_name(gi(CR_BKGRND_BM)), 64);
            x.i(credits_text_hash());
        }
        1 => {
            for i in [IN_MOUSE_MODE, IN_PRESSED, IN_SELECTED_ROW, IN_SCROLL, IN_ROW_COUNT] {
                x.i(gi(i));
            }
            x.i(b01(IN_OPEN_MODE));
            x.i(gi(IN_PAUSED));
            x.i(b01(IN_LIST_ROW));
            x.i(b01(IN_SB_VISIBLE));
            for i in [IN_SB_X, IN_SB_Y, IN_SB_W, IN_SB_H, IN_ACTION_COUNT] {
                x.i(gi(i));
            }
            for k in 0..5 {
                x.i(gai(IN_ACTIONS, k));
                x.i(gat(IN_ACTION_ENABLED, k) as i32);
            }
            hash_buttons(x, IN_BUTTONS, 45);
        }
        2 => {
            for i in [ST_MOUSE_MODE, ST_PRESSED, ST_FLAGS, ST_SCROLL, ST_NUM_SKILLS, ST_HOVER, ST_DIRTY,
                      ST_PENDING_SCREEN] {
                x.i(gi(i));
            }
            x.i(b01(ST_SB_SHOWN));
            x.i(b01(ST_SB_SIDE));
            x.i(b01(ST_SB_PRESSED));
            x.i(b01(ST_SCROLLBAR));
            for i in [ST_THUMB_X, ST_THUMB_Y, ST_THUMB_W, ST_THUMB_H] {
                x.i(gi(i));
            }
            hash_buttons(x, ST_BUTTONS, 21);
            for k in 0..status_rows() {
                let r = rec(ga(ST_ENTRIES), S_STATUS_ENTRY, k);
                x.i(rt(r, SSE_CHAIN) as i32);
                x.i(ri(r, SSE_SKILL));
                x.i(ri(r, SSE_BASE));
                x.i(ri(r, SSE_LEVEL));
                x.i(ri(r, SSE_PENDING));
            }
        }
        4 => {
            for i in [PU_MOUSE_MODE, PU_PRESSED, PU_FLAGS, PU_SCROLL, PU_HOVER] {
                x.i(gi(i));
            }
            x.i(b01(PU_LIST_PRESSED));
            x.i(b01(PU_SB_VISIBLE));
            for i in [PU_THUMB_X, PU_THUMB_Y, PU_THUMB_W, PU_THUMB_H] {
                x.i(gi(i));
            }
            x.i(pickup_items());
            for k in 0..16 {
                x.i(gat(PU_SELECTED, k) as i32);
            }
            hash_buttons(x, PU_BUTTONS, 9);
        }
        5 => {
            for i in [SP_PAGE, SP_MOUSE_MODE, SP_PRESSED, SP_HOVER] {
                x.i(gi(i));
            }
            x.i(b01(SP_POPUP_PENDING));
            x.i(gi(SP_LIST_COUNT));
            for k in 0..7 {
                x.i(gai(SP_LIST, k));
            }
            hash_buttons(x, SP_BUTTONS, 49);
        }
        6 => {
            for i in [SK_PAGE, SK_MOUSE_MODE, SK_PRESSED, SK_HOVER] {
                x.i(gi(i));
            }
            x.i(b01(SK_POPUP_PENDING));
            x.i(gi(SK_LIST_COUNT));
            for k in 0..7 {
                x.i(gai(SK_LIST, k));
            }
            x.i(gi(SK_GROUP_COUNT));
            for k in 0..7 {
                x.i(gai(SK_GROUPS, k));
            }
            x.i(gi(SK_POPUP_COUNT));
            for k in 0..16 {
                x.i(gai(SK_POPUP_FLAGS, k));
                x.i(gat(SK_POPUP_ENABLED, k) as i32);
                let s = gap(SK_POPUP_SKILLS, k);
                x.s_max(if s.is_null() { b"\0".as_ptr() } else { s }, 64);
            }
            hash_buttons(x, SK_BUTTONS, 49);
        }
        7 => {
            for i in [BS_MODE, BS_SCROLL, BS_SELECTED, BS_HOVER, BS_ROW_COUNT, BS_LIST_COUNT, BS_MOUSE_MODE, BS_PRESSED,
                      BS_PAUSED] {
                x.i(gi(i));
            }
            x.i(b01(BS_SB_VISIBLE));
            for i in [BS_SB_X, BS_SB_Y, BS_SB_W, BS_SB_H] {
                x.i(gi(i));
            }
            x.s_max(shop_name(), 64);
            hash_buttons(x, BS_BUTTONS, 40);
        }
        13 => {
            x.i(gi(DG_MODE));
            x.i(b01(DG_BUILT));
            x.i(gi(DG_SELECTED));
            x.s_max(ga(DG_TITLE), 64);
            hash_buttons(x, DG_BUTTONS, 2);
            let tb = ga(DG_TEXT_BOX);
            hash_box(x, tb);
            let (first, count) = (ri(tb, DB_FIRST), ri(tb, DB_COUNT));
            let mut k = 0;
            while k < count && k < 64 {
                let l = rec(ga(DG_LINES), S_DLINE, ((first + k) % 64) as isize as usize);
                x.i(ri(l, DL_TOP));
                x.i(ri(l, DL_HEIGHT));
                x.i(ri(l, DL_KIND));
                x.s_max(rs(l, DL_TEXT), 0x400);
                k += 1;
            }
            let pb = ga(DG_TOPIC_BOX);
            hash_box(x, pb);
            let (first, count) = (ri(pb, DB_FIRST), ri(pb, DB_COUNT));
            let mut k = 0;
            while k < count && k < 64 {
                let e = rec(ga(DG_ENTRIES), S_DTOPIC, ((first + k) % 64) as isize as usize);
                x.i(ri(e, DT_TOP));
                x.i(ri(e, DT_HEIGHT));
                x.i(ri(e, DT_STATE));
                let t = rp(e, DT_TOPIC);
                x.s_max(if t.is_null() { core::ptr::null() } else { rs(t, TOPIC_TEXT) }, 0x400);
                k += 1;
            }
        }
        14 => {
            x.i(gi(MM_MOUSE_MODE));
            x.i(gi(MM_PRESSED));
            hash_buttons(x, MM_BUTTONS, 13);
        }
        9 => {
            x.i(gi(PM_MOUSE_MODE));
            x.i(gi(PM_PRESSED));
            x.i(gi(PM_FLAGS));
            hash_buttons(x, PM_BUTTONS, 9);
        }
        22 => {
            x.i(gi(HP_PAGE));
            x.i(gi(HP_PAUSED));
            x.s_max(bm_name(gi(HP_BKGRND_BM)), 64);
        }
        _ => {}
    }
    if gt(IP_VISIBLE) {
        x.i(0x1f0);
        for i in [IP_MOUSE_MODE, IP_PRESSED, IP_SCROLL, IP_LINES, IP_SOURCE] {
            x.i(gi(i));
        }
        x.i(b01(IP_SB_VISIBLE));
        for i in [IP_SB_X, IP_SB_Y, IP_SB_W, IP_SB_H] {
            x.i(gi(i));
        }
        x.s_max(popup_item_name(), 64);
        hash_buttons(x, IP_BUTTONS, 7);
    }
    let tc = gp(TU_CURRENT);
    if !tc.is_null() {
        x.i(0x7c0);
        x.i(tutorial_index());
        x.i(gi(TU_PAGE));
        x.i(b01(TU_WAS_PAUSED));
        x.i(b01(TU_IGNORE));
        x.i(ri(tc, TE_X));
        x.i(ri(tc, TE_Y));
        x.i(ri(tc, TE_W));
    }
    if gi(G_CUR_LEVEL_INDEX) == 4 {
        hash_worldmap(x);
    }
}

unsafe fn dump_options(f: &mut Out, frame: i32, kind: &[u8], o: *const u8) {
    w(f).s(b"D ").d(frame).s(b" ").s(kind).s(b" sfx ").x8(rb(o, SO_SFX)).s(b" music ").x8(rb(o, SO_MUSIC))
        .s(b" eax ").d(ri(o, SO_EAX)).s(b" invert ").d(ri(o, SO_INVERT)).s(b" u0a ").d(ri(o, SO_U0A)).s(b" u0b ")
        .d(ri(o, SO_U0B)).s(b" combat ").d(ri(o, SO_COMBAT)).s(b" solo ").d(ri(o, SO_SOLO)).s(b" dcam ")
        .d(ri(o, SO_DCAM)).s(b" d14 ").d(ri(o, SO_D14)).s(b" d18 ").d(ri(o, SO_D18)).s(b" tex ").d(ri(o, SO_TEX))
        .s(b" lmoff ").d(ri(o, SO_LMOFF)).s(b" c21 ").d(ri(o, SO_C21)).s(b" d24 ").d(ri(o, SO_D24)).s(b" fog ")
        .d(ri(o, SO_FOG)).s(b" aa ").d(ri(o, SO_AA)).s(b" gamma ").x8(rb(o, SO_GAMMA)).s(b" c34 ").d(ri(o, SO_C34))
        .s(b" camspeed ").x8(rb(o, SO_CAMSPEED)).s(b" c3c ").d(ri(o, SO_C3C)).nl();
}

unsafe fn screen_dump(f: &mut Out, frame: i32) {
    match gi(G_SCREEN) {
        3 => {
            w(f).s(b"D ").d(frame).s(b" S3 mode ").d(gi(AM_MOUSE_MODE)).s(b" pressed ").d(gi(AM_PRESSED))
                .s(b" scroll ").d(gi(AM_SCROLL_X)).s(b",").d(gi(AM_SCROLL_Y)).s(b" saved ").d(gi(AM_SAVED_X)).s(b",")
                .d(gi(AM_SAVED_Y)).s(b" layer ").d(gi(AM_LAYER)).s(b" size ").d(gi(AM_LAYER_W)).s(b",")
                .d(gi(AM_LAYER_H)).s(b" centered ").d(b01(AM_CENTERED)).s(b" onlayer ").d(b01(AM_ON_PLAYER_LAYER))
                .s(b" scale ").x8(gb(AM_SCALE_X)).s(b",").x8(gb(AM_SCALE_Y)).s(b" sel ").d(gi(AM_SELECTED))
                .s(b" hover ").d(gi(AM_HOVER)).s(b" editmode ").d(gi(AM_EDIT_MODE)).s(b" editing ")
                .d(b01(AM_EDITING)).s(b" cursor ").d(b01(AM_CURSOR)).s(b" drag ").d(gi(AM_DRAG_MX)).s(b",")
                .d(gi(AM_DRAG_MY)).s(b",").d(gi(AM_DRAG_SX)).s(b",").d(gi(AM_DRAG_SY)).s(b" flags ")
                .d(b01(AM_MAP_MASK)).d(b01(AM_MAP_GRID)).d(b01(AM_SHOW_COORDS)).s(b" labelbox ").d(gi(AM_BOX_X))
                .s(b",").d(gi(AM_BOX_Y)).s(b",").d(gi(AM_LABEL_W)).s(b",").d(gi(AM_LABEL_H)).s(b" labels ")
                .d(gi(AM_NUM_LABELS)).s(b" text ").word(ga(AM_TEXT), 0x140, size(AM_TEXT)).nl();
            for k in 0..automap_labels() {
                let l = rec(ga(AM_LABELS), S_AM_LABEL, k);
                w(f).s(b"D ").d(frame).s(b" L3 ").d(k as i32).s(b" type ").d(ri(l, AL_TYPE)).s(b" at ")
                    .x8(rb(l, AL_X)).s(b",").x8(rb(l, AL_Z)).s(b" layer ").d(ri(l, AL_LAYER)).s(b" screen ")
                    .d(gai(AM_SCREEN_POS, k * 2)).s(b",").d(gai(AM_SCREEN_POS, k * 2 + 1)).s(b" text ")
                    .word(at(l, AL_TEXT), 0x140, size(AL_TEXT)).nl();
            }
            dump_buttons(f, frame, 3, AM_BUTTONS, 9);
        }
        8 => {
            w(f).s(b"D ").d(frame).s(b" S8 save ").d(b01(SL_SAVE_MODE)).s(b" flags ").x(gi(SL_FLAGS) as u32)
                .s(b" mode ").d(gi(SL_MOUSE_MODE)).s(b" pressed ").d(gi(SL_PRESSED)).s(b" scroll ").d(gi(SL_SCROLL))
                .s(b" sel ").d(gi(SL_SELECTED)).s(b" hover ").d(gi(SL_HOVER)).s(b" n ").d(gi(SL_NUM_SAVES))
                .s(b" editing ").d(b01(SL_EDITING)).s(b" listp ").d(b01(SL_LIST_PRESSED)).s(b" sb ")
                .d(b01(SL_SB_VISIBLE)).s(b" cursor ").d(b01(SL_CURSOR)).s(b" thumb ").d(gi(SL_THUMB_X)).s(b",")
                .d(gi(SL_THUMB_Y)).s(b",").d(gi(SL_THUMB_W)).s(b",").d(gi(SL_THUMB_H)).s(b" pic ")
                .d((gi(SL_THUMB_BM) >= 0) as i32).s(b" input ").word(ga(SL_INPUT), 0x110, size(SL_INPUT)).nl();
            for k in 0..saveload_rows() {
                let e = rec(ga(SL_ENTRIES), S_SL_ENTRY, k);
                let t = load(at(e, SE_TIME), SE_TIME);
                w(f).s(b"D ").d(frame).s(b" R8 ").d(k as i32).s(b" file ").word(at(e, SE_FILENAME), 0x30, size(SE_FILENAME))
                    .s(b" level ").d(ri(e, SE_LEVEL)).s(b" script ").d(ri(e, SE_SCRIPT)).s(b" ltime ")
                    .x8(rb(e, SE_LEVEL_TIME)).s(b" t ").ll(t).s(b" name ").word(at(e, SE_NAME), 0x110, size(SE_NAME))
                    .nl();
            }
            dump_buttons(f, frame, 8, SL_BUTTONS, 23);
        }
        10 => {
            w(f).s(b"D ").d(frame).s(b" S10 mode ").d(gi(JO_MOUSE_MODE)).s(b" pressed ").d(gi(JO_PRESSED))
                .s(b" drag ").d(gi(JO_DRAG_INDEX)).s(b" quest ").d(quest_index(JO_SELECTED)).s(b" hover ")
                .d(quest_index(JO_HOVER)).s(b" desc ").d(gi(JO_DESC_FIRST)).s(b"/").d(gi(JO_DESC_COUNT))
                .s(b" dthumb ").d(gi(JO_DSB_X)).s(b",").d(gi(JO_DSB_Y)).s(b",").d(gi(JO_DSB_W)).s(b",")
                .d(gi(JO_DSB_H)).s(b" dsb ").d(b01(JO_DSB_VISIBLE)).s(b" leave ").x(gi(JO_LEAVE) as u32);
            for k in 0..2 {
                w(f).s(b" list").d(k as i32).s(b" ").d(gai(JO_LIST_COUNT, k)).s(b"/").d(gai(JO_LIST_SCROLL, k))
                    .s(b"/").d(gat(JO_LIST_SB_VISIBLE, k) as i32).s(b"/").d(gai(JO_THUMB_POS, k * 2)).s(b",")
                    .d(gai(JO_THUMB_POS, k * 2 + 1)).s(b",").d(gai(JO_LIST_SB_SIZE, k * 2)).s(b",")
                    .d(gai(JO_LIST_SB_SIZE, k * 2 + 1));
            }
            f.put(b"\n");
            dump_buttons(f, frame, 10, JO_BUTTONS, 19);
        }
        12 => {
            w(f).s(b"D ").d(frame).s(b" S12 flags ").x(gi(OP_FLAGS) as u32).s(b" mode ").d(gi(OP_MOUSE_MODE))
                .s(b" pressed ").d(gi(OP_PRESSED)).s(b" pxo ").x(gi(OP_PXO_FLAGS) as u32).s(b" gamma ")
                .x8(gb(OP_GAMMA)).nl();
            dump_options(f, frame, b"O12", ga(OP_EDIT));
            dump_options(f, frame, b"C12", ga(OP_APPLIED));
            dump_buttons(f, frame, 12, OP_BUTTONS, 75);
        }
        20 => {
            w(f).s(b"D ").d(frame).s(b" S20 paused ").x(gi(AS_PAUSED) as u32).s(b" mode ").d(gi(AS_MOUSE_MODE))
                .s(b" pressed ").d(gi(AS_PRESSED)).s(b" scroll ").d(gi(AS_SCROLL)).s(b" lines ").d(gi(AS_LINES))
                .s(b" sb ").d(b01(AS_SB_VISIBLE)).s(b" thumb ").d(gi(AS_SB_X)).s(b",").d(gi(AS_SB_Y)).s(b",")
                .d(gi(AS_SB_W)).s(b",").d(gi(AS_SB_H)).s(b" text ").word(ga(AS_TEXT), 0x110, size(AS_TEXT)).nl();
            dump_buttons(f, frame, 20, AS_BUTTONS, 7);
        }
        21 => {
            w(f).s(b"D ").d(frame).s(b" S21 y ").x8(gb(CR_SCROLL_Y)).s(b" lines ").d(gi(CR_LINE_COUNT)).s(b" left ")
                .d(gi(CR_LEFT_ALIGN)).s(b" timer ").d(sys::ta_credits_timer_valid()).s(b" bm ")
                .word(bm_name(gi(CR_BKGRND_BM)), 80, 64).s(b" text ").x8(credits_text_hash() as u32).nl();
        }
        1 => {
            w(f).s(b"D ").d(frame).s(b" S1 mode ").d(gi(IN_MOUSE_MODE)).s(b" pressed ").d(gi(IN_PRESSED)).s(b" row ")
                .d(gi(IN_SELECTED_ROW)).s(b" scroll ").d(gi(IN_SCROLL)).s(b" rows ").d(gi(IN_ROW_COUNT)).s(b" open ")
                .d(b01(IN_OPEN_MODE)).s(b" paused ").x(gi(IN_PAUSED) as u32).s(b" list ").d(b01(IN_LIST_ROW))
                .s(b" sb ").d(b01(IN_SB_VISIBLE)).s(b" rect ").d(gi(IN_SB_X)).s(b",").d(gi(IN_SB_Y)).s(b",")
                .d(gi(IN_SB_W)).s(b",").d(gi(IN_SB_H)).s(b" actions ").d(gi(IN_ACTION_COUNT));
            for k in 0..5 {
                w(f).s(b" a").d(k as i32).s(b" ").d(gai(IN_ACTIONS, k)).s(b"/").d(gat(IN_ACTION_ENABLED, k) as i32);
            }
            f.put(b"\n");
            dump_buttons(f, frame, 1, IN_BUTTONS, 45);
        }
        2 => {
            w(f).s(b"D ").d(frame).s(b" S2 mode ").d(gi(ST_MOUSE_MODE)).s(b" pressed ").d(gi(ST_PRESSED))
                .s(b" flags ").x(gi(ST_FLAGS) as u32).s(b" scroll ").d(gi(ST_SCROLL)).s(b" n ").d(gi(ST_NUM_SKILLS))
                .s(b" hover ").d(gi(ST_HOVER)).s(b" dirty ").d(gi(ST_DIRTY)).s(b" pending ").d(gi(ST_PENDING_SCREEN))
                .s(b" shown ").d(b01(ST_SB_SHOWN)).s(b" side ").d(b01(ST_SB_SIDE)).s(b" bpress ")
                .d(b01(ST_SB_PRESSED)).s(b" sb ").d(b01(ST_SCROLLBAR)).s(b" thumb ").d(gi(ST_THUMB_X)).s(b",")
                .d(gi(ST_THUMB_Y)).s(b",").d(gi(ST_THUMB_W)).s(b",").d(gi(ST_THUMB_H)).nl();
            dump_buttons(f, frame, 2, ST_BUTTONS, 21);
            w(f).s(b"D ").d(frame).s(b" R2");
            for k in 0..status_rows() {
                let r = rec(ga(ST_ENTRIES), S_STATUS_ENTRY, k);
                w(f).s(b" r").d(k as i32).s(b" ").d(rt(r, SSE_CHAIN) as i32).s(b",").d(ri(r, SSE_SKILL)).s(b",")
                    .d(ri(r, SSE_BASE)).s(b",").d(ri(r, SSE_LEVEL)).s(b",").d(ri(r, SSE_PENDING));
            }
            f.put(b"\n");
        }
        4 => {
            let mut sel = [0u8; 16];
            for k in 0..16 {
                sel[k] = if gat(PU_SELECTED, k) { b'1' } else { b'0' };
            }
            w(f).s(b"D ").d(frame).s(b" S4 mode ").d(gi(PU_MOUSE_MODE)).s(b" pressed ").d(gi(PU_PRESSED))
                .s(b" flags ").x(gi(PU_FLAGS) as u32).s(b" scroll ").d(gi(PU_SCROLL)).s(b" hover ").d(gi(PU_HOVER))
                .s(b" listp ").d(b01(PU_LIST_PRESSED)).s(b" sb ").d(b01(PU_SB_VISIBLE)).s(b" thumb ")
                .d(gi(PU_THUMB_X)).s(b",").d(gi(PU_THUMB_Y)).s(b",").d(gi(PU_THUMB_W)).s(b",").d(gi(PU_THUMB_H))
                .s(b" items ").d(pickup_items()).s(b" sel ").s(&sel).nl();
            dump_buttons(f, frame, 4, PU_BUTTONS, 9);
        }
        5 => {
            w(f).s(b"D ").d(frame).s(b" S5 page ").d(gi(SP_PAGE)).s(b" mode ").d(gi(SP_MOUSE_MODE)).s(b" pressed ")
                .d(gi(SP_PRESSED)).s(b" hover ").d(gi(SP_HOVER)).s(b" pending ").d(b01(SP_POPUP_PENDING))
                .s(b" list ").d(gi(SP_LIST_COUNT)).s(b" rows ");
            ints(f, SP_LIST, 7);
            f.put(b"\n");
            dump_buttons(f, frame, 5, SP_BUTTONS, 49);
        }
        6 => {
            w(f).s(b"D ").d(frame).s(b" S6 page ").d(gi(SK_PAGE)).s(b" mode ").d(gi(SK_MOUSE_MODE)).s(b" pressed ")
                .d(gi(SK_PRESSED)).s(b" hover ").d(gi(SK_HOVER)).s(b" pending ").d(b01(SK_POPUP_PENDING))
                .s(b" list ").d(gi(SK_LIST_COUNT)).s(b" rows ");
            ints(f, SK_LIST, 7);
            w(f).s(b" groups ").d(gi(SK_GROUP_COUNT)).s(b" grows ");
            ints(f, SK_GROUPS, 7);
            w(f).s(b" popup ").d(gi(SK_POPUP_COUNT));
            for k in 0..16 {
                w(f).s(b" p").d(k as i32).s(b" ").x(gai(SK_POPUP_FLAGS, k) as u32).s(b"/")
                    .d(gat(SK_POPUP_ENABLED, k) as i32).s(b"/").word(gap(SK_POPUP_SKILLS, k), 80, 64);
            }
            f.put(b"\n");
            dump_buttons(f, frame, 6, SK_BUTTONS, 49);
        }
        7 => {
            w(f).s(b"D ").d(frame).s(b" S7 mode ").d(gi(BS_MODE)).s(b" scroll ").d(gi(BS_SCROLL)).s(b" sel ")
                .d(gi(BS_SELECTED)).s(b" hover ").d(gi(BS_HOVER)).s(b" rows ").d(gi(BS_ROW_COUNT)).s(b" list ")
                .d(gi(BS_LIST_COUNT)).s(b" mmode ").d(gi(BS_MOUSE_MODE)).s(b" pressed ").d(gi(BS_PRESSED))
                .s(b" paused ").x(gi(BS_PAUSED) as u32).s(b" sb ").d(b01(BS_SB_VISIBLE)).s(b" rect ").d(gi(BS_SB_X))
                .s(b",").d(gi(BS_SB_Y)).s(b",").d(gi(BS_SB_W)).s(b",").d(gi(BS_SB_H)).s(b" shop ")
                .word(shop_name(), 80, 64).nl();
            dump_buttons(f, frame, 7, BS_BUTTONS, 40);
        }
        13 => {
            w(f).s(b"D ").d(frame).s(b" S13 mode ").d(gi(DG_MODE)).s(b" built ").d(b01(DG_BUILT)).s(b" sel ")
                .d(gi(DG_SELECTED)).s(b" title ").word(ga(DG_TITLE), 80, 64).nl();
            dump_buttons(f, frame, 13, DG_BUTTONS, 2);
            let bx = [ga(DG_TEXT_BOX) as *const u8, ga(DG_TOPIC_BOX) as *const u8];
            for (k, &b) in bx.iter().enumerate() {
                w(f).s(b"D ").d(frame).s(b" X13 ").d(k as i32).s(b" rect ").d(ri(b, DB_X)).s(b",").d(ri(b, DB_Y))
                    .s(b",").d(ri(b, DB_W)).s(b",").d(ri(b, DB_LINES)).s(b" scroll ").x8(rb(b, DB_SCROLL))
                    .s(b" target ").d(ri(b, DB_SCROLL_TARGET)).s(b" height ").d(ri(b, DB_TEXT_HEIGHT)).s(b" first ")
                    .d(ri(b, DB_FIRST)).s(b" count ").d(ri(b, DB_COUNT)).nl();
            }
            let pb = ga(DG_TOPIC_BOX);
            let (first, count) = (ri(pb, DB_FIRST), ri(pb, DB_COUNT));
            let mut k = 0;
            while k < count && k < 64 {
                let e = rec(ga(DG_ENTRIES), S_DTOPIC, ((first + k) % 64) as isize as usize);
                w(f).s(b"D ").d(frame).s(b" E13 ").d(k).s(b" top ").d(ri(e, DT_TOP)).s(b" h ").d(ri(e, DT_HEIGHT))
                    .s(b" state ").d(ri(e, DT_STATE)).nl();
                k += 1;
            }
        }
        14 => {
            w(f).s(b"D ").d(frame).s(b" S14 mode ").d(gi(MM_MOUSE_MODE)).s(b" pressed ").d(gi(MM_PRESSED)).nl();
            dump_buttons(f, frame, 14, MM_BUTTONS, 13);
        }
        9 => {
            w(f).s(b"D ").d(frame).s(b" S9 mode ").d(gi(PM_MOUSE_MODE)).s(b" pressed ").d(gi(PM_PRESSED))
                .s(b" flags ").x(gi(PM_FLAGS) as u32).nl();
            dump_buttons(f, frame, 9, PM_BUTTONS, 9);
        }
        22 => {
            w(f).s(b"D ").d(frame).s(b" S22 page ").d(gi(HP_PAGE)).s(b" paused ").x(gi(HP_PAUSED) as u32)
                .s(b" bm ").word(bm_name(gi(HP_BKGRND_BM)), 80, 64).nl();
        }
        _ => {}
    }
    if gt(IP_VISIBLE) {
        w(f).s(b"D ").d(frame).s(b" IP mode ").d(gi(IP_MOUSE_MODE)).s(b" pressed ").d(gi(IP_PRESSED)).s(b" scroll ")
            .d(gi(IP_SCROLL)).s(b" lines ").d(gi(IP_LINES)).s(b" source ").d(gi(IP_SOURCE)).s(b" sb ")
            .d(b01(IP_SB_VISIBLE)).s(b" rect ").d(gi(IP_SB_X)).s(b",").d(gi(IP_SB_Y)).s(b",").d(gi(IP_SB_W)).s(b",")
            .d(gi(IP_SB_H)).s(b" item ").word(popup_item_name(), 80, 64).nl();
        dump_buttons(f, frame, 101, IP_BUTTONS, 7);
    }
    let tc = gp(TU_CURRENT);
    if !tc.is_null() {
        w(f).s(b"D ").d(frame).s(b" T0 entry ").d(tutorial_index()).s(b" page ").d(gi(TU_PAGE)).s(b" paused ")
            .d(b01(TU_WAS_PAUSED)).s(b" ignore ").d(b01(TU_IGNORE)).s(b" box ").d(ri(tc, TE_X)).s(b",")
            .d(ri(tc, TE_Y)).s(b",").d(ri(tc, TE_W)).nl();
    }
    if gi(G_CUR_LEVEL_INDEX) == 4 {
        dump_worldmap(f, frame);
    }
}

// ---- every frame: the VSDK window list ----
unsafe fn gadget_index(win: *const u8, g: *const u8) -> i32 {
    if g.is_null() {
        return -1;
    }
    let sentinel = at(win, WI_GADGETS) as *const u8;
    let mut p = rp(sentinel, GD_WNEXT) as *const u8;
    let mut i = 0;
    while !p.is_null() && p != sentinel && i < 512 {
        if p == g {
            return i;
        }
        p = rp(p, GD_WNEXT);
        i += 1;
    }
    -2
}

unsafe fn hash_windows(x: &mut Fnv) {
    let sentinel = ga(G_WINDOW_SENTINEL) as *const u8;
    let mut n = 0;
    let mut win = rp(sentinel, WI_NEXT) as *const u8;
    while !win.is_null() && win != sentinel && n < 16 {
        for i in [WI_FLAGS, WI_GROUP, WI_X, WI_Y, WI_W, WI_H] {
            x.i(ri(win, i));
        }
        x.i(rt(win, WI_HIDDEN) as i32);
        x.i(rt(win, WI_DISABLED) as i32);
        x.i(rt(win, WI_REFRESH) as i32);
        x.s_max(bm_name(ri(win, WI_MASK_BM)), 64);
        x.s_max(bm_name(ri(win, WI_BACKGROUND_BM)), 64);
        x.i(gadget_index(win, rp(win, WI_SELECTED)));
        x.i(gadget_index(win, rp(win, WI_MOUSE_OVER)));
        win = rp(win, WI_NEXT);
        n += 1;
    }
    x.i(n);
}

unsafe fn dump_windows(f: &mut Out, frame: i32) {
    let sentinel = ga(G_WINDOW_SENTINEL) as *const u8;
    let mut n = 0;
    let mut win = rp(sentinel, WI_NEXT) as *const u8;
    while !win.is_null() && win != sentinel && n < 16 {
        w(f).s(b"D ").d(frame).s(b" WN ").d(n).s(b" flags ").x(ri(win, WI_FLAGS) as u32).s(b" group ")
            .d(ri(win, WI_GROUP)).s(b" rect ").d(ri(win, WI_X)).s(b",").d(ri(win, WI_Y)).s(b",").d(ri(win, WI_W))
            .s(b",").d(ri(win, WI_H)).s(b" hid ").d(rt(win, WI_HIDDEN) as i32).s(b" dis ")
            .d(rt(win, WI_DISABLED) as i32).s(b" refresh ").d(rt(win, WI_REFRESH) as i32).s(b" mask ")
            .word(bm_name(ri(win, WI_MASK_BM)), 80, 64).s(b" bg ").word(bm_name(ri(win, WI_BACKGROUND_BM)), 80, 64)
            .s(b" sel ").d(gadget_index(win, rp(win, WI_SELECTED))).s(b" over ")
            .d(gadget_index(win, rp(win, WI_MOUSE_OVER))).nl();
        win = rp(win, WI_NEXT);
        n += 1;
    }
}

// ---- every frame: the HUD ----
unsafe fn portrait(k: usize) -> *const u8 {
    rec(ga(HU_PORTRAITS), S_PORTRAIT, k)
}

unsafe fn hash_hud(x: &mut Fnv) {
    for i in [HU_MOUSE_MODE, HU_HOVER, HU_HOT_HOVER, HU_HOT_USED, HU_SELECTED, HU_COUNT, HU_CAMERA_MODE] {
        x.i(gi(i));
    }
    x.i(gb(HU_DRAG_FLAGS) as i32);
    for i in [HU_ICON_X, HU_ICON_Y, HU_ICON_W, HU_ICON_H, HU_TARGET_MODE] {
        x.i(gi(i));
    }
    x.u32b(gb(HU_PAUSE_ANIM));
    x.u32b(gb(HU_FLASH_ANIM));
    for i in [HU_T_HOT, HU_T_DEATH, HU_T_CAM_FORCED, HU_T_CAM_MODE] {
        x.i((gi(i) != -1) as i32);
    }
    for k in 0..5 {
        let p = portrait(k);
        x.i(ri(p, PS_STATE));
        x.i(ri(p, PS_SPECIES));
        x.i(!rp(p, PS_CHARACTER).is_null() as i32);
    }
    hash_buttons(x, HU_BUTTONS, 62);
}

unsafe fn dump_hud(f: &mut Out, frame: i32) {
    w(f).s(b"D ").d(frame).s(b" H0 mode ").d(gi(HU_MOUSE_MODE)).s(b" hover ").d(gi(HU_HOVER)).s(b" hot ")
        .d(gi(HU_HOT_HOVER)).s(b" used ").d(gi(HU_HOT_USED)).s(b" sel ").d(gi(HU_SELECTED)).s(b" count ")
        .d(gi(HU_COUNT)).s(b" cam ").d(gi(HU_CAMERA_MODE)).s(b" drag ").x(gb(HU_DRAG_FLAGS)).s(b" icon ")
        .d(gi(HU_ICON_X)).s(b",").d(gi(HU_ICON_Y)).s(b",").d(gi(HU_ICON_W)).s(b",").d(gi(HU_ICON_H)).s(b" target ")
        .d(gi(HU_TARGET_MODE)).s(b" anim ").x8(gb(HU_PAUSE_ANIM)).s(b" flash ").x8(gb(HU_FLASH_ANIM)).s(b" timers ")
        .d((gi(HU_T_HOT) != -1) as i32).d((gi(HU_T_DEATH) != -1) as i32).d((gi(HU_T_CAM_FORCED) != -1) as i32)
        .d((gi(HU_T_CAM_MODE) != -1) as i32).nl();
    for k in 0..5 {
        let p = portrait(k);
        w(f).s(b"D ").d(frame).s(b" P0 ").d(k as i32).s(b" state ").d(ri(p, PS_STATE)).s(b" species ")
            .d(ri(p, PS_SPECIES)).s(b" char ").d(!rp(p, PS_CHARACTER).is_null() as i32).nl();
    }
    dump_buttons(f, frame, 0, HU_BUTTONS, 62);
}

// ---- every frame: the interface core ----
unsafe fn choice_enabled(p: *const u8, k: usize) -> i32 {
    let en = rp(p, CP_ENABLED);
    if en.is_null() {
        -1
    } else {
        (*en.add(k) != 0) as i32
    }
}
unsafe fn choice_value(p: *const u8, k: usize) -> i32 {
    let vals = rp(p, CP_VALUES) as *const i32;
    if !vals.is_null() && gi(G_CP_FLAGS) & 4 != 0 {
        *vals.add(k)
    } else {
        0
    }
}
unsafe fn choice(p: *const u8, k: usize) -> *const u8 {
    (at(p, CP_CHOICES).add(k * size(CP_CHOICES)) as *const *const u8).read_unaligned()
}

unsafe fn hash_core(x: &mut Fnv) {
    if (gi(G_CP_FLAGS) as u32) & 0x8000_0000 != 0 {
        let p = ga(G_CHOICE_POPUP) as *const u8;
        x.s_max(at(p, CP_TITLE), size(CP_TITLE));
        for i in [CP_X, CP_Y, CP_W, CP_H, CP_HOVER] {
            x.i(ri(p, i));
        }
        let n = ri(p, CP_COUNT);
        x.i(n);
        let mut k = 0;
        while k < n && k < 16 {
            x.s_max(choice(p, k as usize), 64);
            x.i(choice_enabled(p, k as usize));
            x.i(choice_value(p, k as usize));
            k += 1;
        }
    }
    if gt(G_TOOLTIP_VISIBLE) {
        for i in [TT_X, TT_Y, TT_TEXT_W, TT_TEXT_H, TT_RECT_X, TT_RECT_Y, TT_RECT_W, TT_RECT_H] {
            x.i(gi(i));
        }
        x.s_max(gs(TT_TEXT), 64);
    }
    let hm = gi(HM_TIMER) >= 0;
    x.i(hm as i32);
    if hm {
        x.s_max(gs(HM_TEXT), 68);
    }
    let hc = gi(HC_TIMER) >= 0;
    x.i(hc as i32);
    if hc {
        x.s_max(gs(HC_TEXT), 16);
    }
    x.i(gi(CL_PROGRESS));
    x.i(gi(CL_TOTAL));
    x.i(gi(UI_LIGHT_COUNT));
    let sc = gp(G_STATUS_CHARACTER);
    x.i(if sc.is_null() { -1 } else { ri(sc, CH_HANDLE) });
}

unsafe fn dump_core(f: &mut Out, frame: i32) {
    let tip = gt(G_TOOLTIP_VISIBLE);
    let sc = gp(G_STATUS_CHARACTER);
    w(f).s(b"D ").d(frame).s(b" U0 tip ").d(tip as i32).s(b" at ").d(gi(TT_X)).s(b",").d(gi(TT_Y)).s(b" size ")
        .d(gi(TT_TEXT_W)).s(b",").d(gi(TT_TEXT_H)).s(b" rect ").d(gi(TT_RECT_X)).s(b",").d(gi(TT_RECT_Y)).s(b",")
        .d(gi(TT_RECT_W)).s(b",").d(gi(TT_RECT_H)).s(b" text ").word(if tip { gs(TT_TEXT) } else { b"\0".as_ptr() }, 0x110, 64)
        .s(b" msg ").d((gi(HM_TIMER) >= 0) as i32).s(b" chain ").d((gi(HC_TIMER) >= 0) as i32).s(b" load ")
        .d(gi(CL_PROGRESS)).s(b"/").d(gi(CL_TOTAL)).s(b" lights ").d(gi(UI_LIGHT_COUNT)).s(b" status ")
        .d(if sc.is_null() { -1 } else { ri(sc, CH_HANDLE) }).nl();
    if (gi(G_CP_FLAGS) as u32) & 0x8000_0000 != 0 {
        let p = ga(G_CHOICE_POPUP) as *const u8;
        let n = ri(p, CP_COUNT);
        w(f).s(b"D ").d(frame).s(b" C0 head title ").word(at(p, CP_TITLE), 0x110, size(CP_TITLE)).s(b" at ")
            .d(ri(p, CP_X)).s(b",").d(ri(p, CP_Y)).s(b",").d(ri(p, CP_W)).s(b",").d(ri(p, CP_H)).s(b" hover ")
            .d(ri(p, CP_HOVER)).s(b" count ").d(n).nl();
        let mut k = 0;
        while k < n && k < 16 {
            w(f).s(b"D ").d(frame).s(b" C0 ").d(k).s(b" text ").word(choice(p, k as usize), 0x110, 64).s(b" en ")
                .d(choice_enabled(p, k as usize)).s(b" val ").d(choice_value(p, k as usize)).nl();
            k += 1;
        }
    }
}

// ---- the interface's state ----
unsafe fn hash() -> u64 {
    let mut x = Fnv::new();
    if S.fault == 1 {
        x.h ^= 1; // (fault 1, planted: a wrong seed)
    }
    x.i(gi(G_STATE));
    x.i(b01(G_STATE_PENDING));
    x.i(gi(G_SCREEN));
    x.i(gi(G_MOUSE_X));
    x.i(gi(G_MOUSE_Y));
    if S.fault != 2 {
        x.i(gi(G_MOUSE_Z)); // (fault 2, planted: this field skipped)
    }
    let g = gp(G_CUR_GADGET);
    if !g.is_null() {
        x.i(1);
        for i in [GD_KIND, GD_X, GD_Y, GD_W, GD_H] {
            x.i(ri(g, i));
        }
        x.i(rt(g, GD_HIDDEN) as i32);
        x.i(rt(g, GD_DISABLED) as i32);
    } else {
        x.i(0);
    }
    let mbf = gi(G_MB_FLAGS);
    x.i(mbf);
    x.i(gi(G_MB_MOUSE));
    if (mbf as u32) & 0x8000_0000 != 0 {
        let m = ga(G_MB) as *const u8;
        x.s_max(at(m, MB_TITLE), size(MB_TITLE));
        x.s_max(at(m, MB_TEXT), size(MB_TEXT));
        x.i(ri(m, MB_X));
        x.i(ri(m, MB_Y));
        let n = ri(m, MB_COUNT);
        x.i(n);
        let mut k = 0;
        while k < n && k < 3 {
            x.s_max(at(m, MB_LABELS).add(k as usize * size(MB_LABELS)), 32);
            k += 1;
        }
        x.i(ri(m, MB_HOVER));
    }
    x.i(gi(G_CP_FLAGS));
    x.i(gi(G_CP_MOUSE));
    x.i(b01(G_TOOLTIP_VISIBLE));
    x.i(b01(G_INPUT_LOCKED));
    screen_hash(&mut x);
    hash_windows(&mut x);
    hash_hud(&mut x);
    hash_core(&mut x);
    x.h
}

unsafe fn dump(frame: i32) {
    let f = &mut S.file;
    let g = gp(G_CUR_GADGET);
    w(f).s(b"D ").d(frame).s(b" G state ").d(gi(G_STATE)).s(b" pending ").d(b01(G_STATE_PENDING)).s(b" screen ")
        .d(gi(G_SCREEN)).s(b" mouse ").d(gi(G_MOUSE_X)).s(b",").d(gi(G_MOUSE_Y)).s(b",").d(gi(G_MOUSE_Z));
    if !g.is_null() {
        w(f).s(b" gadget ").d(ri(g, GD_KIND)).s(b",").d(ri(g, GD_X)).s(b",").d(ri(g, GD_Y)).s(b",").d(ri(g, GD_W))
            .s(b",").d(ri(g, GD_H)).s(b",").d(rt(g, GD_HIDDEN) as i32).s(b",").d(rt(g, GD_DISABLED) as i32).nl();
    } else {
        f.put(b" gadget none\n");
    }
    let mbf = gi(G_MB_FLAGS);
    w(f).s(b"D ").d(frame).s(b" P msgbox ").x(mbf as u32).s(b" mbmode ").d(gi(G_MB_MOUSE)).s(b" choice ")
        .x(gi(G_CP_FLAGS) as u32).s(b" cpmode ").d(gi(G_CP_MOUSE)).s(b" tooltip ").d(b01(G_TOOLTIP_VISIBLE))
        .s(b" locked ").d(b01(G_INPUT_LOCKED)).nl();
    if (mbf as u32) & 0x8000_0000 != 0 {
        let m = ga(G_MB) as *const u8;
        let n = ri(m, MB_COUNT);
        w(f).s(b"D ").d(frame).s(b" M title ").word(at(m, MB_TITLE), 0x40, size(MB_TITLE)).s(b" text ")
            .word(at(m, MB_TEXT), 0x110, size(MB_TEXT)).s(b" at ").d(ri(m, MB_X)).s(b",").d(ri(m, MB_Y))
            .s(b" hover ").d(ri(m, MB_HOVER)).s(b" buttons ").d(n).s(b" labels ");
        let mut k = 0;
        while k < n && k < 3 {
            if k != 0 {
                f.put(b"|");
            }
            word(f, at(m, MB_LABELS).add(k as usize * size(MB_LABELS)), 0x40, 32);
            k += 1;
        }
        f.put(b"\n");
    }
    screen_dump(f, frame);
    dump_windows(f, frame);
    dump_hud(f, frame);
    dump_core(f, frame);
}

// ---- [Debug] ScreenTraceDraws=1: the 2D draws of the interface ----
/// The widescreen wrappers' hook (the glue calls it when this side records the draws).
#[no_mangle]
pub unsafe extern "C" fn rs_screen_trace_draw(kind: c_char, bm: i32, text: *const c_char, iv: *const i32, ni: i32,
                                              fv: *const f32, nf: i32, mode: *const u32) {
    let s = &mut S;
    let ni = if ni > 10 { 10 } else { ni };
    let nf = if nf > 4 { 4 } else { nf };
    let m = if mode.is_null() { 0xffff_ffffu32 } else { mode.read_unaligned() };
    let rgba = gb(G_GR_COLOR);
    let k = kind as u8;
    let t: *const u8 = if k == b's' {
        if text.is_null() {
            b"(null)\0".as_ptr()
        } else {
            text as *const u8
        }
    } else if matches!(k, b'b' | b'e' | b't' | b'f') {
        bm_name(bm)
    } else {
        b"\0".as_ptr()
    };
    let x = &mut s.draw_hash;
    x.i(kind as i32);
    x.i(ni);
    for j in 0..ni.max(0) as usize {
        x.i(*iv.add(j));
    }
    x.i(nf);
    x.raw(fv as *const u8, 4 * nf.max(0) as usize);
    x.i(m as i32);
    x.i(rgba as i32);
    x.s_max(t, 1024);
    if (s.draw_count as usize) < DRAWS_MAX {
        let d = &mut s.draws[s.draw_count as usize];
        d.kind = k;
        d.nv = ni;
        for j in 0..ni.max(0) as usize {
            d.v[j] = *iv.add(j);
        }
        d.nf = nf;
        for j in 0..nf.max(0) as usize {
            d.f[j] = *fv.add(j);
        }
        d.mode = m;
        d.rgba = rgba;
        let mut b = Fixed::<72>::new();
        word(&mut b, t, 72, 64);
        d.text = b.b;
        d.tn = b.n;
    }
    s.draw_count += 1;
}

unsafe fn dump_draws(frame: i32) {
    const KINDS: &[u8] = b"sbetfrlc";
    const NAMES: [&[u8]; 8] = [b"string", b"bitmap", b"bitmap_ex", b"stretched", b"float", b"rect", b"line", b"clip"];
    let s = &mut S;
    let n = if (s.draw_count as usize) < DRAWS_MAX { s.draw_count as usize } else { DRAWS_MAX };
    let f = &mut s.file;
    for k in 0..n {
        let d = &s.draws[k];
        let name: &[u8] = match KINDS.iter().position(|&c| c == d.kind) {
            Some(i) => NAMES[i],
            None => b"?",
        };
        w(f).s(b"D ").d(frame).s(b" W ").d(k as i32).s(b" kind ").s(name).s(b" args ");
        let ni = if d.nv >= 2 { (d.nv - 2) as usize } else { 0 };
        for j in 0..ni {
            if j != 0 {
                f.put(b",");
            }
            out::d(f, d.v[j] as i64);
        }
        if ni == 0 {
            f.put(b"~");
        }
        if d.nf != 0 {
            f.put(b" f ");
            for j in 0..d.nf as usize {
                if j != 0 {
                    f.put(b",");
                }
                out::g9f(f, d.f[j]);
            }
        }
        if d.nv >= 2 {
            w(f).s(b" sh ").d(d.v[d.nv as usize - 2]).s(b",").d(d.v[d.nv as usize - 1]);
        }
        w(f).s(b" mode ").x(d.mode).s(b" rgba ").x8(d.rgba).s(if d.kind == b's' { b" text " } else { b" bm " })
            .s(&d.text[..d.tn]).nl();
    }
    if s.draw_count as usize > n {
        w(f).s(b"D ").d(frame).s(b" W more ").d(s.draw_count - n as i32).nl();
    }
}

unsafe fn init() {
    let s = &mut S;
    s.on = 0;
    if !super::table_ok() {
        return;
    }
    if sys::ta_host() == 0 || sys::ini(cs!("ScreenTrace"), 0) == 0 {
        return;
    }
    s.fault = sys::fault();
    s.every = sys::ini(cs!("ScreenTraceEvery"), 0);
    s.from = sys::ini(cs!("ScreenTraceDumpFrom"), -1);
    s.to = sys::ini(cs!("ScreenTraceDumpTo"), -1);
    s.last = sys::ini(cs!("ScreenTraceLast"), 0);
    s.before_epoch = sys::ini(cs!("ScreenTraceBeforeEpoch"), 0);
    s.draws_on = sys::ini(cs!("ScreenTraceDraws"), 0) != 0;
    s.draws_skip = sys::ini(cs!("ScreenTraceDrawsSkip"), 2);
    s.save_times = sys::ini(cs!("ScreenTraceSaveTimes"), 0);
    let mut name = [0u8; 260];
    sys::ta_ini_str(cs!("Debug"), cs!("ScreenTraceFile"), cs!("agent\\screentrace.txt"), name.as_mut_ptr() as *mut c_char,
                    260);
    let mut path = [0u8; 260];
    sys::trace_path(&name, false, true, &mut path);
    let mut lb = Fixed::<512>::new();
    if !s.file.open(path.as_ptr() as *const c_char, 1 << 18) {
        lb.put(b"screen trace (rust writer): cannot write ");
        lb.put(sys::cstr_bytes(path.as_ptr() as *const c_char));
        sys::log(&lb);
        return;
    }
    s.file.put(b"# screentrace 4\n");
    lb.put(b"screen trace (rust writer): ");
    lb.put(sys::cstr_bytes(path.as_ptr() as *const c_char));
    if s.draws_on {
        lb.put(b" (draws recorded through the widescreen hook)");
    }
    sys::log(&lb);
    s.on = 1;
}

unsafe fn draws_reset() {
    S.draw_count = 0;
    S.draw_hash.h = FNV_BASIS;
}

/// After the first frame call: this side records the 2D draws.
#[no_mangle]
pub unsafe extern "C" fn rs_screen_trace_draws_on() -> i32 {
    (S.on > 0 && S.draws_on) as i32
}

/// Once per game frame (modern_screen_trace_frame).
#[no_mangle]
pub unsafe extern "C" fn rs_screen_trace_frame() {
    if S.on < 0 {
        init();
    }
    if S.on <= 0 {
        return;
    }
    let s = &mut S;
    let epoch = gi(G_EXP_EPOCHS);
    let frame = gi(G_EXP_FRAME);
    if (epoch == 0 && s.before_epoch == 0) || (s.last > 0 && frame > s.last) {
        draws_reset();
        return;
    }
    if epoch != s.epoch_seen {
        s.epoch_seen = epoch;
        s.epoch_frames = 0;
        s.have_prev = false;
        w(&mut s.file).s(b"E ").d(epoch + if s.fault == 3 { 1 } else { 0 }).nl(); // (fault 3, planted: off by one)
    }
    let draws_hashed = s.draws_on && s.epoch_frames >= s.draws_skip;
    s.epoch_frames += 1;
    let h = hash();
    let dh = if draws_hashed { s.draw_hash.h } else { 0 };
    w(&mut s.file).s(b"S ").d(frame).s(b" st ").d(gi(G_STATE)).s(b" scr ").d(gi(G_SCREEN)).s(b" m ")
        .d(gi(G_MOUSE_X)).s(b",").d(gi(G_MOUSE_Y)).s(b" h ").x16(h);
    if draws_hashed {
        w(&mut s.file).s(b" d ").x16(dh).s(b" n ").d(s.draw_count);
    } else if s.draws_on {
        s.file.put(b" d - n -");
    }
    s.file.put(b"\n");
    if !s.have_prev || h != s.prev_hash || (draws_hashed && dh != s.prev_draw_hash) || (s.every > 0 && frame % s.every == 0)
        || (frame >= s.from && frame <= s.to)
    {
        dump(frame);
        if draws_hashed {
            dump_draws(frame);
        }
    }
    s.prev_hash = h;
    s.prev_draw_hash = dh;
    s.have_prev = true;
    draws_reset();
    s.file.flush();
}
