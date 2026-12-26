//! What a screen of rows and buttons is made of, without the game: the events, the selected row and the scrolling, a field typed in, a question.
//! The settings pages (game_page.rs) and the battle setup (skirmish/setup_screen.rs) are both built from it; page_host.rs gives them the
//! input, game_page_draw.rs draws them.
use super::game_page_layout::Layout;
use super::game_page_model::{lossy, scrolled};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;

/// The keys of the pages (scan codes, 0x80 added for the extended ones).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const BACKSPACE: i32 = 0x0e;
    pub const TAB: i32 = 0x0f;
    pub const ENTER: i32 = 0x1c;
    pub const ENTER_PAD: i32 = 0x9c;
    pub const SPACE: i32 = 0x39;
    pub const SHIFT: [i32; 2] = [0x2a, 0x36];
    pub const HOME: i32 = 0xc7;
    pub const UP: i32 = 0xc8;
    pub const PAGE_UP: i32 = 0xc9;
    pub const LEFT: i32 = 0xcb;
    pub const RIGHT: i32 = 0xcd;
    pub const END: i32 = 0xcf;
    pub const DOWN: i32 = 0xd0;
    pub const PAGE_DOWN: i32 = 0xd1;
    pub const DELETE: i32 = 0xd3;
}

/// The game's sounds of a yes, a no and a click.
pub const SOUND_YES: i32 = 0x23;
pub const SOUND_NO: i32 = 0x24;
pub const SOUND_CLICK: i32 = 0x28;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    /// A key by its scan code; true: held, repeating.
    Key(i32, bool),
    Char(u8),
    Button(i32),
}

/// The selected row and the first one shown. The buttons under the rows follow them in the count. `can`: which rows can be selected (a heading
/// cannot).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct List {
    pub at: usize,
    pub first: usize,
}

impl List {
    /// Goes on in the direction `by` from a row that cannot be selected.
    pub fn skip(&mut self, can: &[bool], buttons: usize, by: i32) {
        let n = (can.len() + buttons) as i32;
        for _ in 0..n {
            if can.get(self.at) != Some(&false) {
                return;
            }
            self.at = (self.at as i32 + by).rem_euclid(n) as usize;
        }
    }

    /// Up and down, through the buttons and round the end. The buttons are one step.
    pub fn walk(&mut self, can: &[bool], buttons: usize, by: i32) {
        let n = can.len();
        self.at = if self.at >= n { if by > 0 { 0 } else { n.saturating_sub(1) } } else { (self.at as i32 + by).rem_euclid(n as i32 + 1) as usize };
        self.skip(can, buttons, by);
    }

    /// Page Up and Down, Home and End: stays among the rows.
    pub fn jump(&mut self, can: &[bool], buttons: usize, by: i32) {
        let n = can.len();
        if n == 0 {
            return;
        }
        self.at = (self.at.min(n - 1) as i32 + by).clamp(0, n as i32 - 1) as usize;
        self.skip(can, buttons, if by > 0 { 1 } else { -1 });
        if self.at >= n {
            self.at = 0; // from the heading at the top
            self.skip(can, buttons, 1);
        }
    }

    /// Left and right among the `buttons` after `n` rows.
    pub fn side(&mut self, n: usize, buttons: usize, by: i32) {
        self.at = n + ((self.at - n) as i32 + by).rem_euclid(buttons as i32) as usize;
    }

    /// The wheel moves the rows and the selection with them. True: another row is selected.
    pub fn wheel(&mut self, can: &[bool], buttons: usize, fits: usize, by: i32) -> bool {
        let n = can.len();
        let to = (self.first as i32 + by).clamp(0, n.saturating_sub(fits) as i32);
        let moved = to - self.first as i32;
        self.first = to as usize;
        if moved == 0 || self.at >= n {
            return false;
        }
        self.at = (self.at as i32 + moved).clamp(0, n as i32 - 1) as usize;
        self.skip(can, buttons, moved.signum());
        true
    }

    /// Scrolls to the selected row. The buttons are always there: the rows stay as they are.
    pub fn show(&mut self, n: usize, fits: usize) {
        if self.at < n {
            self.first = scrolled(self.first, self.at, n, fits);
        }
    }
}

/// A field typed in. `fresh`: the first character replaces the old text.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Field {
    pub text: Vec<u8>,
    pub fresh: bool,
}

impl Field {
    pub fn new(text: &[u8]) -> Field {
        Field { text: text.to_vec(), fresh: true }
    }

    /// Some(true): Enter; Some(false): Esc; None: goes on.
    pub fn event(&mut self, e: Ev, max: usize) -> Option<bool> {
        match e {
            Ev::Key(key::ESC, _) => return Some(false),
            Ev::Key(key::ENTER | key::ENTER_PAD, _) => return Some(true),
            Ev::Key(key::BACKSPACE, _) => drop(self.text.pop()),
            Ev::Key(key::DELETE, _) => self.text.clear(),
            Ev::Char(c) => {
                if core::mem::take(&mut self.fresh) {
                    self.text.clear();
                }
                if self.text.len() < max {
                    self.text.push(c);
                }
            }
            _ => {}
        }
        self.fresh &= matches!(e, Ev::Key(k, _) if k != key::BACKSPACE && k != key::DELETE);
        None
    }

    /// With its cursor.
    pub fn shown(&self) -> String {
        format!("{}_", lossy(&self.text))
    }
}

