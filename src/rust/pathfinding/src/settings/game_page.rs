//! A settings page drawn by the game itself: the first proof for round 19's pages (src/rust/notes/r19-settings.md). One page with one switch,
//! one list and one slider of the table, in the game's own panel, font and colours, for mouse and keyboard. Only the agent command
//! `settingspage` opens it; nothing a player can press does. While it is closed the interface asks `is_open` twice a frame and nothing else.
//! Everything is measured from the font's height, so it fits every game resolution. Drawing and the mouse go through the interface's own
//! functions (`ui_gr_*`, game_mouse_x), which place the 1024-wide layout on wide screens.
//! Save writes summonerfix.ini as the settings window does (`ini::save_changed`: only what changed); the game follows the file by itself.
use super::ini::{atof, atoi, save_changed, Ini, Value};
use super::table::{self as t, Kind, Setting, When};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_char;

const ROWS: [&Setting; 3] = [&t::SPEED_BADGE, &t::SPEED_MODE, &t::SPEED_FACTOR];

// ---- The parts without the game: where everything is, and what a click or a key does to a value ----------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// The page in a layout of `w` x `h` with a font `fh` high.
pub struct Layout {
    pub panel: Rect,
    pub title: Rect,
    /// The rows that fit; the rest needs scrolling.
    pub rows: usize,
    first: Rect,
    pub help: Rect,
    pub save: Rect,
    pub close: Rect,
    fh: i32,
}

impl Layout {
    pub fn new(w: i32, h: i32, fh: i32) -> Layout {
        let fh = fh.max(1);
        let m = fh;
        let panel = Rect { x: 0, y: 0, w: (w - 2 * m).min(fh * 40), h: (h - 2 * m).min(fh * 28) };
        let panel = Rect { x: (w - panel.w) / 2, y: (h - panel.h) / 2, ..panel };
        let inner = Rect { x: panel.x + m, y: panel.y + m, w: panel.w - 2 * m, h: panel.h - 2 * m };
        let title = Rect { h: fh * 3 / 2, ..inner };
        let bottom = inner.y + inner.h;
        let button = Rect { x: inner.x, y: bottom - fh * 3 / 2, w: fh * 6, h: fh * 3 / 2 };
        // three lines: two of help, one that says when the change takes effect
        let help = Rect { y: button.y - fh * 7 / 2, h: fh * 3, ..inner };
        let first = Rect { y: title.y + title.h + fh / 2, h: fh * 3 / 2, ..inner };
        Layout { panel, title, rows: ((help.y - first.y) / first.h).max(1) as usize, first, help, save: button, close: Rect { x: inner.x + inner.w - button.w, ..button }, fh }
    }

    pub fn row(&self, i: usize) -> Rect {
        Rect { y: self.first.y + i as i32 * self.first.h, ..self.first }
    }

    /// The right part of a row: the box, the list or the slider.
    pub fn control(&self, i: usize) -> Rect {
        let r = self.row(i);
        let w = r.w * 9 / 20;
        Rect { x: r.x + r.w - w, y: r.y + self.fh / 4, w, h: self.fh }
    }

    /// A slider's bar; the value's text stands at its right.
    pub fn bar(&self, i: usize) -> Rect {
        let c = self.control(i);
        Rect { w: c.w - self.fh * 5 / 2, ..c }
    }
}

/// A slider's lower and upper end and its step.
fn range(s: &Setting) -> Option<(f64, f64, f64)> {
    match s.kind {
        Kind::Int { lo, hi, step, .. } => Some((lo as f64, hi as f64, step as f64)),
        Kind::Real { lo, hi, step, .. } | Kind::Positive { lo, hi, step } => Some((lo, hi, step)),
        _ => None,
    }
}

fn number(s: &Setting, v: f64) -> Vec<u8> {
    let Some((lo, hi, step)) = range(s) else { return Vec::new() };
    let nearest = |x: f64| (x + 0.5) as i64 as f64; // x is 0 or more
    let v = (lo + nearest((v.clamp(lo, hi) - lo) / step) * step).min(hi);
    // two places are enough for every step of the table
    format!("{}", nearest(v * 100.0) / 100.0).into_bytes()
}

/// Where a slider's value is, 0 to 1.
fn position(s: &Setting, v: &[u8]) -> f64 {
    range(s).map_or(0.0, |(lo, hi, _)| ((atof(v) - lo) / (hi - lo)).clamp(0.0, 1.0))
}

