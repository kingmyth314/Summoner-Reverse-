//! The picture of the settings pages and of the battle setup: a `Sheet` with its lines, and the question over it. Everything is measured from the height of the text (game_page_layout.rs), and the text is drawn at the game's height over 768:
//! the pages keep their size at every [Display] InterfaceScale. The marble is the game's own message box picture, which is always loaded; frames, ticks and sliders are
//! drawn. Coordinates are the game's pixels without the interface's shift for wide screens (rs_gr2d_*, not ui_gr_*).
use super::game_page::{State, BUTTONS};
use super::game_page_layout::{field, Layout, Rect, SETTINGS_TABS};
use super::game_page_model::{position, range, short, typed, wrap, Row, PAGES};
use super::ini::{atoi, z};
use super::page_parts::{Dialog, List};
use super::table::{Kind, Page, Setting};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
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

/// Round 22: what was said (history.rs).
#[path = "text_page.rs"]
pub mod text_page;
/// Round 23: the encyclopedia (encyclopedia/page.rs).
#[path = "../encyclopedia/draw.rs"]
pub mod book_page;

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

pub unsafe fn layout_of(s: &Screen, tabs: &[i32], buttons: usize) -> Layout {
    Layout::new(s.w, s.h, (gr_get_font_height(-1) as f32 * s.scale + 0.5) as i32, tabs, buttons)
}
pub unsafe fn layout(s: &Screen) -> Layout {
    layout_of(s, &SETTINGS_TABS[..PAGES.len() - 1], BUTTONS.len())
}
/// The layout of the page that is shown.
pub unsafe fn layout_for(s: &Screen, st: &State) -> Layout {
    let Some(m) = &st.model else { return layout(s) };
    let l = layout_of(s, &SETTINGS_TABS[..m.pages()], BUTTONS.len());
    if PAGES[st.page].0 != Page::Mods {
        return l;
    }
    let mut l = l.with_help(5);
    l.side = st.mod_row().map(|_| ["Move up", "Move down", "Read all"]);
    l
}

/// The bytes of a text for the game's fonts, which are Latin-1.
fn glyphs(s: &str) -> Vec<u8> {
    s.chars().map(|c| u8::try_from(c).unwrap_or(b'?')).collect()
}

struct Pen {
    scale: f32,
    fh: i32,
}

impl Pen {
    unsafe fn width(&self, s: &str) -> i32 {
        let (mut w, mut h) = (0, 0);
        gr_get_string_size(&mut w, &mut h, z(&glyphs(s)).as_ptr() as _, -1, -1);
        (w as f32 * self.scale + 0.9) as i32
    }
    unsafe fn color(&self, c: Color) {
        gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32);
    }
    unsafe fn big(&self, x: i32, y: i32, s: &str, c: Color, by: f32) {
        self.color(c);
        gr_string_scaled(x as f32, y as f32, z(&glyphs(s)).as_ptr() as _, self.scale * by, gr_string_mode);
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

/// The right part of a line.
pub enum Control {
    /// On or off.
    Check(bool),
    /// Where its value is, 0 to 1; whether a click on the number starts a field.
    Slider(f64, bool),
    /// One of a list, between two arrows.
    Choice,
    /// A value that Enter or a click asks for.
    Field,
    Button,
    /// Only to read.
    Text,
}

pub struct Line {
    pub name: String,
    /// None: a heading.
    pub control: Option<Control>,
    pub shown: String,
    /// The dot of a change that is not saved.
    pub changed: bool,
    pub warn: bool,
    /// What stands in the field while it waits for a key or is typed in.
    pub entry: Option<String>,
    /// There is no value: the name has the whole line.
    pub wide: bool,
}

/// The help: up to three lines and whether they warn, and the grey line under them with the same.
pub struct Help {
    pub text: (String, bool),
    pub under: (String, bool),
}

/// A screen of rows. `line` is asked for the rows that are seen.
pub struct Sheet<'a> {
    pub title: String,
    pub tabs: &'a [&'a str],
    pub tab: usize,
    pub rows: usize,
    pub line: &'a dyn Fn(usize) -> Line,
    pub list: List,
    pub help: Help,
    pub buttons: &'a [&'a str],
    /// A question is over it.
    pub asking: bool,
}

