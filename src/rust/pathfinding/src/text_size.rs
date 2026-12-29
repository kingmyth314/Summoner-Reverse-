//! Larger text (round 21, 2026-12-29, src/rust/notes/r21-text.md; `[Display] TextSize` = 100, 125 or 150 percent; 100 = off, the original). Not in the original.
//!
//! The one place that knows the size. A function that draws or measures running text enters a [`Scope`]; until it leaves, gr2d.rs's strings, string sizes, font
//! heights and line breaks are all in that size, so what is measured is what is drawn. Outside a scope, and always at 100, gr2d.rs takes the original path.
//! The key is read once, when the fonts are loaded; until then the size is 100.

use alloc::vec::Vec;

/// A TextSize the game uses: what is not from 100 to 150 becomes the nearest that is.
pub fn percent(ini: i32) -> i32 {
    ini.clamp(100, 150)
}

/// v pixels of the original, in the size.
pub fn scaled(v: i32, factor: f32) -> i32 {
    if factor == 1.0 {
        return v;
    }
    let p = v as f64 * factor as f64;
    (if p < 0.0 { p - 0.5 } else { p + 0.5 }) as i32
}

/// The width of a text whose glyphs' steps add up to `sum`: never less than what is drawn.
pub fn width(sum: i32, factor: f32) -> i32 {
    let p = sum as f64 * factor as f64 - 1e-3;
    p as i32 + ((p as i32 as f64) < p) as i32
}

/// Which of the game's own fonts (their heights, the smallest first) serves a text that is to be `want` pixels high, and how much its glyphs are scaled: the smallest
/// font that is high enough, else the largest. A scale within 3 % of 1 is 1: glyphs drawn pixel for pixel are the sharpest.
pub fn pick(want: f32, heights: &[i32]) -> (usize, f32) {
    let i = heights.iter().position(|&h| h as f32 >= want * 0.97).unwrap_or(heights.len() - 1);
    let f = want / heights[i] as f32;
    (i, if (f - 1.0).abs() < 0.03 { 1.0 } else { f })
}

/// One direction of a glyph's picture: `n` source pixels from `src`, drawn from `at` (scaled by `factor`), inside [lo, hi]. (first screen pixel, size on the
/// screen, first source pixel, source pixels). Whole source pixels only, so a cut glyph loses at most one screen pixel more than it must, and never leaves the clip.
pub fn clip(at: i32, src: i32, n: i32, factor: f32, lo: i32, hi: i32) -> Option<(i32, i32, i32, i32)> {
    let edge = |c: i32| at + scaled(c, factor);
    let (mut a, mut b) = (0, n);
    while a < b && edge(a) < lo {
        a += 1;
    }
    while b > a && edge(b) > hi + 1 {
        b -= 1;
    }
    (edge(b) > edge(a)).then(|| (edge(a), edge(b) - edge(a), src + a, b - a))
}

/// New places in a `size` x `size` atlas for glyphs of these widths, one empty pixel between them (the game packs them edge to edge, and a scaled glyph is filtered: its
/// neighbours would show as thin lines beside it). None when they do not fit.
pub fn apart(widths: &[i32], h: i32, size: i32) -> Option<Vec<(i32, i32)>> {
    let (mut x, mut y) = (0, 0);
    let places = widths.iter().map(|w| {
        if x + w + 1 >= size {
            (x, y) = (0, y + h + 1);
        }
        x += w + 1;
        (x - w - 1, y)
    });
    let places: Vec<_> = places.collect();
    (y + h < size).then_some(places)
}

/// Breaks a line at its spaces so that no line is wider than `max`, where a break fits (a word is never cut): spaces become line breaks, the length stays.
pub fn wrap(text: &mut [u8], max: i32, width: impl Fn(&[u8]) -> i32) {
    let (mut start, mut space) = (0, None);
    for i in 0..=text.len() {
        let c = text.get(i).copied().unwrap_or(b'\n');
        if c != b' ' && c != b'\n' {
            continue;
        }
        if let Some(s) = space {
            if width(&text[start..i]) > max {
                text[s] = b'\n';
                start = s + 1;
            }
        }
        space = (c == b' ').then_some(i);
        if c == b'\n' {
            start = i + 1;
        }
    }
}

/// The factor for one line of a fixed width: `factor`, or as much of it as `room` holds of a text `width` wide at 100 %.
pub fn fit(width: i32, room: i32, factor: f32) -> f32 {
    if width <= 0 || width as f32 * factor <= room as f32 { factor } else { (room as f32 / width as f32).clamp(1.0, factor) }
}

/// The factor for what people say over their heads: up to five lines and the name must stand in a third of the screen's height, less the interface (render_scene.rs).
pub fn speech_factor(screen_h: i32, font_h: i32, factor: f32) -> f32 {
    (((screen_h - 120) / 3 - 30) as f32 / (6 * font_h.max(1)) as f32).clamp(1.0, factor)
}

