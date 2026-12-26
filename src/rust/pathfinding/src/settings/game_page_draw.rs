//! The settings pages' picture. Everything is measured from the height of the text (game_page_layout.rs), and the text is drawn at the game's height over 768:
//! the pages keep their size at every [Display] InterfaceScale. The marble is the game's own message box picture, which is always loaded; frames, ticks and sliders are
//! drawn. Coordinates are the game's pixels without the interface's shift for wide screens (rs_gr2d_*, not ui_gr_*).
use super::game_page::{Ask, State};
use super::game_page_layout::{Layout, Rect};
use super::game_page_model::{position, range, short, typed, wrap, Row, PAGES};
use super::ini::{atoi, z};
use super::table::{Kind, Setting};
use alloc::format;
use alloc::string::String;
use core::ffi::c_char;

extern "C" {
    static message_popup_bkgrnd_bm: i32;
    static mut exp_ws_clip_shifted: i32;
    static ui_color_text: [u8; 4];
    static ui_color_highlight: [u8; 4];
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    static gr_bitmap_wrap_mode: u32;
    #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_gr2d_rect"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "rs_gr2d_string_scaled"] fn gr_string_scaled(x: f32, y: f32, s: *const c_char, scale: f32, mode: u32);
    #[link_name = "rs_gr2d_bitmap_stretched"] fn gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
    #[link_name = "rs_bitmaps_get_dimensions"] fn bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[link_name = "rs_gr2d_get_clip"] fn gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "rs_gr2d_set_clip"] fn gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "rs_gr2d_screen_width"] fn gr_screen_width() -> i32;
    #[link_name = "rs_gr2d_screen_height"] fn gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
}

type Color = [u8; 4];
const GREEN: Color = [40, 215, 85, 255];
const DARK_GREEN: Color = [16, 92, 34, 255];
const BRONZE: Color = [130, 96, 68, 255];
const LIGHT_BRONZE: Color = [205, 160, 110, 255];
const BLACK: Color = [0, 0, 0, 255];
/// Under the help. The interface's own grey for disabled text is too dark for a line one should read.
const GREY: Color = [135, 135, 135, 255];
const BAND: Color = [20, 60, 26, 150];
const WARN: Color = [255, 150, 60, 255];

/// The size of the text on this screen: its scale, its height, and the area to draw in. `over`: the main menu behind stays, and the picture is still moved to
/// its 1024 x 768 in the middle (host_display's menu_shift).
pub struct Screen {
    pub w: i32,
    pub h: i32,
    pub scale: f32,
}

pub unsafe fn screen(over: bool) -> Screen {
    let (mut w, mut h) = (gr_screen_width(), gr_screen_height());
    if over {
        (w, h) = (w.min(1024), h.min(768));
    }
    Screen { w, h, scale: (h as f32 / 768.0).max(1.0) }
}

pub unsafe fn layout(s: &Screen) -> Layout {
    Layout::new(s.w, s.h, (gr_get_font_height(-1) as f32 * s.scale + 0.5) as i32)
}

struct Pen {
    scale: f32,
    fh: i32,
}

