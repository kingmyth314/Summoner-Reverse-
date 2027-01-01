//! The conversation tables of the game (`<script>_dlg.tbl`), read again for the encyclopedia (round 23, 2026-12-31, src/rust/notes/r23-record.md).
//!
//! `parse` takes what the game's own parser takes (tables_game.rs, rs_tables_game_conversation_parse_table) and refuses the rest with `None`, where the
//! game stops with an error box or leaves the level without conversations. It asks nothing of the game and is tested with invented tables.
//! The quests need no second reader: names, stages and flags of events.tbl are in the game's memory in the player's language (record.rs).
use alloc::vec::Vec;

pub type Text = Vec<u8>;

/// Who says a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// The one who leads the party.
    Leader,
    Speaker,
    /// Somebody else, by the name in the table.
    Other(Text),
    /// One of the four, by name.
    Member(&'static str),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub who: Who,
    pub text: Text,
}

/// What a topic does to another topic: (speaker, topic), both as places in the table.
pub type TopicAt = (usize, usize);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topic {
    pub name: Text,
    pub hidden: bool,
    pub initial: bool,
    pub shop: bool,
    pub farewell: bool,
    pub lines: Vec<Line>,
    /// `+Event:`: flags of the level it sets.
    pub events: Vec<Text>,
    /// Topics of the same speaker that its lines show or hide by an item, a flag or gold.
    pub toggles: Vec<Text>,
    /// add, remove, add initial, remove initial, hide, unhide, set hail.
    pub refs: [Vec<TopicAt>; 7],
    pub hide_quests: Vec<Text>,
    pub unhide_quests: Vec<Text>,
    pub set_important: Vec<usize>,
    pub clear_important: Vec<usize>,
}
pub const ADD: usize = 0;
pub const ADD_INITIAL: usize = 2;
pub const REMOVE_INITIAL: usize = 3;
pub const HIDE: usize = 4;
pub const UNHIDE: usize = 5;
pub const SET_HAIL: usize = 6;

impl Topic {
    /// What the player says: the name up to a '#'.
    pub fn question(&self) -> &[u8] {
        let end = self.name.iter().position(|c| *c == b'#').unwrap_or(self.name.len());
        &self.name[..end]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Speaker {
    pub name: Text,
    pub important: bool,
    pub persistent: bool,
    pub greeting: Option<usize>,
    pub topics: Vec<Topic>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub speakers: Vec<Speaker>,
}

/// The game's TextFile over the bytes of a file: the same white space, comments and case rules. `None` is its error box.
struct Reader<'a> {
    rest: &'a [u8],
}
const NAME: usize = 0x100;
const TEXT: usize = 0x400;
const Q: (u8, u8) = (b'"', b'"');
const B: (u8, u8) = (b'{', b'}');

impl<'a> Reader<'a> {
    fn new(file: &'a [u8]) -> Reader<'a> {
        let end = file.iter().position(|c| *c == 0).unwrap_or(file.len());
        Reader { rest: &file[..end] }
    }
    fn blanks(&mut self) {
        loop {
            match self.rest {
                [b' ' | 9..=13, r @ ..] => self.rest = r,
                // to the end of the line, which is a CR for the game
                [b'/', b'/', r @ ..] => self.rest = &r[r.iter().position(|c| *c == b'\r').unwrap_or(r.len())..],
                [b'/', b'*', r @ ..] => self.rest = r.windows(2).position(|w| w == b"*/").map_or(&[], |n| &r[n + 2..]),
                _ => return,
            }
        }
    }
    fn peek(&mut self, word: &str) -> bool {
        self.blanks();
        self.rest.get(..word.len()).is_some_and(|w| w.eq_ignore_ascii_case(word.as_bytes()))
    }
    fn accept(&mut self, word: &str) -> bool {
        let is = self.peek(word);
        if is {
            self.rest = &self.rest[word.len()..];
        }
        is
    }
    fn string(&mut self, (open, close): (u8, u8), size: usize) -> Option<&'a [u8]> {
        self.blanks();
        let r = self.rest.strip_prefix(&[open])?;
        let end = r.iter().position(|c| *c == close || *c == b'\r').filter(|n| r[*n] == close && *n < size)?;
        self.rest = &r[end + 1..];
        Some(&r[..end])
    }
    /// The same where the game also refuses an empty one.
    fn filled(&mut self, marks: (u8, u8), size: usize) -> Option<&'a [u8]> {
        self.string(marks, size).filter(|s| !s.is_empty())
    }
    fn int(&mut self) -> Option<()> {
        self.blanks();
        self.rest = self.rest.strip_prefix(b"-").unwrap_or(self.rest);
        let hex = matches!(self.rest, [b'0', b'x' | b'X', ..]);
        if hex {
            self.rest = &self.rest[2..];
        }
        let n = self.rest.iter().take_while(|c| if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() }).count();
        self.rest = &self.rest[n..];
        (n > 0).then_some(())
    }
}

pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.eq_ignore_ascii_case(b)
}
pub fn topic_at(topics: &[Topic], name: &[u8]) -> Option<usize> {
    topics.iter().position(|t| same(&t.name, name))
}

/// A name whose place is known only when the whole table is read.
struct Later {
    from: TopicAt,
    kind: usize,
    speaker: Option<Text>,
    topic: Text,
}
const FAREWELL: &[u8] = b"\"Farewell.\"";

pub fn parse(file: &[u8]) -> Option<Table> {
    let r = &mut Reader::new(file);
    let mut table = Table::default();
    let mut later: Vec<Later> = Vec::new();
    // set and clear important: from, set, the speaker's name
    let mut marks: Vec<(TopicAt, bool, Option<Text>)> = Vec::new();
    while r.accept("$Character:") {
        let name = r.filled(Q, NAME)?;
        if table.speakers.iter().any(|s| same(&s.name, name)) {
            return None;
        }
        let me = table.speakers.len();
        let mut s = Speaker { name: name.to_vec(), ..Speaker::default() };
        for time in ["+Move in time:", "+Move out time:"] {
            if r.accept(time) {
                r.int()?;
            }
        }
        if r.accept("+Flags:") {
            while r.peek("\"") {
                match r.string(Q, NAME)?.to_ascii_lowercase().as_slice() {
                    b"cflag_important" => s.important = true,
                    b"cflag_persistent" => s.persistent = true,
                    b"cflag_none" | b"cflag_dontfaceplayer" | b"cflag_nocameramovement" | b"cflag_noabort" => {}
                    _ => return None, // the game closes the file there and reads on in nothing
                }
            }
        }
        while r.accept("+Topic:") {
            let t = topic(r, (me, s.topics.len()), &mut later, &mut marks)?;
            if topic_at(&s.topics, &t.name).is_some() {
                return None;
            }
            s.topics.push(t);
        }
        if !s.topics.iter().any(|t| t.farewell) {
            let at = topic_at(&s.topics, FAREWELL).unwrap_or_else(|| {
                s.topics.push(Topic { name: FAREWELL.to_vec(), ..Topic::default() });
                s.topics.len() - 1
            });
            s.topics[at].farewell = true;
            s.topics[at].initial = true;
        }
        if !r.accept("$Initial topics:") {
            return None;
        }
        while r.peek("{") {
            let at = topic_at(&s.topics, r.string(B, NAME)?)?;
            s.topics[at].initial = true;
            s.greeting = s.greeting.or(Some(at));
        }
        table.speakers.push(s);
    }
    if !r.accept("$End") {
        return None;
    }
    let speaker_at = |table: &Table, name: &[u8]| table.speakers.iter().position(|s| same(&s.name, name));
    for l in later {
        let s = l.speaker.map_or(Some(l.from.0), |n| speaker_at(&table, &n))?;
        let t = topic_at(&table.speakers[s].topics, &l.topic)?;
        table.speakers[l.from.0].topics[l.from.1].refs[l.kind].push((s, t));
    }
    for (from, set, name) in marks {
        let s = name.map_or(Some(from.0), |n| speaker_at(&table, &n))?;
        let t = &mut table.speakers[from.0].topics[from.1];
        if set { &mut t.set_important } else { &mut t.clear_important }.push(s);
    }
    Some(table)
}