/// The factor for a box `h` high at 100 % that has `room` lines: `factor`, or the largest that keeps it inside. Never below 1.
pub fn room(h: i32, room: i32, factor: f32) -> f32 {
    if h <= 0 { factor } else { (room as f32 / h as f32).clamp(1.0, factor) }
}

/// In play's smaller space (play_space.rs) `speech_factor` would leave most of what people say at 100 %: there each text has a factor of its own, from its
/// width and lines at 100 % and the name above it, in the same half and third of the screen.
pub fn speech_fit(w: i32, lines: i32, font_h: i32, screen: (i32, i32), factor: f32) -> f32 {
    room((lines + 1) * font_h, (screen.1 - 120) / 3 - 30, fit(w, screen.0 / 2 - 30, factor))
}

/// The conversation's panel in the size: the original's rectangle (x, y, w, h in the interface's layout), the layout's left edge on the screen, the screen's width.
/// It grows about its middle, stays the original's distance from both sides of the screen, and gets narrower than its height asks for when the screen is.
pub fn panel(r: [i32; 4], left: i32, screen_w: i32, factor: f32) -> [i32; 4] {
    if factor == 1.0 {
        return r;
    }
    let margin = r[0].min(screen_w - r[2]).max(0);
    let w = scaled(r[2], factor).min(screen_w - 2 * margin).max(r[2]);
    let mid = left + r[0] + r[2] / 2;
    let x = (mid - w / 2).min(screen_w - margin - w).max(margin);
    [x - left, r[1], w, scaled(r[3], factor)]
}

#[cfg(test)]
#[path = "text_size_tests.rs"]
mod tests;

#[cfg(not(test))]
pub use game::*;
#[cfg(not(test))]
mod game {
    use core::ffi::c_char;
    static mut PERCENT: i32 = 100;
    static mut SCOPE: f32 = 1.0;
    static mut LARGER_FONT: i32 = -1;

    /// The size of the texts, 1.0 to 1.5.
    pub fn factor() -> f32 {
        // SAFETY: written once, at the start of the game, on the only thread that draws text.
        unsafe { PERCENT as f32 / 100.0 }
    }
    /// v pixels of the original, in the size.
    pub fn px(v: i32) -> i32 {
        super::scaled(v, factor())
    }
    pub fn on() -> bool {
        factor() != 1.0
    }

    /// While it lives, text is drawn and measured in the size. Scopes may stand in each other; the inner one counts.
    pub struct Scope(f32);
    impl Scope {
        pub fn enter() -> Scope {
            Scope::at(factor())
        }
        /// A size of the caller's own.
        pub fn at(factor: f32) -> Scope {
            // SAFETY: only the game's main thread draws and measures text.
            unsafe {
                let old = SCOPE;
                SCOPE = factor;
                Scope(old)
            }
        }
    }
    impl Drop for Scope {
        fn drop(&mut self) {
            unsafe { SCOPE = self.0 }
        }
    }
    /// What people say over their heads (`speech_factor`).
    pub fn speech() -> f32 {
        if !on() {
            return 1.0;
        }
        // SAFETY: the screen and the fonts are there before anybody speaks.
        unsafe {
            let _original = Scope::at(1.0);
            super::speech_factor(crate::gr2d::rs_gr2d_screen_height(), crate::gr2d::rs_gr2d_get_font_height(-1), factor())
        }
    }
    /// The conversation's own size: what its panel has room for above the HUD (dialogue.rs settles it when it lays the panel out).
    static mut TALK: f32 = 0.0;
    pub fn talk() -> f32 {
        // SAFETY: written once, when the interface's pictures are loaded, on the only thread that draws text.
        unsafe { if TALK == 0.0 { factor() } else { TALK } }
    }
    pub unsafe fn settle_talk(f: f32) {
        TALK = f;
    }
    /// The size of this text over a head, with its line breaks: `speech`, or in play's smaller space `speech_fit`.
    pub unsafe fn speech_of(text: *const c_char) -> f32 {
        if !on() || !crate::features::play_space::on() {
            return speech();
        }
        let _original = Scope::at(1.0);
        let (mut w, mut h) = (0, 0);
        crate::gr2d::rs_gr2d_get_string_size(&mut w, &mut h, text, -1, -1);
        let font_h = crate::gr2d::rs_gr2d_get_font_height(-1).max(1);
        super::speech_fit(w, h / font_h, font_h, (crate::gr2d::rs_gr2d_screen_width(), crate::gr2d::rs_gr2d_screen_height()), factor())
    }
    /// Breaks what somebody says into at most five lines, `width` wide at 100 % (rewire/char_records.rs); `split` breaks at a width and gives the number of lines.
    /// In play's smaller space: for the largest size in which all of it has room.
    pub unsafe fn split_speech(width: i32, split: impl Fn(i32) -> i32) -> i32 {
        let half = crate::gr2d::rs_gr2d_screen_width() / 2 - 30;
        if on() && crate::features::play_space::on() {
            let _original = Scope::at(1.0);
            let screen = (crate::gr2d::rs_gr2d_screen_width(), crate::gr2d::rs_gr2d_screen_height());
            let font_h = crate::gr2d::rs_gr2d_get_font_height(-1).max(1);
            let mut f = factor();
            while f > 1.0 {
                let w = width.min((half as f32 / f) as i32);
                let lines = split(w);
                if lines < 5 && super::speech_fit(w, lines, font_h, screen, f) >= f {
                    return lines;
                }
                f -= 0.125;
            }
            return split(width);
        }
        // the lines of the original, or shorter ones when half the screen does not hold them
        let f = speech();
        let _size = Scope::at(f);
        split(if f == 1.0 { width } else { super::scaled(width, f).min(half) })
    }
    /// How many lines of `page` lines of the original a box of fixed height holds in the size.
    pub fn lines(page: i32) -> i32 {
        if !on() {
            return page;
        }
        unsafe {
            let h = |f: f32| {
                let _size = Scope::at(f);
                crate::gr2d::rs_gr2d_get_font_height(-1).max(1)
            };
            (page * h(1.0) / h(factor())).max(1)
        }
    }
    /// `wrap` for a C string, in place, in the size: no line is as wide as `max`.
    pub unsafe fn wrap_c(text: *mut c_char, max: i32) {
        let _size = Scope::enter();
        let mut n = 0;
        while *text.add(n) != 0 {
            n += 1;
        }
        super::wrap(core::slice::from_raw_parts_mut(text as *mut u8, n), max - 1, |s| {
            let (mut w, mut h) = (0, 0);
            if !s.is_empty() {
                crate::gr2d::rs_gr2d_get_string_size(&mut w, &mut h, s.as_ptr() as *const c_char, s.len() as i32, -1);
            }
            w
        });
    }

