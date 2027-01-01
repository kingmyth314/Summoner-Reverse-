//! The encyclopedia's screen (round 23, 2026-12-31, src/rust/notes/r23-page.md): what it shows and how it answers to keys and mouse, without the game. Not in the original.
//!
//! On the left the entries of one of the four parts, on the right the chosen one's text with its links. Typing filters the list. draw.rs draws it, page/game.rs
//! gives it the input and opens it. The rows are made once for each entry and size, not every frame.
use super::model::{Entry, Para, Part};
use crate::settings::game_page_layout::Rect;
use crate::settings::game_page_model::wrap;
use crate::settings::page_parts::{key, Ev};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The parts, their names on the tabs, and what stands in one that has no entry yet.
pub const PARTS: [(Part, &str, &str); 4] = [
    (Part::Quests, "Quests", "Nobody has asked you for anything yet. What you take on is kept here, with what people said about it."),
    (Part::People, "People", "You have not talked to anyone yet. Everyone you talk to is kept here, with what they told you."),
    (Part::Places, "Places", "No place is known yet. The places you come to are kept here, with the people you met there."),
    (Part::Lore, "Lore", "You have not heard any stories yet. Ask people about gods, rings and old times: what they tell you is kept here."),
];
/// The most that can be typed, and the most steps back.
const FILTER_MAX: usize = 40;
const BACK_MAX: usize = 100;

// ---- What is kept while the page is closed ----------------------------------------------------------------------------------------------------------

/// Kept until another game is loaded: what was read, the hints that were opened, and where the player was.
pub struct Memory {
    /// The book was open in this game. What it held then is not marked: only what comes later is new.
    started: bool,
    /// The text of each entry as it was last looked at (`print`), by its key.
    seen: BTreeMap<String, u64>,
    /// The hints as they were, and how many of them are open.
    hints: BTreeMap<String, (u64, usize)>,
    last: [Option<String>; 4],
    part: usize,
}

impl Memory {
    pub const fn new() -> Memory {
        Memory { started: false, seen: BTreeMap::new(), hints: BTreeMap::new(), last: [const { None }; 4], part: 0 }
    }
    fn open_hints(&self, e: &Entry) -> usize {
        self.hints.get(&e.key).filter(|h| h.0 == print(e.hints.iter().map(|h| h.as_str()))).map_or(0, |h| h.1.min(e.hints.len()))
    }
}

/// A number for some texts, another one when anything in them changes (FNV-1a).
fn print<'a>(texts: impl Iterator<Item = &'a str>) -> u64 {
    let mut n = 0xcbf2_9ce4_8422_2325u64;
    for t in texts {
        for b in t.bytes().chain([0xff]) {
            n = (n ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    n
}

/// Every text of an entry but its hints, which nobody may find or notice before they are opened. The number behind a link is left out: it changes with the list.
fn texts(e: &Entry) -> impl Iterator<Item = &str> {
    [e.title.as_str(), &e.note].into_iter().chain(e.body.iter().flat_map(|p| match p {
        Para::Heading(t) | Para::Text(t) | Para::Note(t) | Para::Link(_, t) => [t.as_str(), "", "", ""],
        Para::Said { who, place, question, text } => [who.as_str(), place, question, text],
    }))
}

/// Small letters without accents, so that a search finds them however they are typed (the page gets no other letters than a to z). A letter above 127 is the
/// game font's own number for it, not Unicode (localize.rs remap_charset: mostly code page 437).
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        out.push_str(match c as u32 {
            0x83..=0x86 | 0x8e | 0x8f | 0xa0 => "a",
            0x91 | 0x92 => "ae",
            0x80 | 0x87 => "c",
            0x82 | 0x88..=0x8a | 0x90 => "e",
            0x8b..=0x8d | 0xa1 => "i",
            0xa4 | 0xa5 => "n",
            0x93..=0x95 | 0x99 | 0xa2 => "o",
            0x9b | 0x9c => "oe",
            0x81 | 0x96 | 0x97 | 0x9a | 0xa3 => "u",
            0x98 => "y",
            0xbc | 0xe1 => "ss",
            0..0x20 => " ",
            _ => {
                out.push(c.to_ascii_lowercase());
                continue;
            }
        });
    }
    out
}

/// Does a word of `text` begin with `w` (both folded)? "ring" is not for "offering".
fn has_word(text: &str, w: &str) -> bool {
    text.match_indices(w).any(|(i, _)| !text[..i].ends_with(|c: char| c.is_ascii_alphanumeric()))
}

/// Does the key put a character into the search? Such a key opens the page but cannot close it.
pub fn types(scan: i32) -> bool {
    matches!(scan, 0x02..=0x0d | 0x10..=0x1b | 0x1e..=0x29 | 0x2b..=0x35 | 0x37 | 0x39 | 0x47..=0x53 | 0x56 | 0xb5)
}

// ---- The text as rows -------------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Title,
    Head,
    /// The game's own text.
    Text,
    Name,
    /// The place beside a name, the note under the title.
    Small,
    Question,
    /// In quotation marks, and what is told without them, as in the conversation's own box.
    Speech,
    Told,
    /// Our own words.
    Note,
    Link,
    Hint,
}