fn topic(r: &mut Reader, me: TopicAt, later: &mut Vec<Later>, marks: &mut Vec<(TopicAt, bool, Option<Text>)>) -> Option<Topic> {
    let mut t = Topic { name: r.filled(B, NAME)?.to_vec(), ..Topic::default() };
    loop {
        if r.accept("+Shop") {
            t.shop = true;
        } else if r.accept("+Hidden") {
            t.hidden = true;
        } else {
            break;
        }
    }
    const LINES: [(&str, Who); 6] = [
        ("+PCText:", Who::Leader),
        ("+NPCText:", Who::Speaker),
        ("+JosephText:", Who::Member("Joseph")),
        ("+RosalindText:", Who::Member("Rosalind")),
        ("+FleceText:", Who::Member("Flece")),
        ("+JekharText:", Who::Member("Jekhar")),
    ];
    while let Some((_, who)) = LINES.iter().find(|l| r.accept(l.0)) {
        let mut who = who.clone();
        if who == Who::Speaker && r.peek("\"") {
            who = Who::Other(r.filled(Q, NAME)?.to_vec());
        }
        t.lines.push(Line { who, text: r.filled(B, TEXT)?.to_vec() });
        while action(r, &mut t)? {}
    }
    const REFS: [&str; 11] = ["+Add topic:", "+Remove topic:", "+Add initial topic:", "+Remove initial topic:", "+Hide topic:", "+Unhide topic:",
        "+Set hail topic:", "+Hide quest:", "+Unhide quest:", "+Set important", "+Clear important"];
    while let Some(kind) = REFS.iter().position(|w| r.accept(w)) {
        if kind >= 9 {
            let name = if r.accept(":") { Some(r.string(Q, NAME)?.to_vec()) } else { None };
            marks.push((me, kind == 9, name));
        }
        while r.peek("{") {
            if kind >= 9 {
                return None; // the game reads the same brace for ever
            }
            let name = r.string(B, TEXT)?;
            if kind >= 7 {
                // in quotes, which go away
                let name = name.trim_ascii();
                let name = name.get(1..name.len().saturating_sub(1)).unwrap_or(b"").to_vec();
                if kind == 7 { &mut t.hide_quests } else { &mut t.unhide_quests }.push(name);
                continue;
            }
            let to = match kind {
                ADD | ADD_INITIAL => "To:",
                SET_HAIL => "For:",
                _ => "From:",
            };
            let speaker = if r.accept(to) { Some(r.string(Q, NAME)?.to_vec()) } else { None };
            later.push(Later { from: me, kind, speaker, topic: name.to_vec() });
        }
    }
    if r.accept("+Farewell") {
        t.farewell = true;
    }
    (!t.lines.is_empty() || t.farewell || t.shop).then_some(t)
}

/// What comes after a line; false when there is none left.
fn action(r: &mut Reader, t: &mut Topic) -> Option<bool> {
    if r.accept("+Event:") {
        t.events.push(r.string(Q, NAME)?.to_vec());
        return Some(true);
    }
    // topics that come and go: by an item, by gold, by a flag of a level
    for (word, strings) in [("+Unhide by item:", 1), ("+Unhide by gold:", 0), ("+Unhide by event:", 2), ("+Hide by item:", 1), ("+Hide by gold:", 0), ("+Hide by event:", 2)] {
        if r.accept(word) {
            t.toggles.push(r.string(B, NAME)?.to_vec());
            for _ in 0..strings {
                r.string(Q, NAME)?;
            }
            if strings == 0 {
                r.int()?;
            }
            return Some(true);
        }
    }
    if r.accept("+AddXP:") {
        r.int()?;
        if r.peek("\"") {
            r.string(Q, NAME)?;
        }
    } else if r.accept("+AddSP:") {
        r.int()?;
        r.string(Q, NAME)?;
    } else if r.accept("+AdjustGP:") {
        r.int()?;
    } else if r.accept("+Trigger:") || r.accept("+Gain item:") || r.accept("+Lose item:") {
        r.string(Q, NAME)?;
    } else {
        return Some(false);
    }
    Some(true)
}

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
