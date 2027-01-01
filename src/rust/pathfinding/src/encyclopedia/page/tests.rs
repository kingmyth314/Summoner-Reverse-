use super::invented::{few, many};
use super::*;

const SIZES: [(i32, i32, i32); 9] = [(640, 480, 14), (640, 480, 21), (800, 600, 17), (1024, 768, 22), (1024, 768, 33), (1366, 768, 22), (1366, 768, 33), (1920, 1080, 31), (1920, 1080, 47)];

fn width(s: &str) -> i32 {
    s.chars().count() as i32 * 6
}
fn plain(r: &Row) -> String {
    r.runs.iter().map(|r| r.0.as_str()).collect()
}
struct Reader {
    s: State,
    m: Memory,
    p: Places,
}
impl Reader {
    fn new(entries: Vec<Entry>, m: Memory) -> Reader {
        Self::with(entries, m, true)
    }
    fn with(entries: Vec<Entry>, mut m: Memory, hints: bool) -> Reader {
        let mut r = Reader { s: State::new(entries, hints, &mut m), m, p: Places::new(1024, 768, 22) };
        r.lay();
        r.s.deaf = false;
        r
    }
    fn lay(&mut self) {
        self.s.lay(&self.p, &self.m, &width);
    }
    fn ev(&mut self, e: Ev) -> Did {
        let d = self.s.event(e, false, 0x3b, &mut self.m);
        self.lay();
        d
    }
    fn key(&mut self, k: i32) -> Did {
        self.ev(Ev::Key(k, false))
    }
    fn say(&mut self, t: &str) {
        t.bytes().for_each(|c| _ = self.ev(Ev::Char(c)));
    }
    fn click(&mut self, r: Rect) -> Did {
        let d = self.s.press(&self.p, (r.x + r.w / 2, r.y + r.h / 2), &mut self.m);
        self.lay();
        d
    }
    fn title(&self) -> &'static str {
        self.s.at.map_or("", |i| self.s.entries[i].title.clone().leak())
    }
    fn page(&self) -> String {
        self.s.text.rows.iter().map(plain).collect::<Vec<_>>().join("\n")
    }
    /// Another look into the book, with other entries.
    fn again(mut self, entries: Vec<Entry>) -> Reader {
        self.s.leave(&mut self.m);
        Reader::new(entries, self.m)
    }
    fn marked(&self) -> Vec<&'static str> {
        self.s.marks.iter().zip(&self.s.entries).filter(|m| *m.0).map(|m| &*m.1.title.clone().leak()).collect()
    }
}

#[test]
fn everything_inside_and_apart() {
    for (w, h, fh) in SIZES {
        let p = Places::new(w, h, fh);
        let all = [&[p.title, p.search, p.list, p.list_bar, p.text, p.text_bar, p.back, p.close][..], &p.tabs].concat();
        assert!(all.iter().all(|r| r.x >= p.panel.x && r.y >= p.panel.y && r.x + r.w <= p.panel.x + p.panel.w && r.y + r.h <= p.panel.y + p.panel.h), "{w}x{h} {fh}");
        for (n, a) in all.iter().enumerate() {
            for b in &all[n + 1..] {
                assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{w}x{h} {fh}: {a:?} {b:?}");
            }
        }
        assert!(p.list_fits() >= 6 && p.text_fits() >= 9 && p.text.w >= 14 * fh && p.title_width() >= 7 * fh, "{w}x{h} {fh}: {} {} {:?}", p.list_fits(), p.text_fits(), p.text);
        assert!(p.list_row(p.list_fits() - 1).y + p.list_row(0).h <= p.list.y + p.list.h && p.text_row(p.text_fits() - 1).y + fh <= p.text.y + p.text.h);
    }
}