/// The value of line `i` on the screen.
unsafe fn value(p: &Pen, l: &Layout, i: usize, control: &Control, shown: &str, color: Color, lit: bool) {
    let c = l.control(i);
    match *control {
        Control::Check(on) => {
            let b = Rect { w: c.h, ..c }.grown(-p.line());
            p.check(b, on, lit);
            p.text(b.x + l.fh * 3 / 2, c.y, &p.cut(shown, c.w - l.fh * 3 / 2), color);
        }
        Control::Slider(place, typed) => {
            let b = l.bar(i);
            let b = Rect { y: b.y + b.h / 4, h: b.h / 2, ..b };
            p.fill(b, BLACK);
            let full = (b.w as f64 * place) as i32;
            p.fill(Rect { w: full, ..b }, if lit { GREEN } else { DARK_GREEN });
            p.frame(b, BRONZE);
            let k = (l.fh / 4).max(3);
            p.fill(Rect { x: b.x + full - k / 2 - 1, y: c.y - 1, w: k + 2, h: c.h + 2 }, BLACK);
            p.fill(Rect { x: b.x + full - k / 2, y: c.y, w: k, h: c.h }, if lit { LIGHT_BRONZE } else { BRONZE });
            let t = Rect { x: b.x + b.w + l.fh / 2, w: c.x + c.w - b.x - b.w - l.fh / 2, ..c };
            if typed {
                p.fill(Rect { y: t.y + t.h, h: 1, ..t }, BRONZE);
            }
            p.centred(t, shown, color);
        }
        Control::Field => key(p, c, shown, color, lit),
        Control::Choice => {
            let inner = c.w - 3 * l.fh;
            let t = if p.width(shown) > inner { short(shown) } else { shown };
            let arrow = if lit { GREEN } else { BRONZE };
            p.text(c.x, c.y, "<", arrow);
            p.text(c.x + c.w - p.width(">"), c.y, ">", arrow);
            p.centred(Rect { x: c.x + l.fh * 3 / 2, w: inner, ..c }, t, color);
        }
        Control::Button => {
            let b = Rect { x: c.x + c.w - l.fh * 8, w: l.fh * 8, ..c }.grown(-p.line());
            p.button(b, shown, lit);
        }
        Control::Text => {
            let t = p.cut(shown, c.w);
            p.text(c.x + c.w - p.width(&t), c.y, &t, color);
        }
    }
}

unsafe fn key(p: &Pen, c: Rect, s: &str, color: Color, lit: bool) {
    p.fill(c, [0, 0, 0, 170]);
    p.fill(Rect { y: c.y + c.h, h: p.line(), ..c }, if lit { LIGHT_BRONZE } else { BRONZE });
    p.centred(c, s, color);
}

/// A field with its cursor; the end of a long text is where the typing goes on.
unsafe fn typing(p: &Pen, c: Rect, text: &str) {
    let e = c.grown(p.line());
    p.fill(e, BLACK);
    p.frame(e, LIGHT_BRONZE);
    let mut t: String = text.into();
    while p.width(&t) > c.w - p.fh / 2 {
        t.remove(0);
    }
    p.text(c.x + p.fh / 4, c.y + (c.h - p.fh) / 2, &t, ui_color_highlight);
}

