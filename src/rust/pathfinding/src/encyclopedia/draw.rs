//! The picture of the encyclopedia's page (page.rs), in the look of the settings pages. A child of settings/game_page_draw.rs, whose pen it uses.
use super::*;
use crate::encyclopedia::page::{is_finished, Focus, Places, State, Tone, PARTS};

extern "C" {
    static dialogue_color_blue: Color;
    static dialogue_color_green: Color;
}
/// Our own words, and a link.
const NOTE: Color = [190, 165, 220, 255];
const LINK: Color = [120, 200, 235, 255];

pub struct Page {
    s: Screen,
    p: Pen,
    pub places: Places,
}

impl Page {
    pub unsafe fn new() -> Page {
        let mut s = screen(false);
        s.scale *= crate::text_size::factor();
        let fh = ((gr_get_font_height(-1) as f32 * s.scale + 0.5) as i32).max(1);
        Page { p: Pen { scale: s.scale, fh }, places: Places::new(s.w, s.h, fh), s }
    }
    pub unsafe fn measure(&self, s: &str) -> i32 {
        self.p.width(s)
    }
}

unsafe fn bar(p: &Pen, r: Rect, first: usize, fits: usize, n: usize) {
    if n > fits {
        p.fill(r, [0, 0, 0, 170]);
        let part = |k: usize| (r.h as i64 * k as i64 / n as i64) as i32;
        let h = part(fits).max(p.fh / 2);
        p.fill(Rect { y: r.y + part(first).min(r.h - h), h, ..r }, BRONZE);
    }
}
/// The mark of what is new: a small green square.
unsafe fn mark(p: &Pen, x: i32, y: i32) {
    let d = (p.fh * 3 / 8).max(3);
    p.fill(Rect { x: x - 1, y: y - 1, w: d + 2, h: d + 2 }, BLACK);
    p.fill(Rect { x, y, w: d, h: d }, GREEN);
}