impl Pen {
    unsafe fn width(&self, s: &str) -> i32 {
        let (mut w, mut h) = (0, 0);
        gr_get_string_size(&mut w, &mut h, z(s.as_bytes()).as_ptr() as _, -1, -1);
        (w as f32 * self.scale + 0.9) as i32
    }
    unsafe fn color(&self, c: Color) {
        gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32);
    }
    unsafe fn big(&self, x: i32, y: i32, s: &str, c: Color, by: f32) {
        self.color(c);
        gr_string_scaled(x as f32, y as f32, z(s.as_bytes()).as_ptr() as _, self.scale * by, gr_string_mode);
    }
    unsafe fn text(&self, x: i32, y: i32, s: &str, c: Color) {
        self.big(x, y, s, c, 1.0);
    }
    /// A text cut to `w` with dots.
    unsafe fn cut(&self, s: &str, w: i32) -> String {
        if self.width(s) <= w {
            return s.into();
        }
        let mut t: String = s.into();
        while !t.is_empty() && self.width(&format!("{t}...")) > w {
            t.pop();
        }
        format!("{}...", t.trim_end())
    }
    unsafe fn centred(&self, r: Rect, s: &str, c: Color) {
        let s = self.cut(s, r.w);
        self.text(r.x + (r.w - self.width(&s)) / 2, r.y + (r.h - self.fh) / 2, &s, c);
    }
    unsafe fn fill(&self, r: Rect, c: Color) {
        if r.w > 0 && r.h > 0 {
            self.color(c);
            gr_rect(r.x, r.y, r.w, r.h, gr_rect_mode, 1.0);
        }
    }
    /// The width of the game's bronze lines.
    fn line(&self) -> i32 {
        (self.fh / 10).max(1)
    }
    /// A bronze frame around `r` with the dark edge of the game's frames.
    unsafe fn frame(&self, r: Rect, c: Color) {
        let l = self.line();
        for (g, c) in [(2 * l, BLACK), (l, c), (0, BLACK)] {
            let o = r.grown(g);
            self.fill(Rect { h: l, ..o }, c);
            self.fill(Rect { y: o.y + o.h - l, h: l, ..o }, c);
            self.fill(Rect { w: l, ..o }, c);
            self.fill(Rect { x: o.x + o.w - l, w: l, ..o }, c);
        }
    }
    /// The green marble of the game's message box. Its picture is 474 x 267 with the frame and the title line around the part used.
    unsafe fn marble(&self, r: Rect) {
        let (mut w, mut h) = (0, 0);
        if message_popup_bkgrnd_bm >= 0 {
            bm_get_dimensions(message_popup_bkgrnd_bm, &mut w, &mut h);
        }
        if w < 100 || h < 100 {
            return self.fill(r, [2, 22, 2, 255]);
        }
        self.color([255; 4]);
        let part = |of: i32, a: i32, all: i32| of * a / all;
        let (sx, sy) = (part(w, 14, 474), part(h, 52, 267));
        gr_bitmap_stretched(message_popup_bkgrnd_bm, r.x, r.y, r.w, r.h, sx, sy, part(w, 460, 474) - sx, part(h, 254, 267) - sy, gr_bitmap_wrap_mode);
    }
    unsafe fn button(&self, r: Rect, s: &str, lit: bool) {
        self.fill(r, if lit { [8, 44, 14, 255] } else { [1, 14, 3, 255] });
        self.frame(r, if lit { LIGHT_BRONZE } else { BRONZE });
        self.centred(r, s, if lit { ui_color_highlight } else { ui_color_text });
    }
    /// The game's check box: a black box in a thin bronze frame, with a green tick.
    unsafe fn check(&self, r: Rect, on: bool, lit: bool) {
        self.fill(r, BLACK);
        self.frame(r, if lit { LIGHT_BRONZE } else { BRONZE });
        if on {
            const TICK: [(i32, i32); 9] = [(1, 5), (2, 6), (3, 7), (4, 6), (4, 5), (5, 4), (6, 3), (7, 2), (8, 1)];
            for (x, y) in TICK {
                let at = |v: i32| v * r.w / 10;
                self.fill(Rect { x: r.x + at(x), y: r.y + at(y), w: at(x + 2) - at(x), h: at(y + 2) - at(y) + self.line() }, GREEN);
            }
        }
    }
}

/// The value of a setting's row.
unsafe fn value(p: &Pen, l: &Layout, i: usize, s: &'static Setting, v: &[u8], shown: &str, lit: bool) {
    let c = l.control(i);
    let color = if lit { ui_color_highlight } else { ui_color_text };
    match s.kind {
        Kind::Switch => {
            let b = Rect { w: c.h, ..c }.grown(-p.line());
            p.check(b, atoi(v) != 0, lit);
            p.text(b.x + l.fh * 3 / 2, c.y, shown, color);
        }
        _ if range(s).is_some() => {
            let b = l.bar(i);
            let b = Rect { y: b.y + b.h / 4, h: b.h / 2, ..b };
            p.fill(b, BLACK);
            let full = (b.w as f64 * position(s, v)) as i32;
            p.fill(Rect { w: full, ..b }, if lit { GREEN } else { DARK_GREEN });
            p.frame(b, BRONZE);
            let k = (l.fh / 4).max(3);
            p.fill(Rect { x: b.x + full - k / 2 - 1, y: c.y - 1, w: k + 2, h: c.h + 2 }, BLACK);
            p.fill(Rect { x: b.x + full - k / 2, y: c.y, w: k, h: c.h }, if lit { LIGHT_BRONZE } else { BRONZE });
            let t = Rect { x: b.x + b.w + l.fh / 2, w: c.x + c.w - b.x - b.w - l.fh / 2, ..c };
            if typed(s) {
                p.fill(Rect { y: t.y + t.h, h: 1, ..t }, BRONZE);
            }
            p.centred(t, shown, color);
        }
        Kind::KeyName | Kind::Input => key(p, c, shown, color, lit),
        _ => {
            let inner = c.w - 3 * l.fh;
            let t = if p.width(shown) > inner { short(shown) } else { shown };
            let arrow = if lit { GREEN } else { BRONZE };
            p.text(c.x, c.y, "<", arrow);
            p.text(c.x + c.w - p.width(">"), c.y, ">", arrow);
            p.centred(Rect { x: c.x + l.fh * 3 / 2, w: inner, ..c }, t, color);
        }
    }
}

