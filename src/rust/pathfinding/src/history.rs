//! What was said (round 22, 2026-12-30, src/rust/notes/r22-story.md; `[Game] HistoryKey`, default none = off): the conversation lines since the game was
//! started or loaded, with who spoke and the answers chosen, to read again on a key. Not in the original.
//!
//! The lines are copied into this module's own memory (the C runtime's heap): the conversations' texts lie in a pool that the game empties at every
//! level. The oldest go when there are too many. Nothing is saved. While the key is none nothing is kept and nothing is asked but the setting.
//!
//! `Store` and `rows` are plain and tested without the game; `game` takes the lines and is the screen; settings/text_page.rs draws it.
use crate::settings::game_page_model::wrap;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

/// The most lines kept, and the most bytes of text.
pub const MAX_LINES: usize = 4000;
pub const MAX_BYTES: usize = 512 * 1024;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// A conversation begins: with whom, and where.
    Meet,
    /// What was said or told.
    Line,
    /// The answer the player chose.
    Answer,
    /// What it brought: gold, experience, a thing.
    Gain,
}

pub struct Entry {
    pub what: What,
    pub who: Vec<u8>,
    pub text: Vec<u8>,
}

impl Entry {
    fn bytes(&self) -> usize {
        self.who.len() + self.text.len()
    }
}

#[derive(Default)]
pub struct Store {
    list: VecDeque<Entry>,
    bytes: usize,
}

impl Store {
    pub const fn new() -> Store {
        Store { list: VecDeque::new(), bytes: 0 }
    }
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn clear(&mut self) {
        *self = Store::new();
    }

    pub fn push(&mut self, what: What, who: &[u8], text: &[u8]) {
        if what != What::Meet && text.is_empty() {
            return;
        }
        // nothing was said in the last one
        if what == What::Meet && self.list.back().is_some_and(|e| e.what == What::Meet) {
            self.drop_one(true);
        }
        let e = Entry { what, who: who.to_vec(), text: text.to_vec() };
        self.bytes += e.bytes();
        self.list.push_back(e);
        while self.list.len() > MAX_LINES || self.bytes > MAX_BYTES && self.list.len() > 1 {
            self.drop_one(false);
        }
    }

    fn drop_one(&mut self, last: bool) {
        let e = if last { self.list.pop_back() } else { self.list.pop_front() };
        self.bytes -= e.map_or(0, |e| e.bytes());
    }

    /// Without the last `unread` lines: the conversation on the screen has not come to them yet.
    pub fn read(&self, unread: usize) -> impl Iterator<Item = &Entry> {
        self.list.iter().take(self.list.len().saturating_sub(unread))
    }
}

/// How a piece of a row is coloured.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Head,
    Name,
    /// In quotation marks, as the conversation's own box has it.
    Speech,
    Told,
    Answer,
    Gain,
}

/// A row of the page: whether it stands a little to the right, and its pieces.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Row {
    pub indent: bool,
    pub runs: Vec<(String, Tone)>,
}

/// The game's texts are Latin-1; line breaks and tabs count as blanks.
fn latin(b: &[u8]) -> String {
    b.iter().map(|&c| if c < 0x20 { ' ' } else { c as char }).collect()
}

/// The entries as rows of at most `w`, with `indent` left free at the later rows of an entry.
pub fn rows<'a>(list: impl Iterator<Item = &'a Entry>, w: i32, indent: i32, width: &dyn Fn(&str) -> i32) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for e in list {
        if e.what == What::Meet {
            if !out.is_empty() {
                out.push(Row::default());
            }
            let head = if e.text.is_empty() { latin(&e.who) } else { latin(&[&e.who[..], b", ", &e.text].concat()) };
            let head = wrap(&head, w, width).into_iter().next().unwrap_or_default();
            out.push(Row { indent: false, runs: [(head, Tone::Head)].into() });
            continue;
        }
        let mut name = latin(&e.who);
        if !name.is_empty() {
            name.push(':');
        }
        let mut left = name.chars().count(); // of the name, over the rows
        let mut quoted = false;
        let text = [&name, " ", &latin(&e.text)].concat();
        for (n, line) in wrap(&text, w - indent, width).into_iter().enumerate() {
            let mut row = Row { indent: n > 0, runs: Vec::new() };
            let mut add = |c: char, tone: Tone| match row.runs.last_mut() {
                Some((s, t)) if *t == tone => s.push(c),
                _ => row.runs.push((c.into(), tone)),
            };
            for c in line.chars() {
                if left > 0 {
                    left -= 1;
                    add(c, Tone::Name);
                    continue;
                }
                let mark = c == '"';
                add(c, match e.what {
                    What::Answer => Tone::Answer,
                    What::Gain => Tone::Gain,
                    _ if quoted || mark => Tone::Speech,
                    _ => Tone::Told,
                });
                quoted ^= mark;
            }
            left = left.saturating_sub(1); // the blank where a long name was cut
            out.push(row);
        }
    }
    out
}

/// Where the page's scrolling goes: `first` of `n` rows with `fits` on the screen.
pub fn scroll_to(first: i32, n: usize, fits: usize) -> usize {
    first.clamp(0, n.saturating_sub(fits) as i32) as usize
}