/// One step on (`by` 1) or back (-1): the next row of a list (round the end), the other side of a switch, a slider's next step.
fn step(s: &Setting, v: &[u8], by: i32) -> Vec<u8> {
    match s.kind {
        Kind::Switch => if atoi(v) != 0 { b"0".to_vec() } else { b"1".to_vec() },
        Kind::Words(r) | Kind::Numbers(r) => {
            let i = s.row_of(v).map_or(0, |i| (i as i32 + by).rem_euclid(r.len() as i32));
            r[i as usize].0.as_bytes().to_vec()
        }
        _ => range(s).map_or_else(|| v.to_vec(), |(_, _, st)| number(s, atof(v) + by as f64 * st)),
    }
}

fn shown_text(s: &Setting, v: &[u8]) -> String {
    match s.row_of(v) {
        Some(i) => s.rows()[i].1.into(),
        None => String::from_utf8_lossy(v).into_owned(),
    }
}

/// What is left of a list row that is too wide: the text without its remark in brackets.
fn short(s: &str) -> &str {
    s.find(" (").map_or(s, |i| &s[..i])
}

fn when_text(w: When) -> &'static str {
    match w {
        When::Now => "Applies at once.",
        When::Restart => "Applies the next time the game starts.",
    }
}

// ---- The page in the game ---------------------------------------------------------------------------------------------------------------------

extern "C" {
    static mut game_mouse_x: i32;
    static mut game_mouse_y: i32;
    static mut ui_tooltip_visible: bool;
    static mut ui_color_text: [u8; 4];
    static mut ui_color_highlight: [u8; 4];
    static mut ui_color_disabled: [u8; 4];
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    #[link_name = "rs_gr2d_set_color_ptr"] fn gr_set_color_ptr(c: *const u8);
    #[link_name = "rs_ui_core_ui_draw_panel_frame"] fn panel_frame(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "rs_ui_core_ui_draw_text_box"] fn text_box(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z18ui_gr_screen_widthv"] fn gr_screen_width() -> i32;
    #[link_name = "_Z19ui_gr_screen_heightv"] fn gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_gr2d_split_str"] fn gr_split_str(len: *mut i32, off: *mut i32, s: *const c_char, max_w: i32, max_lines: i32, ignore: c_char, font: i32) -> i32;
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_game_sound_game_play_sound"] fn game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
}

struct State {
    ini: Ini,
    shown: Vec<Value>,
    now: Vec<Value>,
    selected: usize,
    drag: bool,
}
static mut OPEN: bool = false;
static mut STATE: State = State { ini: Ini::new(), shown: Vec::new(), now: Vec::new(), selected: 0, drag: false };

/// The keys of the game (DirectInput scan codes).
const ESC: i32 = 0x01;
const ENTER: i32 = 0x1c;
const UP: i32 = 0xc8;
const DOWN: i32 = 0xd0;
const LEFT: i32 = 0xcb;
const RIGHT: i32 = 0xcd;

#[inline(always)]
pub unsafe fn is_open() -> bool {
    OPEN
}

unsafe fn layout() -> Layout {
    Layout::new(gr_screen_width(), gr_screen_height(), gr_get_font_height(-1))
}

/// Game thread. Opens the page with the file's values, or closes it without saving.
pub unsafe fn show(on: bool) {
    let st = &mut *(&raw mut STATE);
    if on {
        st.ini.set_path(&[&super::folder()[..], b"summonerfix.ini"].concat());
        let read = || ROWS.iter().map(|s| Value { key: s.key(), text: st.ini.str(s.key(), s.def, 32), group: 0 }).collect::<Vec<_>>();
        (st.shown, st.now, st.selected, st.drag) = (read(), read(), 0, false);
    }
    OPEN = on;
}

unsafe fn sound(handle: i32) {
    game_play_sound(handle, 1.0, 0.0, 0, 0);
}

unsafe fn save() {
    let st = &mut *(&raw mut STATE);
    if save_changed(&st.ini, &st.shown, &st.now).is_ok() {
        sound(0x23);
        show(false);
    } else {
        sound(0x24);
    }
}