/// What a row does when it is clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Go {
    Entry(usize),
    /// Opens the next step of the hints.
    Hint,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Row {
    /// How far it stands to the right.
    pub indent: i32,
    pub runs: Vec<(String, Tone)>,
    /// Its number in `Text::go`; the rows of a long link have the same.
    pub go: Option<usize>,
    /// The words searched for are in it.
    pub hit: bool,
}

#[derive(Default)]
pub struct Text {
    pub rows: Vec<Row>,
    pub go: Vec<Go>,
    /// The rows of the hints.
    hints: core::ops::Range<usize>,
}

struct Maker<'a> {
    out: Text,
    w: i32,
    step: i32,
    width: &'a dyn Fn(&str) -> i32,
}

impl Maker<'_> {
    fn gap(&mut self) {
        if self.out.rows.last().is_some_and(|r| !r.runs.is_empty()) {
            self.out.rows.push(Row::default());
        }
    }
    /// A text as rows; `spoken`: what stands in quotation marks has its own colour.
    fn add(&mut self, text: &str, tone: Tone, steps: i32, spoken: bool) {
        let (indent, mut quoted) = (steps * self.step, false);
        for part in text.split(['\n', '\r']) {
            let part: String = part.chars().map(|c| if c < ' ' { ' ' } else { c }).collect();
            for line in wrap(&part, self.w - indent, self.width) {
                let mut runs: Vec<(String, Tone)> = Vec::new();
                for c in line.chars() {
                    let mark = spoken && c == '"';
                    let t = if quoted || mark { Tone::Speech } else { tone };
                    match runs.last_mut() {
                        Some((s, was)) if *was == t => s.push(c),
                        _ => runs.push((c.into(), t)),
                    }
                    quoted ^= mark;
                }
                self.out.rows.push(Row { indent, runs, go: None, hit: false });
            }
        }
    }
    fn link(&mut self, text: &str, go: Go) {
        let from = self.out.rows.len();
        self.add(text, Tone::Link, 1, false);
        let n = self.out.go.len();
        self.out.rows[from..].iter_mut().for_each(|r| r.go = Some(n));
        self.out.go.push(go);
    }
    /// The hints of an entry, `open` of them. `short`: without the heading and the explanation.
    fn hints(&mut self, e: &Entry, open: usize, short: bool) {
        let (n, open) = (e.hints.len(), open.min(e.hints.len()));
        self.gap();
        let from = self.out.rows.len();
        if !short {
            self.add("Hints", Tone::Head, 0, false);
        }
        for (i, h) in e.hints.iter().take(open).enumerate() {
            self.add(&format!("{}. {h}", i + 1), Tone::Hint, 1, false);
        }
        if open < n {
            self.link(&format!("Show hint {} of {n}", open + 1), Go::Hint);
        }
        if open == 0 && !short {
            self.add("Help from this book, not something you were told. Each step says a little more.", Tone::Note, 0, false);
        }
        self.out.hints = from..self.out.rows.len();
    }
}