/// The row shown first for a place `at` on a scroll bar `h` high, with the thumb's middle there.
pub fn scroll_at(at: i32, h: i32, n: usize, fits: usize) -> usize {
    let first = (at as i64 * n as i64 / h.max(1) as i64) as i32 - fits as i32 / 2;
    scroll_to(first, n, fits)
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
#[path = "history/game.rs"]
mod game;
#[cfg(test)]
pub unsafe fn key_down(_scan: i32) {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    fn width(s: &str) -> i32 {
        s.chars().count() as i32
    }
    fn plain(r: &Row) -> String {
        r.runs.iter().map(|r| r.0.as_str()).collect()
    }

    #[test]
    fn the_oldest_go() {
        let mut s = Store::new();
        for i in 0..MAX_LINES + 10 {
            s.push(What::Line, b"A", format!("{i}").as_bytes());
        }
        assert_eq!((s.len(), s.list[0].text.as_slice()), (MAX_LINES, &b"10"[..]));
        assert_eq!(s.bytes, s.list.iter().map(Entry::bytes).sum::<usize>());
        let long = alloc::vec![b'x'; 1000];
        for _ in 0..1000 {
            s.push(What::Line, b"", &long);
        }
        assert!(s.bytes <= MAX_BYTES && s.bytes > MAX_BYTES - 1001 && s.len() == MAX_BYTES / 1000);
        assert_eq!(s.bytes, s.list.iter().map(Entry::bytes).sum::<usize>());
        // one that is larger than everything stays alone
        s.push(What::Line, b"", &alloc::vec![b'y'; MAX_BYTES + 1]);
        assert_eq!(s.len(), 1);
        s.clear();
        assert_eq!((s.len(), s.bytes), (0, 0));
    }

    #[test]
    fn what_is_kept() {
        let mut s = Store::new();
        s.push(What::Meet, b"Merden", b"Lenele");
        s.push(What::Meet, b"Azha", b"Lenele"); // nothing was said to Merden
        s.push(What::Line, b"Azha", b"");
        s.push(What::Line, b"Azha", b"one");
        s.push(What::Answer, b"Joseph", b"two");
        assert_eq!(s.list.iter().map(|e| (e.what, e.text.as_slice())).collect::<Vec<_>>(),
                   [(What::Meet, &b"Lenele"[..]), (What::Line, b"one"), (What::Answer, b"two")]);
        assert_eq!((s.read(0).count(), s.read(1).last().unwrap().text.as_slice(), s.read(9).count()), (3, &b"one"[..], 0));
    }

    #[test]
    fn rows_and_their_colours() {
        let e = |what, who: &[u8], text: &[u8]| Entry { what, who: who.to_vec(), text: text.to_vec() };
        let list = [
            e(What::Meet, b"Merden", b"Lenele"),
            e(What::Line, b"Merden", b"He looks up. \"Yes? What\nis it?\" He waits."),
            e(What::Answer, b"Joseph", b"\"Who are you?\""),
            e(What::Gain, b"", b"100 gold"),
            e(What::Meet, b"Azha", b""),
        ];
        let r = rows(list.iter(), 24, 2, &width);
        let text: Vec<_> = r.iter().map(plain).collect();
        assert_eq!(text, ["Merden, Lenele", "Merden: He looks up.", "\"Yes? What is it?\" He", "waits.", "Joseph: \"Who are you?\"", "100 gold", "", "Azha"]);
        assert_eq!(r.iter().map(|r| r.indent).collect::<Vec<_>>(), [false, false, true, true, false, false, false, false]);
        assert_eq!(r[1].runs, [("Merden:".into(), Tone::Name), (" He looks up.".into(), Tone::Told)]);
        assert_eq!(r[2].runs, [("\"Yes? What is it?\"".into(), Tone::Speech), (" He".into(), Tone::Told)]);
        assert_eq!(r[4].runs[1].1, Tone::Answer);
        assert_eq!(r[5].runs, [("100 gold".into(), Tone::Gain)]);
        // speech goes on over a cut
        let l = [e(What::Line, b"", b"\"aaaa bbbb cccc\" dd")];
        let r = rows(l.iter(), 11, 1, &width);
        assert_eq!(r.iter().map(|r| r.runs[0].1).collect::<Vec<_>>(), [Tone::Speech, Tone::Speech]);
        assert_eq!(r[1].runs, [("cccc\"".into(), Tone::Speech), (" dd".into(), Tone::Told)]);
        // a name longer than a row
        let l = [e(What::Line, b"Old Man By The Sea", b"Hm.")];
        let r = rows(l.iter(), 10, 0, &width);
        assert_eq!(r.iter().map(plain).collect::<Vec<_>>(), ["Old Man By", "The Sea:", "Hm."]);
        assert_eq!(r.iter().map(|r| r.runs[0].1).collect::<Vec<_>>(), [Tone::Name, Tone::Name, Tone::Told]);
    }

    #[test]
    fn no_row_is_too_wide() {
        let l = [Entry { what: What::Line, who: b"Zhimin".to_vec(), text: b"\"Long ago, before the walls of Wolong, there were fishermen here and they told each other this.\"".to_vec() }];
        for w in 8..60 {
            let r = rows(l.iter(), w, 3, &width);
            assert!(r.iter().all(|r| width(&plain(r)) <= w - 3), "{w}");
            let words = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>().concat();
            assert_eq!(words(&r.iter().map(plain).collect::<Vec<_>>().concat()), words(&format!("Zhimin:{}", latin(&l[0].text))));
        }
    }

    #[test]
    fn scrolling() {
        assert_eq!([-5, 0, 7, 99].map(|f| scroll_to(f, 30, 10)), [0, 0, 7, 20]);
        assert_eq!(scroll_to(3, 5, 10), 0);
        assert_eq!([-9, 0, 100, 199, 400].map(|y| scroll_at(y, 200, 100, 10)), [0, 0, 45, 90, 90]);
    }
}
