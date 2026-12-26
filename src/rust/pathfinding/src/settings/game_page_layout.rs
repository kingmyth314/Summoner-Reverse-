//! Where everything of the settings pages and of the battle setup is, for any size of the picture and of the text (game_page_draw.rs draws it).
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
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
    pub fn grown(&self, by: i32) -> Rect {
        Rect { x: self.x - by, y: self.y - by, w: self.w + 2 * by, h: self.h + 2 * by }
    }
}

/// What is under the mouse.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Tab(usize),
    Button(usize),
    /// The line on the screen, from 0.
    Row(usize),
}

/// The shares of the pages' tabs: each is as wide as its word asks for. The last one is only there while the player uses mods.
pub const SETTINGS_TABS: [i32; 7] = [16, 19, 16, 21, 25, 17, 14];

/// The pages in an area of `w` x `h` with text `fh` high.
pub struct Layout {
    pub panel: Rect,
    pub title: Rect,
    pub tabs: Vec<Rect>,
    /// The rows that fit; the rest needs scrolling.
    pub rows: usize,
    first: Rect,
    pub scroll: Rect,
    /// Three lines of help and one that says when a change takes effect.
    pub help: Rect,
    pub buttons: Vec<Rect>,
    pub fh: i32,
    /// Buttons at the right of the help.
    pub side: Option<[&'static str; 3]>,
}

impl Layout {
    /// `shares`: how wide each tab is beside the others; `buttons`: how many there are at the bottom, two or more.
    pub fn new(w: i32, h: i32, fh: i32, shares: &[i32], buttons: usize) -> Layout {
        let fh = fh.max(1);
        let panel = Rect { x: 0, y: 0, w: w.min(fh * 56), h: h.min(fh * 44) };
        let panel = Rect { x: (w - panel.w) / 2, y: (h - panel.h) / 2, ..panel };
        let i = panel.grown(-fh);
        let title = Rect { h: fh * 3 / 2, ..i };
        let left = |n: usize| i.w * shares[..n].iter().sum::<i32>() / shares.iter().sum::<i32>();
        let gap = |n: usize| if n + 1 < shares.len() { fh / 4 } else { 0 };
        let tab = |n| Rect { x: i.x + left(n), y: title.y + title.h + fh / 2, w: left(n + 1) - left(n) - gap(n), h: fh * 3 / 2 };
        let tabs: Vec<Rect> = (0..shares.len()).map(tab).collect();
        let button = Rect { x: i.x, y: i.y + i.h - fh * 3 / 2, w: fh * 8, h: fh * 3 / 2 };
        let buttons = (0..buttons as i32).map(|b| Rect { x: i.x + (i.w - button.w) * b / (buttons as i32 - 1), ..button }).collect();
        let help = Rect { y: button.y - fh * 9 / 2, h: fh * 4, ..i };
        let first = Rect { y: tabs[0].y + tabs[0].h + fh / 2, w: i.w - fh, h: fh * 11 / 8, ..i };
        let rows = ((help.y - fh / 2 - first.y) / first.h).max(1);
        let scroll = Rect { x: i.x + i.w - fh / 2, y: first.y, w: fh / 2, h: rows * first.h };
        Layout { panel, title, tabs, rows: rows as usize, first, scroll, help, buttons, fh, side: None }
    }

    /// `lines` more lines of help, for as many rows as they take.
    pub fn with_help(mut self, lines: i32) -> Layout {
        let rows = (self.rows as i32 - (lines * self.fh + self.first.h - 1) / self.first.h).max(3);
        self.rows = rows as usize;
        self.scroll.h = rows * self.first.h;
        let to = self.first.y + self.scroll.h + self.fh / 2;
        self.help = Rect { y: to, h: self.help.y + self.help.h - to, ..self.help };
        self
    }
    /// How many lines the help has over the grey one.
    pub fn help_lines(&self) -> usize {
        (self.help.h / self.fh - 1).max(1) as usize
    }
    /// The width of the help's text.
    pub fn help_width(&self) -> i32 {
        self.help.w - if self.side.is_some() { self.fh * 9 } else { 0 }
    }
    /// The buttons at the right of the help, one over the other.
    pub fn side_buttons(&self) -> [Rect; 3] {
        let (w, h) = (self.fh * 8, self.fh * 3 / 2);
        [0, 1, 2].map(|i| Rect { x: self.help.x + self.help.w - w, y: self.help.y + self.fh / 4 + i * (h + self.fh / 2), w, h })
    }