/// One frame of input. The page takes every key and click: nothing goes on to the game's screens.
pub unsafe fn frame(key: i32) {
    let st = &mut *(&raw mut STATE);
    let (l, x, y) = (layout(), game_mouse_x, game_mouse_y);
    let n = ROWS.len().min(l.rows);
    ui_tooltip_visible = false; // one of the HUD would be drawn over the page
    match key {
        ESC => {
            sound(0x24);
            return show(false);
        }
        ENTER => return save(),
        UP => st.selected = (st.selected + n - 1) % n,
        DOWN => st.selected = (st.selected + 1) % n,
        LEFT | RIGHT => st.now[st.selected].text = step(ROWS[st.selected], &st.now[st.selected].text, if key == RIGHT { 1 } else { -1 }),
        _ => {}
    }
    let pressed = mouse_was_pressed(0);
    if !mouse_is_down(0) {
        st.drag = false;
    }
    if pressed && l.save.has(x, y) {
        return save();
    }
    if pressed && l.close.has(x, y) {
        sound(0x24);
        return show(false);
    }
    if pressed {
        if let Some(i) = (0..n).find(|&i| l.row(i).has(x, y)) {
            st.selected = i;
            let c = l.control(i);
            if range(ROWS[i]).is_some() {
                st.drag = c.has(x, y);
            } else if c.has(x, y) {
                // the left half of a list goes back
                let by = if x < c.x + c.w / 2 && !matches!(ROWS[i].kind, Kind::Switch) { -1 } else { 1 };
                st.now[i].text = step(ROWS[i], &st.now[i].text, by);
                sound(0x28);
            }
        }
    }
    if st.drag {
        let (s, b) = (ROWS[st.selected], l.bar(st.selected));
        if let Some((lo, hi, _)) = range(s) {
            st.now[st.selected].text = number(s, lo + (hi - lo) * (x - b.x) as f64 / b.w as f64);
        }
    }
}

fn cstr(s: &str) -> Vec<u8> {
    super::ini::z(s.as_bytes())
}

unsafe fn width(s: &str) -> i32 {
    let (mut w, mut h) = (0, 0);
    gr_get_string_size(&mut w, &mut h, cstr(s).as_ptr() as _, -1, -1);
    w
}

unsafe fn text(x: i32, y: i32, s: &str, color: *mut [u8; 4]) {
    gr_set_color_ptr(color.cast());
    gr_string(x, y, cstr(s).as_ptr() as _, -1, gr_string_mode);
}

unsafe fn fill(r: Rect, color: *mut [u8; 4]) {
    gr_set_color_ptr(color.cast());
    gr_rect(r.x, r.y, r.w, r.h, gr_rect_mode, 1.0);
}

/// A text cut into lines of at most `w`.
unsafe fn lines(s: &str, w: i32) -> Vec<String> {
    let z = cstr(s);
    let (mut len, mut off) = ([0i32; 16], [0i32; 16]);
    let n = gr_split_str(len.as_mut_ptr(), off.as_mut_ptr(), z.as_ptr() as _, w, 16, 0, -1);
    (0..n.clamp(0, 16) as usize).map(|i| s.get(off[i] as usize..(off[i] + len[i]) as usize).unwrap_or("").into()).collect()
}

pub unsafe fn draw() {
    let st = &*(&raw const STATE);
    let l = layout();
    let (plain, bright, grey) = (&raw mut ui_color_text, &raw mut ui_color_highlight, &raw mut ui_color_disabled);
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
    panel_frame(l.panel.x, l.panel.y, l.panel.w, l.panel.h);
    text(l.title.x, l.title.y, "Settings: Controls", bright);
    for (i, s) in ROWS.iter().enumerate().take(l.rows) {
        let (r, c, v) = (l.row(i), l.control(i), &st.now[i].text);
        let color = if i == st.selected { bright } else { plain };
        text(r.x, c.y, s.name, color);
        match s.kind {
            Kind::Switch => {
                let b = Rect { w: l.fh, ..c };
                text_box(b.x, b.y, b.w, b.h);
                let on = atoi(v) != 0;
                if on {
                    let d = (l.fh / 4).max(2);
                    fill(Rect { x: b.x + d, y: b.y + d, w: b.w - 2 * d + 1, h: b.h - 2 * d + 1 }, bright);
                }
                text(b.x + l.fh * 3 / 2, c.y, if on { "On" } else { "Off" }, color);
            }
            _ if range(s).is_some() => {
                let b = l.bar(i);
                text_box(b.x, b.y, b.w, b.h);
                fill(Rect { x: b.x + 1, y: b.y + 1, w: ((b.w - 1) as f64 * position(s, v)) as i32, h: b.h - 1 }, if i == st.selected { bright } else { grey });
                text(b.x + b.w + l.fh / 2, c.y, &shown_text(s, v), color);
            }
            _ => {
                let all = shown_text(s, v);
                let t = if width(&all) > c.w - 2 * l.fh { short(&all) } else { &all };
                text(c.x, c.y, "<", color);
                text(c.x + (c.w - width(t)) / 2, c.y, t, color);
                text(c.x + c.w - width(">"), c.y, ">", color);
            }
        }
    }
    let s = ROWS[st.selected];
    for (i, t) in lines(s.help, l.help.w).iter().take(2).enumerate() {
        text(l.help.x, l.help.y + i as i32 * l.fh, t, plain);
    }
    text(l.help.x, l.help.y + 2 * l.fh, when_text(s.when), grey);
    for (b, t) in [(l.save, "Save"), (l.close, "Cancel")] {
        text_box(b.x, b.y, b.w, b.h);
        text(b.x + (b.w - width(t)) / 2, b.y + l.fh / 4, t, if b.has(game_mouse_x, game_mouse_y) { bright } else { plain });
    }
    gr_set_clip(cx, cy, cw, ch);
}

