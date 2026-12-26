//! The battle setup, without its picture: the list of battles, the battle being put together, what every key and click does to it, and the
//! questions (setup_screen.rs shows it, src/rust/notes/r19-setup.md). It knows files, but no game, so `cargo test` plays with it.
use super::files::{Entry, Folder, MAX_FILES};
use super::setup::{built_in, kind_by_name, name_ok, number, Group, Hero, Setup, HEROES, KINDS, MAX_ALL, MAX_GROUPS, MAX_LEVEL, MAX_READY, MAX_SIDE, PLACES};
use crate::friendly_fire::FriendlyFire;
use crate::settings::game_page_layout::{Hit, Layout};
use crate::settings::game_page_model::lossy;
use crate::settings::page_parts::{key, Dialog, Ev, Field, List, SOUND_CLICK, SOUND_NO, SOUND_YES};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const TABS: [&str; 4] = ["Battles", "Party", "Your side", "The enemy"];
/// How wide each tab is beside the others.
pub const TAB_SHARES: [i32; 4] = [1; 4];
pub const BUTTONS: [&str; 4] = ["Start", "Save as", "Delete", "Back"];
/// The longest name one can type; a file name has as much room.
const MAX_NAME: usize = 32;
const START: usize = 0;
const SAVE_AS: usize = 1;
const DELETE: usize = 2;
pub const CHOOSER_BUTTONS: [&str; 2] = ["Take", "Go back"];