pub unsafe fn draw(page: &Page, s: &State, mouse: (i32, i32)) {
    let (p, l, line) = (&page.p, &page.places, page.p.line());
    let fh = l.fh;
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let shifted = exp_ws_clip_shifted; // set_clip clears it
    gr_set_clip(0, 0, gr_screen_width(), gr_screen_height());
    p.fill(Rect { x: 0, y: 0, w: page.s.w, h: page.s.h }, BLACK);
    p.marble(l.panel);
    p.frame(l.panel.grown(-3 * line), BRONZE);
    let title = "Encyclopedia";
    p.big(l.title.x, l.title.y, title, GREEN, 1.35);
    let x = l.title.x + (p.width(title) as f32 * 1.35) as i32 + fh / 2;
    p.fill(Rect { x, y: l.title.y + fh * 2 / 3, w: l.title.x + l.title.w - x, h: 2 * line }, BRONZE);

    let searching = !s.filter.trim().is_empty();
    // the counts of a search, in brackets when they fit on every tab
    let named = |i: usize, t: &Rect| p.width(&format!("{} ({})", PARTS[i].1, s.counts[i])) <= t.w - fh * 3 / 4;
    let brackets = l.tabs.iter().enumerate().all(|(i, t)| named(i, t));
    for (i, t) in l.tabs.iter().enumerate() {
        let on = i == s.part;
        p.fill(*t, if on { [10, 58, 20, 255] } else { [0, 8, 1, 200] });
        p.frame(*t, if on { LIGHT_BRONZE } else { BRONZE });
        let (name, n) = (PARTS[i].1, s.counts[i]);
        let name = match (searching, brackets) {
            (false, _) => name.into(),
            (_, true) => format!("{name} ({n})"),
            _ => format!("{name} {n}"),
        };
        p.centred(*t, &name, if on { GREEN } else if t.has(mouse.0, mouse.1) { ui_color_highlight } else { ui_color_text });
        if s.part_marked(i) {
            mark(p, t.x + t.w - fh * 5 / 8, t.y + fh / 4);
        }
    }

    // the search and the list
    if s.filter.is_empty() {
        p.fill(l.search, [0, 0, 0, 170]);
        p.frame(l.search, BRONZE);
        p.text(l.search.x + fh / 4, l.search.y + (l.search.h - fh) / 2, &p.cut("Type to search", l.search.w - fh / 2), GREY);
    } else {
        typing(p, l.search, &format!("{}_", s.filter));
    }
    let over = s.entry_at(l, mouse);
    for n in 0..l.list_fits() {
        let Some(row) = s.lines.get(s.list_first + n) else { break };
        let r = l.list_row(n);
        let y = r.y + (r.h - fh) / 2;
        let Some(i) = row.entry else {
            p.text(r.x, y, &row.text, GREY);
            let x = r.x + p.width(&row.text) + fh / 2;
            p.fill(Rect { x, y: y + fh / 2, w: r.x + r.w - x, h: line }, BRONZE);
            continue;
        };
        let on = s.at == Some(i);
        if on {
            p.fill(r, if s.focus == Focus::List { [24, 84, 34, 220] } else { BAND });
        }
        if s.marks[i] && row.first {
            mark(p, r.x + fh / 4, r.y + (r.h - fh * 3 / 8) / 2);
        }
        let color = if on || over == Some(i) { ui_color_highlight } else if is_finished(&s.entries[i]) { GREY } else { ui_color_text };
        p.text(r.x + fh * 3 / 4 + if row.first { 0 } else { fh / 2 }, y, &row.text, color);
        if !row.note.is_empty() {
            p.text(r.x + r.w - fh / 4 - p.width(&row.note), y, &row.note, GREY);
        }
    }
    bar(p, l.list_bar, s.list_first, l.list_fits(), s.lines.len());
    p.fill(Rect { x: l.text.x - fh * 5 / 8, y: l.search.y, w: line, h: l.text.y + l.text.h - l.search.y }, BRONZE);

    // the text
    let hover = s.link_at(l, mouse);
    for n in 0..l.text_fits() {
        let Some(row) = s.text.rows.get(s.text_first + n) else { break };
        let r = l.text_row(n);
        if row.hit {
            p.fill(r, BAND);
        }
        let mut x = r.x + row.indent;
        for (t, tone) in &row.runs {
            let lit = row.go.is_some() && (row.go == hover || row.go == s.link && s.focus == Focus::Text);
            let c = match tone {
                Tone::Title | Tone::Head => GREEN,
                Tone::Text => ui_color_text,
                Tone::Name => LIGHT_BRONZE,
                Tone::Small => GREY,
                Tone::Question => ui_color_highlight,
                Tone::Speech => dialogue_color_blue,
                Tone::Told => dialogue_color_green,
                Tone::Note => NOTE,
                Tone::Link => if lit { ui_color_highlight } else { LINK },
                Tone::Hint => WARN,
            };
            p.text(x, r.y, t, c);
            let w = p.width(t);
            if *tone == Tone::Link {
                p.fill(Rect { x, y: r.y + fh - line, w, h: line }, if lit { ui_color_highlight } else { [LINK[0] / 2, LINK[1] / 2, LINK[2] / 2, 255] });
            }
            x += w;
            if *tone == Tone::Title && s.text.rows.get(s.text_first + n + 1).is_none_or(|r| r.runs.first().is_none_or(|r| r.1 != Tone::Title)) {
                p.fill(Rect { x: x + fh / 2, y: r.y + fh / 2, w: r.x + r.w - x - fh / 2, h: line }, BRONZE);
            }
        }
    }
    bar(p, l.text_bar, s.text_first, l.text_fits(), s.text.rows.len());

    let f = l.foot;
    p.fill(Rect { y: f.y - fh / 4, h: line, ..f }, BRONZE);
    let over = |r: Rect| r.has(mouse.0, mouse.1);
    let mut x = f.x;
    if s.can_go_back() {
        p.button(l.back, "Back", over(l.back));
        x += l.back.w + fh / 2;
    }
    p.button(l.close, "Close", over(l.close));
    let room = l.close.x - fh / 2 - x;
    let help = match s.focus {
        _ if searching => ["Esc ends the search. Tab: next part. Right: into the text", "Esc ends the search. Tab: next part", "Esc ends the search", "Esc"],
        Focus::List => ["Arrows: choose. Right: into the text. Tab: next part. Esc: close", "Tab: next part. Right: into the text", "Tab: next part", "Tab"],
        Focus::Text => ["Arrows: read and go to links. Enter: open. Left: to the list", "Enter: open a link. Left: to the list", "Left: to the list", "Left"],
    };
    let help = help.into_iter().find(|t| p.width(t) <= room).unwrap_or("");
    p.text(x, f.y + (f.h - fh) / 2, help, GREY);
    gr_set_clip(cx, cy, cw, ch);
    exp_ws_clip_shifted = shifted;
}
