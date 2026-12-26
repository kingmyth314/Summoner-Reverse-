//! The save editor's screen without its picture: the pages, the rows, what every key and click does, the questions (screen.rs shows it,
//! src/rust/notes/r20-saveedit.md). The save itself is save_edit::Document. No game call and no file in here, so `cargo test` plays with it.
use crate::save_edit::{Document, Field as At, Group, Kind, Text, LEVEL_NAMES};
use crate::settings::game_page_layout::{Hit, Layout};
use crate::settings::page_parts::{key, Dialog, Ev, Field, List, SOUND_CLICK, SOUND_NO, SOUND_YES};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const TABS: [&str; 6] = ["General", "Party", "Skills", "Items", "Story", "Changes"];
/// How wide each tab is beside the others.
pub const TAB_SHARES: [i32; 6] = [17, 14, 14, 14, 14, 19];
const GENERAL: usize = 0;
const PARTY: usize = 1;
const SKILLS: usize = 2;
const ITEMS: usize = 3;
const STORY: usize = 4;
const CHANGES: usize = 5;
pub const BUTTONS: [&str; 3] = ["Save new", "Undo all", "Cancel"];
pub const CHOOSER_BUTTONS: [&str; 2] = ["Take", "Go back"];
/// The Load screen lists this many saves; the game itself makes no further one.
pub const MAX_SAVES: i32 = 32;
const RISK: &str = "The story's own notes of what has happened. A wrong one can stop a quest or the whole story.";

/// The words of the game for what the save has only by number or by its English name.
#[derive(Default)]
pub struct Names {
    /// By level number; an empty one: the name of its file.
    pub levels: Vec<Text>,
    /// By name hash; an item that is not here keeps the name of the tables.
    pub items: Vec<(u32, Text)>,
}

/// Is a save's item list the game's? `older`: the name an old name stands for now. The game reads a save with other items too, but it changes
/// the list (mods/saves.rs); the editor would count wrong, so it leaves such a save alone.
pub fn same_items(saved: &[u32], now: &[u32], older: impl Fn(u32) -> u32) -> bool {
    saved.len() == now.len() && saved.iter().zip(now).all(|(s, n)| s == n || older(*s) == *n)
}

/// Bytes of the save as text; game_page_draw turns them back.
pub fn latin(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Row {
    Head(&'static str),
    Field(At),
    /// The empty charges of an old editor.
    Repair,
    File,
    Place,
    Member,
    /// The number of a worn item.
    Worn(usize),
    Add,
    Level,
    Change(At),
    ChangedRepair,
    /// Nothing to change here: why.
    NoMember,
    NoFlags,
    NoChange,
    /// The chooser's: an item type, a level.
    Item(u32),
    To(usize),
}

/// How a row is edited; the picture follows it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edit {
    Head,
    /// Only to read, or Enter does something with the whole line.
    Text,
    Button,
    Choice,
    Switch(bool),
    /// Typed in.
    Field,
}

/// What the screen has to do; the rest is done here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do {
    Close,
    /// `save` with the folder.
    Save,
    /// A new save was written: close, and read the list of saves again.
    Saved,
}

struct Chooser {
    levels: bool,
    search: String,
    list: List,
}

#[derive(Clone, Copy, PartialEq)]
enum Question {
    Say,
    Save,
    Saved,
    Leave,
    UndoAll,
    /// The first story flag.
    Risk(At),
}

pub struct Editor {
    doc: Document,
    names: Names,
    file: String,
    pub tab: usize,
    lists: [List; TABS.len()],
    member: usize,
    level: usize,
    repair: bool,
    warned: bool,
    chooser: Option<Chooser>,
    field: Option<Field>,
    said: Option<(String, bool)>,
    ask: Option<(Question, Dialog)>,
    /// The sound of the last action.
    pub sound: Option<i32>,
}

fn many(n: usize) -> String {
    if n == 1 { "1 change".into() } else { format!("{n} changes") }
}

impl Editor {
    pub fn new(doc: Document, names: Names, file: &[u8]) -> Editor {
        let here = doc.header().level.clone();
        let mut e = Editor {
            doc, names, file: latin(file), tab: GENERAL, lists: [List::default(); TABS.len()], member: 0, level: 0, repair: false, warned: false, chooser: None,
            field: None, said: None, ask: None, sound: None,
        };
        // the story page begins with the level the save is in
        let levels = e.levels();
        e.level = levels.iter().copied().find(|l| LEVEL_NAMES[*l].as_bytes().eq_ignore_ascii_case(&here)).or(levels.first().copied()).unwrap_or(0);
        e.settle();
        e
    }