unsafe fn sheet(p: &Pen, l: &Layout, s: &Sheet, mouse: (i32, i32)) {
    let line = p.line();
    p.fill(l.panel.grown(3 * line), BLACK);
    p.marble(l.panel);
    p.frame(l.panel.grown(-3 * line), BRONZE);
    // the title and its line, as on the game's Options screen
    let title = p.cut(&s.title, l.title.w * 5 / 7);
    p.big(l.title.x, l.title.y, &title, GREEN, 1.35);
    let x = l.title.x + (p.width(&title) as f32 * 1.35) as i32 + l.fh / 2;
    p.fill(Rect { x, y: l.title.y + l.fh * 2 / 3, w: l.title.x + l.title.w - x, h: 2 * line }, BRONZE);
    for (i, t) in l.tabs.iter().enumerate() {
        let on = i == s.tab;
        p.fill(*t, if on { [10, 58, 20, 255] } else { [0, 8, 1, 200] });
        p.frame(*t, if on { LIGHT_BRONZE } else { BRONZE });
        p.centred(*t, s.tabs[i], if on { GREEN } else if t.has(mouse.0, mouse.1) { ui_color_highlight } else { ui_color_text });
    }
    let List { at: sel, first } = s.list;
    for i in (first..s.rows).take(l.rows) {
        let (n, lit) = (i - first, i == sel);
        let (a, c) = (l.row(n), l.control(n));
        let v = (s.line)(i);
        let Some(control) = &v.control else {
            p.text(a.x, c.y, &v.name, GREEN);
            let x = a.x + p.width(&v.name) + l.fh / 2;
            p.fill(Rect { x, y: a.y + a.h / 2, w: a.x + a.w - x - l.fh / 4, h: line }, BRONZE);
            continue;
        };
        if lit {
            p.fill(a, BAND);
        }
        let color = if lit { ui_color_highlight } else { ui_color_text };
        let name = p.cut(&v.name, if v.wide { a.w } else { c.x - a.x } - l.fh);
        p.text(a.x + l.fh / 2, c.y, &name, color);
        if v.changed {
            p.fill(Rect { x: a.x + l.fh / 8, y: c.y + l.fh * 3 / 8, w: l.fh / 4, h: l.fh / 4 }, GREEN);
        }
        match &v.entry {
            Some(t) => typing(p, c, t),
            None => value(p, l, n, control, &v.shown, if v.warn { WARN } else { color }, lit),
        }
    }
    if s.rows > l.rows {
        p.fill(l.scroll, [0, 0, 0, 170]);
        let part = |n: usize| (l.scroll.h as usize * n / s.rows) as i32;
        p.fill(Rect { y: l.scroll.y + part(first), h: part(l.rows), ..l.scroll }, BRONZE);
    }
    p.fill(Rect { y: l.help.y - l.fh / 4, h: line, ..l.help }, BRONZE);
    let width = |s: &str| unsafe { p.width(s) };
    let tone = |bad: bool, c: Color| if bad { WARN } else { c };
    // a warning is the first paragraph
    let text = s.help.text.0.split('\n').enumerate().flat_map(|(n, t)| wrap(t, l.help_width(), &width).into_iter().map(move |t| (t, n)));
    let fits = l.help_lines();
    let mut text: Vec<_> = text.take(fits + 1).collect();
    if text.len() > fits {
        text.truncate(fits);
        text[fits - 1].0 += "...";
    }
    for (i, (t, n)) in text.iter().enumerate() {
        p.text(l.help.x, l.help.y + i as i32 * l.fh, t, tone(s.help.text.1 && *n == 0, ui_color_text));
    }
    p.text(l.help.x, l.help.y + fits as i32 * l.fh, &p.cut(&s.help.under.0, l.help_width()), tone(s.help.under.1, GREY));
    for (r, t) in l.side_buttons().into_iter().zip(l.side.iter().flatten()) {
        p.button(r, t, !s.asking && r.has(mouse.0, mouse.1));
    }
    for (i, t) in s.buttons.iter().enumerate() {
        p.button(l.buttons[i], t, sel == s.rows + i || (!s.asking && l.buttons[i].has(mouse.0, mouse.1)));
    }
}

/// The lines of a question at this size (its frame depends on them).
unsafe fn ask_lines(p: &Pen, l: &Layout, d: &Dialog) -> Vec<String> {
    d.text().split('\n').flat_map(|t| wrap(t, l.ask(1, 1).0.w - 2 * l.fh, &|t: &str| unsafe { p.width(t) }))
        .take((l.panel.h / l.fh - 7).max(1) as usize).collect()
}
/// The button of a question under the mouse.
pub unsafe fn ask_click(s: &Screen, l: &Layout, d: &Dialog, mouse: (i32, i32)) -> Option<usize> {
    d.click(l, ask_lines(&Pen { scale: s.scale, fh: l.fh }, l, d).len(), mouse)
}

unsafe fn question(p: &Pen, l: &Layout, d: &Dialog, mouse: (i32, i32)) {
    let lines = ask_lines(p, l, d);
    let (r, buttons) = l.ask(d.rows(lines.len()), d.buttons.len());
    p.fill(r.grown(3 * p.line()), BLACK);
    p.marble(r);
    p.frame(r.grown(-3 * p.line()), LIGHT_BRONZE);
    for (i, t) in lines.iter().enumerate() {
        p.centred(Rect { x: r.x + l.fh, y: r.y + l.fh * (i as i32 + 1) + l.fh / 2, w: r.w - 2 * l.fh, h: l.fh }, t, ui_color_text);
    }
    if let Some((f, _)) = &d.field {
        typing(p, field(r, buttons[0], l.fh), &f.shown());
    }
    for (i, t) in d.buttons.iter().enumerate() {
        p.button(buttons[i], t, i == d.focus || buttons[i].has(mouse.0, mouse.1));
    }
}

/// A sheet over a black picture, and a question over it; without a sheet only the question.
pub unsafe fn draw_sheet(s: &Screen, l: &Layout, sheet_: Option<&Sheet>, d: Option<&Dialog>, mouse: (i32, i32)) {
    let p = Pen { scale: s.scale, fh: l.fh };
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let shifted = exp_ws_clip_shifted; // set_clip clears it
    gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
    if let Some(v) = sheet_ {
        p.fill(Rect { x: 0, y: 0, w: s.w, h: s.h }, BLACK);
        sheet(&p, l, v, mouse);
    }
    if let Some(d) = d {
        question(&p, l, d, mouse);
    }
    gr_set_clip(cx, cy, cw, ch);
    exp_ws_clip_shifted = shifted;
}

