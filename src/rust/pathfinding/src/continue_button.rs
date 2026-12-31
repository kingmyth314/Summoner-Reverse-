//! "Continue" in the main menu (round 22, 2026-12-30, src/rust/notes/r22-story.md; `[Game] ContinueButton`, default 1 since 2026-12-31, 0 = off): a button at the bottom left, or
//! the key C, loads the newest save there is, the player's own, a quicksave or an autosave; its place and name stand under the button. Not in the original.
//!
//! The save is found and loaded by the Load screen's own functions (saveload.rs): its list has the newest first and leaves out damaged saves
//! and those of levels that do not exist, and its "Load" does the rest. A save damaged further in, which that list cannot see, is
//! passed over too (`sound`). Without a save there is no button.
//!
//! The word is put together from the letters of the player's own menu pictures while the game runs, as "Battle" is (skirmish/menu_word.rs): C of CREDITS, O and
//! N of OPTIONS, T, I, U and E of QUIT GAME; the frame is that of the Options button. Only the places of the letters are written down here.

use crate::settings::game_page_model::wrap;
use alloc::{format, string::String, vec::Vec};

/// Which of the menu's buttons lends a letter; the number is that of its lit picture in the menu's table, the pressed one follows it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Options = 7,
    Credits = 9,
    Quit = 11,
}

/// A letter: the button it is from, and x, y, width, height on that button's picture.
pub type Letter = (Button, [i32; 4]);

/// The menu's pictures come in two sizes, with a background 640 and 1024 wide.
pub struct Pictures {
    pub width: i32,
    /// The three buttons' places on the background.
    pub options: [i32; 2],
    pub credits: [i32; 2],
    pub quit: [i32; 2],
    /// The Options button's frame on the background, how much of it is the left and the right end, and a clean place between its last letter and
    /// the right end (x, width), which is drawn out to the length of the word.
    pub frame: [i32; 4],
    pub ends: [i32; 2],
    pub clean: [i32; 2],
    /// Where the letters begin under the frame's top.
    pub down: i32,
    pub letters: [Letter; 8],
    /// Where the button goes: the empty corner at the bottom left.
    pub at: [i32; 2],
}
use Button::*;
pub static PICTURES: [Pictures; 2] = [
    Pictures {
        width: 640,
        options: [447, 324],
        credits: [447, 372],
        quit: [413, 420],
        frame: [462, 320, 132, 41],
        ends: [14, 12],
        clean: [577, 4],
        down: 8,
        letters: [
            (Credits, [34, 4, 18, 24]),
            (Options, [84, 4, 19, 24]),
            (Options, [103, 4, 15, 24]),
            (Quit, [78, 4, 15, 24]),
            (Quit, [69, 4, 9, 24]),
            (Options, [103, 4, 15, 24]),
            (Quit, [53, 4, 15, 24]),
            (Quit, [150, 4, 14, 24]),
        ],
        at: [5, 391],
    },
    Pictures {
        width: 1024,
        options: [734, 521],
        credits: [734, 598],
        quit: [683, 675],
        frame: [721, 516, 209, 61],
        ends: [18, 18],
        clean: [906, 6],
        down: 11,
        letters: [
            (Credits, [15, 6, 27, 36]),
            (Options, [96, 6, 31, 36]),
            (Options, [127, 6, 27, 36]),
            (Quit, [82, 5, 24, 36]),
            (Quit, [69, 5, 13, 36]),
            (Options, [127, 6, 27, 36]),
            (Quit, [42, 5, 25, 32]), // the tail of the Q is under it
            (Quit, [202, 5, 23, 36]),
        ],
        at: [9, 630],
    },
];

/// The button's size beside the menu's others.
const SIZE: (i32, i32) = (22, 25);
fn small(v: i32) -> i32 {
    (v * SIZE.0 + SIZE.1 / 2) / SIZE.1
}

