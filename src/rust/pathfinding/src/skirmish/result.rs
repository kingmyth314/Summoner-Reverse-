//! The result of a battle, drawn with the game's own panel, font and colours (as settings/game_page.rs does it): who won, how long it took, the
//! losses, what the hero did, and three ways on. Everything is measured from the font's height, so it fits every game resolution.
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

// ---- Without the game: the layout and the words ------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Victory,
    Defeat,
    GivenUp,
}

/// What the result shows, and the numbers the tests read.
#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub seconds: f32,
    /// (at the start, lost) of the groups of each side.
    pub friends: (usize, usize),
    pub enemies: (usize, usize),
    pub party: (usize, usize),
    pub hero_kills: u32,
    pub hero_damage: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

pub const BUTTONS: [&str; 3] = ["Again", "Change setup", "Main menu"];

/// Where everything is in a screen of `w` x `h` with a font `fh` high.
pub struct Layout {
    pub panel: Rect,
    pub inner: Rect,
    pub row: i32,
    pub buttons: [Rect; 3],
}
impl Layout {
    pub fn new(w: i32, h: i32, fh: i32, rows: i32) -> Layout {
        let fh = fh.max(1);
        let row = fh * 5 / 4;
        let (pw, ph) = ((fh * 26).min(w - fh), (row * (rows + 3) + fh * 9 / 2).min(h - fh));
        let panel = Rect { x: (w - pw) / 2, y: (h - ph) / 2, w: pw, h: ph };
        let inner = Rect { x: panel.x + fh, y: panel.y + fh, w: pw - 2 * fh, h: ph - 2 * fh };
        let (bw, bh) = ((inner.w - fh) / 3, fh * 3 / 2);
        let button = |i: i32| Rect { x: inner.x + i * (bw + fh / 2), y: inner.y + inner.h - bh, w: bw, h: bh };
        Layout { panel, inner, row, buttons: [button(0), button(1), button(2)] }
    }
}

pub fn title(o: Outcome) -> &'static str {
    match o {
        Outcome::Victory => "Victory",
        Outcome::Defeat => "Defeat",
        Outcome::GivenUp => "You gave up",
    }
}

/// What stands in the panel: a label and its value.
pub fn rows(t: &Tally, hero: &str) -> Vec<(String, String)> {
    let s = t.seconds as i32;
    let lost = |(all, lost): (usize, usize)| format!("{lost} of {all}");
    let mut v = alloc::vec![("Time".into(), format!("{}:{:02}", s / 60, s % 60)), ("Your party lost".into(), lost(t.party))];
    if t.friends.0 > 0 {
        v.push(("Your friends lost".into(), lost(t.friends)));
    }
    v.push(("The enemy lost".into(), lost(t.enemies)));
    v.push((format!("{hero}'s kills"), format!("{}", t.hero_kills)));
    v.push((format!("{hero}'s damage"), format!("{}", (t.hero_damage + 0.5) as i64)));
    v
}

// ---- In the game ---------------------------------------------------------------------------------------------------------------------------------

#[cfg(not(test))]
pub use shown::{draw, frame, open};
#[cfg(not(test))]
mod shown {
    use super::super::battle::{again, battle, change_setup, tally, to_menu, Battle, Phase};
    use super::*;
    use core::ffi::c_char;