/// Entry number `me` of `count` as rows of at most `w`. `open`: how many of its hints are open; None: there are no hints at all. They stand after the first texts,
/// before the links and what was said: there they are seen without scrolling.
///
/// `fits`: the rows on the screen. When the button of the hints would stand below them, the hints come first, in fewer words. That does not change when one is opened.
pub fn rows(e: &Entry, me: usize, count: usize, open: Option<usize>, w: i32, step: i32, fits: usize, width: &dyn Fn(&str) -> i32) -> Text {
    let late = |open| made(e, me, count, open, false, w, step, width);
    match open {
        Some(_) if late(Some(0)).rows.iter().rposition(|r| r.go == Some(0)).is_some_and(|n| n >= fits && !e.hints.is_empty()) => made(e, me, count, open, true, w, step, width),
        _ => late(open),
    }
}
fn made(e: &Entry, me: usize, count: usize, open: Option<usize>, early: bool, w: i32, step: i32, width: &dyn Fn(&str) -> i32) -> Text {
    let mut m = Maker { out: Text::default(), w, step, width };
    m.add(&e.title, Tone::Title, 0, false);
    m.add(&e.note, Tone::Small, 0, false);
    let mut teller = None;
    let (mut linked, mut headed) = (false, false);
    let mut hints = open.filter(|_| !e.hints.is_empty());
    if let Some(open) = hints.take_if(|_| early) {
        m.hints(e, open, true);
    }
    for p in &e.body {
        if !matches!(p, Para::Text(_) | Para::Note(_)) {
            if let Some(open) = hints.take() {
                m.hints(e, open, false);
            }
        }
        // several answers of one person and place stand under one name, links stand together
        let same = matches!((p, teller), (Para::Said { who, place, .. }, Some(t)) if t == (who, place));
        if !(headed || linked && matches!(p, Para::Link(..))) {
            m.gap();
        }
        (teller, linked, headed) = (None, matches!(p, Para::Link(..)), matches!(p, Para::Heading(_)));
        match p {
            Para::Heading(t) => m.add(t, Tone::Head, 0, false),
            Para::Text(t) => m.add(t, Tone::Text, 0, false),
            Para::Note(t) => m.add(t, Tone::Note, 0, false),
            Para::Link(to, t) if *to < count && *to != me => m.link(t, Go::Entry(*to)),
            Para::Link(_, t) => m.add(t, Tone::Text, 1, false), // leads nowhere
            Para::Said { who, place, question, text } => {
                if !same {
                    let head = if who.is_empty() || place.is_empty() { format!("{who}{place}") } else { format!("{who}, {place}") };
                    let from = m.out.rows.len();
                    m.add(&head, Tone::Name, 0, false);
                    if !who.is_empty() {
                        // the place is paler, from the comma on
                        let mut left = who.chars().count();
                        for r in &mut m.out.rows[from..] {
                            let t: Vec<char> = r.runs.iter().flat_map(|r| r.0.chars()).collect();
                            let (a, b) = t.split_at(left.min(t.len()));
                            r.runs = [(a, Tone::Name), (b, Tone::Small)].into_iter().filter(|s| !s.0.is_empty()).map(|(s, t)| (s.iter().collect(), t)).collect();
                            left = left.saturating_sub(t.len() + 1);
                        }
                    }
                }
                m.add(question, Tone::Question, 1, false);
                m.add(text, Tone::Told, 1, true);
                teller = Some((who, place));
            }
        }
    }
    if let Some(open) = hints {
        m.hints(e, open, false);
    }
    while m.out.rows.last().is_some_and(|r| r.runs.is_empty()) {
        m.out.rows.pop();
    }
    m.out
}

// ---- Where everything is ----------------------------------------------------------------------------------------------------------------------------

/// The page in a picture of a size with text of a height.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Places {
    pub panel: Rect,
    pub title: Rect,
    pub tabs: [Rect; 4],
    pub search: Rect,
    pub list: Rect,
    pub list_bar: Rect,
    pub text: Rect,
    pub text_bar: Rect,
    pub foot: Rect,
    pub back: Rect,
    pub close: Rect,
    pub fh: i32,
}

impl Places {
    pub fn new(w: i32, h: i32, fh: i32) -> Places {
        let fh = fh.max(1);
        let (pw, ph) = (w.min(fh * 64), h.min(fh * 46));
        let panel = Rect { x: (w - pw) / 2, y: (h - ph) / 2, w: pw, h: ph };
        let i = panel.grown(-fh);
        let title = Rect { h: fh * 3 / 2, ..i };
        let left = |n: i32| i.w * n / 4;
        let tab = |n: i32| Rect { x: i.x + left(n), y: title.y + title.h + fh / 2, w: left(n + 1) - left(n) - if n < 3 { fh / 4 } else { 0 }, h: fh * 3 / 2 };
        let tabs = [0, 1, 2, 3].map(tab);
        let foot = Rect { y: i.y + i.h - fh * 3 / 2, h: fh * 3 / 2, ..i };
        let button = Rect { w: fh * 6, ..foot };
        let top = tabs[0].y + tabs[0].h + fh * 3 / 4;
        let bottom = foot.y - fh / 2;
        let column = i.w * 2 / 5;
        let search = Rect { y: top, w: column, h: fh * 5 / 4, ..i };
        let list = Rect { x: i.x, y: search.y + search.h + fh / 2, w: column - fh * 3 / 4, h: 0 };
        let row = Self::row_height(fh);
        let list = Rect { h: ((bottom - list.y) / row).max(1) * row, ..list };
        let x = i.x + column + fh;
        let text = Rect { x, y: top, w: i.x + i.w - x - fh * 3 / 4, h: ((bottom - top) / fh).max(1) * fh };
        let bar = |r: Rect| Rect { x: r.x + r.w + fh / 4, w: fh / 2, ..r };
        Places { panel, title, tabs, search, list, list_bar: bar(list), text, text_bar: bar(text), foot, back: button, close: Rect { x: foot.x + foot.w - button.w, ..button }, fh }
    }
    fn row_height(fh: i32) -> i32 {
        fh * 5 / 4
    }
    pub fn list_fits(&self) -> usize {
        (self.list.h / Self::row_height(self.fh)) as usize
    }
    pub fn text_fits(&self) -> usize {
        (self.text.h / self.fh) as usize
    }
    pub fn list_row(&self, n: usize) -> Rect {
        let h = Self::row_height(self.fh);
        Rect { y: self.list.y + n as i32 * h, h, ..self.list }
    }
    pub fn text_row(&self, n: usize) -> Rect {
        Rect { y: self.text.y + n as i32 * self.fh, h: self.fh, ..self.text }
    }
    /// The room of a title and its note beside it, after the mark.
    pub fn title_width(&self) -> i32 {
        self.list.w - self.fh
    }
}