#[test]
fn no_row_is_too_wide_and_nothing_is_lost() {
    let list = many();
    let words = |s: &str| s.split_whitespace().collect::<String>();
    for (i, e) in list.iter().enumerate().step_by(9) {
        for w in [200, 336, 700] {
            let t = rows(e, i, list.len(), Some(3), w, 14, 99, &width);
            assert!(t.rows.iter().all(|r| r.indent + width(&plain(r)) <= w), "{}", e.title);
            assert!(t.rows.windows(2).all(|r| !(r[0].runs.is_empty() && r[1].runs.is_empty())), "two empty rows");
            let all = words(&t.rows.iter().map(plain).collect::<Vec<_>>().join(" "));
            for p in &e.body {
                if let Para::Said { text, question, .. } = p {
                    assert!(all.contains(&words(question)) && all.contains(&words(text)));
                }
            }
        }
    }
}

#[test]
fn how_an_entry_reads() {
    let list = few();
    let t = rows(&list[3], 3, list.len(), Some(0), 600, 10, 99, &width);
    let text: Vec<String> = t.rows.iter().map(plain).collect();
    // one name over both answers, no hints where there are none
    assert_eq!(text, ["Mason", "North Gate", "", "Mason, North Gate", "The wall?", "\"The old wall has a hole behind the mill. My father patched it with straw and good wishes.\" He", "spits. \"The straw is gone.\"", "",
        "Lime?", "\"Gone.\"", "", "See also", "The Hole in the Wall"]);
    assert_eq!(t.rows[3].runs, [("Mason".into(), Tone::Name), (", North Gate".into(), Tone::Small)]);
    assert_eq!(t.rows[4].runs[0].1, Tone::Question);
    assert_eq!(t.rows[5].runs.iter().map(|r| r.1).collect::<Vec<_>>(), [Tone::Speech, Tone::Told]);
    assert_eq!(t.rows[6].runs.iter().map(|r| r.1).collect::<Vec<_>>(), [Tone::Told, Tone::Speech]);
    assert_eq!((t.go.as_slice(), t.rows[12].go), (&[Go::Entry(1)][..], Some(0)));
    // links stand together; one that leads nowhere, or to the same entry, is only text
    let e = Entry { body: [Para::Link(1, "a".into()), Para::Link(99, "b".into()), Para::Link(0, "c".into())].into(), ..list[0].clone() };
    let t = rows(&e, 0, list.len(), None, 600, 10, 99, &width);
    assert_eq!((t.go.len(), t.rows.len()), (1, 6));
}

#[test]
fn a_long_name_and_its_place() {
    let list = few();
    let t = rows(&list[5], 5, list.len(), None, 180, 10, 99, &width);
    let who = &list[5].title;
    let names: String = t.rows.iter().flat_map(|r| &r.runs).filter(|r| r.1 == Tone::Name).map(|r| r.0.as_str()).collect::<Vec<_>>().join(" ");
    assert_eq!(&names, who);
}