unsafe fn key(p: &Pen, c: Rect, s: &str, color: Color, lit: bool) {
    let r = Rect { y: c.y, h: c.h, ..c };
    p.fill(r, [0, 0, 0, 170]);
    p.fill(Rect { y: r.y + r.h, h: p.line(), ..r }, if lit { LIGHT_BRONZE } else { BRONZE });
    p.centred(r, s, color);
}

unsafe fn pages(p: &Pen, l: &Layout, st: &State, mouse: (i32, i32)) {
    let Some(m) = &st.model else { return };
    let line = p.line();
    p.fill(l.panel.grown(3 * line), BLACK);
    p.marble(l.panel);
    p.frame(l.panel.grown(-3 * line), BRONZE);
    // the title and its line, as on the game's Options screen
    let title = format!("Settings: {}", PAGES[st.page].2);
    p.big(l.title.x, l.title.y, &title, GREEN, 1.35);
    let x = l.title.x + (p.width(&title) as f32 * 1.35) as i32 + l.fh / 2;
    p.fill(Rect { x, y: l.title.y + l.fh * 2 / 3, w: l.title.x + l.title.w - x, h: 2 * line }, BRONZE);
    for (i, t) in l.tabs.iter().enumerate() {
        let on = i == st.page;
        p.fill(*t, if on { [10, 58, 20, 255] } else { [0, 8, 1, 200] });
        p.frame(*t, if on { LIGHT_BRONZE } else { BRONZE });
        p.centred(*t, PAGES[i].1, if on { GREEN } else if t.has(mouse.0, mouse.1) { ui_color_highlight } else { ui_color_text });
    }
    let rows = m.rows(st.page);
    let (sel, first) = (st.selected[st.page], st.first[st.page]);
    for (i, r) in rows.iter().enumerate().skip(first).take(l.rows) {
        let (n, lit) = (i - first, i == sel);
        let (a, c) = (l.row(n), l.control(n));
        if let Row::Head(t) = r {
            p.text(a.x, c.y, t, GREEN);
            let x = a.x + p.width(t) + l.fh / 2;
            p.fill(Rect { x, y: a.y + a.h / 2, w: a.x + a.w - x - l.fh / 4, h: line }, BRONZE);
            continue;
        }
        if lit {
            p.fill(a, BAND);
        }
        let color = if lit { ui_color_highlight } else { ui_color_text };
        let name = p.cut(&m.name(*r), c.x - a.x - l.fh);
        p.text(a.x + l.fh / 2, c.y, &name, color);
        if m.row_changed(*r) {
            p.fill(Rect { x: a.x + l.fh / 8, y: c.y + l.fh * 3 / 8, w: l.fh / 4, h: l.fh / 4 }, GREEN);
        }
        let shown = m.text(*r);
        if let Some(t) = st.entry(i) {
            // waiting for a key, or a field being typed in
            let e = c.grown(line);
            p.fill(e, BLACK);
            p.frame(e, LIGHT_BRONZE);
            let mut t = t;
            while p.width(&t) > c.w - l.fh / 2 {
                t.remove(0); // the end of a long command is where the typing goes on
            }
            p.text(c.x + l.fh / 4, c.y, &t, ui_color_highlight);
            continue;
        }
        let color = if m.conflict(*r).is_some() { WARN } else { color };
        match r {
            Row::Set(s) if matches!(s.kind, Kind::KeyName | Kind::Input) => key(p, c, &shown, color, lit),
            Row::Set(s) => value(p, l, n, s, m.get(s), &shown, lit),
            Row::Action(_) | Row::Console(_) => key(p, c, &shown, color, lit),
            _ => {
                let b = Rect { x: c.x + c.w - l.fh * 8, w: l.fh * 8, ..c }.grown(-line);
                p.button(b, &shown, lit);
            }
        }
    }
    if rows.len() > l.rows {
        p.fill(l.scroll, [0, 0, 0, 170]);
        let part = |n: usize| (l.scroll.h as usize * n / rows.len()) as i32;
        p.fill(Rect { y: l.scroll.y + part(first), h: part(l.rows), ..l.scroll }, BRONZE);
    }
    p.fill(Rect { y: l.help.y - l.fh / 4, h: line, ..l.help }, BRONZE);
    let (help, when, bad) = st.help();
    let width = |s: &str| unsafe { p.width(s) };
    for (i, t) in wrap(&help, l.help.w, &width).iter().take(3).enumerate() {
        p.text(l.help.x, l.help.y + i as i32 * l.fh, t, if bad { WARN } else { ui_color_text });
    }
    p.text(l.help.x, l.help.y + 3 * l.fh, &p.cut(&when, l.help.w), GREY);
    for (i, t) in ["Save", "Defaults", "Cancel"].iter().enumerate() {
        p.button(l.buttons[i], t, sel == rows.len() + i || (st.ask.is_none() && l.buttons[i].has(mouse.0, mouse.1)));
    }
}