/// Does every text of the table fit its place at this game size? One line that says so, for the agent command.
pub unsafe fn fit() -> String {
    let l = layout();
    let (name_w, value_w) = (l.control(0).x - l.row(0).x - l.fh / 2, l.control(0).w - 2 * l.fh);
    let (mut names, mut values, mut helps, mut n) = (0, 0, 0, 0);
    let mut first = String::new();
    for s in t::all().filter(|s| !s.name.is_empty()) {
        n += 1;
        let long = [(&mut names, width(s.name) > name_w, s.name), (&mut helps, lines(s.help, l.help.w).len() > 2, s.help)];
        for (count, bad, t) in long {
            if bad {
                *count += 1;
                first = format!("{first} [{t}]");
            }
        }
        for r in s.rows() {
            if width(short(r.1)) > value_w {
                values += 1;
                first = format!("{first} [{}]", r.1);
            }
        }
    }
    format!("layout {}x{} font {} panel {}x{} rows {}; {n} settings: too wide: {names} names, {values} list rows, {helps} helps{first}",
            gr_screen_width(), gr_screen_height(), l.fh, l.panel.w, l.panel.h, l.rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_inside_the_panel_and_apart() {
        for (w, h, fh) in [(640, 480, 14), (800, 600, 17), (1024, 768, 22), (1024, 768, 30)] {
            let l = Layout::new(w, h, fh);
            let inside = |r: Rect| r.x >= l.panel.x && r.y >= l.panel.y && r.x + r.w <= l.panel.x + l.panel.w && r.y + r.h <= l.panel.y + l.panel.h;
            assert!(l.panel.x >= 0 && l.panel.y >= 0 && l.panel.x + l.panel.w <= w && l.panel.y + l.panel.h <= h);
            assert!(l.rows >= 8, "{w}x{h}: {} rows", l.rows);
            for i in 0..l.rows {
                assert!(inside(l.row(i)) && inside(l.control(i)) && inside(l.bar(i)) && l.bar(i).w > 4 * fh);
                assert!(l.row(i).y + l.row(i).h <= l.help.y);
            }
            assert!([l.title, l.help, l.save, l.close].into_iter().all(inside));
            assert!(l.help.y + l.help.h <= l.save.y && l.save.x + l.save.w < l.close.x);
        }
    }

    #[test]
    fn steps() {
        let go = |s: &Setting, v: &str, by| String::from_utf8(step(s, v.as_bytes(), by)).unwrap();
        assert_eq!((go(&t::VSYNC, "0", 1), go(&t::VSYNC, "1", -1)), ("1".into(), "0".into()));
        assert_eq!((go(&t::SPEED_MODE, "toggle", 1), go(&t::SPEED_MODE, "Hold", 1), go(&t::ANTIALIASING, "0", -1)), ("Hold".into(), "Toggle".into(), "8".into()));
        assert_eq!((go(&t::SPEED_FACTOR, "3", 1), go(&t::SPEED_FACTOR, "8", 1), go(&t::SPEED_FACTOR, "1", -1)), ("3.5".into(), "8".into(), "1".into()));
        for s in t::all() {
            for by in [1, -1] {
                assert!(s.valid(&step(s, s.def.as_bytes(), by)), "{}", s.name);
            }
        }
    }
}