    pub fn document(&self) -> &Document {
        &self.doc
    }
    /// The levels that have story flags.
    fn levels(&self) -> Vec<usize> {
        self.doc.groups().into_iter().filter_map(|g| if let Group::Flags(l) = g { Some(l) } else { None }).collect()
    }
    fn members(&self) -> usize {
        self.doc.groups().iter().filter(|g| matches!(g, Group::Member(_))).count()
    }

    // ---- What is shown ----

    pub fn asking(&self) -> Option<&Dialog> {
        self.ask.as_ref().map(|a| &a.1)
    }
    pub fn buttons(&self) -> &'static [&'static str] {
        if self.chooser.is_some() { &CHOOSER_BUTTONS } else { &BUTTONS }
    }
    pub fn list(&self) -> List {
        self.chooser.as_ref().map_or(self.lists[self.tab], |c| c.list)
    }
    fn list_mut(&mut self) -> &mut List {
        match &mut self.chooser {
            Some(c) => &mut c.list,
            None => &mut self.lists[self.tab],
        }
    }

    pub fn title(&self) -> String {
        match &self.chooser {
            Some(c) => format!("{}{}", if c.levels { "Which level?" } else { "Which item?" }, if c.search.is_empty() { String::new() } else { format!(" {}_", c.search) }),
            None => format!("Edit a copy of {}", self.file),
        }
    }

    /// "Masad (masad)": some levels share a name, and the file's name tells them apart.
    fn level_name(&self, l: usize) -> String {
        let file = LEVEL_NAMES.get(l).copied().unwrap_or("");
        match self.names.levels.get(l) {
            Some(n) if !n.is_empty() => format!("{} ({file})", latin(n)),
            _ => file.into(),
        }
    }
    /// "Hunting Horn#Horn of Vadagar" is a Hunting Horn until it is identified: here it has its real name.
    fn item_name(&self, hash: u32, table: &[u8]) -> String {
        let n = latin(self.names.items.iter().find(|n| n.0 == hash).map_or(table, |n| &n.1));
        n.split_once('#').map_or(n.clone(), |n| n.1.into())
    }

    /// Sorted by name, so that a row stays where it is when its number changes.
    fn sorted(mut v: Vec<(String, Row)>) -> impl Iterator<Item = Row> {
        v.sort_by_cached_key(|r| r.0.to_ascii_lowercase());
        v.into_iter().map(|r| r.1)
    }

    pub fn rows(&self) -> Vec<Row> {
        if let Some(c) = &self.chooser {
            let has = |n: &str| n.to_ascii_lowercase().contains(&c.search.trim().to_ascii_lowercase());
            let all: Vec<(String, Row)> = if c.levels {
                self.levels().into_iter().map(|l| (self.level_name(l), Row::To(l))).collect()
            } else {
                self.doc.addable_items().iter().map(|i| (self.item_name(i.hash, &i.name), Row::Item(i.hash))).collect()
            };
            return Self::sorted(all.into_iter().filter(|r| has(&r.0)).collect()).collect();
        }
        let fields = |g| self.doc.fields(g).into_iter().map(|f| Row::Field(f.field));
        let mut v = Vec::new();
        match self.tab {
            GENERAL => {
                v.extend(fields(Group::General));
                if self.doc.items_without_charges() > 0 {
                    v.push(Row::Repair);
                }
                v.extend([Row::Head("The opened save"), Row::File, Row::Place]);
            }
            PARTY | SKILLS if self.members() == 0 => v.push(Row::NoMember),
            PARTY => {
                v.push(Row::Member);
                v.extend(fields(Group::Member(self.member)));
                let worn: Vec<Row> = self.worn().iter().enumerate().filter(|w| w.1.is_some()).map(|w| Row::Worn(w.0)).collect();
                if !worn.is_empty() {
                    v.push(Row::Head("Worn (cannot be changed here)"));
                    v.extend(worn);
                }
            }
            SKILLS => {
                v.push(Row::Member);
                v.extend(fields(Group::Skills(self.member)));
            }
            ITEMS => {
                v.extend([Row::Add, Row::Head("The party's things")]);
                let all = self.doc.fields(Group::Inventory).into_iter();
                v.extend(Self::sorted(all.filter_map(|f| if let At::Item(h) = f.field { Some((self.item_name(h, &f.label), Row::Field(f.field))) } else { None }).collect()));
            }
            STORY if self.levels().is_empty() => v.push(Row::NoFlags),
            STORY => {
                v.extend([Row::Level, Row::Head("Risky: for those who know what a flag does")]);
                v.extend(fields(Group::Flags(self.level)));
            }
            _ => {
                v.extend(self.doc.changed_fields().into_iter().map(Row::Change));
                if self.repair {
                    v.push(Row::ChangedRepair);
                }
                if v.is_empty() {
                    v.push(Row::NoChange);
                }
            }
        }
        v
    }
    fn can(&self) -> Vec<bool> {
        self.rows().iter().map(|r| !matches!(r, Row::Head(_))).collect()
    }
    /// The selected row; None when it is a button.
    pub fn row(&self) -> Option<Row> {
        self.rows().get(self.list().at).copied()
    }
    fn worn(&self) -> [Option<Text>; 9] {
        self.doc.members().into_iter().nth(self.member).map_or([const { None }; 9], |m| m.equipment)
    }
    fn member_name(&self, i: usize) -> String {
        latin(&self.doc.group_label(Group::Member(i)))
    }

    /// The name of a field on its own page, or with its page for the list of changes.
    fn field_name(&self, f: At, whole: bool) -> String {
        let label = self.doc.field(f).map_or(Text::new(), |i| i.label);
        match f {
            At::Item(h) => self.item_name(h, &label),
            At::Stat { member, .. } | At::Skill { member, .. } if whole => format!("{}: {}", self.member_name(member), latin(&label)),
            _ => latin(&label),
        }
    }

    pub fn name(&self, r: Row) -> String {
        match r {
            Row::Head(t) => t.into(),
            Row::Field(f) => self.field_name(f, false),
            Row::Change(f) => self.field_name(f, true),
            Row::Repair | Row::ChangedRepair => "Repair items that do nothing".into(),
            Row::File => "File".into(),
            Row::Place => "Level".into(),
            Row::Member => "Party member".into(),
            Row::Worn(i) => self.worn().get(i).cloned().flatten().map_or(String::new(), |n| self.item_name(crate::save_edit::name_hash(&n), &n)),
            Row::Add => "Another item".into(),
            Row::Level => "Level".into(),
            Row::NoMember => "This save has no living party member.".into(),
            Row::NoFlags => "This save's story flags cannot be read.".into(),
            Row::NoChange => "Nothing is changed yet.".into(),
            Row::Item(h) => self.doc.addable_items().iter().find(|i| i.hash == h).map_or(String::new(), |i| self.item_name(h, &i.name)),
            Row::To(l) => self.level_name(l),
        }
    }

    pub fn edit(&self, r: Row) -> Edit {
        match r {
            Row::Head(_) => Edit::Head,
            Row::Field(f) => match self.doc.field(f) {
                Some(i) if i.locked.is_none() => match i.kind {
                    Kind::OnOff => Edit::Switch(i.value == b"1"),
                    _ => Edit::Field,
                },
                _ => Edit::Text,
            },
            Row::Repair => Edit::Switch(self.repair),
            Row::Member | Row::Level => Edit::Choice,
            Row::Add => Edit::Button,
            _ => Edit::Text,
        }
    }

    fn value(&self, f: At, v: &[u8], shown: &[u8]) -> String {
        match f {
            At::Flag { .. } => if v == b"1" { "Set" } else { "Not set" }.into(),
            At::Skill { .. } if v != shown => format!("{}  ({})", latin(v), latin(shown)),
            _ => latin(v),
        }
    }
    pub fn shown(&self, r: Row) -> String {
        match r {
            Row::Field(f) => self.doc.field(f).map_or(String::new(), |i| self.value(f, &i.value, &i.shown)),
            Row::Change(f) => self.doc.field(f).map_or(String::new(), |i| match f {
                At::Description => latin(&i.value),
                _ => format!("{} -> {}", self.value(f, &i.before, &i.before), self.value(f, &i.value, &i.value)),
            }),
            Row::Repair => if self.repair { "Yes" } else { "No" }.into(),
            Row::ChangedRepair => self.doc.items_without_charges().to_string(),
            Row::File => self.file.clone(),
            Row::Place => {
                let l = &self.doc.header().level;
                LEVEL_NAMES.iter().position(|n| n.as_bytes().eq_ignore_ascii_case(l)).map_or_else(|| latin(l), |l| self.level_name(l))
            }
            Row::Member => self.member_name(self.member),
            Row::Add => "Add".into(),
            Row::Level => self.level_name(self.level),
            Row::Item(h) => match self.doc.field(At::Item(h)) {
                Some(i) if i.value != b"0" => format!("has {}", latin(&i.value)),
                _ => String::new(),
            },
            _ => String::new(),
        }
    }
    /// A row whose name has the whole line.
    pub fn wide(&self, r: Row) -> bool {
        matches!(r, Row::NoMember | Row::NoFlags | Row::NoChange | Row::To(_) | Row::Worn(_))
    }
    pub fn marked(&self, r: Row) -> bool {
        match r {
            Row::Field(f) => self.doc.field(f).is_some_and(|i| i.changed),
            Row::Repair => self.repair,
            Row::To(l) => l == self.level,
            _ => false,
        }
    }
    pub fn faulty(&self, r: Row) -> bool {
        match r {
            Row::Field(f @ At::Flag { .. }) => self.marked(Row::Field(f)),
            Row::Field(f) | Row::Change(f) => matches!(f, At::Flag { .. }) || self.doc.field(f).is_some_and(|i| i.warning.is_some()),
            _ => false,
        }
    }
    pub fn entry(&self, i: usize) -> Option<String> {
        self.field.as_ref().filter(|_| i == self.list().at).map(|f| format!("{}_", latin(&f.text)))
    }

    fn limits(k: Kind) -> String {
        match k {
            Kind::Text { max } => format!("Up to {max} characters."),
            Kind::Whole { lo, hi } => format!("A whole number, {lo} to {hi}."),
            Kind::Decimal => "A number.".into(),
            Kind::OnOff => String::new(),
        }
    }

    /// The help for what is selected, and whether it warns.
    pub fn help(&self) -> (String, bool) {
        if let Some(s) = &self.said {
            return s.clone();
        }
        let r = self.row();
        if self.field.is_some() {
            let limits = if let Some(Row::Field(f)) = r { self.doc.field(f).map_or(String::new(), |i| Self::limits(i.kind)) } else { String::new() };
            return (format!("{limits} Enter: take it. Esc: no change."), false);
        }
        let Some(r) = r else {
            let i = self.list().at - self.rows().len();
            let t = if self.chooser.is_some() {
                ["Takes the marked line.", "Back without a change."][i.min(1)]
            } else {
                ["Writes a new save with your changes. The opened save is never touched.", "Every value back to the opened save's.",
                 "Back to the Load screen without a new save."][i.min(2)]
            };
            return (t.into(), false);
        };
        let t = match r {
            Row::Field(f) => {
                let Some(i) = self.doc.field(f) else { return (String::new(), false) };
                if let Some(why) = i.locked.or(i.warning) {
                    return (why.into(), true);
                }
                if let At::Flag { .. } = f {
                    return (self.flag_help(f), true); // its name can be too long for the row
                }
                let limits = if i.kind == (Kind::Text { max: 255 }) { String::new() } else { Self::limits(i.kind) };
                return (format!("{} {limits}", i.help).trim().into(), false);
            }
            Row::Repair | Row::ChangedRepair => {
                let n = self.doc.items_without_charges();
                return (format!("{n} of the party's things have no charges left to use: old save editors wrote them so. This fills them up."), false);
            }
            Row::File | Row::Place => "The opened save stays as it is. Your changes go into a new one.",
            Row::Member => "Left and right: another of the party. A dead one has no numbers in a save.",
            Row::Worn(_) => "What this one wears. To change it, load the save and dress in the game.",
            Row::Add => "Enter: the list of all items.",
            Row::Level => return (format!("{}. {RISK} Enter: the list of levels.", self.level_name(self.level)), true),
            Row::Change(f @ At::Flag { .. }) => return (self.flag_help(f), true),
            Row::Change(f) => {
                if let Some(w) = self.doc.field(f).and_then(|i| i.warning) {
                    return (w.into(), true);
                }
                "Enter goes there, Delete takes the change back."
            }
            Row::NoFlags => return (latin(self.doc.no_flags_reason().unwrap_or(b"")), true),
            Row::Item(_) | Row::To(_) => "Type a part of a name to search. Enter or a click takes the line, Esc goes back.",
            Row::Head(_) | Row::NoMember | Row::NoChange => "",
        };
        (t.into(), false)
    }

    fn flag_help(&self, f: At) -> String {
        format!("{}: {RISK}", self.field_name(f, true))
    }

    pub fn changes(&self) -> usize {
        self.doc.changes()
    }
    /// The line under the help.
    pub fn under(&self) -> (String, bool) {
        let n = self.changes();
        let all = if n == 0 { "Nothing is changed yet.".into() } else { format!("{} for a new save.", many(n)) };
        let was = match self.row() {
            Some(Row::Field(f)) => self.doc.field(f).filter(|i| i.changed).map(|i| format!("Before: {}. ", self.value(f, &i.before, &i.before))),
            _ => None,
        };
        (format!("{}{all}", was.unwrap_or_default()), false)
    }

    // ---- Changing it ----

    fn say(&mut self, text: String, bad: bool) {
        self.said = Some((text, bad));
        self.sound = Some(if bad { SOUND_NO } else { SOUND_YES });
    }
    fn ask(&mut self, q: Question, text: String, buttons: &'static [&'static str], focus: usize) {
        self.ask = Some((q, Dialog::new(text, buttons, focus)));
        self.sound = Some(SOUND_CLICK);
    }
    fn turn_to(&mut self, tab: usize) {
        (self.tab, self.said, self.field, self.chooser) = (tab, None, None, None);
        self.settle();
    }
    /// The selection is on something that is there.
    fn settle(&mut self) {
        let (can, buttons) = (self.can(), self.buttons().len());
        let list = self.list_mut();
        list.at = list.at.min(can.len() + buttons - 1);
        list.skip(&can, buttons, 1);
    }
    fn select(&mut self, r: Row) {
        if let Some(i) = self.rows().iter().position(|x| *x == r) {
            self.list_mut().at = i;
        }
        self.settle();
    }

    /// Another value; a refusal is said and changes nothing.
    fn set(&mut self, f: At, v: &[u8]) -> bool {
        let row = self.row();
        match self.doc.set(f, v) {
            Ok(()) => {
                (self.said, self.sound) = (None, Some(SOUND_YES));
                self.stay(row);
                true
            }
            Err(why) => {
                self.say(latin(&why.plain), true);
                false
            }
        }
    }
    /// The rows can be fewer now: the same one stays selected, or the one that took its place, not a button.
    fn stay(&mut self, row: Option<Row>) {
        let Some(row) = row else { return };
        let last = self.rows().len().saturating_sub(1);
        let list = self.list_mut();
        list.at = list.at.min(last);
        self.select(row);
    }
    fn set_flag(&mut self, f: At) {
        let on = self.doc.field(f).is_some_and(|i| i.value == b"1");
        self.set(f, if on { b"0" } else { b"1" });
    }

    /// Left and right, and a click on a list or a box.
    fn change(&mut self, r: Row, by: i64) {
        fn next(all: &[usize], now: usize, by: i64) -> usize {
            let i = all.iter().position(|a| *a == now).unwrap_or(0) as i64 + by.signum();
            all.get(i.rem_euclid(all.len().max(1) as i64) as usize).copied().unwrap_or(now)
        }
        self.said = None;
        match (self.edit(r), r) {
            (Edit::Switch(_), Row::Field(f)) if !self.warned => self.ask(Question::Risk(f), format!("{RISK} Your opened save stays as it is. Change it?"), &["Change it", "Go back"], 1),
            (Edit::Switch(_), Row::Field(f)) => self.set_flag(f),
            (Edit::Switch(on), Row::Repair) => {
                self.repair = !on;
                self.doc.repair_charges(!on);
            }
            (Edit::Field, Row::Field(f)) => {
                let Some(i) = self.doc.field(f) else { return };
                let Kind::Whole { lo, hi } = i.kind else { return };
                if let Ok(v) = latin(&i.value).parse::<i64>() {
                    self.set(f, v.saturating_add(by).clamp(lo, hi).to_string().as_bytes());
                }
            }
            (_, Row::Member) => {
                let all: Vec<usize> = (0..self.members()).collect();
                self.member = next(&all, self.member, by);
            }
            (_, Row::Level) => self.level = next(&self.levels(), self.level, by),
            _ => {}
        }
    }

    fn type_in(&mut self, f: At) {
        if let Some(i) = self.doc.field(f) {
            // one adds to a description, and types a new number
            self.field = Some(Field { fresh: f != At::Description, text: i.value });
        }
    }

    /// Enter, or a click on the value.
    fn start(&mut self, r: Row) {
        (self.said, self.sound) = (None, Some(SOUND_CLICK));
        match r {
            Row::Field(f) if self.edit(r) == Edit::Field => self.type_in(f),
            Row::Field(f) if self.edit(r) == Edit::Text => {
                let why = self.doc.field(f).and_then(|i| i.locked).unwrap_or("");
                self.say(why.into(), true);
            }
            Row::Change(f) => {
                match f {
                    At::Description | At::Gold => self.turn_to(GENERAL),
                    At::Stat { member, .. } | At::Skill { member, .. } => {
                        self.member = member;
                        self.turn_to(if matches!(f, At::Stat { .. }) { PARTY } else { SKILLS });
                    }
                    At::Item(_) => self.turn_to(ITEMS),
                    At::Flag { level, .. } => {
                        self.level = level;
                        self.turn_to(STORY);
                    }
                }
                self.select(Row::Field(f));
            }
            Row::ChangedRepair => {
                self.turn_to(GENERAL);
                self.select(Row::Repair);
            }
            Row::Add => self.choose(false),
            Row::Level => self.choose(true),
            Row::To(l) => {
                self.level = l;
                self.chooser = None;
                self.lists[STORY] = List::default();
                self.settle();
            }
            Row::Item(h) => self.add(h),
            _ => self.change(r, 1),
        }
    }

    fn choose(&mut self, levels: bool) {
        self.chooser = Some(Chooser { levels, search: String::new(), list: List::default() });
        self.settle();
        if levels {
            self.select(Row::To(self.level));
        }
    }
    /// One more of an item from the list; then its number can be typed.
    fn add(&mut self, h: u32) {
        let Some(i) = self.doc.addable_items().into_iter().find(|i| i.hash == h) else { return };
        let name = self.item_name(h, &i.name);
        self.chooser = None;
        if i.only_one && i.held > 0 {
            self.say(format!("The party has {name} already, and it does not stack."), true);
        } else if let Err(why) = self.doc.add_item(h, 1) {
            self.say(latin(&why.plain), true);
        } else if i.only_one {
            self.say(format!("{name} is added. It does not stack: one is all the party can have."), false);
        } else {
            self.sound = Some(SOUND_YES);
            self.select(Row::Field(At::Item(h)));
            self.type_in(At::Item(h));
        }
        self.select(Row::Field(At::Item(h)));
    }

    /// Delete: takes an item out, else takes a change back.
    fn take_back(&mut self) {
        match self.row() {
            Some(Row::Field(f) | Row::Change(f)) => {
                let on_changes = self.tab == CHANGES;
                let Some(i) = self.doc.field(f).filter(|i| i.locked.is_none()) else { return };
                let out = matches!(f, At::Item(_)) && i.value != b"0" && !on_changes;
                self.set(f, if out { b"0" } else { &i.before });
            }
            Some(Row::Repair | Row::ChangedRepair) => {
                let row = self.row();
                self.repair = false;
                self.doc.repair_charges(false);
                self.stay(row);
            }
            _ => {}
        }
    }

    fn take_field(&mut self, f: Field) {
        let Some(Row::Field(at)) = self.row() else { return };
        if !self.set(at, &f.text) {
            self.field = Some(Field { fresh: at != At::Description, ..f });
        }
    }

    // ---- The buttons ----

    fn press(&mut self, button: usize) -> Option<Do> {
        self.sound = Some(SOUND_CLICK);
        self.said = None;
        if self.chooser.is_some() {
            match self.row().filter(|_| button == 0) {
                Some(r) => self.start(r),
                None => {
                    self.chooser = None;
                    self.settle();
                }
            }
            return None;
        }
        let n = self.changes();
        match button {
            0 if n == 0 => self.say("Nothing is changed yet: there is nothing to save.".into(), true),
            0 => match self.doc.build() {
                Err(why) => self.ask(Question::Say, format!("{} Nothing is written.", latin(&why.plain)), &["OK"], 0),
                Ok(_) => {
                    self.turn_to(CHANGES);
                    self.ask(Question::Save, format!("A new save with {}, as listed here? {} stays as it is.", many(n), self.file), &["Save", "Go back"], 0);
                }
            },
            1 if n == 0 => self.say("Nothing is changed yet.".into(), true),
            1 => self.ask(Question::UndoAll, format!("Take back all changes ({n})?"), &["Take back", "Go back"], 1),
            _ => return self.back(),
        }
        None
    }
    fn back(&mut self) -> Option<Do> {
        self.sound = Some(SOUND_NO);
        match self.changes() {
            0 => return Some(Do::Close),
            n => self.ask(Question::Leave, format!("{} without a new save would be lost.", many(n)), &["Drop them", "Go back"], 1),
        }
        None
    }

    /// `saves`: how many are in the folder; `write` makes the new file and says its name, or why not.
    pub fn save(&mut self, saves: i32, write: &mut dyn FnMut(&[u8]) -> Result<Text, Text>) {
        let done = if saves >= MAX_SAVES {
            Err(full(saves))
        } else {
            match self.doc.build() {
                Err(why) => Err(latin(&why.plain)),
                Ok(new) => write(new.save.bytes()).map_err(|e| latin(&e)),
            }
        };
        match done {
            Ok(name) => {
                self.ask(Question::Saved, format!("Saved as {}. It is the first in the list of saves.", latin(&name)), &["OK"], 0);
                self.sound = Some(SOUND_YES);
            }
            Err(why) => {
                self.ask(Question::Say, format!("{why} Nothing is written. Your changes are still here."), &["OK"], 0);
                self.sound = Some(SOUND_NO);
            }
        }
    }

    fn answer(&mut self, button: usize) -> Option<Do> {
        let (q, _) = self.ask.take()?;
        let yes = button == 0;
        self.sound = Some(if yes { SOUND_YES } else { SOUND_NO });
        match q {
            Question::Saved => return Some(Do::Saved),
            Question::Save if yes => return Some(Do::Save),
            Question::Leave if yes => return Some(Do::Close),
            Question::UndoAll if yes => {
                self.doc.revert();
                self.repair = false;
                self.settle();
            }
            Question::Risk(f) if yes => {
                self.warned = true;
                self.set_flag(f);
            }
            _ => {}
        }
        None
    }

    // ---- Input ----

    pub fn event(&mut self, e: Ev, fits: usize, shift: bool) -> Option<Do> {
        if let Some((_, d)) = &mut self.ask {
            let b = d.event(e)?;
            return self.answer(b);
        }
        if let Some(mut f) = self.field.take() {
            let max = if self.row() == Some(Row::Field(At::Description)) { 255 } else { 20 };
            match f.event(e, max) {
                Some(true) => self.take_field(f),
                Some(false) => (self.said, self.sound) = (None, Some(SOUND_NO)),
                None => self.field = Some(f),
            }
            return None;
        }
        if let Some(c) = &mut self.chooser {
            let old = c.search.len();
            match e {
                Ev::Char(b) if old < 24 && !(b == b' ' && old == 0) => c.search.push(b as char),
                Ev::Key(key::BACKSPACE, _) => drop(c.search.pop()),
                _ => {}
            }
            if c.search.len() != old {
                c.list = List::default();
                self.said = None;
                self.settle();
                if self.rows().is_empty() {
                    self.say("Nothing has this in its name. Backspace takes a letter back.".into(), true);
                }
                return None;
            }
        }
        match e {
            Ev::Key(k, held) => self.key(k, held, fits, shift),
            // a digit begins a new number
            Ev::Char(c) if c.is_ascii_digit() => {
                if let Some(Row::Field(f)) = self.row().filter(|r| self.edit(*r) == Edit::Field && *r != Row::Field(At::Description)) {
                    self.type_in(f);
                    self.said = None;
                    if let Some(f) = &mut self.field {
                        f.event(e, 20);
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn key(&mut self, k: i32, held: bool, fits: usize, shift: bool) -> Option<Do> {
        let (can, buttons) = (self.can(), self.buttons().len());
        let (n, at) = (can.len(), self.list().at);
        let page = fits as i32 - 1;
        let walk = |me: &mut Self, f: &dyn Fn(&mut List)| {
            f(me.list_mut());
            me.said = None;
        };
        let choosing = self.chooser.is_some();
        match k {
            key::ESC if !held && choosing => return self.press(1),
            key::ESC if !held => return self.back(),
            key::UP => walk(self, &|l| l.walk(&can, buttons, -1)),
            key::DOWN => walk(self, &|l| l.walk(&can, buttons, 1)),
            key::PAGE_UP => walk(self, &|l| l.jump(&can, buttons, -page)),
            key::PAGE_DOWN => walk(self, &|l| l.jump(&can, buttons, page)),
            key::HOME => walk(self, &|l| l.jump(&can, buttons, -(n as i32))),
            key::END => walk(self, &|l| l.jump(&can, buttons, n as i32)),
            key::TAB => self.turn_to((self.tab + if shift { TABS.len() - 1 } else { 1 }) % TABS.len()),
            key::LEFT | key::RIGHT => {
                let by = if k == key::RIGHT { 1 } else { -1 };
                match self.row() {
                    // held down, a box would flicker and a question come again
                    Some(r) if !held || !matches!(self.edit(r), Edit::Switch(_)) => self.change(r, by * if shift { 10 } else { 1 }),
                    Some(_) => {}
                    None => walk(self, &|l| l.side(n, buttons, by as i32)),
                }
            }
            key::SPACE if choosing => {} // a letter of the search
            key::ENTER | key::ENTER_PAD if choosing && n == 0 => self.sound = Some(SOUND_NO),
            key::ENTER | key::ENTER_PAD | key::SPACE if !held => match self.row() {
                Some(r) => self.start(r),
                None => return self.press(at - n),
            },
            key::DELETE if !held && !choosing => self.take_back(),
            _ => {}
        }
        None
    }

    /// The mouse in one frame: `pressed` its left button just now.
    pub fn mouse(&mut self, l: &Layout, (x, y): (i32, i32), mut pressed: bool, wheel: i32) -> Option<Do> {
        if pressed {
            if let Some(f) = self.field.take() {
                self.take_field(f); // a click ends a field as Enter does, and then does what it is for
                pressed = self.field.is_none();
            }
        }
        if pressed {
            let rows = self.rows();
            let first = self.list().first;
            match l.hit(x, y, first, rows.len()) {
                Some(Hit::Tab(t)) => {
                    self.turn_to(t);
                    self.sound = Some(SOUND_CLICK);
                }
                Some(Hit::Button(b)) => return self.press(b),
                Some(Hit::Row(i)) if !matches!(rows[first + i], Row::Head(_)) => {
                    let r = rows[first + i];
                    self.list_mut().at = first + i;
                    self.said = None;
                    let c = l.control(i);
                    match self.edit(r) {
                        Edit::Text if matches!(r, Row::Change(_) | Row::ChangedRepair | Row::Item(_) | Row::To(_)) => self.start(r), // the whole line
                        _ if !c.has(x, y) => {}
                        // the arrows of a list step through it; its middle opens the levels
                        Edit::Choice => {
                            let arrow = x < c.x + l.fh * 3 / 2 || x >= c.x + c.w - l.fh * 3 / 2;
                            if r == Row::Level && !arrow {
                                self.start(r);
                            } else {
                                self.change(r, if x < c.x + c.w / 2 { -1 } else { 1 });
                                self.sound = Some(SOUND_CLICK);
                            }
                        }
                        _ => self.start(r),
                    }
                }
                _ => {}
            }
        }
        if self.field.is_none() && wheel != 0 {
            let (can, buttons) = (self.can(), self.buttons().len());
            if self.list_mut().wheel(&can, buttons, l.rows, wheel) {
                self.said = None;
            }
        }
        self.scroll(l.rows);
        None
    }

    /// A click on a question's button.
    pub fn clicked(&mut self, button: usize) -> Option<Do> {
        self.answer(button)
    }

    pub fn scroll(&mut self, fits: usize) {
        let n = self.rows().len();
        self.list_mut().show(n, fits);
    }

    /// Every text of the screen for the opened save, for the check that all fit: (names, values, helps).
    pub fn all_texts(&mut self) -> (Vec<String>, Vec<String>, Vec<String>) {
        let (mut names, mut values, mut helps) = (Vec::new(), Vec::new(), Vec::new());
        let (tab, level, lists) = (self.tab, self.level, self.lists);
        let mut page = |e: &mut Editor| {
            for (i, r) in e.rows().into_iter().enumerate() {
                if !e.wide(r) && !matches!(r, Row::Head(_)) {
                    // a flag's whole name is in its help, a level's short one is enough, and a description can have any length
                    if !matches!(r, Row::Field(At::Flag { .. })) {
                        names.push(e.name(r));
                    }
                    if !matches!(r, Row::Field(At::Description) | Row::Level) {
                        values.push(crate::settings::game_page_model::short(&e.shown(r)).into());
                    }
                }
                e.list_mut().at = i;
                helps.push(e.help().0);
            }
        };
        for t in 0..TABS.len() {
            self.turn_to(t);
            page(self);
        }
        for l in self.levels() {
            self.level = l;
            self.turn_to(STORY);
            page(self);
        }
        self.level = level;
        self.choose(false);
        page(self);
        self.lists = lists;
        self.turn_to(tab);
        (names, values, helps)
    }
}

/// The folder has no room for a save more.
pub fn full(saves: i32) -> String {
    format!("The save folder is full: {saves} saves, and the game takes {MAX_SAVES}. Delete one first.")
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