    pub fn row(&self, i: usize) -> Rect {
        Rect { y: self.first.y + i as i32 * self.first.h, ..self.first }
    }
    /// The right part of a row: the box, the list, the slider or the key.
    pub fn control(&self, i: usize) -> Rect {
        let r = self.row(i);
        let w = r.w * 12 / 25;
        Rect { x: r.x + r.w - w - self.fh / 4, y: r.y + (r.h - self.fh) / 2, w, h: self.fh }
    }
    /// A slider's bar; the value's text stands at its right.
    pub fn bar(&self, i: usize) -> Rect {
        let c = self.control(i);
        Rect { w: c.w - self.fh * 5, ..c }
    }
    /// What is at a place, with `first` of `n` rows as the first one shown.
    pub fn hit(&self, x: i32, y: i32, first: usize, n: usize) -> Option<Hit> {
        let at = |r: &[Rect]| r.iter().position(|r| r.has(x, y));
        at(&self.tabs).map(Hit::Tab).or_else(|| at(&self.buttons).map(Hit::Button))
            .or_else(|| (0..self.rows.min(n.saturating_sub(first))).find(|&i| self.row(i).has(x, y)).map(Hit::Row))
    }
    /// The question in the middle: its frame for `lines` lines, and `n` buttons.
    pub fn ask(&self, lines: usize, n: usize) -> (Rect, [Rect; 3]) {
        let fh = self.fh;
        let (w, h) = ((fh * 32).min(self.panel.w - fh), fh * (lines as i32 + 5));
        let r = Rect { x: self.panel.x + (self.panel.w - w) / 2, y: self.panel.y + (self.panel.h - h) / 2, w, h };
        let bw = (fh * 11).min((w - 2 * fh) / n.max(1) as i32 - fh / 2);
        let gap = (w - n as i32 * bw) / (n as i32 + 1);
        (r, core::array::from_fn(|i| Rect { x: r.x + gap + i as i32 * (bw + gap), y: r.y + h - fh * 5 / 2, w: bw, h: fh * 3 / 2 }))
    }
}

/// Where a question's name is typed: above its buttons.
pub fn field(ask: Rect, buttons: Rect, fh: i32) -> Rect {
    Rect { x: ask.x + 2 * fh, y: buttons.y - fh * 9 / 4, w: ask.w - 4 * fh, h: fh * 5 / 4 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_more_help() {
        for (w, h, fh) in [(640, 480, 14), (1024, 768, 22), (1920, 1080, 31), (3840, 2160, 62)] {
            let (a, b) = (Layout::new(w, h, fh, &SETTINGS_TABS, 3), Layout::new(w, h, fh, &SETTINGS_TABS, 3).with_help(5));
            assert_eq!((a.help_lines(), a.help.y + a.help.h), (3, b.help.y + b.help.h));
            assert!(b.help_lines() >= 8 && b.rows >= 8 && b.rows < a.rows, "{w}x{h}: {} lines, {} rows", b.help_lines(), b.rows);
            assert!(b.row(b.rows - 1).y + b.row(0).h <= b.help.y && b.scroll.y + b.scroll.h <= b.help.y);
            let [u, m, d] = b.side_buttons();
            assert!(u.y > b.help.y && u.y + u.h < m.y && m.y + m.h < d.y && d.y + d.h < b.help.y + b.help.h && d.x + d.w == b.help.x + b.help.w);
        }
    }

    #[test]
    fn everything_inside_the_panel_and_apart() {
        for (w, h, fh) in [(640, 480, 14), (800, 600, 17), (1024, 768, 22), (1366, 768, 22), (2732, 1536, 44), (3440, 1536, 44)] {
          for (shares, buttons) in [(&SETTINGS_TABS[..], 3), (&SETTINGS_TABS[..6], 3), (&crate::skirmish::edit::TAB_SHARES[..], crate::skirmish::edit::BUTTONS.len()),
                                  (&crate::save_screen::edit::TAB_SHARES[..], crate::save_screen::edit::BUTTONS.len())] {
            let l = Layout::new(w, h, fh, shares, buttons);
            let inside = |r: Rect| r.x >= l.panel.x && r.y >= l.panel.y && r.x + r.w <= l.panel.x + l.panel.w && r.y + r.h <= l.panel.y + l.panel.h;
            assert!(l.panel.x >= 0 && l.panel.y >= 0 && l.panel.x + l.panel.w <= w && l.panel.y + l.panel.h <= h);
            assert!(l.rows >= 10, "{w}x{h}: {} rows", l.rows);
            for i in 0..l.rows {
                assert!(inside(l.row(i)) && inside(l.control(i)) && inside(l.bar(i)) && l.bar(i).w > 4 * fh);
                assert!(l.row(i).y + l.row(i).h <= l.help.y && l.row(i).x + l.row(i).w <= l.scroll.x);
            }
            assert!([l.title, l.help, l.scroll].into_iter().chain(l.tabs.iter().copied()).chain(l.buttons.iter().copied()).all(inside));
            assert!((l.tabs.len(), l.buttons.len()) == (shares.len(), buttons) && l.tabs[shares.len() - 1].x + l.tabs[shares.len() - 1].w == l.title.x + l.title.w);
            let mid = |r: Rect| (r.x + r.w / 2, r.y + r.h / 2);
            let hit = |r: Rect, n| l.hit(mid(r).0, mid(r).1, 5, n);
            assert_eq!((hit(l.tabs[1], 9), hit(l.buttons[1], 9), hit(l.row(3), 9), hit(l.row(4), 9)), (Some(Hit::Tab(1)), Some(Hit::Button(1)), Some(Hit::Row(3)), None));
            assert!(l.help.y + l.help.h <= l.buttons[0].y && l.tabs[0].y + l.tabs[0].h < l.row(0).y);
            for b in [&l.tabs[..], &l.buttons[..]] {
                assert!(b.windows(2).all(|b| b[0].x + b[0].w < b[1].x));
            }
            for n in 1..=3 {
                let (r, b) = l.ask(5, n);
                assert!(inside(r) && b[..n].iter().all(|b| b.x > r.x && b.x + b.w < r.x + r.w) && b[..n].windows(2).all(|b| b[0].x + b[0].w < b[1].x));
                let f = field(r, b[0], fh);
                assert!(inside(f) && f.y > r.y + fh && f.y + f.h < b[0].y);
            }
          }
        }
    }
}