/// The first row shown for a place `at` on a bar `h` high, with the thumb's middle there.
fn on_bar(at: i32, h: i32, n: usize, fits: usize) -> usize {
    let first = at as i64 * n as i64 / h.max(1) as i64 - fits as i64 / 2;
    first.clamp(0, n.saturating_sub(fits) as i64) as usize
}
/// The first row shown, moved no more than it takes to see the rows `r`, their end when they are too many.
fn shown_from(first: usize, r: &core::ops::Range<usize>, fits: usize) -> usize {
    first.min(r.start).max(r.end.saturating_sub(fits))
}
fn moved(first: usize, by: i32, n: usize, fits: usize) -> usize {
    (first as i64 + by as i64).clamp(0, n.saturating_sub(fits) as i64) as usize
}

/// One row of the list: a heading, or a row of an entry's title.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    /// None: a heading.
    pub entry: Option<usize>,
    /// The first row of its entry, where the mark stands; the others stand a little to the right.
    pub first: bool,
    pub text: String,
    pub note: String,
}

/// A title as rows of at most `w`, never cut, so that two entries never look alike; the rows after the first have `step` less. The note stands beside a title of one row
/// when both are whole there. `keep`: else it has a row of its own; without it is left out.
pub fn title_rows(title: &str, note: &str, w: i32, step: i32, keep: bool, width: &dyn Fn(&str) -> i32) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = if width(title) <= w { alloc::vec![(title.into(), String::new())] } else { wrap(title, w - step, width).into_iter().map(|t| (t, String::new())).collect() };
    if out.len() == 1 && width(title) + step + width(note) <= w {
        out[0].1 = note.into();
    } else if keep {
        out.extend(wrap(note, w - step, width).into_iter().map(|n| (String::new(), n)));
    }
    out
}

/// Under which heading an entry stands in the list, by guide.rs's words beside a quest. Those words are left out there.
fn section(e: &Entry) -> usize {
    match (e.part, e.note.as_str()) {
        (Part::Quests, _) if e.key == "next" => 0,
        (Part::Quests, "main story") => 1,
        (Part::Quests, "finished") => 3,
        (Part::Quests, _) => 2,
        _ => 0,
    }
}
const SECTIONS: [&str; 4] = ["", "Main story", "Other quests", "Finished"];
/// Finished quests are paler.
pub fn is_finished(e: &Entry) -> bool {
    section(e) == 3
}

// ---- The page ----------------------------------------------------------------------------------------------------------------------------------------