/// The lines of a question at this size (its frame depends on them).
pub unsafe fn ask_lines(s: &Screen, l: &Layout, a: &Ask) -> alloc::vec::Vec<String> {
    let p = Pen { scale: s.scale, fh: l.fh };
    wrap(&a.text(), l.ask(1, 1).0.w - 2 * l.fh, &|t: &str| unsafe { p.width(t) })
}

unsafe fn question(p: &Pen, s: &Screen, l: &Layout, a: &Ask, mouse: (i32, i32)) {
    let lines = ask_lines(s, l, a);
    let (r, buttons) = l.ask(lines.len(), a.buttons.len());
    p.fill(r.grown(3 * p.line()), BLACK);
    p.marble(r);
    p.frame(r.grown(-3 * p.line()), LIGHT_BRONZE);
    for (i, t) in lines.iter().enumerate() {
        p.centred(Rect { x: r.x + l.fh, y: r.y + l.fh * (i as i32 + 1) + l.fh / 2, w: r.w - 2 * l.fh, h: l.fh }, t, ui_color_text);
    }
    for (i, t) in a.buttons.iter().enumerate() {
        p.button(buttons[i], t, i == a.focus || buttons[i].has(mouse.0, mouse.1));
    }
}

/// `over`: only a question, over the main menu.
pub unsafe fn draw(st: &State, over: bool, mouse: (i32, i32)) {
    let s = screen(over);
    let l = layout(&s);
    let p = Pen { scale: s.scale, fh: l.fh };
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let shifted = exp_ws_clip_shifted; // set_clip clears it
    gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
    if !over {
        p.fill(Rect { x: 0, y: 0, w: s.w, h: s.h }, BLACK);
        pages(&p, &l, st, mouse);
    }
    if let Some(a) = &st.ask {
        question(&p, &s, &l, a, mouse);
    }
    gr_set_clip(cx, cy, cw, ch);
    exp_ws_clip_shifted = shifted;
}

/// Does every text fit its place at this game size? One line that says so, for the agent command.
pub unsafe fn fit(m: &super::game_page_model::Model) -> String {
    let s = screen(false);
    let l = layout(&s);
    let p = Pen { scale: s.scale, fh: l.fh };
    let width = |s: &str| unsafe { p.width(s) };
    let (mut names, mut values, mut helps, mut n) = (0, 0, 0, 0);
    let mut bad = String::new();
    let name_w = l.control(0).x - l.row(0).x - l.fh;
    for page in 0..PAGES.len() {
        if width(PAGES[page].1) > l.tabs[page].w {
            bad = format!("{bad} [tab {}]", PAGES[page].1);
        }
        for r in m.rows(page).into_iter().filter(|r| r.can_select()) {
            n += 1;
            if width(&m.name(r)) > name_w {
                names += 1;
                bad = format!("{bad} [{}]", m.name(r));
            }
            if wrap(&m.help(r), l.help.w, &width).len() > 3 {
                helps += 1;
                bad = format!("{bad} [{}]", m.help(r));
            }
            if let Row::Set(set) = r {
                for t in set.rows() {
                    if width(short(t.1)) > l.control(0).w - 3 * l.fh {
                        values += 1;
                        bad = format!("{bad} [{}]", t.1);
                    }
                }
            }
        }
    }
    format!("screen {}x{} text {} panel {}x{} rows {}; {n} rows of the pages: too wide: {names} names, {values} list rows, {helps} helps{bad}",
            s.w, s.h, l.fh, l.panel.w, l.panel.h, l.rows)
}