impl Pictures {
    fn word(&self) -> i32 {
        self.letters.iter().map(|l| l.1[2]).sum()
    }
    /// Its width before `small`: the ends, the word and a little room.
    fn full(&self) -> i32 {
        self.ends[0] + self.ends[1] + self.word() + self.down / 2
    }
    /// The button on the background: x, y, width, height.
    pub fn button(&self) -> [i32; 4] {
        [self.at[0], self.at[1], small(self.full()), small(self.frame[3])]
    }
    pub fn place(&self, of: Button) -> [i32; 2] {
        match of {
            Options => self.options,
            Credits => self.credits,
            Quit => self.quit,
        }
    }
    /// The three parts of the frame, from the background: where from, where to on the button.
    pub fn frame_parts(&self) -> [([i32; 4], [i32; 4]); 3] {
        let ([x, y, w, h], [left, right], full) = (self.frame, self.ends, self.full());
        let to = |a: i32, b: i32| [small(a), 0, small(b) - small(a), small(h)];
        [([x, y, left, h], to(0, left)), ([self.clean[0], y, self.clean[1], h], to(left, full - right)), ([x + w - right, y, right, h], to(full - right, full))]
    }
    /// Where the letters go on the button.
    pub fn letter_places(&self) -> [[i32; 4]; 8] {
        let mut x = self.ends[0] + self.down / 4;
        self.letters.map(|(_, [_, _, w, h])| {
            let r = [small(x), small(self.down), small(x + w) - small(x), small(self.down + h) - small(self.down)];
            x += w;
            r
        })
    }
}

/// The second line: an autosave's description repeats the place, which is over it already.
pub fn second_line<'a>(file: &[u8], description: &'a [u8]) -> &'a [u8] {
    let auto = file.len() >= 8 && file[..8].eq_ignore_ascii_case(b"autosave");
    if !auto {
        return description;
    }
    let end = description.windows(3).position(|w| w == b" - ").unwrap_or(description.len());
    &description[..end]
}

/// The place and the name in at most `max` lines of `w`: the place in two, one where there is no room, the name in the rest. What does not fit ends in dots.
pub fn lines(place: &str, name: &str, w: i32, max: usize, width: &dyn Fn(&str) -> i32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (text, room) in [(place, if name.is_empty() { max } else { (max - 1).clamp(1, 2) }), (name, max)] {
        let all = wrap(text, w, width);
        let room = if out.is_empty() { room } else { room - out.len() };
        let cut = all.len() > room;
        out.extend(all.into_iter().filter(|l| !l.is_empty()).take(room));
        if let Some(l) = out.last_mut().filter(|_| cut) {
            while !l.is_empty() && width(&format!("{l}...")) > w {
                l.pop();
            }
            l.truncate(l.trim_end().len());
            l.push_str("...");
        }
    }
    out
}

/// The newest sound save. The list goes by whole seconds, newest first; `exact` (100 ns) decides between those of the same one, and a save without an exact time
/// counts as the oldest of them.
pub fn newest(seconds: &[i64], exact: &dyn Fn(usize) -> Option<i64>, sound: &dyn Fn(usize) -> bool) -> Option<usize> {
    let mut at = 0;
    while at < seconds.len() {
        let same = seconds[at..].iter().take_while(|&&t| t == seconds[at]).count();
        let mut group: Vec<_> = (at..at + same).map(|i| (if same > 1 { exact(i) } else { None }, i)).collect();
        group.sort_by(|a, b| b.0.cmp(&a.0)); // keeps the list's order between equals
        if let Some(&(_, i)) = group.iter().find(|g| sound(g.1)) {
            return Some(i);
        }
        at += same;
    }
    None
}