/// A question in the middle of the screen, with a field where it asks for a name. The first button is yes, the last one no.
pub struct Dialog {
    pub text: String,
    pub buttons: &'static [&'static str],
    pub focus: usize,
    /// GetTickCount64 of the answer "no"; 0: waits.
    pub until: u64,
    /// The field and its room.
    pub field: Option<(Field, usize)>,
}

impl Dialog {
    pub fn new(text: String, buttons: &'static [&'static str], focus: usize) -> Dialog {
        Dialog { text, buttons, focus, until: 0, field: None }
    }

    pub fn text(&self) -> String {
        if self.until == 0 {
            return self.text.clone();
        }
        let left = self.until.saturating_sub(unsafe { GetTickCount64() }).div_ceil(1000);
        format!("{} The old ones come back in {left} seconds.", self.text)
    }

    /// The button that a key chose.
    pub fn event(&mut self, e: Ev) -> Option<usize> {
        let n = self.buttons.len();
        let typing = self.field.is_some();
        match e {
            Ev::Key(key::ESC, false) => return Some(n - 1),
            Ev::Key(key::ENTER | key::ENTER_PAD, false) => return Some(self.focus),
            Ev::Key(key::SPACE, false) if !typing => return Some(self.focus),
            Ev::Key(key::LEFT | key::UP, _) => self.focus = (self.focus + n - 1) % n,
            Ev::Key(key::RIGHT | key::DOWN | key::TAB, _) => self.focus = (self.focus + 1) % n,
            _ => {
                if let Some((f, max)) = &mut self.field {
                    f.event(e, *max);
                }
            }
        }
        None
    }

    /// How many lines of text it needs room for: its own, and the field's.
    pub fn rows(&self, lines: usize) -> usize {
        lines + if self.field.is_some() { 2 } else { 0 }
    }

    /// The button under a click, for a text of `lines` lines.
    pub fn click(&self, l: &Layout, lines: usize, (x, y): (i32, i32)) -> Option<usize> {
        let (_, b) = l.ask(self.rows(lines), self.buttons.len());
        (0..self.buttons.len()).find(|&i| b[i].has(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walking_through_rows_and_buttons() {
        let can = [false, true, true, false, true]; // two headings
        let mut l = List::default();
        l.skip(&can, 3, 1);
        assert_eq!(l.at, 1);
        let mut seen = alloc::vec![];
        for _ in 0..5 {
            l.walk(&can, 3, 1);
            seen.push(l.at);
        }
        assert_eq!(seen, [2, 4, 5, 1, 2]);
        l.at = 1;
        l.walk(&can, 3, -1); // over the heading at the top to the last button
        assert_eq!(l.at, 7);
        l.walk(&can, 3, -1);
        assert_eq!(l.at, 4);
        l.jump(&can, 3, -9);
        assert_eq!(l.at, 1);
        l.jump(&can, 3, 9);
        assert_eq!(l.at, 4);
        // among the buttons, both ways and round
        l.at = 5;
        l.side(5, 3, -1);
        assert_eq!(l.at, 7);
        l.side(5, 3, -1);
        assert_eq!(l.at, 6);
        l.side(5, 3, 1);
        l.side(5, 3, 1);
        assert_eq!(l.at, 5);
        // nothing to select, and no rows at all
        let mut none = List::default();
        none.skip(&[false; 2], 0, 1);
        none.walk(&[], 4, 1);
        none.jump(&[], 4, 3);
        assert_eq!(none.at, 0);
    }

    #[test]
    fn the_wheel_takes_the_selection_along() {
        let can = [true; 30];
        let mut l = List { at: 2, first: 0 };
        assert!(l.wheel(&can, 3, 10, 3) && l == List { at: 5, first: 3 });
        assert!(l.wheel(&can, 3, 10, 40) && l == List { at: 22, first: 20 });
        assert!(!l.wheel(&can, 3, 10, 3));
        l.at = 31; // a button
        assert!(!l.wheel(&can, 3, 10, -3) && l == List { at: 31, first: 17 });
        l.at = 0;
        l.show(30, 10);
        assert_eq!(l.first, 0);
    }

    #[test]
    fn a_field_and_a_question() {
        let mut f = Field::new(b"old");
        assert_eq!(f.event(Ev::Char(b'a'), 3), None);
        for c in b"bcd" {
            f.event(Ev::Char(*c), 3);
        }
        assert_eq!((f.shown().as_str(), f.event(Ev::Key(key::ENTER, false), 3)), ("abc_", Some(true)));
        f.event(Ev::Key(key::BACKSPACE, true), 3);
        assert_eq!(f.text, b"ab");
        assert_eq!(f.event(Ev::Key(key::ESC, false), 3), Some(false));
        let mut d = Dialog::new("?".into(), &["Yes", "No"], 1);
        assert_eq!((d.event(Ev::Key(key::SPACE, false)), d.event(Ev::Key(key::LEFT, false)), d.event(Ev::Key(key::ENTER, false))), (Some(1), None, Some(0)));
        assert_eq!(d.event(Ev::Key(key::ENTER, true)), None); // held down since before the question
        d.field = Some((Field::new(b"x"), 8));
        assert_eq!((d.event(Ev::Key(key::SPACE, false)), d.event(Ev::Char(b' ')), d.rows(2)), (None, None, 4));
        assert_eq!(d.field.as_ref().unwrap().0.text, b" ");
        assert_eq!(d.event(Ev::Key(key::ESC, false)), Some(1));
    }
}