/// What came of a key or a click, for the sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Did {
    Nothing,
    Something,
    Close,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Focus {
    List,
    Text,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drag {
    List,
    Text,
}

/// Where a link was followed from.
struct Was {
    part: usize,
    at: Option<usize>,
    filter: String,
    list_first: usize,
    text_first: usize,
    link: Option<(usize, Go)>,
}

pub struct State {
    pub entries: Vec<Entry>,
    /// Title and all texts for the search.
    find: Vec<(String, String)>,
    /// New, or more in it than when it was last looked at.
    pub marks: Vec<bool>,
    /// [Game] QuestHints.
    hints: bool,
    pub part: usize,
    pub filter: String,
    /// The entries in the list, and how many each part has under this filter.
    pub shown: Vec<usize>,
    pub counts: [usize; 4],
    pub at: Option<usize>,
    /// The player looked at it: leaving it takes its mark away. The search only passes by.
    looked: bool,
    pub focus: Focus,
    pub list_first: usize,
    pub text_first: usize,
    /// The link the keys are on (`Text::go`).
    pub link: Option<usize>,
    back: Vec<Was>,
    pub text: Text,
    /// Titles and notes as rows, for each entry, and the list made of them.
    titles: Vec<Vec<(String, String)>>,
    pub lines: Vec<Line>,
    /// The entry a search chooses: the first with the words in its title.
    best: Option<usize>,
    places: Option<Places>,
    laid: bool,
    /// The list goes to the chosen entry, the text to the first place found.
    reveal: bool,
    jump: bool,
    /// A hint was opened: it must show.
    to_hint: bool,
    /// The link to be on again after a step back, if it is still that one.
    relink: Option<(usize, Go)>,
    pub drag: Option<Drag>,
    /// The key that opened the page is still down: its letter is not for the search.
    deaf: bool,
}

impl State {
    pub fn new(entries: Vec<Entry>, hints: bool, mem: &mut Memory) -> State {
        if !mem.started {
            mem.started = true;
            mem.seen = entries.iter().map(|e| (e.key.clone(), print(texts(e)))).collect();
        }
        let marks = entries.iter().map(|e| mem.seen.get(&e.key) != Some(&print(texts(e)))).collect();
        let find = entries.iter().map(|e| (fold(&e.title), fold(&texts(e).collect::<Vec<_>>().join(" ")))).collect();
        let mut s = State {
            entries, find, marks, hints, part: mem.part, filter: String::new(), shown: Vec::new(), counts: [0; 4], at: None, looked: false, focus: Focus::List, list_first: 0,
            text_first: 0, link: None, back: Vec::new(), text: Text::default(), titles: Vec::new(), lines: Vec::new(), best: None, places: None, laid: false, reveal: true, jump: false, to_hint: false, relink: None, drag: None, deaf: true,
        };
        s.turn(mem.part, mem);
        s
    }

    fn part_of(&self, i: usize) -> usize {
        PARTS.iter().position(|p| p.0 == self.entries[i].part).unwrap_or(0)
    }
    /// Is there something new in this part?
    pub fn part_marked(&self, part: usize) -> bool {
        self.marks.iter().zip(&self.entries).any(|(m, e)| *m && e.part == PARTS[part].0)
    }
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// The list again, after the part or the search changed: by headings, and under each those with the words in their title first.
    fn refilter(&mut self) {
        let filter = fold(&self.filter);
        let words: Vec<&str> = filter.split_whitespace().collect();
        let all = |t: &str| words.iter().all(|w| has_word(t, w));
        self.counts = [0; 4];
        let (mut first, mut later) = (Vec::new(), Vec::new());
        for (i, (title, text)) in self.find.iter().enumerate() {
            let named = all(title);
            if !named && !all(text) {
                continue;
            }
            let part = self.part_of(i);
            self.counts[part] += 1;
            if part == self.part {
                if named { first.push(i) } else { later.push(i) }
            }
        }
        first.append(&mut later);
        self.best = first.first().copied();
        first.sort_by_key(|&i| section(&self.entries[i]));
        self.shown = first;
        self.laid = false;
    }

    /// The chosen entry is left: it was read.
    pub fn leave(&mut self, mem: &mut Memory) {
        if let Some(i) = self.at.filter(|_| self.looked && mem.started) {
            self.marks[i] = false;
            mem.seen.insert(self.entries[i].key.clone(), print(texts(&self.entries[i])));
        }
    }
    fn choose(&mut self, i: Option<usize>, looked: bool, mem: &mut Memory) {
        if i != self.at {
            self.leave(mem);
            (self.at, self.text_first, self.link, self.looked) = (i, 0, None, false);
        }
        self.looked |= looked;
        if let Some(i) = i {
            mem.last[self.part] = Some(self.entries[i].key.clone());
        } else {
            self.focus = Focus::List;
        }
        (self.laid, self.reveal, self.jump) = (false, true, !self.filter.is_empty());
    }

    /// Another part, with the entry the player saw there last.
    fn turn(&mut self, part: usize, mem: &mut Memory) {
        (self.part, mem.part, self.list_first) = (part, part, 0);
        self.refilter();
        let last = self.shown.iter().copied().find(|&i| mem.last[part].as_ref() == Some(&self.entries[i].key));
        self.focus = Focus::List;
        self.choose(last.or(self.shown.first().copied()), true, mem);
    }

    /// The search changed. More letters choose the first entry found; with fewer the chosen one stays, as it is still in the list.
    fn search(&mut self, more: bool, mem: &mut Memory) {
        self.refilter();
        self.focus = Focus::List;
        let stays = self.at.filter(|i| !more && self.shown.contains(i));
        self.choose(stays.or(if self.filter.trim().is_empty() { self.shown.first().copied() } else { self.best }), false, mem);
    }

    fn follow(&mut self, go: usize, mem: &mut Memory) -> Did {
        let Some(&go) = self.text.go.get(go) else { return Did::Nothing };
        match go {
            Go::Hint => {
                let Some(i) = self.at else { return Did::Nothing };
                let e = &self.entries[i];
                let open = mem.open_hints(e) + 1;
                mem.hints.insert(e.key.clone(), (print(e.hints.iter().map(|h| h.as_str())), open));
                (self.laid, self.looked, self.to_hint) = (false, true, true);
                if open >= e.hints.len() {
                    self.link = None;
                }
            }
            Go::Entry(to) => {
                if self.back.len() >= BACK_MAX {
                    self.back.remove(0);
                }
                self.back.push(Was { part: self.part, at: self.at, filter: self.filter.clone(), list_first: self.list_first, text_first: self.text_first, link: self.link.and_then(|g| Some((g, *self.text.go.get(g)?))) });
                self.filter.clear();
                let part = self.part_of(to);
                (self.part, mem.part) = (part, part);
                self.refilter();
                self.choose(Some(to), true, mem);
            }
        }
        Did::Something
    }

    pub fn go_back(&mut self, mem: &mut Memory) -> Did {
        let Some(w) = self.back.pop() else { return Did::Nothing };
        (self.part, mem.part, self.filter) = (w.part, w.part, w.filter);
        self.refilter();
        self.choose(w.at, true, mem);
        (self.list_first, self.text_first, self.link, self.relink) = (w.list_first, w.text_first, None, w.link);
        (self.reveal, self.jump) = (false, false);
        Did::Something
    }

    /// Makes what is shown fit the places: the titles for each size, the text for each entry and size.
    pub fn lay(&mut self, p: &Places, mem: &Memory, width: &dyn Fn(&str) -> i32) {
        if self.places != Some(*p) {
            let old = self.places.replace(*p);
            if old.is_none_or(|o| (o.title_width(), o.fh) != (p.title_width(), p.fh)) {
                self.titles = self.entries.iter().map(|e| title_rows(&e.title, if e.part == Part::Quests { "" } else { &e.note }, p.title_width(), p.fh / 2, e.part == Part::Places, width)).collect();
            }
            (self.laid, self.reveal) = (false, true);
        }
        if !self.laid {
            self.laid = true;
            self.list();
            self.text = match self.at {
                Some(i) => {
                    let e = &self.entries[i];
                    rows(e, i, self.entries.len(), self.hints.then(|| mem.open_hints(e)), p.text.w, p.fh, p.text_fits(), width)
                }
                None => {
                    let mut m = Maker { out: Text::default(), w: p.text.w, step: p.fh, width };
                    m.add(&self.nothing(), Tone::Note, 0, false);
                    m.out
                }
            };
            let filter = fold(&self.filter);
            let words: Vec<&str> = filter.split_whitespace().collect();
            if !words.is_empty() && self.at.is_some() {
                for r in &mut self.text.rows {
                    let t = fold(&r.runs.iter().map(|r| r.0.as_str()).collect::<String>());
                    r.hit = words.iter().any(|w| has_word(&t, w)) && r.runs.iter().all(|r| r.1 != Tone::Hint) && r.go.is_none_or(|g| self.text.go[g] != Go::Hint);
                }
            }
        }
        let (n, fits) = (self.text.rows.len(), p.text_fits());
        if core::mem::take(&mut self.jump) {
            let hit = self.text.rows.iter().position(|r| r.hit).unwrap_or(0);
            self.text_first = if hit < fits { 0 } else { hit - 2.min(fits - 1) };
        }
        if let Some((g, go)) = self.relink.take() {
            self.link = (self.text.go.get(g) == Some(&go)).then_some(g);
        }
        if core::mem::take(&mut self.to_hint) {
            self.text_first = shown_from(self.text_first, &self.text.hints, fits);
        }
        self.text_first = moved(self.text_first, 0, n, fits);
        let (n, fits) = (self.lines.len(), p.list_fits());
        if core::mem::take(&mut self.reveal) {
            if let Some(r) = self.at.map(|i| self.lines_of(i)) {
                // with a row before, which can be its heading, and one after
                self.list_first = shown_from(self.list_first, &(r.start.saturating_sub(1)..(r.end + 1).min(n)), fits);
            }
        }
        self.list_first = moved(self.list_first, 0, n, fits);
    }

    /// The rows of the list out of the entries shown.
    fn list(&mut self) {
        self.lines.clear();
        let mut was = 0;
        for &i in &self.shown {
            let s = section(&self.entries[i]);
            if s != was {
                self.lines.push(Line { entry: None, first: true, text: SECTIONS[s].into(), note: String::new() });
                was = s;
            }
            self.lines.extend(self.titles[i].iter().enumerate().map(|(n, (t, note))| Line { entry: Some(i), first: n == 0, text: t.clone(), note: note.clone() }));
        }
    }
    /// The rows of entry `i` in the list.
    fn lines_of(&self, i: usize) -> core::ops::Range<usize> {
        let from = self.lines.iter().position(|l| l.entry == Some(i)).unwrap_or(0);
        from..from + self.lines[from..].iter().take_while(|l| l.entry == Some(i)).count()
    }

    /// The place of the chosen entry in the list.
    fn list_at(&self) -> Option<usize> {
        self.shown.iter().position(|&i| Some(i) == self.at)
    }

    /// What stands in the place of a text when the list is empty.
    fn nothing(&self) -> String {
        if self.filter.trim().is_empty() {
            return PARTS[self.part].2.into();
        }
        let others: Vec<&str> = (0..4).filter(|&p| self.counts[p] > 0).map(|p| PARTS[p].1).collect();
        if others.is_empty() { "Nothing in the book has these words.".into() } else { format!("Nothing here has these words. Look under {}.", others.join(", ")) }
    }

    /// A page of the list up or down: to the entry that stands there, or the next one.
    fn leaf(&mut self, by: i32, mem: &mut Memory) -> Did {
        let Some(at) = self.at else { return Did::Nothing };
        let to = moved(self.lines_of(at).start, by, self.lines.len(), 1);
        let to = if by > 0 { self.lines[to..].iter().find_map(|l| l.entry) } else { self.lines[..=to].iter().rev().find_map(|l| l.entry).or(self.shown.first().copied()) };
        if to.is_some() && to != self.at {
            self.choose(to, true, mem);
        }
        Did::Nothing
    }

    /// Up and down in the list, `by` entries.
    fn walk(&mut self, by: i32, mem: &mut Memory) -> Did {
        let n = self.shown.len();
        let Some(at) = self.list_at() else { return Did::Nothing };
        let to = moved(at, by, n, 1);
        if to != at {
            self.choose(Some(self.shown[to]), true, mem);
        }
        Did::Nothing
    }

    /// The rows of link `go`.
    fn link_rows(&self, go: usize) -> core::ops::Range<usize> {
        let from = self.text.rows.iter().position(|r| r.go == Some(go)).unwrap_or(0);
        from..from + self.text.rows[from..].iter().take_while(|r| r.go == Some(go)).count()
    }

    /// From the list into the text, on its first link if one is to be seen: Enter then does what the line below says.
    fn into_text(&mut self, fits: usize) {
        (self.focus, self.looked) = (Focus::Text, true);
        if self.link.is_none() {
            self.link = (0..self.text.go.len()).find(|&g| self.link_rows(g).start >= self.text_first && self.link_rows(g).end <= self.text_first + fits);
        }
    }

    /// Up and down in the text: to the next link when it is on the screen, else a row on.
    fn read_on(&mut self, by: i32, fits: usize) {
        let seen = |s: &State, g: usize| s.link_rows(g).start >= s.text_first && s.link_rows(g).end <= s.text_first + fits;
        let n = self.text.go.len();
        self.link = self.link.filter(|&g| g < n && seen(self, g));
        let next = match self.link {
            Some(g) if by > 0 => (g + 1 < n).then_some(g + 1),
            Some(g) => g.checked_sub(1),
            None if by > 0 => (0..n).find(|&g| seen(self, g)),
            None => (0..n).rev().find(|&g| seen(self, g)),
        };
        if let Some(g) = next.filter(|&g| seen(self, g)) {
            self.link = Some(g);
            return;
        }
        self.scroll(by, fits);
        self.link = self.link.filter(|&g| seen(self, g));
    }
    fn scroll(&mut self, by: i32, fits: usize) {
        self.looked = true;
        self.text_first = moved(self.text_first, by, self.text.rows.len(), fits);
    }

    /// A key or a character. `own`: the key that opens and closes the page. `lay` must have run since the last change.
    pub fn event(&mut self, e: Ev, shift: bool, own: i32, mem: &mut Memory) -> Did {
        let Some(p) = self.places else { return Did::Nothing };
        let page = |fits: usize| (fits as i32 - 1).max(1);
        if let Ev::Key(k, repeat) = e {
            self.deaf &= repeat;
            if k == own && !repeat && !types(k) {
                return Did::Close;
            }
        }
        const FAR: i32 = i32::MAX;
        match e {
            Ev::Char(_) if self.deaf => {}
            Ev::Char(b' ') if self.filter.is_empty() => {}
            Ev::Char(c) => {
                if self.filter.len() >= FILTER_MAX {
                    return Did::Nothing;
                }
                self.filter.push(c as char);
                self.search(true, mem);
            }
            Ev::Key(key::ESC, false) => {
                if self.filter.is_empty() {
                    return Did::Close;
                }
                self.filter.clear();
                self.search(false, mem);
                return Did::Something;
            }
            Ev::Key(key::BACKSPACE, repeat) => {
                if self.filter.pop().is_some() {
                    self.search(false, mem);
                } else if !repeat {
                    return self.go_back(mem);
                }
            }
            Ev::Key(key::DELETE, _) if !self.filter.is_empty() => {
                self.filter.clear();
                self.search(false, mem);
            }
            Ev::Button(3) => return self.go_back(mem),
            Ev::Key(key::TAB, _) => {
                self.turn((self.part + if shift { 3 } else { 1 }) % 4, mem);
                return Did::Something;
            }
            Ev::Key(key::LEFT, _) => (self.focus, self.link) = (Focus::List, None),
            Ev::Key(key::RIGHT, _) if self.at.is_some() => self.into_text(p.text_fits()),
            Ev::Key(key::ENTER | key::ENTER_PAD, false) if self.at.is_some() => {
                if self.focus == Focus::Text {
                    return self.link.map_or(Did::Nothing, |g| self.follow(g, mem));
                }
                self.into_text(p.text_fits());
            }
            Ev::Key(k, _) => {
                let (list, fits) = (self.focus == Focus::List, p.text_fits());
                let by = match k {
                    key::UP => -1,
                    key::DOWN => 1,
                    key::PAGE_UP => -page(if list { p.list_fits() } else { fits }),
                    key::PAGE_DOWN => page(if list { p.list_fits() } else { fits }),
                    key::HOME => -FAR,
                    key::END => FAR,
                    _ => return Did::Nothing,
                };
                if list && matches!(k, key::PAGE_UP | key::PAGE_DOWN) {
                    return self.leaf(by, mem);
                }
                if list {
                    return self.walk(by, mem);
                }
                if by.abs() == 1 {
                    self.read_on(by, fits);
                } else {
                    self.scroll(by, fits);
                    self.link = None;
                }
            }
            _ => {}
        }
        Did::Nothing
    }

    /// The link under the mouse.
    pub fn link_at(&self, p: &Places, (x, y): (i32, i32)) -> Option<usize> {
        let n = (0..p.text_fits()).find(|&n| p.text_row(n).has(x, y))?;
        self.text.rows.get(self.text_first + n)?.go
    }
    /// The entry under the mouse.
    pub fn entry_at(&self, p: &Places, (x, y): (i32, i32)) -> Option<usize> {
        let n = (0..p.list_fits()).find(|&n| p.list_row(n).has(x, y))?;
        self.lines.get(self.list_first + n)?.entry
    }

    /// The left button goes down.
    pub fn press(&mut self, p: &Places, mouse: (i32, i32), mem: &mut Memory) -> Did {
        let (x, y) = mouse;
        if p.close.has(x, y) {
            return Did::Close;
        }
        if p.back.has(x, y) {
            return self.go_back(mem);
        }
        if let Some(t) = p.tabs.iter().position(|t| t.has(x, y)) {
            if t == self.part {
                return Did::Nothing;
            }
            self.turn(t, mem);
            return Did::Something;
        }
        if let Some(i) = self.entry_at(p, mouse) {
            self.focus = Focus::List;
            let same = self.at == Some(i);
            self.choose(Some(i), true, mem);
            self.jump &= !same;
            return Did::Something;
        }
        if let Some(g) = self.link_at(p, mouse) {
            return self.follow(g, mem);
        }
        let wide = |r: Rect| Rect { x: r.x - p.fh / 4, w: r.w + p.fh / 2, ..r };
        self.drag = if wide(p.list_bar).has(x, y) { Some(Drag::List) } else if wide(p.text_bar).has(x, y) { Some(Drag::Text) } else { None };
        self.dragged(p, y);
        Did::Nothing
    }
    /// The mouse moves with the button down on a scroll bar.
    pub fn dragged(&mut self, p: &Places, y: i32) {
        match self.drag {
            Some(Drag::List) => self.list_first = on_bar(y - p.list_bar.y, p.list_bar.h, self.lines.len(), p.list_fits()),
            Some(Drag::Text) => self.text_first = on_bar(y - p.text_bar.y, p.text_bar.h, self.text.rows.len(), p.text_fits()),
            None => {}
        }
    }
    /// The wheel moves what is under the mouse.
    pub fn wheel(&mut self, p: &Places, (x, y): (i32, i32), by: i32) {
        if x < p.text.x - p.fh / 2 && y >= p.search.y {
            self.list_first = moved(self.list_first, by, self.lines.len(), p.list_fits());
        } else if by != 0 {
            self.scroll(by, p.text_fits());
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
#[path = "page/game.rs"]
mod game;
#[cfg(test)]
pub unsafe fn key_down(_scan: i32) {}

/// Invented entries: for the tests, and in the game with [Debug] EncyclopediaSample.
#[path = "page/invented.rs"]
pub mod invented;

#[cfg(test)]
#[path = "page/tests.rs"]
mod tests;
