//! A page of text in the look of the settings pages: what was said (history.rs). A child of game_page_draw.rs, whose pen it uses.
use super::*;
use crate::history::{Row, Tone};

extern "C" {
    static dialogue_color_blue: Color;
    static dialogue_color_green: Color;
}

/// Where everything is, for this size of the picture and of the text ([Display] TextSize).
pub struct Page {
    s: Screen,
    p: Pen,
    panel: Rect,
    text: Rect,
}

/// The panel and the room for the text, in a picture of `w` x `h` with text `fh` high.
fn places(w: i32, h: i32, fh: i32) -> (Rect, Rect) {
    let (pw, ph) = (w.min(fh * 50), h.min(fh * 44));
    let panel = Rect { x: (w - pw) / 2, y: (h - ph) / 2, w: pw, h: ph };
    let i = panel.grown(-fh);
    let top = i.y + fh * 2;
    (panel, Rect { x: i.x, y: top, w: i.w - fh, h: i.y + i.h - fh * 2 - top })
}

impl Page {
    pub unsafe fn new() -> Page {
        let mut s = screen(false);
        s.scale *= crate::text_size::factor();
        let fh = ((gr_get_font_height(-1) as f32 * s.scale + 0.5) as i32).max(1);
        let (panel, text) = places(s.w, s.h, fh);
        Page { p: Pen { scale: s.scale, fh }, s, panel, text }
    }
    /// The rows must be made again when this changes.
    pub fn size(&self) -> (i32, i32) {
        (self.text.w, self.p.fh)
    }
    pub fn width(&self) -> i32 {
        self.text.w
    }
    pub fn indent(&self) -> i32 {
        self.p.fh
    }
    pub fn fits(&self) -> usize {
        (self.text.h / self.p.fh).max(1) as usize
    }
    pub unsafe fn measure(&self, s: &str) -> i32 {
        self.p.width(s)
    }
    /// The scroll bar.
    pub fn bar(&self) -> Rect {
        let fh = self.p.fh;
        Rect { x: self.text.x + self.text.w + fh / 2, w: fh / 2, ..self.text }
    }
    pub fn button(&self) -> Rect {
        let (fh, i) = (self.p.fh, self.panel.grown(-self.p.fh));
        Rect { x: i.x + i.w - fh * 8, y: i.y + i.h - fh * 3 / 2, w: fh * 8, h: fh * 3 / 2 }
    }
}

pub unsafe fn draw(page: &Page, rows: &[Row], first: usize, mouse: (i32, i32)) {
    let (p, fh, line) = (&page.p, page.p.fh, page.p.line());
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let shifted = exp_ws_clip_shifted; // set_clip clears it
    gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
    p.fill(Rect { x: 0, y: 0, w: page.s.w, h: page.s.h }, BLACK);
    p.marble(page.panel);
    p.frame(page.panel.grown(-3 * line), BRONZE);
    let i = page.panel.grown(-fh);
    let title = "What was said";
    p.big(i.x, i.y, title, GREEN, 1.35);
    let x = i.x + (p.width(title) as f32 * 1.35) as i32 + fh / 2;
    p.fill(Rect { x, y: i.y + fh * 2 / 3, w: i.x + i.w - x, h: 2 * line }, BRONZE);
    let t = page.text;
    if rows.is_empty() {
        p.text(t.x, t.y, &p.cut("Nothing has been said since the game was started or loaded.", t.w), ui_color_text);
    }
    for (n, r) in rows.iter().skip(first).take(page.fits()).enumerate() {
        let (mut x, y) = (t.x + if r.indent { page.indent() } else { 0 }, t.y + n as i32 * fh);
        for (s, tone) in &r.runs {
            p.text(x, y, s, match tone {
                Tone::Head => GREEN,
                Tone::Name => LIGHT_BRONZE,
                Tone::Speech => dialogue_color_blue,
                Tone::Told => dialogue_color_green,
                Tone::Answer => ui_color_highlight,
                Tone::Gain => WARN,
            });
            x += p.width(s);
            if *tone == Tone::Head {
                p.fill(Rect { x: x + fh / 2, y: y + fh / 2, w: t.x + t.w - x - fh / 2, h: line }, BRONZE);
            }
        }
    }
    let bar = page.bar();
    if rows.len() > page.fits() {
        p.fill(bar, [0, 0, 0, 170]);
        let part = |n: usize| (bar.h as usize * n / rows.len()) as i32;
        p.fill(Rect { y: bar.y + part(first), h: part(page.fits()).max(fh / 2), ..bar }, BRONZE);
    }
    let b = page.button();
    p.fill(Rect { y: b.y - fh / 4, h: line, ..i }, BRONZE);
    p.text(i.x, b.y + (b.h - fh) / 2, &p.cut("Arrows, Page Up and Down, Home, End or the wheel", i.w - b.w - fh), GREY);
    p.button(b, "Close", b.has(mouse.0, mouse.1));
    gr_set_clip(cx, cy, cw, ch);
    exp_ws_clip_shifted = shifted;
}