/// A heading before a kind of KINDS, which stand in families.
const FAMILIES: [(&str, &str); 10] = [
    ("Medeva", "Medevan Soldier1"),
    ("Other fighters", "Generic Fighter"),
    ("Orenia", "Orenian Scout"),
    ("Khosani", "Khosani Warrior1"),
    ("The dead", "Bone Servant"),
    ("Golems", "Golem"),
    ("Minotaurs, rokhul, gargoyles", "Red Minotaur"),
    ("Oni and imps", "Oni Male"),
    ("Bacites", "Baby Bacite"),
    ("Beasts, elementals, witches", "Alligator Beast"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Kind,
    Count,
    Level,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Row {
    Head(&'static str),
    /// One of `Editor::battles`.
    Battle(usize),
    New,
    Place,
    Hero,
    HeroLevel,
    Companion(Hero),
    FriendlyFire,
    Ready,
    /// A group of the tab's side.
    Group(usize, What),
    AddGroup,
    /// The chooser's.
    Choice(&'static str),
    NoGroup,
}

/// How a row's value is edited; the picture follows it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edit {
    Head,
    /// Enter does something.
    Text,
    Button,
    Choice,
    Switch(bool),
    /// Value, lowest, highest.
    Number(i32, i32, i32),
}

/// What the screen has to do; the rest is done here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do {
    Start,
    Back,
}

/// The list of fighters, open over the rows of a side.
struct Chooser {
    group: usize,
    /// The group was only just added: Esc takes it away again.
    new: bool,
    search: String,
    list: List,
}

#[derive(PartialEq)]
enum Question {
    Say,
    Name,
    /// The name as typed, and its file.
    Overwrite(String, String),
    Delete(String),
    /// None: a new battle.
    Load(Option<usize>),
}

pub struct Editor {
    pub setup: Setup,
    /// `setup` as it was loaded or saved.
    clean: Setup,
    /// The entry it came from: its file, and whether it is the game's.
    from: Option<(String, bool)>,
    folder: Folder,
    battles: Vec<Entry>,
    pub tab: usize,
    lists: [List; TABS.len()],
    chooser: Option<Chooser>,
    field: Option<Field>,
    said: Option<(String, bool)>,
    ask: Option<(Question, Dialog)>,
    drag: bool,
    /// The sound of the last action.
    pub sound: Option<i32>,
}

/// "Orenian Soldier1" as a player reads it: "Orenian Soldier 1".
pub fn kind_shown(kind: &str) -> String {
    let word = kind.trim_end_matches(|c: char| c.is_ascii_digit());
    if word.len() == kind.len() || word.ends_with(' ') { kind.into() } else { format!("{word} {}", &kind[word.len()..]) }
}

/// The kinds with their headings, those that the search finds in their own name or their family's.
fn choices(search: &str) -> Vec<Row> {
    let search = search.trim().to_ascii_lowercase();
    let mut v = Vec::new();
    let (mut family, mut whole) = ("", false);
    let mut headed = false;
    for k in KINDS {
        if let Some(f) = FAMILIES.iter().find(|f| f.1 == k) {
            (family, headed) = (f.0, false);
            whole = f.0.to_ascii_lowercase().contains(&search);
        }
        if whole || k.to_ascii_lowercase().contains(&search) || kind_shown(k).to_ascii_lowercase().contains(&search) {
            if !headed {
                v.push(Row::Head(family));
                headed = true;
            }
            v.push(Row::Choice(k));
        }
    }
    v
}

/// The file of a battle's name: what a file name cannot have becomes `_`. Never one that would hide a battle of the game.
fn file_of(name: &str) -> String {
    let plain = |c: char| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '_' };
    let f: String = name.trim().chars().map(plain).take(32).collect();
    let f = f.trim_end();
    if name_ok(f) && !built_in().iter().any(|b| b.0.eq_ignore_ascii_case(f)) { f.into() } else { format!("battle {f}").chars().take(32).collect::<String>().trim_end().into() }
}

impl Editor {
    /// Begins with the first battle of the game.
    pub fn new(folder: Folder) -> Editor {
        let mut e = Editor {
            setup: Setup::default(), clean: Setup::default(), from: None, folder, battles: Vec::new(), tab: 0, lists: [List::default(); TABS.len()], chooser: None,
            field: None, said: None, ask: None, drag: false, sound: None,
        };
        e.open();
        if let Some(i) = e.battles.iter().position(|b| b.fault.is_none()) {
            e.load(Some(i));
            e.said = None;
        }
        e.select_row(|r| matches!(r, Row::Battle(_)));
        e
    }

    /// The screen is shown again: the files may have changed; what was edited is still there.
    pub fn open(&mut self) {
        self.battles = self.folder.list();
        (self.chooser, self.field, self.said, self.ask, self.drag) = (None, None, None, None, false);
        self.settle();
    }

    /// The setup of a battle that was fought ("Change setup").
    pub fn take(&mut self, s: Setup) {
        if s != self.setup {
            (self.clean, self.from) = (s.clone(), None);
            self.setup = s;
            // the battle it is, when there is one like it
            if let Some(b) = self.battles.iter().find(|b| b.fault.is_none() && self.folder.load(&b.file).as_ref() == Ok(&self.setup)) {
                self.from = Some((b.file.clone(), b.built_in));
            }
        }
        self.turn_to(1);
    }

    pub fn changed(&self) -> bool {
        self.setup != self.clean
    }

    // ---- What is shown ----

    pub fn asking(&self) -> Option<&Dialog> {
        self.ask.as_ref().map(|a| &a.1)
    }
    pub fn choosing(&self) -> bool {
        self.chooser.is_some()
    }
    pub fn buttons(&self) -> &'static [&'static str] {
        if self.choosing() { &CHOOSER_BUTTONS } else { &BUTTONS }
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
        if let Some(c) = &self.chooser {
            return if c.search.is_empty() { "Choose a fighter".into() } else { format!("Choose a fighter: {}_", c.search) };
        }
        format!("Battle: {}{}", self.setup.name, if self.changed() { " (changed)" } else { "" })
    }

    fn groups(&self) -> &Vec<Group> {
        if self.tab == 3 { &self.setup.enemies } else { &self.setup.friends }
    }
    fn groups_mut(&mut self) -> &mut Vec<Group> {
        if self.tab == 3 { &mut self.setup.enemies } else { &mut self.setup.friends }
    }

    pub fn rows(&self) -> Vec<Row> {
        if let Some(c) = &self.chooser {
            let mut v = choices(&c.search);
            if c.search.is_empty() && !c.new {
                v.insert(0, Row::NoGroup);
            }
            return v;
        }
        let mut v = Vec::new();
        match self.tab {
            0 => {
                let of = |mine: bool| (0..self.battles.len()).filter(move |&i| self.battles[i].built_in != mine).map(Row::Battle);
                v.push(Row::Head("Battles of the game"));
                v.extend(of(false));
                v.push(Row::Head("Your battles"));
                v.push(Row::New);
                v.extend(of(true));
            }
            1 => {
                v.extend([Row::Place, Row::Hero, Row::HeroLevel, Row::Head("Companions")]);
                v.extend(HEROES.into_iter().filter(|h| *h != self.setup.hero).map(Row::Companion));
                v.extend([Row::Head("Rules"), Row::FriendlyFire, Row::Ready]);
            }
            _ => {
                let n = self.groups().len();
                v.extend((0..n).flat_map(|g| [What::Kind, What::Count, What::Level].map(|w| Row::Group(g, w))));
                if n < MAX_GROUPS {
                    v.push(Row::AddGroup);
                }
            }
        }
        v
    }
    fn can(&self) -> Vec<bool> {
        self.rows().iter().map(|r| !matches!(r, Row::Head(_))).collect()
    }
    /// The selected row; None when it is a button.
    fn row(&self) -> Option<Row> {
        self.rows().get(self.list().at).copied()
    }

    pub fn name(&self, r: Row) -> String {
        match r {
            Row::Head(t) => t.into(),
            Row::Battle(i) => self.battles[i].name.clone(),
            Row::New => "New battle".into(),
            Row::Place => "Battlefield".into(),
            Row::Hero => "You play".into(),
            Row::HeroLevel => "Level of the party".into(),
            Row::Companion(h) => h.name().into(),
            Row::FriendlyFire => "Friendly fire".into(),
            Row::Ready => "Seconds before the fight".into(),
            Row::Group(g, What::Kind) => format!("Group {}", g + 1),
            Row::Group(_, What::Count) => "    Number".into(),
            Row::Group(_, What::Level) => "    Level".into(),
            Row::AddGroup => "Another group".into(),
            Row::Choice(k) => kind_shown(k),
            Row::NoGroup => "No fighters: take this group away".into(),
        }
    }

    pub fn edit(&self, r: Row) -> Edit {
        let s = &self.setup;
        match r {
            Row::Head(_) => Edit::Head,
            Row::Battle(_) | Row::Choice(_) | Row::NoGroup => Edit::Text,
            Row::New | Row::AddGroup => Edit::Button,
            Row::Place | Row::Hero | Row::FriendlyFire | Row::Group(_, What::Kind) => Edit::Choice,
            Row::Companion(h) => Edit::Switch(s.companions.contains(&h)),
            Row::HeroLevel => Edit::Number(s.hero_level, 1, MAX_LEVEL),
            Row::Ready => Edit::Number((s.ready + 0.5) as i32, 0, MAX_READY as i32),
            Row::Group(g, What::Count) => Edit::Number(self.groups()[g].count as i32, 1, MAX_SIDE as i32),
            Row::Group(g, What::Level) => Edit::Number(self.groups()[g].level, 1, MAX_LEVEL),
        }
    }

    pub fn shown(&self, r: Row) -> String {
        let s = &self.setup;
        match r {
            Row::Battle(i) => match (&self.battles[i].fault, self.battles[i].sides) {
                (None, (ours, theirs)) => format!("{ours} against {theirs}"),
                _ => "Damaged".into(),
            },
            Row::New => "New".into(),
            Row::Place => s.place().map_or(s.level.clone(), |p| p.shown.into()),
            Row::Hero => s.hero.name().into(),
            Row::FriendlyFire => s.friendly_fire.name().into(),
            Row::Companion(h) => if s.companions.contains(&h) { "Comes along" } else { "Stays at home" }.into(),
            Row::Ready => format!("{}", s.ready),
            Row::Group(g, What::Kind) => kind_shown(&self.groups()[g].kind),
            Row::AddGroup => "Add".into(),
            _ => match self.edit(r) {
                Edit::Number(v, ..) => v.to_string(),
                _ => String::new(),
            },
        }
    }

    /// The battle on the table.
    pub fn marked(&self, r: Row) -> bool {
        match r {
            Row::Battle(i) => self.from.as_ref().is_some_and(|f| f.0 == self.battles[i].file && f.1 == self.battles[i].built_in),
            Row::Choice(k) => self.chooser.as_ref().is_some_and(|c| self.groups()[c.group].kind == k),
            _ => false,
        }
    }
    pub fn faulty(&self, r: Row) -> bool {
        matches!(r, Row::Battle(i) if self.battles[i].fault.is_some())
    }
    pub fn entry(&self, i: usize) -> Option<String> {
        self.field.as_ref().filter(|_| i == self.list().at).map(Field::shown)
    }

    /// The help for what is selected, and whether it warns.
    pub fn help(&self) -> (String, bool) {
        if let Some(s) = &self.said {
            return s.clone();
        }
        if self.field.is_some() {
            return ("Enter: take it. Esc: no change.".into(), false);
        }
        let Some(r) = self.row() else {
            let i = self.list().at - self.rows().len();
            let t = if self.choosing() {
                ["Takes the marked fighter.", "Back without a change."][i.min(1)]
            } else {
                ["Begins the battle.", "Writes this battle under a name of your own.", "Deletes the file of this battle, when it is one of yours.",
                 "Back to the main menu. What you have set stays until you leave the game."][i.min(3)]
            };
            return (t.into(), false);
        };
        let t = match r {
            Row::Head(_) => "",
            Row::Battle(i) => {
                if let Some(f) = &self.battles[i].fault {
                    return (f.clone(), true);
                }
                let how = if self.marked(r) && !self.changed() { "Enter or another click begins it." } else { "Enter or a click takes it." };
                return (format!("{} {how}", self.battles[i].text), false);
            }
            Row::New => "An empty battlefield, to fill as you like.",
            Row::Place => "Where the two sides meet.",
            Row::Hero => "The hero you lead. When this one falls, you lead the next.",
            Row::HeroLevel => "Of all heroes in the party. Arms, skills and Joseph's summoning rings go by it. The story ends at about 25.",
            Row::Companion(_) => "Fights beside you, as in the story. You can lead every one of the party.",
            Row::FriendlyFire => match self.setup.friendly_fire {
                FriendlyFire::Original => "As in the story: some spells of an area hurt your own side, most do not.",
                FriendlyFire::Off => "Your spells never hurt your own side.",
                FriendlyFire::On => "Spells of an area hurt everybody in it, your own side too.",
            },
            Row::Ready => "Time to look around and to give orders before the two sides see each other. Enter a number or use the arrows.",
            Row::Group(_, What::Kind) => "Enter: the list of all fighters. Delete takes the group away. The first group stands in front.",
            Row::Group(_, What::Count) => return (format!("How many of them, 1 to {MAX_SIDE}. A side has {MAX_SIDE} at most, both together with the party {MAX_ALL}."), false),
            Row::Group(_, What::Level) => "How strong they are. At the same level most fighters are weaker than a hero.",
            Row::AddGroup if self.tab == 2 => "Fighters that help you, up to five groups.",
            Row::AddGroup => "Fighters against you, up to five groups.",
            Row::Choice(_) | Row::NoGroup => "Type a part of a name to search. Enter or a click takes the fighter, Esc goes back.",
        };
        (t.into(), false)
    }

    /// The line under the help: what does not work yet, and the numbers with their limits.
    pub fn totals(&self) -> (String, bool) {
        let s = &self.setup;
        let t = format!("Party {}, friends {} of {MAX_SIDE}, enemies {} of {MAX_SIDE}, together {} of {MAX_ALL}.", 1 + s.companions.len(), number(&s.friends),
                        number(&s.enemies), s.total());
        match s.check() {
            Ok(()) => (t, false),
            Err(e) => (format!("{e} {t}"), true),
        }
    }

    // ---- Changing it ----

    fn say(&mut self, text: &str, bad: bool) {
        self.said = Some((text.into(), bad));
        self.sound = Some(if bad { SOUND_NO } else { SOUND_YES });
    }
    fn turn_to(&mut self, tab: usize) {
        self.close_chooser(false); // before the tab changes: it can take a group of this side away
        (self.tab, self.said, self.field, self.drag) = (tab, None, None, false);
        self.settle();
    }
    /// The files have changed. A selected button stays selected although the rows before it are more or fewer now.
    fn list_again(&mut self) {
        let button = self.list().at.checked_sub(self.rows().len());
        self.battles = self.folder.list();
        if let Some(b) = button {
            let n = self.rows().len();
            self.list_mut().at = n + b;
        }
        self.settle();
    }
    /// The selection is on something that is there.
    fn settle(&mut self) {
        let (can, buttons) = (self.can(), self.buttons().len());
        let list = self.list_mut();
        list.at = list.at.min(can.len() + buttons - 1);
        list.skip(&can, buttons, 1);
    }
    fn select_row(&mut self, f: impl Fn(&Row) -> bool) {
        if let Some(i) = self.rows().iter().position(f) {
            self.list_mut().at = i;
        }
    }

    /// `at` of the entry, or a new battle.
    fn load(&mut self, at: Option<usize>) {
        let Some(i) = at else {
            (self.setup, self.from) = (Setup::default(), None);
            self.clean = self.setup.clone();
            self.turn_to(1);
            return self.say("A new battle. Choose the party here, then the fighters of both sides.", false);
        };
        let b = &self.battles[i];
        match self.folder.load(&b.file) {
            Ok(s) => {
                self.from = Some((b.file.clone(), b.built_in));
                self.clean = s.clone();
                self.setup = s;
                (self.said, self.sound) = (None, Some(SOUND_CLICK));
            }
            Err(e) => self.say(&e, true),
        }
    }
    /// Asks first when something would be lost.
    fn wants(&mut self, at: Option<usize>) {
        if self.changed() {
            let t = format!("Your changes to \"{}\" are not saved.", self.setup.name);
            self.ask(Question::Load(at), t, &["Drop them", "Go back"], 1);
        } else {
            self.load(at);
        }
    }

    fn ask(&mut self, q: Question, text: String, buttons: &'static [&'static str], focus: usize) {
        self.ask = Some((q, Dialog::new(text, buttons, focus)));
        self.sound = Some(SOUND_CLICK);
    }

    fn set_number(&mut self, r: Row, v: i32) {
        match r {
            Row::HeroLevel => self.setup.hero_level = v,
            Row::Ready => self.setup.ready = v as f32,
            Row::Group(g, What::Count) => self.groups_mut()[g].count = v as usize,
            Row::Group(g, What::Level) => self.groups_mut()[g].level = v,
            _ => {}
        }
    }

    /// Left and right, and a click on a list or a box.
    fn change(&mut self, r: Row, by: i32) {
        fn next<T: Copy + PartialEq>(all: &[T], now: Option<T>, by: i32) -> T {
            let i = all.iter().position(|a| Some(*a) == now).map_or(0, |i| i as i32 + by);
            all[i.rem_euclid(all.len() as i32) as usize]
        }
        self.said = None;
        match (self.edit(r), r) {
            (Edit::Number(v, lo, hi), _) => self.set_number(r, (v + by).clamp(lo, hi)),
            (_, Row::Place) => {
                let all: Vec<&str> = PLACES.iter().map(|p| p.level).collect();
                self.setup.level = next(&all, self.setup.place().map(|p| p.level), by).into();
            }
            (_, Row::Hero) => {
                let old = self.setup.hero;
                self.setup.hero = next(&HEROES, Some(old), by);
                // who is led from now on is no companion; the last leader takes the place
                for c in &mut self.setup.companions {
                    if *c == self.setup.hero {
                        *c = old;
                    }
                }
            }
            (Edit::Switch(on), Row::Companion(h)) => {
                self.setup.companions.retain(|c| *c != h);
                if !on {
                    self.setup.companions.push(h);
                    self.setup.companions.sort_by_key(|c| *c as usize); // on and off again is no change
                }
            }
            (_, Row::FriendlyFire) => self.setup.friendly_fire = next(&[FriendlyFire::Original, FriendlyFire::Off, FriendlyFire::On], Some(self.setup.friendly_fire), by),
            (_, Row::Group(g, What::Kind)) => {
                let now = kind_by_name(&self.groups()[g].kind);
                self.groups_mut()[g].kind = next(&KINDS, now, by).into();
            }
            _ => {}
        }
    }

    /// Enter, or a click on the value.
    fn start(&mut self, r: Row) -> Option<Do> {
        (self.said, self.sound) = (None, Some(SOUND_CLICK));
        match r {
            Row::Battle(i) if self.battles[i].fault.is_some() => {
                let b = &self.battles[i];
                let t = format!("{} This file is no battle.", b.fault.as_deref().unwrap_or(""));
                self.ask(Question::Delete(b.file.clone()), t, &["Delete it", "Go back"], 1);
            }
            Row::Battle(i) => {
                if self.marked(r) && !self.changed() {
                    return self.begin();
                }
                self.wants(Some(i));
            }
            Row::New => self.wants(None),
            Row::Group(g, What::Kind) => self.choose(g, false),
            Row::AddGroup => {
                let level = self.setup.hero_level;
                let new = self.groups().last().cloned().unwrap_or(Group { kind: KINDS[0].into(), count: 5, level: (level / 2).max(1) });
                self.groups_mut().push(new);
                self.choose(self.groups().len() - 1, true);
            }
            Row::Choice(k) => {
                if let Some(c) = &self.chooser {
                    let g = c.group;
                    self.groups_mut()[g].kind = k.into();
                    self.close_chooser(true);
                    self.select_row(|r| *r == Row::Group(g, What::Count));
                }
            }
            Row::NoGroup => {
                if let Some(c) = self.chooser.take() {
                    self.remove_group(c.group);
                }
            }
            _ => match self.edit(r) {
                Edit::Number(v, ..) => self.field = Some(Field::new(v.to_string().as_bytes())),
                _ => self.change(r, 1),
            },
        }
        None
    }

    fn choose(&mut self, group: usize, new: bool) {
        self.chooser = Some(Chooser { group, new, search: String::new(), list: List::default() });
        let now = self.groups()[group].kind.clone();
        self.select_row(|r| matches!(r, Row::Choice(k) if *k == now));
        self.settle();
    }
    fn close_chooser(&mut self, taken: bool) {
        if let Some(c) = self.chooser.take() {
            if c.new && !taken {
                self.groups_mut().pop();
            }
            self.settle();
        }
    }
    fn remove_group(&mut self, g: usize) {
        self.groups_mut().remove(g);
        let last = self.groups().len().saturating_sub(1);
        self.select_row(|r| *r == Row::Group(g.min(last), What::Kind) || *r == Row::AddGroup);
        self.settle();
        self.say(&format!("Group {} is gone.", g + 1), false);
    }

    fn take_field(&mut self, f: Field) {
        let Some(r) = self.row() else { return };
        let Edit::Number(_, lo, hi) = self.edit(r) else { return };
        match lossy(&f.text).trim().parse::<i32>() {
            Ok(v) if (lo..=hi).contains(&v) => {
                self.set_number(r, v);
                (self.said, self.sound) = (None, Some(SOUND_YES));
            }
            _ => {
                self.say(&format!("A whole number from {lo} to {hi}."), true);
                self.field = Some(Field { fresh: true, ..f });
            }
        }
    }

    // ---- The buttons ----

    fn begin(&mut self) -> Option<Do> {
        match self.setup.check() {
            Ok(()) => Some(Do::Start),
            Err(e) => {
                self.say(&e, true);
                None
            }
        }
    }
    /// The game did not begin the battle.
    pub fn refused(&mut self, why: String) {
        self.ask(Question::Say, why, &["OK"], 0);
    }

    fn press(&mut self, button: usize) -> Option<Do> {
        self.sound = Some(SOUND_CLICK);
        if let Some(c) = &self.chooser {
            // the row that was selected before the click, else what the group has already
            let row = if let Some(Row::Choice(k)) = self.row() { Some(k) } else { kind_by_name(&self.groups()[c.group].kind) };
            let k = row.filter(|_| button == 0);
            match k {
                Some(k) => return self.start(Row::Choice(k)),
                None => self.close_chooser(false),
            }
            return None;
        }
        match button {
            START => return self.begin(),
            SAVE_AS => match self.setup.check() {
                Ok(()) => self.ask_name(None),
                Err(e) => self.say(&e, true),
            },
            DELETE => match &self.from {
                Some((f, false)) => {
                    let (f, back) = (f.clone(), built_in().iter().any(|b| b.0.eq_ignore_ascii_case(f)));
                    let more = if back { " The battle of the game with this name comes back." } else { "" };
                    let t = format!("Do you want to delete \"{}\"? This cannot be undone.{more}", self.clean.name);
                    self.ask(Question::Delete(f), t, &["Delete", "Go back"], 1);
                }
                Some(_) => self.say("This battle comes with the game and stays. Only your own battles can be deleted.", true),
                None => self.say("This battle is not saved: there is nothing to delete.", true),
            },
            _ => return self.back(),
        }
        None
    }
    fn back(&mut self) -> Option<Do> {
        self.sound = Some(SOUND_NO);
        Some(Do::Back)
    }

    fn ask_name(&mut self, typed: Option<(String, String)>) {
        let own = matches!(self.from, Some((_, false)));
        let (name, why) = typed.unwrap_or_else(|| {
            let n = &self.setup.name;
            let n = if own || self.from.is_none() { n.clone() } else { format!("My {n}") };
            (n.chars().take(MAX_NAME).collect(), String::new())
        });
        self.ask(Question::Name, format!("{why}{}The name of the battle:", if why.is_empty() { "" } else { " " }), &["Save", "Go back"], 0);
        if let Some((_, d)) = &mut self.ask {
            d.field = Some((Field::new(name.as_bytes()), MAX_NAME));
        }
    }

    fn save(&mut self, name: String, file: String) {
        let s = Setup { name, ..self.setup.clone() };
        match self.folder.save(&file, &s) {
            Ok(()) => {
                (self.setup, self.clean) = (s.clone(), s);
                self.list_again();
                let file = self.battles.iter().find(|b| b.file.eq_ignore_ascii_case(&file)).map_or(file, |b| b.file.clone());
                self.from = Some((file, false));
                self.say(&format!("\"{}\" is saved.", self.setup.name), false);
            }
            Err(e) => self.ask(Question::Say, format!("{e} The battle is not saved."), &["OK"], 0),
        }
    }

    fn answer(&mut self, button: usize) {
        let Some((q, d)) = self.ask.take() else { return };
        let yes = button == 0;
        self.sound = Some(if yes { SOUND_YES } else { SOUND_NO });
        match q {
            Question::Say => {}
            Question::Name if yes => {
                let name = d.field.map_or(String::new(), |f| lossy(&f.0.text).trim().to_string());
                if let Err(e) = (Setup { name: name.clone(), ..self.setup.clone() }).check() {
                    self.ask_name(Some((name, e)));
                    self.sound = Some(SOUND_NO);
                    return;
                }
                let file = file_of(&name);
                if self.folder.has(&file) {
                    let old = self.battles.iter().find(|b| b.file.eq_ignore_ascii_case(&file)).map_or(file.clone(), |b| b.name.clone());
                    return self.ask(Question::Overwrite(name, file), format!("There is a battle \"{old}\" already. Do you want to replace it?"), &["Replace it", "Go back"], 1);
                }
                if self.battles.iter().filter(|b| !b.built_in).count() >= MAX_FILES {
                    return self.ask(Question::Say, format!("There are {MAX_FILES} battles already, more are not shown. Delete one first."), &["OK"], 0);
                }
                self.save(name, file);
            }
            Question::Overwrite(name, file) if yes => self.save(name, file),
            Question::Overwrite(name, _) => self.ask_name(Some((name, String::new()))),
            Question::Delete(file) if yes => match self.folder.remove(&file) {
                Ok(()) => {
                    self.list_again();
                    if self.from.as_ref().is_some_and(|f| f.0 == file) {
                        self.from = None;
                        self.say(&format!("\"{}\" is deleted. It stays here until you take another battle.", self.clean.name), false);
                    } else {
                        self.say(&format!("{file}.txt is deleted."), false);
                    }
                }
                Err(e) => self.ask(Question::Say, e, &["OK"], 0),
            },
            Question::Load(at) if yes => self.load(at),
            _ => {}
        }
    }

    // ---- Input ----

    pub fn event(&mut self, e: Ev, fits: usize, shift: bool) -> Option<Do> {
        if let Some((_, d)) = &mut self.ask {
            if let Some(b) = d.event(e) {
                self.answer(b);
            }
            return None;
        }
        if let Some(mut f) = self.field.take() {
            match f.event(e, 6) {
                Some(true) => self.take_field(f),
                Some(false) => (self.said, self.sound) = (None, Some(SOUND_NO)),
                None => self.field = Some(f),
            }
            return None;
        }
        if let Some(c) = &mut self.chooser {
            let old = c.search.len();
            match e {
                Ev::Char(b) if c.search.len() < 24 && !(b == b' ' && c.search.is_empty()) => c.search.push(b as char),
                Ev::Key(key::BACKSPACE, _) => drop(c.search.pop()),
                _ => {}
            }
            if c.search.len() != old {
                c.list = List::default();
                self.said = None;
                self.settle();
                if self.rows().is_empty() {
                    self.say("No fighter has this in its name. Backspace takes a letter back.", true);
                }
                return None;
            }
        }
        match e {
            Ev::Key(k, held) => self.key(k, held, fits, shift),
            // a digit begins a new number
            Ev::Char(c) if c.is_ascii_digit() && self.row().is_some_and(|r| matches!(self.edit(r), Edit::Number(..))) => {
                self.field = Some(Field { text: alloc::vec![c], fresh: false });
                self.said = None;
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
        match k {
            key::ESC if !held => {
                if !self.choosing() {
                    return self.back();
                }
                self.sound = Some(SOUND_NO);
                self.close_chooser(false);
            }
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
                    Some(r) => self.change(r, by),
                    None => walk(self, &|l| l.side(n, buttons, by)),
                }
            }
            key::SPACE if self.choosing() => {} // a letter of the search
            key::ENTER | key::ENTER_PAD if self.choosing() && n == 0 => self.sound = Some(SOUND_NO),
            key::ENTER | key::ENTER_PAD | key::SPACE if !held => {
                return match self.row() {
                    Some(r) => self.start(r),
                    None => self.press(at - n),
                }
            }
            key::DELETE if !held && !self.choosing() => {
                if let Some(Row::Group(g, _)) = self.row() {
                    self.remove_group(g);
                } else if let Some(Row::Battle(_)) = self.row().filter(|r| self.marked(*r)) {
                    return self.press(DELETE);
                }
            }
            _ => {}
        }
        None
    }

    /// The mouse in one frame: `pressed` its left button just now, `down` still.
    pub fn mouse(&mut self, l: &Layout, (x, y): (i32, i32), mut pressed: bool, down: bool, wheel: i32) -> Option<Do> {
        if pressed {
            if let Some(f) = self.field.take() {
                self.take_field(f); // a click ends a field as Enter does, and then does what it is for
                pressed = self.field.is_none();
            }
        }
        self.drag &= down;
        let rows = self.rows();
        let first = self.list().first;
        if pressed {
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
                    let (c, b) = (l.control(i), l.bar(i));
                    match self.edit(r) {
                        Edit::Text => return self.start(r), // the whole line
                        _ if !c.has(x, y) => {}
                        Edit::Number(..) => {
                            self.drag = x < b.x + b.w + l.fh / 4;
                            if !self.drag {
                                return self.start(r);
                            }
                        }
                        // the arrows of a list step through it; its middle opens the fighters
                        Edit::Choice => {
                            let left = x < c.x + c.w / 2;
                            let arrow = x < c.x + l.fh * 3 / 2 || x >= c.x + c.w - l.fh * 3 / 2;
                            if matches!(r, Row::Group(..)) && !arrow {
                                return self.start(r);
                            }
                            self.change(r, if left { -1 } else { 1 });
                            self.sound = Some(SOUND_CLICK);
                        }
                        _ => return self.start(r),
                    }
                }
                _ => {}
            }
        }
        if let (true, Some(r)) = (self.drag, self.row()) {
            if let Edit::Number(_, lo, hi) = self.edit(r) {
                let b = l.bar(self.list().at.saturating_sub(self.list().first));
                let place = ((x - b.x) as f64 / b.w as f64).clamp(0.0, 1.0);
                self.set_number(r, lo + (place * (hi - lo) as f64 + 0.5) as i32);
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
    pub fn clicked(&mut self, button: usize) {
        self.answer(button);
    }

    pub fn scroll(&mut self, fits: usize) {
        let n = self.rows().len();
        self.list_mut().show(n, fits);
    }

    /// Every text of the screen, for the check that all fit: (names, values, helps).
    pub fn all_texts() -> (Vec<String>, Vec<String>, Vec<String>) {
        let mut e = Editor::new(Folder::nowhere());
        let full = |n: usize| (0..MAX_GROUPS).map(|_| Group { kind: KINDS[0].into(), count: n, level: MAX_LEVEL }).collect::<Vec<_>>();
        (e.setup.friends, e.setup.enemies) = (full(9), full(9));
        let (mut names, mut values, mut helps) = (Vec::new(), Vec::new(), alloc::vec![e.totals().0]);
        for tab in 0..TABS.len() {
            e.turn_to(tab);
            for (i, r) in e.rows().into_iter().enumerate() {
                names.push(e.name(r));
                values.push(e.shown(r));
                e.list_mut().at = i;
                helps.push(e.help().0);
            }
        }
        values.extend(KINDS.iter().map(|k| kind_shown(k)));
        (names, values, helps)
    }
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