/// The list knows only the first bytes of a save. This looks at the whole file: its sections add up to its length, and what the party has and who is in it
/// can be read. A save cut off by a full disk or a power failure is not offered.
pub fn sound(file: Vec<u8>) -> bool {
    let Ok(s) = crate::save_edit::Save::from_bytes(file) else { return false };
    s.inventory().is_ok_and(|i| i.length_ok) && s.item_types().is_ok() && s.party().is_ok()
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::features::{config, sys, widescreen};
    use crate::saveload::{rs_saveload_format_level_name, rs_saveload_load_selected, rs_saveload_scan_saves, Entry};
    use core::ffi::{c_char, CStr};
    use core::ptr::addr_of;
    use windows_sys::Win32::Storage::FileSystem::{GetFileAttributesExA, GetFileExInfoStandard, WIN32_FILE_ATTRIBUTE_DATA};

    extern "C" {
        static ui_scale: f32;
        static game_mouse_x: i32;
        static game_mouse_y: i32;
        static mainmenu_buttons: [crate::mainmenu::ButtonState; 13];
        static ui_color_text: [u8; 4];
        static ui_color_highlight: [u8; 4];
        static gr_bitmap_wrap_mode: u32;
        static gr_string_mode: u32;
        static saveload_entries: [Entry; 32];
        static mut saveload_save_mode: bool;
        static mut saveload_num_saves: i32;
        static mut saveload_scroll_pos: i32;
        static mut saveload_selected_row: i32;
        #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
        #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
        #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
        #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
        #[link_name = "rs_bitmaps_get_dimensions"] fn dimensions(bm: i32, w: *mut i32, h: *mut i32);
        #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"]
        fn bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
        #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
        #[link_name = "rs_game_sound_game_play_sound"] fn game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    }
    const KEY_C: i32 = 0x2e;

    /// The place and the name of the save, while there is one to go on with.
    static mut SAVE: Option<[String; 2]> = None;
    static mut ON: bool = false;
    static mut HOVER: bool = false;
    static mut PRESSED: bool = false;

    /// The setting, read again once a second: the settings pages are opened over the menu.
    unsafe fn on() -> bool {
        static mut AT: (u32, bool) = (0, false);
        let now = sys::GetTickCount();
        let (at, known) = AT;
        if !known || now.wrapping_sub(at) >= 1000 {
            AT = (now, true);
            let was = ON;
            ON = config::ini_int(c"Game".as_ptr(), c"ContinueButton".as_ptr(), 1) != 0;
            if ON && !was {
                look();
            }
        }
        ON
    }

    unsafe fn path_of(e: &Entry) -> Option<Vec<u8>> {
        let p = crate::console_saves::savegame_path(CStr::from_ptr(e.filename.as_ptr()), 0)?;
        Some(CStr::from_ptr(p.as_ptr().cast()).to_bytes().into())
    }
    /// When a save was last written, in units of 100 ns.
    unsafe fn time_of(e: &Entry) -> Option<i64> {
        let mut d: WIN32_FILE_ATTRIBUTE_DATA = core::mem::zeroed();
        let p = [path_of(e)?, [0].into()].concat();
        let ok = GetFileAttributesExA(p.as_ptr(), GetFileExInfoStandard, (&raw mut d).cast()) != 0;
        ok.then(|| (d.ftLastWriteTime.dwHighDateTime as i64) << 32 | d.ftLastWriteTime.dwLowDateTime as i64)
    }

    /// Reads the saves as the Load screen does. The newest usable one's row.
    unsafe fn find() -> Option<usize> {
        saveload_save_mode = false;
        rs_saveload_scan_saves();
        let list = &(&*addr_of!(saveload_entries))[..saveload_num_saves.clamp(0, 32) as usize];
        let seconds: Vec<i64> = list.iter().map(|e| e.time).collect();
        newest(&seconds, &|i| unsafe { time_of(&list[i]) }, &|i| unsafe { path_of(&list[i]) }.is_some_and(|p| crate::save_edit::files::read(&p).is_ok_and(sound)))
    }

    unsafe fn look() {
        SAVE = find().map(|i| {
            let e = &(&*addr_of!(saveload_entries))[i];
            let mut place = [0 as c_char; 256];
            rs_saveload_format_level_name(place.as_mut_ptr(), e.level);
            let bytes = |p: *const c_char| unsafe { CStr::from_ptr(p) }.to_bytes();
            let text = |b: &[u8]| b.iter().map(|&c| c as char).collect::<String>(); // Latin-1
            [text(bytes(place.as_ptr())), text(second_line(bytes(e.filename.as_ptr()), bytes(e.name.as_ptr())))]
        });
    }

    /// The main menu is shown, for the first time or again (mainmenu_init).
    pub unsafe fn shown() {
        (HOVER, PRESSED) = (false, false);
        if ON {
            look(); // a save may have been deleted or made
        }
    }

    unsafe fn at(v: i32) -> i32 {
        (v as f32 * ui_scale + 0.5) as i32
    }
    unsafe fn pictures() -> Option<&'static Pictures> {
        let (mut w, mut h) = (0, 0);
        dimensions(mainmenu_buttons[0].bitmap, &mut w, &mut h);
        PICTURES.iter().find(|p| p.width == w)
    }
    unsafe fn there() -> Option<&'static Pictures> {
        if !on() || (*addr_of!(SAVE)).is_none() {
            return None;
        }
        pictures()
    }

    /// A frame of the menu while none of its own buttons is held. True: it was for this button.
    pub unsafe fn frame(key: i32) -> bool {
        let Some(p) = there() else {
            (HOVER, PRESSED) = (false, false);
            return false;
        };
        let [x, y, w, h] = p.button();
        HOVER = (at(x)..at(x + w)).contains(&game_mouse_x) && (at(y)..at(y + h)).contains(&game_mouse_y);
        if PRESSED {
            // as the menu's own: it acts when the button is let go on it
            if !mouse_is_down(0) {
                PRESSED = false;
                if HOVER {
                    go_on();
                }
            }
            return true;
        }
        if HOVER && mouse_was_pressed(0) {
            PRESSED = true;
            return true;
        }
        if key == KEY_C {
            go_on();
            return true;
        }
        false
    }

    /// Loads it, by the Load screen's own way. The folder is read again: what was the newest may have gone or be damaged by now.
    unsafe fn go_on() {
        let Some(i) = find() else {
            SAVE = None;
            return;
        };
        (saveload_scroll_pos, saveload_selected_row) = (0, i as i32);
        rs_saveload_load_selected();
        game_play_sound(0x23, 1.0, 0.0, 0, 0);
    }

    pub unsafe fn draw() {
        let Some(p) = there() else { return };
        let [x, y, w, h] = p.button();
        let part = |bm: i32, [sx, sy, sw, sh]: [i32; 4], [dx, dy, dw, dh]: [i32; 4]| unsafe {
            if bm >= 0 {
                let (l, t) = (at(x + dx), at(y + dy));
                bitmap_stretched(bm, l, t, at(x + dx + dw) - l, at(y + dy + dh) - t, sx, sy, sw, sh, gr_bitmap_wrap_mode);
            }
        };
        let buttons = &*addr_of!(mainmenu_buttons);
        gr_set_color(255, 255, 255, 255);
        for (from, to) in p.frame_parts() {
            part(buttons[0].bitmap, from, to);
        }
        let lit = HOVER || PRESSED;
        for ((of, [lx, ly, lw, lh]), to) in p.letters.into_iter().zip(p.letter_places()) {
            if lit {
                // pressed, the picture is the one behind the lit one
                part(buttons[of as usize + (HOVER && PRESSED) as usize].bitmap, [lx, ly, lw, lh], to);
            } else {
                let [bx, by] = p.place(of);
                part(buttons[0].bitmap, [bx + lx, by + ly, lw, lh], to);
            }
        }
        // smaller than the menu font of old, but no smaller than can be read in the small picture
        let font = gr_get_font_height(-1) as f32;
        let scale = ((12.0 / font).max(0.7) * crate::text_size::factor()).min(1.0);
        let _size = crate::text_size::Scope::at(scale);
        let fh = gr_get_font_height(-1);
        let z = |s: &str| s.chars().map(|c| c as u8).chain([0]).collect::<Vec<u8>>();
        let width = |s: &str| {
            let (mut w, mut h) = (0, 0);
            unsafe { gr_get_string_size(&mut w, &mut h, z(s).as_ptr().cast(), -1, -1) };
            w
        };
        let top = at(y + h) + at(2);
        let room = (at(p.width * 3 / 4) - top) / fh;
        let c = if lit { ui_color_highlight } else { ui_color_text };
        if let Some([place, name]) = &*addr_of!(SAVE) {
            for (n, l) in lines(place, name, at(w), room.max(1) as usize, &width).iter().enumerate() {
                let (tx, ty) = (at(x) + at(2), top + n as i32 * fh);
                gr_set_color(0, 0, 0, 255);
                widescreen::ui_gr_string(tx + 1, ty + 1, z(l).as_ptr().cast(), -1, gr_string_mode);
                gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, 255);
                widescreen::ui_gr_string(tx, ty, z(l).as_ptr().cast(), -1, gr_string_mode);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_are_inside_and_side_by_side() {
        for (p, (width, height)) in PICTURES.iter().zip([(640, 480), (1024, 768)]) {
            assert_eq!(p.width, width);
            let [x, y, w, h] = p.button();
            // clear of the menu's own buttons, with room for two lines of the font (15 and 24 high) under it
            assert!(x > 0 && x + w < width / 4 && y + h + 2 + 2 * if width == 640 { 15 } else { 24 } <= height, "{:?}", p.button());
            let parts = p.frame_parts();
            assert_eq!((parts[0].1[0], parts[2].1[0] + parts[2].1[2]), (0, w));
            assert!(parts.windows(2).all(|a| a[0].1[0] + a[0].1[2] == a[1].1[0]));
            assert!(parts.iter().all(|q| q.1[3] == h && q.0[1] == p.frame[1] && q.0[0] >= p.frame[0] && q.0[0] + q.0[2] <= p.frame[0] + p.frame[2]));
            let l = p.letter_places();
            assert!(l.windows(2).all(|a| a[0][0] + a[0][2] == a[1][0]));
            assert!(l[0][0] >= parts[1].1[0] && l[7][0] + l[7][2] <= parts[2].1[0], "{l:?} {parts:?}");
            assert!(l.iter().all(|r| r[1] > 0 && r[1] + r[3] < h));
            // the letters are on their buttons, which have the menu's height
            let end = |f| if f == Quit { p.frame[0] + p.frame[2] - p.quit[0] } else { p.frame[0] + p.frame[2] - p.options[0] };
            assert!(p.letters.iter().all(|(f, [a, b, c, d])| *a > 0 && *b > 0 && a + c < end(*f) && b + d < p.frame[3]));
        }
    }

    #[test]
    fn the_words_under_it() {
        assert_eq!(second_line(b"autosave2.sav", b"Autosave 2 - Lenele - 3:05 pm"), b"Autosave 2");
        assert_eq!(second_line(b"AutoSave1.sav", b"Autosave 1"), b"Autosave 1");
        assert_eq!(second_line(b"summoner3.sav", b"Lenele - before the palace"), b"Lenele - before the palace");
        assert_eq!(second_line(b"a.sav", b""), b"");
    }

    #[test]
    fn they_are_cut_to_the_room() {
        let w = |s: &str| s.chars().count() as i32;
        let t = |a, b, n| lines(a, b, 10, n, &w).join("|");
        assert_eq!(t("Lenele Old City", "before the palace gate", 5), "Lenele Old|City|before the|palace|gate");
        assert_eq!(t("Lenele Old City", "before the palace gate", 4), "Lenele Old|City|before the|palace...");
        assert_eq!(t("Lenele Old City", "before the palace gate", 2), "Lenele...|before...");
        assert_eq!(t("Masad", "Quicksave", 5), "Masad|Quicksave");
        assert_eq!(t("Lenele Old City", "", 2), "Lenele Old|City");
        assert_eq!(t("The Old City of Lenele", "a", 4), "The Old|City of...|a");
        for n in 1..7 {
            let l = lines("Khosani Stronghold", "a very long name of a save that goes on and on", 10, n.max(2), &w);
            assert!(l.len() <= n.max(2) && l.iter().all(|l| w(l) <= 10), "{l:?}");
        }
    }

    #[test]
    fn the_newest_sound_one() {
        let t = |v: &'static [Option<i64>]| move |i: usize| v[i];
        let all = |_| true;
        assert_eq!(newest(&[], &t(&[]), &all), None);
        assert_eq!(newest(&[9, 8, 7], &|_| panic!("not needed"), &all), Some(0));
        assert_eq!(newest(&[9, 9, 9, 8], &t(&[Some(91), Some(97), Some(94)]), &all), Some(1));
        assert_eq!(newest(&[9, 9], &t(&[None, Some(1)]), &all), Some(1));
        assert_eq!(newest(&[9, 9], &t(&[None, None]), &all), Some(0));
        assert_eq!(newest(&[9, 9], &t(&[Some(5), Some(5)]), &all), Some(0));
        // damaged ones
        assert_eq!(newest(&[9, 9, 9, 8], &t(&[Some(91), Some(97), Some(94)]), &|i| i != 1), Some(2));
        assert_eq!(newest(&[9, 8, 7, 7], &t(&[None, None, Some(1), Some(2)]), &|i| i > 1), Some(3));
        assert_eq!(newest(&[9, 8], &t(&[]), &|_| false), None);
    }

    /// The repository's own test saves (testsaves/), and what a cut or a wrong byte does to them.
    #[test]
    fn sound_saves() {
        let at = |n: &str| std::fs::read(format!("{}/../../../testsaves/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for n in ["01-barbarian-fighter.sav", "21-titus.sav", "playthrough/pt-03-lenele-arrival.sav", "playthrough/pt-32-act4-after-ulsadana.sav"] {
            assert!(sound(at(n)), "{n}");
        }
        let b = at("03-carados.sav");
        assert!(sound(b.clone()) && !sound(Vec::new()));
        for n in [100, 0x200, 100_000, b.len() - 1] {
            assert!(!sound(b[..n].into()), "{n}");
        }
        let mut zeros = b.clone();
        zeros[0x8000..].fill(0); // the length was written, the rest was not
        assert!(!sound(zeros));
        // one wrong byte in a part the game checks: its tag, and the inventory's closing length
        let find = |tag: &[u8]| b.windows(4).position(|w| w == tag).unwrap();
        let count = i32::from_le_bytes(b[find(b"INVT") + 8..][..4].try_into().unwrap()) as usize;
        for at in [find(b"INVT"), find(b"ITEM"), find(b"LENT"), find(b"INVT") + 12 + 12 * count] {
            let mut c = b.clone();
            c[at] ^= 1;
            assert!(!sound(c), "{at}");
        }
    }
}