/// How a setting's value is shown.
fn control_of(s: &'static Setting, v: &[u8]) -> Control {
    match s.kind {
        Kind::Switch => Control::Check(atoi(v) != 0),
        _ if range(s).is_some() => Control::Slider(position(s, v), typed(s)),
        Kind::KeyName | Kind::Input => Control::Field,
        _ => Control::Choice,
    }
}

/// The settings pages. `over`: only a question, over the main menu.
pub unsafe fn draw(st: &State, over: bool, mouse: (i32, i32)) {
    let s = screen(over);
    let l = layout_for(&s, st);
    let d = st.ask.as_ref().map(|a| &a.dialog);
    let Some(m) = st.model.as_ref().filter(|_| !over) else { return draw_sheet(&s, &l, None, d, mouse) };
    let rows = m.rows(st.page);
    let line = |i: usize| {
        let r = rows[i];
        let control = match r {
            Row::Head(_) => None,
            Row::Set(s) => Some(control_of(s, m.get(s))),
            Row::Style => Some(Control::Choice),
            Row::Action(_) | Row::Console(_) => Some(Control::Field),
            Row::Mod(i) => m.mods.as_ref().map(|m| Control::Check(m.is_on(i))),
            Row::NoMods | Row::Shared(_) => Some(Control::Text),
            _ => Some(Control::Button),
        };
        Line { name: m.name(r), control, shown: m.text(r), changed: m.row_changed(r), warn: m.conflict(r).is_some() || m.mods.as_ref().is_some_and(|m| m.left_out(r)), entry: st.entry(i), wide: false }
    };
    let (help, when, bad) = st.help();
    let sheet = Sheet {
        title: format!("Settings: {}", PAGES[st.page].2),
        tabs: &PAGES.each_ref().map(|p| p.1)[..m.pages()],
        tab: st.page,
        rows: rows.len(),
        line: &line,
        list: st.lists[st.page],
        help: Help { text: (help, bad), under: (when, false) },
        buttons: &BUTTONS,
        asking: st.ask.is_some(),
    };
    draw_sheet(&s, &l, Some(&sheet), d, mouse);
}

/// Does every text of a screen fit? The names beside a value, the values of lists, the helps in three lines. What does not is named.
pub unsafe fn fit_texts(s: &Screen, l: &Layout, tabs: &[&str], names: &[String], values: &[String], helps: &[String]) -> String {
    let p = Pen { scale: s.scale, fh: l.fh };
    let width = |s: &str| unsafe { p.width(s) };
    let c = l.control(0);
    let too_wide = |all: &[String], w: i32| all.iter().filter(|t| width(t) > w).cloned().collect::<Vec<_>>();
    let tabs: Vec<_> = tabs.iter().enumerate().filter(|(i, t)| width(t) > l.tabs[*i].w).map(|t| String::from(*t.1)).collect();
    let names = too_wide(names, c.x - l.row(0).x - l.fh);
    let values = too_wide(values, c.w - 3 * l.fh);
    let long: Vec<_> = helps.iter().filter(|t| wrap(t, l.help.w, &width).len() > 3).cloned().collect();
    format!("screen {}x{} text {} rows {}: too wide: {} tabs, {} names, {} values, {} helps {tabs:?} {names:?} {values:?} {long:?}", s.w, s.h, l.fh, l.rows, tabs.len(), names.len(),
            values.len(), long.len())
}

/// Does every text fit its place at this game size? One line that says so, for the agent command.
pub unsafe fn fit(m: &super::game_page_model::Model) -> String {
    let s = screen(false);
    let l = layout_of(&s, &SETTINGS_TABS[..m.pages()], BUTTONS.len());
    let p = Pen { scale: s.scale, fh: l.fh };
    let width = |s: &str| unsafe { p.width(s) };
    let (mut names, mut values, mut helps, mut n) = (0, 0, 0, 0);
    let mut bad = String::new();
    let name_w = l.control(0).x - l.row(0).x - l.fh;
    for page in 0..m.pages() {
        if width(PAGES[page].1) > l.tabs[page].w {
            bad = format!("{bad} [tab {}]", PAGES[page].1);
        }
        for r in m.rows(page).into_iter().filter(|r| r.can_select() && !matches!(r, Row::Mod(_) | Row::NoMods | Row::Shared(_))) {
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