#[test]
fn titles_and_notes_in_the_list() {
    let all = |t: &[(String, String)]| t.iter().map(|t| t.0.as_str()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
    assert_eq!(title_rows("Mason", "North Gate", 200, 10, false, &width), [("Mason".into(), "North Gate".into())]);
    assert_eq!(title_rows("Mason", "North Gate", 95, 10, false, &width), [("Mason".into(), String::new())]); // they would touch
    for (title, note) in [("A very long title that goes on and on", "finished"), ("A very long title that goes on and on", "A very long note as well, too long"), ("Short", "A very long note as well, too long"), ("A long title without a note at all", "")] {
        for w in [60, 120, 200, 300] {
            for keep in [false, true] {
                let t = title_rows(title, note, w, 10, keep, &width);
                // the name is whole, the note is whole or not there, nothing is too wide
                assert_eq!(all(&t), title);
                let n = t.iter().map(|t| t.1.as_str()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
                assert!(n == note || n.is_empty() && !keep, "{n}");
                assert!(t.iter().enumerate().all(|(i, t)| width(&t.0) + width(&t.1) + if i > 0 { 10 } else { 0 } <= w), "{t:?} {w}");
            }
        }
    }
}

/// Quests as the guide gives them, with titles that only differ at their end.
fn rings() -> Vec<Entry> {
    let q = |key: &str, title: &str, note: &str| Entry { key: key.into(), title: title.into(), note: note.into(), ..few()[2].clone() };
    alloc::vec![q("next", "Where next", "Find the Lantern of the Harbour"), q("1", "Find the Lantern of the Harbour", "main story"), q("2", "Find the Lantern of the Hills", "main story"), q("3", "A Goat", ""),
        q("4", "Find the Lantern of the Bridge", "finished"), q("5", "Find the Lantern of the Mill", "finished")]
}

#[test]
fn the_list_tells_titles_apart() {
    for (w, h, fh) in SIZES {
        let mut r = Reader::new(rings(), Memory::new());
        r.p = Places::new(w, h, fh);
        // letters about as wide as the font's, at each size
        r.s.lay(&r.p, &r.m, &|s| s.chars().count() as i32 * fh * 3 / 5);
        let list = |r: &Reader| r.s.lines.iter().map(|l| (l.entry, l.text.clone())).collect::<Vec<_>>();
        assert_eq!(list(&r).iter().filter(|l| l.0.is_none()).map(|l| l.1.as_str()).collect::<Vec<_>>(), ["Main story", "Other quests", "Finished"]);
        for (i, e) in r.s.entries.iter().enumerate() {
            let t: Vec<String> = list(&r).into_iter().filter(|l| l.0 == Some(i)).map(|l| l.1).collect();
            assert_eq!(t.join(" "), e.title, "{w}x{h} {fh}");
        }
        assert!(r.s.lines.iter().all(|l| l.note.is_empty())); // the headings say it
    }
    // by keys and clicks: entries, not rows
    let mut r = Reader::new(rings(), Memory::new());
    r.p = Places::new(640, 480, 21);
    let wide = |s: &str| s.chars().count() as i32 * 12;
    let lay = |r: &mut Reader| r.s.lay(&r.p, &r.m, &wide);
    lay(&mut r);
    assert!(r.s.lines.len() > r.p.list_fits());
    for n in 0..6 {
        assert_eq!(r.s.at, Some(n));
        let (rows, seen) = (r.s.lines_of(n), r.s.list_first..r.s.list_first + r.p.list_fits());
        assert!(seen.contains(&rows.start) && seen.contains(&(rows.end - 1)) && (rows.start == 0 || r.s.lines[rows.start - 1].entry.is_some() || seen.contains(&(rows.start - 1))), "{rows:?} {seen:?}");
        r.s.event(Ev::Key(key::DOWN, false), false, 0, &mut r.m);
        lay(&mut r);
    }
    for k in [key::PAGE_UP, key::PAGE_UP, key::PAGE_UP, key::PAGE_UP, key::PAGE_UP] {
        r.s.event(Ev::Key(k, false), false, 0, &mut r.m);
        lay(&mut r);
    }
    assert_eq!((r.s.at, r.s.list_first), (Some(0), 0));
    let (head, second) = (r.s.lines.iter().position(|l| l.entry.is_none()).unwrap(), r.s.lines_of(1).start + 1);
    assert_eq!(r.s.lines[second].entry, Some(1));
    for (row, at) in [(head, Some(0)), (second, Some(1))] {
        let c = r.p.list_row(row);
        r.s.press(&r.p, (c.x + 5, c.y + 5), &mut r.m);
        assert_eq!(r.s.at, at);
    }
    // a page up that ends on a heading takes the entry before it
    let mut r = Reader::new(rings(), Memory::new());
    r.key(key::DOWN);
    r.key(key::DOWN);
    r.key(key::DOWN);
    r.s.leaf(-1, &mut r.m);
    assert_eq!(r.s.at, Some(2));
    // a search takes the title before the text, under whatever heading it stands
    let mut list = rings();
    list[1].body = [Para::Text("over the mill".into())].into();
    let mut r = Reader::new(list, Memory::new());
    r.say("mill");
    assert_eq!((r.s.shown.as_slice(), r.s.at), (&[1, 5][..], Some(5)));
}

#[test]
fn keys_through_parts_list_and_text() {
    let mut r = Reader::new(few(), Memory::new());
    assert_eq!((r.title(), r.s.shown.as_slice()), ("Where next", &[0, 1, 2][..]));
    r.key(key::DOWN);
    assert_eq!((r.title(), r.key(key::UP), r.title()), ("The Hole in the Wall", Did::Nothing, "Where next"));
    r.key(key::END);
    assert_eq!(r.title(), "A Goat for the Baker");
    r.key(key::DOWN);
    assert_eq!(r.title(), "A Goat for the Baker");
    r.key(key::TAB);
    assert_eq!((r.s.part, r.title()), (1, "Mason"));
    r.key(key::TAB);
    r.key(key::TAB);
    assert_eq!((r.s.part, r.s.at, r.page().starts_with("You have not heard any stories")), (3, None, true));
    r.key(key::RIGHT); // nothing to read there
    assert_eq!(r.s.focus, Focus::List);
    r.key(key::TAB); // round, and the entry seen last there
    assert_eq!((r.s.part, r.title()), (0, "A Goat for the Baker"));
    r.key(key::UP);
    r.key(key::ENTER);
    assert_eq!((r.s.focus, r.s.link), (Focus::Text, Some(0))); // on the first link, the hints' button
    r.key(key::LEFT);
    assert_eq!((r.s.focus, r.s.link), (Focus::List, None));
    r.key(key::RIGHT);
    assert_eq!((r.s.focus, r.s.link), (Focus::Text, Some(0)));
    for _ in 0..200 {
        r.key(key::DOWN);
    }
    assert_eq!(r.s.link, Some(3)); // the hints' button is the first one
    assert_eq!((r.key(key::ENTER), r.s.part, r.title(), r.s.can_go_back()), (Did::Something, 2, "North Gate", true));
    assert_eq!((r.key(key::BACKSPACE), r.title(), r.s.link, r.s.can_go_back()), (Did::Something, "The Hole in the Wall", Some(3), false));
    assert_eq!((r.key(0x3b), r.key(key::ESC)), (Did::Close, Did::Close));
}

#[test]
fn typing_finds_titles_first_and_texts() {
    let mut r = Reader::new(few(), Memory::new());
    r.say("Hole"); // "Where next" has it in its text, but the title is chosen
    assert_eq!((r.s.shown.as_slice(), r.s.counts, r.title()), (&[0, 1][..], [2, 1, 0, 0], "The Hole in the Wall"));
    r.key(key::TAB);
    assert_eq!((r.s.shown.as_slice(), r.s.filter.as_str()), (&[3][..], "Hole"));
    r.key(key::TAB);
    assert!(r.s.at.is_none() && r.page() == "Nothing here has these words. Look under Quests, People.");
    assert_eq!((r.key(key::ESC), r.title(), r.key(key::ESC)), (Did::Something, "North Gate", Did::Close));
    assert_eq!(fold("\u{9a}ber Stra\u{bc}e\n\u{90}t\u{82} ABC"), "uber strasse ete abc");
    // from the start of a word
    assert!(["ring of light", "the 'ring", "offering rings"].iter().all(|t| has_word(t, "ring")) && !has_word("bring an offering", "ring"));
    r.say("ole");
    assert_eq!(r.s.counts, [0; 4]);
    r.key(key::ESC);
    // accents, more words, a blank at the start
    r.say(" ");
    assert_eq!(r.s.filter, "");
    r.key(key::TAB);
    r.key(key::TAB);
    r.key(key::TAB);
    r.say("muller zoe");
    assert_eq!(r.s.shown, [5]);
    r.say("x");
    assert_eq!((r.s.counts, r.page().as_str()), ([0; 4], "Nothing in the book has these words."));
    r.key(key::BACKSPACE);
    assert_eq!(r.s.shown, [5]);
    // held down it empties the search and goes no further back
    r.s.back.push(Was { part: 0, at: Some(0), filter: String::new(), list_first: 0, text_first: 0, link: None });
    for _ in 0..30 {
        r.ev(Ev::Key(key::BACKSPACE, true));
    }
    assert!(r.s.filter.is_empty() && r.s.can_go_back() && r.title().starts_with("Zo\u{89}"));
    r.say(&"y".repeat(99));
    assert_eq!(r.s.filter.len(), FILTER_MAX);
}

#[test]
fn hints_only_when_asked_for() {
    let mut r = Reader::new(few(), Memory::new());
    r.say("ladder"); // only a hint has it
    assert_eq!(r.s.counts, [0; 4]);
    r.key(key::ESC);
    r.key(key::DOWN);
    assert!(r.page().contains("not something you were told") && r.page().contains("Show hint 1 of 3") && !r.page().contains("miller knows"));
    r.key(key::ENTER);
    for n in 1..=3 {
        assert_eq!(r.key(key::ENTER), Did::Something);
        let shown = r.s.entries[1].hints.iter().filter(|h| r.page().contains(h.as_str())).count();
        assert_eq!(shown, n);
        // before the links and what was said, and on the screen
        let (end, said) = (r.s.text.hints.end, r.s.text.rows.iter().position(|r| plain(r) == "What people said").unwrap());
        assert!(end < said && end <= r.s.text_first + r.p.text_fits());
    }
    assert!(!r.page().contains("Show") && r.s.link.is_none());
    // still open at the next look, but not when the quest has gone on and the hints are others
    let r = r.again(few());
    assert!(r.title() == "The Hole in the Wall" && r.page().contains("3. Go behind"));
    let mut on = few();
    on[1].hints[2] = "Bring the mason some lime.".into();
    assert!(r.again(on).page().contains("Show hint 1 of 3"));
    // [Game] QuestHints=0
    let mut r = Reader::with(few(), Memory::new(), false);
    r.key(key::DOWN);
    assert!(r.title() == "The Hole in the Wall" && !r.page().contains("int"));
}

#[test]
fn marks_for_what_is_new() {
    // what the book holds at the first look in a game is not new
    let r = Reader::new(few(), Memory::new());
    assert!(r.marked().is_empty());
    let mut more = few();
    more[3].body.push(Para::Text("more".into()));
    more.insert(0, Entry { key: "x".into(), title: "New".into(), ..more[2].clone() });
    for p in more.iter_mut().flat_map(|e| &mut e.body) {
        if let Para::Link(to, _) = p {
            *to += 1; // the links' numbers move with the list: that is no news
        }
    }
    let mut r = r.again(more.clone());
    assert_eq!((r.marked(), r.s.part_marked(0), r.s.part_marked(1), r.s.part_marked(2)), (["New", "Mason"].into(), true, true, false));
    assert_eq!(r.title(), "Where next");
    r.say("new"); // passing by in a search is not reading
    assert_eq!(r.title(), "New");
    r.key(key::ESC);
    r.key(key::TAB);
    assert_eq!(r.marked(), ["New", "Mason"]);
    r.key(key::DOWN); // from the mason to the miller: read
    assert_eq!(r.marked(), ["New"]);
    let mut r = r.again(more.clone());
    assert_eq!(r.marked(), ["New"]);
    // another game
    r.m = Memory::new();
    r.s.leave(&mut r.m); // the page closes after that
    assert!(r.m.seen.is_empty());
}

#[test]
fn the_mouse() {
    let mut r = Reader::new(many(), Memory::new());
    let p = r.p;
    assert_eq!((r.click(p.tabs[1]), r.s.part, r.click(p.tabs[1])), (Did::Something, 1, Did::Nothing));
    r.click(p.list_row(4));
    assert_eq!(r.s.at, Some(r.s.shown[4]));
    let in_list = (p.list.x + 5, p.list.y + 5);
    r.s.wheel(&p, in_list, 9);
    r.lay();
    assert_eq!((r.s.list_first, r.s.at), (9, Some(r.s.shown[4]))); // the list moves, the text stays
    r.click(p.list_row(0));
    assert_eq!((r.s.at, r.s.list_first), (Some(r.s.shown[9]), 8)); // a row before it shows
    // both bars, to their ends and past them
    r.click(p.tabs[3]);
    for (bar, list) in [(p.list_bar, true), (p.text_bar, false)] {
        r.click(Rect { y: bar.y + bar.h - 2, h: 2, ..bar });
        let (first, n, fits) = if list { (r.s.list_first, r.s.lines.len(), p.list_fits()) } else { (r.s.text_first, r.s.text.rows.len(), p.text_fits()) };
        assert!(n > fits && first == n - fits, "{first} {n} {fits}");
        r.s.dragged(&p, -500);
        assert_eq!(if list { r.s.list_first } else { r.s.text_first }, 0);
        r.s.drag = None;
        r.s.dragged(&p, 500);
        assert_eq!(if list { r.s.list_first } else { r.s.text_first }, 0);
    }
    // a link, and back to the same place in the text
    r.s.wheel(&p, (p.text.x + 5, p.text.y + 5), i32::MAX);
    r.lay();
    let (first, at) = (r.s.text_first, r.s.at);
    let row = (0..p.text_fits()).find(|&n| r.s.text.rows.get(first + n).is_some_and(|r| r.go.is_some())).unwrap();
    assert_eq!((r.click(p.text_row(row)), r.s.at != at, r.click(p.back), r.s.at == at, r.s.text_first), (Did::Something, true, Did::Something, true, first));
    assert_eq!((r.click(p.back), r.ev(Ev::Button(3)), r.click(p.close)), (Did::Nothing, Did::Nothing, Did::Close));
}

#[test]
fn an_empty_book() {
    let mut r = Reader::new(Vec::new(), Memory::new());
    for n in 0..4 {
        assert_eq!((r.s.at, r.page().replace('\n', " ").as_str()), (None, PARTS[n].2));
        for k in [key::DOWN, key::UP, key::END, key::HOME, key::PAGE_DOWN, key::ENTER, key::RIGHT, key::DOWN, key::LEFT, key::BACKSPACE] {
            r.key(k);
        }
        r.click(r.p.list_row(0));
        r.click(r.p.text_row(0));
        r.click(r.p.list_bar);
        r.key(key::TAB);
    }
    r.say("a");
    assert_eq!(r.page(), "Nothing in the book has these words.");
}

#[test]
fn the_key_that_opened_it() {
    let mut m = Memory::new();
    let mut s = State::new(few(), true, &mut m);
    let p = Places::new(640, 480, 14);
    s.lay(&p, &m, &width);
    let b = 0x30; // the letter B, still held down
    for e in [Ev::Key(b, true), Ev::Char(b'b'), Ev::Key(b, true), Ev::Char(b'b')] {
        assert_eq!(s.event(e, false, b, &mut m), Did::Nothing);
    }
    assert_eq!(s.filter, "");
    for e in [Ev::Key(b, false), Ev::Char(b'b')] {
        assert_eq!(s.event(e, false, b, &mut m), Did::Nothing); // now it is a letter of the search
    }
    assert_eq!(s.filter, "b");
    assert!([0x3b, 0x57, 0xc7, 0xd2, key::TAB, key::ESC].iter().all(|&k| !types(k)) && [0x02, 0x10, 0x1e, 0x2c, 0x39].iter().all(|&k| types(k)));
}

#[test]
fn a_found_word_far_down_is_shown() {
    let mut r = Reader::new(many(), Memory::new());
    r.click(r.p.tabs[3]);
    r.say("tale 0 ");
    let n = r.s.text.rows.len();
    assert!(n > 2000, "{n}");
    r.key(key::DELETE);
    let word = "kettlewell";
    r.say(word);
    let hit = r.s.text.rows.iter().position(|r| r.hit).unwrap();
    assert!(hit >= r.s.text_first && hit < r.s.text_first + r.p.text_fits() && fold(&plain(&r.s.text.rows[hit])).contains(word));
}

#[test]
fn another_size_keeps_the_choice() {
    let mut r = Reader::new(many(), Memory::new());
    r.click(r.p.tabs[1]);
    r.key(key::END);
    let at = r.s.at;
    for (w, h, fh) in SIZES {
        r.p = Places::new(w, h, fh);
        r.lay();
        let row = r.s.lines_of(at.unwrap()).end - 1;
        assert!(r.s.at == at && (r.s.list_first..r.s.list_first + r.p.list_fits()).contains(&row));
        assert!(r.s.text.rows.iter().all(|t| t.indent + width(&plain(t)) <= r.p.text.w));
        assert!(r.s.lines.iter().all(|t| width(&t.text) + width(&t.note) <= r.p.title_width()));
    }
}

#[test]
fn the_text_goes_where_it_should() {
    // the last of many lines has the word
    let mut list = few();
    list[2].body = (0..200).map(|i| Para::Text(format!("line {i}"))).chain([Para::Text("needle".into()), Para::Link(3, "Mason".into())]).collect();
    list[2].body.extend((0..50).map(|i| Para::Text(format!("after {i}"))));
    list[2].hints = ["one", "two"].map(String::from).into();
    let mut r = Reader::new(list, Memory::new());
    r.say("needle");
    let (at, fits) = (r.s.text.rows.iter().position(|r| plain(r) == "needle").unwrap(), r.p.text_fits());
    assert!(r.s.text_first > 0 && (r.s.text_first..r.s.text_first + fits).contains(&at));
    // through a link and back: the search, the list and the place in the text are as they were
    let link = r.s.text.rows.iter().position(|t| t.go.is_some_and(|g| r.s.text.go[g] == Go::Entry(3))).unwrap();
    r.s.scroll(-1, fits);
    let first = r.s.text_first;
    assert_eq!((r.click(r.p.text_row(link - first)), r.title(), r.s.filter.as_str()), (Did::Something, "Mason", ""));
    r.key(key::BACKSPACE);
    assert_eq!((r.title(), r.s.filter.as_str(), r.s.shown.as_slice(), r.s.text_first), ("A Goat for the Baker", "needle", &[2][..], first));
    // a hint that opens is on the screen
    r.key(key::ESC);
    for from in [0, r.s.text.rows.len() - fits] {
        (r.m.hints, r.s.laid) = (BTreeMap::new(), false);
        r.lay();
        r.s.text_first = from;
        r.s.follow(0, &mut r.m);
        r.lay();
        assert!(r.s.text.hints.start >= r.s.text_first && r.s.text.hints.end <= r.s.text_first + fits, "{from}");
    }
}

#[test]
fn hints_are_seen_without_scrolling() {
    let mut list = few();
    list[1].body[0] = Para::Text("The mason asks. ".repeat(40));
    let mut short = 0;
    for (w, h, fh) in SIZES {
        let mut r = Reader::new(list.clone(), Memory::new());
        r.p = Places::new(w, h, fh);
        let wide = |s: &str| s.chars().count() as i32 * fh * 3 / 5;
        r.s.lay(&r.p, &r.m, &wide);
        r.s.event(Ev::Key(key::DOWN, false), false, 0, &mut r.m);
        r.s.lay(&r.p, &r.m, &wide);
        for n in 0..3 {
            let rows = &r.s.text.rows;
            assert!(rows.iter().position(|r| r.go == Some(0)).unwrap() < r.p.text_fits() || n > 0, "{w}x{h} {fh}");
            short += (!rows.iter().any(|r| plain(r) == "Hints")) as i32;
            assert_eq!(r.s.follow(0, &mut r.m), Did::Something);
            r.s.lay(&r.p, &r.m, &wide);
            assert!(r.s.text.hints.end <= r.s.text_first + r.p.text_fits());
        }
    }
    assert!(short > 0 && short % 3 == 0 && short < 27, "{short}"); // the same way with every hint
    for n in 1..60 {
        list[1].body[0] = Para::Text("The mason asks. ".repeat(n));
        let way = |open| rows(&list[1], 1, list.len(), Some(open), 300, 10, 20, &width).rows.iter().any(|r| plain(r) == "Hints");
        assert!((1..4).all(|open| way(open) == way(0)), "{n}");
    }
}