    /// gr2d.rs: the scope's factor (1.0 outside one).
    #[inline(always)]
    pub fn scope() -> f32 {
        unsafe { SCOPE }
    }
    /// gr2d.rs: the larger font of the game's own, or -1.
    pub fn larger_font() -> i32 {
        unsafe { LARGER_FONT }
    }

    /// GameInit, before the fonts: reads the key.
    pub unsafe fn read() {
        PERCENT = super::percent(crate::features::config::ini_int(c"Display".as_ptr(), c"TextSize".as_ptr(), 100));
    }
    /// gr2d.rs, a font's atlas is packed: moves its glyphs apart (`apart`) and clears the green columns some end with (0x00f0, invisible until they are filtered).
    /// At every size (since 2026-12-29 at 100 too: a scaled layout filters the glyphs as well). Not with the texture pack's atlases, which are drawings of the original's packing.
    pub unsafe fn move_glyphs_apart(widths: &[i32], h: i32, size: i32, bits: *mut u16, xs: *mut i32, ys: *mut i32) {
        if crate::features::config::ini_int(c"Experimental".as_ptr(), c"HiResInterface".as_ptr(), 0) != 0 {
            return;
        }
        let Some(places) = super::apart(widths, h, size) else { return };
        let old = core::slice::from_raw_parts(bits, (size * size) as usize).to_vec();
        core::ptr::write_bytes(bits, 0, old.len());
        for (i, (&w, &(x, y))) in widths.iter().zip(&places).enumerate() {
            for row in 0..h {
                for col in 0..w {
                    let p = old[((*ys.add(i) + row) * size + *xs.add(i) + col) as usize];
                    *bits.offset(((y + row) * size + x + col) as isize) = if p == 0x00f0 { 0 } else { p };
                }
            }
            (*xs.add(i), *ys.add(i)) = (x, y);
        }
    }

    /// GameInit, after the original's three fonts. The 640 and 800 layouts have small fonts, and the game has larger ones: the one that suits is loaded
    /// too (only when the size is not 100: at 100 the game opens the files it always did).
    pub unsafe fn init(resolution_index: i32, load: impl Fn(*const c_char) -> i32) {
        const FONTS: [(*const c_char, i32); 3] = [(c"sumbones640.vf".as_ptr(), 15), (c"sumbones800.vf".as_ptr(), 19), (c"sumbones1024.vf".as_ptr(), 24)];
        if on() {
            let now = resolution_index.clamp(0, 2) as usize;
            let (i, _) = super::pick(FONTS[now].1 as f32 * factor(), &FONTS.map(|f| f.1));
            if i > now {
                LARGER_FONT = load(FONTS[i].0);
            }
        }
    }
}