    extern "C" {
        static mut game_mouse_x: i32;
        static mut game_mouse_y: i32;
        static mut ui_tooltip_visible: bool;
        static mut ui_color_text: [u8; 4];
        static mut ui_color_highlight: [u8; 4];
        static gr_string_mode: u32;
        static mut reported_frametime: f32;
        #[link_name = "rs_gr2d_set_color_ptr"] fn gr_set_color_ptr(c: *const u8);
        #[link_name = "rs_ui_core_ui_draw_panel_frame"] fn panel_frame(x: i32, y: i32, w: i32, h: i32);
        #[link_name = "rs_ui_core_ui_draw_text_box"] fn text_box(x: i32, y: i32, w: i32, h: i32);
        #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
        #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
        #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn gr_set_clip(x: i32, y: i32, w: i32, h: i32);
        #[link_name = "_Z18ui_gr_screen_widthv"] fn gr_screen_width() -> i32;
        #[link_name = "_Z19ui_gr_screen_heightv"] fn gr_screen_height() -> i32;
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
        #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
        #[link_name = "rs_game_sound_game_play_sound"] fn game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    }

    /// The keys of the game (DirectInput scan codes).
    const ESC: i32 = 0x01;
    const TAB: i32 = 0x0f;
    const ENTER: i32 = 0x1c;
    const LEFT: i32 = 0xcb;
    const RIGHT: i32 = 0xcd;
    /// Seconds in which a click or a key still meant the fight.
    const DEAF: f32 = 0.6;

    static mut SELECTED: usize = 0;
    static mut WAIT: f32 = 0.0;
    static mut ROWS: Vec<(String, String)> = Vec::new();

    pub unsafe fn open() {
        SELECTED = 0;
        WAIT = DEAF;
        ROWS = battle().map_or_else(Vec::new, |b| rows(&tally(b), b.setup.hero.name()));
    }

    unsafe fn layout() -> Layout {
        Layout::new(gr_screen_width(), gr_screen_height(), gr_get_font_height(-1), (*(&raw const ROWS)).len() as i32)
    }

    /// One frame of input; the panel takes every key and click.
    pub unsafe fn frame(key: i32) {
        ui_tooltip_visible = false;
        WAIT -= reported_frametime;
        let l = layout();
        let over = l.buttons.iter().position(|b| b.has(game_mouse_x, game_mouse_y));
        if WAIT > 0.0 {
            return;
        }
        let mut chosen = None;
        match key {
            ESC => chosen = Some(2),
            ENTER => chosen = Some(SELECTED),
            LEFT => SELECTED = (SELECTED + 2) % 3,
            RIGHT | TAB => SELECTED = (SELECTED + 1) % 3,
            _ => {}
        }
        if let (Some(i), true) = (over, mouse_was_pressed(0)) {
            chosen = Some(i);
        }
        let Some(i) = chosen else { return };
        game_play_sound(0x23, 1.0, 0.0, 0, 0);
        WAIT = f32::MAX; // one answer
        match i {
            0 => again(),
            1 => change_setup(),
            _ => to_menu(),
        }
    }

    unsafe fn width(s: &str) -> i32 {
        let (mut w, mut h) = (0, 0);
        gr_get_string_size(&mut w, &mut h, crate::settings::ini::z(s.as_bytes()).as_ptr() as _, -1, -1);
        w
    }
    unsafe fn text(x: i32, y: i32, s: &str, color: *mut [u8; 4]) {
        gr_set_color_ptr(color.cast());
        gr_string(x, y, crate::settings::ini::z(s.as_bytes()).as_ptr() as _, -1, gr_string_mode);
    }

    pub unsafe fn draw(b: &Battle) {
        if b.phase != Phase::Result {
            return;
        }
        let l = layout();
        let (plain, bright) = (&raw mut ui_color_text, &raw mut ui_color_highlight);
        let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
        gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
        gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
        panel_frame(l.panel.x, l.panel.y, l.panel.w, l.panel.h);
        let mut y = l.inner.y;
        for (s, color) in [(title(b.outcome), bright), (b.setup.name.as_str(), plain)] {
            text(l.inner.x + (l.inner.w - width(s)) / 2, y, s, color);
            y += l.row;
        }
        y += l.row / 2;
        for (label, value) in &*(&raw const ROWS) {
            text(l.inner.x, y, label, plain);
            text(l.inner.x + l.inner.w - width(value), y, value, bright);
            y += l.row;
        }
        for (i, r) in l.buttons.iter().enumerate() {
            text_box(r.x, r.y, r.w, r.h);
            let on = r.has(game_mouse_x, game_mouse_y) || i == SELECTED;
            text(r.x + (r.w - width(BUTTONS[i])) / 2, r.y + (r.h - l.row * 4 / 5) / 2, BUTTONS[i], if on { bright } else { plain });
        }
        gr_set_clip(cx, cy, cw, ch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_inside_the_panel_and_apart() {
        for (w, h, fh) in [(640, 480, 14), (800, 600, 17), (1024, 768, 22), (1024, 768, 30)] {
            for n in [5, 6] {
                let l = Layout::new(w, h, fh, n);
                assert!(l.panel.x >= 0 && l.panel.y >= 0 && l.panel.x + l.panel.w <= w && l.panel.y + l.panel.h <= h, "{w}x{h}");
                // title, name, half a row, the rows: above the buttons
                assert!(l.inner.y + l.row * (n + 2) + l.row / 2 <= l.buttons[0].y, "{w}x{h}, {n} rows");
                for i in 0..3 {
                    let b = l.buttons[i];
                    assert!(b.x >= l.inner.x && b.x + b.w <= l.inner.x + l.inner.w && b.y + b.h <= l.inner.y + l.inner.h);
                    assert!(i == 0 || l.buttons[i - 1].x + l.buttons[i - 1].w < b.x);
                }
            }
        }
    }

    #[test]
    fn words() {
        let t = Tally { seconds: 185.7, party: (3, 1), friends: (0, 0), enemies: (12, 12), hero_kills: 4, hero_damage: 1234.4 };
        let r = rows(&t, "Joseph");
        let v: Vec<_> = r.iter().map(|r| (r.0.as_str(), r.1.as_str())).collect();
        assert_eq!(v, [("Time", "3:05"), ("Your party lost", "1 of 3"), ("The enemy lost", "12 of 12"), ("Joseph's kills", "4"), ("Joseph's damage", "1234")]);
        assert_eq!(rows(&Tally { friends: (8, 2), ..t }, "Flece").len(), 6);
    }
}
