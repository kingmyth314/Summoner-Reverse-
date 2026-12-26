//! Where everything of the settings pages is, for any size of the picture and of the text (game_page_draw.rs draws it).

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

/// The pages in an area of `w` x `h` with text `fh` high.
pub struct Layout {
    pub panel: Rect,
    pub title: Rect,
    pub tabs: [Rect; 6],
    /// The rows that fit; the rest needs scrolling.
    pub rows: usize,
    first: Rect,
    pub scroll: Rect,
    /// Three lines of help and one that says when a change takes effect.
    pub help: Rect,
    /// Save, Defaults, Cancel.
    pub buttons: [Rect; 3],
    pub fh: i32,
}

impl Layout {
    pub fn new(w: i32, h: i32, fh: i32) -> Layout {
        let fh = fh.max(1);
        let panel = Rect { x: 0, y: 0, w: w.min(fh * 56), h: h.min(fh * 44) };
        let panel = Rect { x: (w - panel.w) / 2, y: (h - panel.h) / 2, ..panel };
        let i = panel.grown(-fh);
        let title = Rect { h: fh * 3 / 2, ..i };
        // a tab is as wide as its word asks for: shares of the width
        let share = [16, 19, 16, 21, 25, 17];
        let left = |n: usize| i.w * share[..n].iter().sum::<i32>() / share.iter().sum::<i32>();
        let tabs = core::array::from_fn(|n| Rect { x: i.x + left(n), y: title.y + title.h + fh / 2, w: left(n + 1) - left(n) - if n < 5 { fh / 4 } else { 0 }, h: fh * 3 / 2 });
        let button = Rect { x: i.x, y: i.y + i.h - fh * 3 / 2, w: fh * 8, h: fh * 3 / 2 };
        let buttons = [button, Rect { x: i.x + (i.w - button.w) / 2, ..button }, Rect { x: i.x + i.w - button.w, ..button }];
        let help = Rect { y: button.y - fh * 9 / 2, h: fh * 4, ..i };
        let first = Rect { y: tabs[0].y + tabs[0].h + fh / 2, w: i.w - fh, h: fh * 11 / 8, ..i };
        let rows = ((help.y - fh / 2 - first.y) / first.h).max(1);
        let scroll = Rect { x: i.x + i.w - fh / 2, y: first.y, w: fh / 2, h: rows * first.h };
        Layout { panel, title, tabs, rows: rows as usize, first, scroll, help, buttons, fh }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_inside_the_panel_and_apart() {
        for (w, h, fh) in [(640, 480, 14), (800, 600, 17), (1024, 768, 22), (1366, 768, 22), (2732, 1536, 44), (3440, 1536, 44)] {
            let l = Layout::new(w, h, fh);
            let inside = |r: Rect| r.x >= l.panel.x && r.y >= l.panel.y && r.x + r.w <= l.panel.x + l.panel.w && r.y + r.h <= l.panel.y + l.panel.h;
            assert!(l.panel.x >= 0 && l.panel.y >= 0 && l.panel.x + l.panel.w <= w && l.panel.y + l.panel.h <= h);
            assert!(l.rows >= 10, "{w}x{h}: {} rows", l.rows);
            for i in 0..l.rows {
                assert!(inside(l.row(i)) && inside(l.control(i)) && inside(l.bar(i)) && l.bar(i).w > 4 * fh);
                assert!(l.row(i).y + l.row(i).h <= l.help.y && l.row(i).x + l.row(i).w <= l.scroll.x);
            }
            assert!([l.title, l.help, l.scroll].into_iter().chain(l.tabs).chain(l.buttons).all(inside));
            assert!(l.help.y + l.help.h <= l.buttons[0].y && l.tabs[0].y + l.tabs[0].h < l.row(0).y);
            for b in [&l.tabs[..], &l.buttons[..]] {
                assert!(b.windows(2).all(|b| b[0].x + b[0].w < b[1].x));
            }
            for n in 1..=3 {
                let (r, b) = l.ask(5, n);
                assert!(inside(r) && b[..n].iter().all(|b| b.x > r.x && b.x + b.w < r.x + r.w) && b[..n].windows(2).all(|b| b[0].x + b[0].w < b[1].x));
            }
        }
    }
}
