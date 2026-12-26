//! The names and sizes that come from the game's tables: items, story flags, quests, the automap's size per level.
//!
//! A save stores name hashes and bits only. `items.tbl` gives the items' names and charges, `events.tbl` the story flags of each
//! level and the quests, `<level>.tbl` the automap layers (they lie between the flags and the variables, so without them no flag
//! can be placed). The item and flag names are the same in all three languages of the game (checked 2026-12-26); only which
//! `#<language>` section is read depends on the language.
use super::text::{all_digits, cat, digits, name_hash, same_name, trim, ByHash, Text};
use alloc::vec::Vec;

pub const LEVEL_COUNT: usize = 51;
/// Quests past this many are not kept (the game's quest_count stops there).
pub const MAX_QUESTS: usize = 200;

/// The game's level_script_table order: the index is the save's level index.
pub const LEVEL_NAMES: [&str; LEVEL_COUNT] = [
    "Wolong", "Catacombs", "test", "masad", "worldmap1", "lenele1b", "lenele1c", "lenele1d", "lenele1e",
    "sewer", "rand-hills01", "IkaemosBottomInt", "IkaemosTopInt", "IkaemosExt", "KhosaniLab", "IonaExt", "WolongCaverns",
    "TempleInt", "rand-forest01", "rand-forestnite1", "Liangshan", "Rand-Desert", "IonaExt02", "KhosaniStrng", "LPalaceInt",
    "tancredhouse", "LPalaceInt02", "KhosaniLab2", "Wolong2", "eleh", "lenele2aa", "lenele2ab", "lenele3a", "lenele3d",
    "jadetemple", "lenele1aa", "lenele1ab", "TempleInt2", "IkaemosExt2", "IkaemosBottomInt2", "Rand-HillsNite01",
    "Rand-Iceland01", "Rand-Grassland01", "Rand-Orenia01", "Rand-OreniaNite01", "Rand-DesertNite01", "Rand-GrasslandNite01",
    "Rand-IcelandNite01", "endgame", "lenele2d", "sewerboss",
];

/// The level of that name (upper or lower case) or with that number.
pub fn find_level(name: &[u8]) -> Option<usize> {
    if let Some(n) = digits(name) {
        return usize::try_from(n).ok().filter(|n| *n < LEVEL_COUNT);
    }
    LEVEL_NAMES.iter().position(|l| same_name(l.as_bytes(), name))
}

#[derive(Clone, Debug)]
pub struct ItemDef {
    pub hash: u32,
    pub name: Text,
    /// The most charges (`+Charge Effect:`), 0 for an item without them. An item of more than one never stacks.
    pub charges: i32,
}

#[derive(Clone, Debug)]
pub struct FlagDef {
    pub hash: u32,
    pub name: Text,
}

#[derive(Clone, Debug, Default)]
pub struct LevelDef {
    /// In the order of their bits.
    pub flags: Vec<FlagDef>,
    pub ints: usize,
    pub floats: usize,
    /// Automap layers, 4096 bits each.
    pub layers: u32,
}

#[derive(Clone, Debug)]
pub struct Quest {
    pub name: Text,
    pub main: bool,
    /// The hash of the flag that takes the quest out of the journal.
    pub ended_by: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Tables {
    /// None: items.tbl was not there, so items have no names and cannot be changed.
    items: Option<Vec<ItemDef>>,
    item_at: ByHash,
    /// False: no events.tbl, so there are no story flags.
    pub have_events: bool,
    /// Always LEVEL_COUNT of them.
    levels: Vec<LevelDef>,
    pub quests: Vec<Quest>,
    /// The names of the 36 saved skills when the caller has them (the game: skill_names); else skills are shown by number.
    pub skill_names: Vec<Text>,
    /// How many `<level>.tbl` were not found.
    pub missing_levels: usize,
    /// What could not be read, for the player.
    pub warnings: Vec<Text>,
}

impl Default for Tables {
    fn default() -> Tables {
        Tables::empty()
    }
}

impl Tables {
    /// No tables at all: description, gold and the party can still be edited.
    pub fn empty() -> Tables {
        Tables {
            items: None,
            item_at: ByHash::default(),
            have_events: false,
            levels: (0..LEVEL_COUNT).map(|_| LevelDef::default()).collect(),
            quests: Vec::new(),
            skill_names: Vec::new(),
            missing_levels: 0,
            warnings: Vec::new(),
        }
    }

    /// Everything from the table files. `source` gives the text of a table by its file name (`items.tbl`), None when it is not
    /// there; `language` is the game's name of its language (`english`).
    pub fn load(source: &mut dyn FnMut(&[u8]) -> Option<Vec<u8>>, language: &[u8]) -> Tables {
        let mut t = Tables::empty();
        match source(b"items.tbl") {
            Some(text) => {
                if !t.items_from_text(&text, language) {
                    t.warnings.push(cat(&[b"items.tbl has no #", language, b" section"]));
                }
            }
            None => t.warnings.push(cat(&[b"items.tbl not found: items are shown by hash"])),
        }
        match source(b"events.tbl") {
            Some(text) => {
                if !t.events_from_text(&text, language) {
                    t.warnings.push(cat(&[b"events.tbl has no #", language, b" section"]));
                    return t;
                }
                for (i, name) in LEVEL_NAMES.iter().enumerate() {
                    match source(&cat(&[name.as_bytes(), b".tbl"])) {
                        Some(text) => t.set_layers(i, automap_layers(&text)),
                        None => t.missing_levels = t.missing_levels.saturating_add(1),
                    }
                }
            }
            None => t.warnings.push(cat(&[b"events.tbl not found: story flags are not available"])),
        }
        t
    }

    /// The items as the game holds them in memory (item_types: name and charge_effect's max_charges, 0 without one).
    pub fn set_items<'a>(&mut self, items: impl Iterator<Item = (&'a [u8], i32)>) {
        self.items = Some(Vec::new());
        self.item_at = ByHash::default();
        for (name, charges) in items {
            if let Some(d) = self.item_named(name) {
                d.charges = charges;
            }
        }
    }

    /// The automap layers of a level (the game: level_script_table's automap_layers).
    pub fn set_layers(&mut self, level: usize, layers: u32) {
        if let Some(l) = self.levels.get_mut(level) {
            l.layers = layers;
        }
    }

    pub fn have_items(&self) -> bool {
        self.items.is_some()
    }
    pub fn items(&self) -> &[ItemDef] {
        self.items.as_deref().unwrap_or(&[])
    }
    pub fn item(&self, hash: u32) -> Option<&ItemDef> {
        self.items().get(usize::try_from(self.item_at.get(hash)?).ok()?)
    }
    pub fn level(&self, i: usize) -> Option<&LevelDef> {
        self.levels.get(i)
    }

    /// The record of that name, new or the one it replaces (its name and charges start again).
    fn item_named(&mut self, name: &[u8]) -> Option<&mut ItemDef> {
        let items = self.items.as_mut()?;
        let hash = name_hash(name);
        let new = ItemDef { hash, name: name.to_vec(), charges: 0 };
        let at = match self.item_at.get(hash) {
            Some(at) => usize::try_from(at).ok()?,
            None => {
                self.item_at.set(hash, items.len() as i64);
                items.push(new.clone());
                items.len().checked_sub(1)?
            }
        };
        let d = items.get_mut(at)?;
        *d = new;
        Some(d)
    }

    /// items.tbl. False without a section for the language.
    pub fn items_from_text(&mut self, text: &[u8], language: &[u8]) -> bool {
        let all = tokens(text);
        let Some(mut t) = section(&all, language) else { return false };
        self.items = Some(Vec::new());
        self.item_at = ByHash::default();
        let mut current: Option<u32> = None;
        while let [word, rest @ ..] = t {
            t = rest;
            if word.is(b"#End") {
                break;
            }
            if word.is(b"$Name:") {
                if let Some(name) = rest.first().and_then(Token::string) {
                    let name = trim(name);
                    self.item_named(name);
                    current = Some(name_hash(name));
                }
            }
            // `+Charge Effect:` and `+Self Only Charge Effect:`, then "spell" and the most charges.
            if word.is(b"+Charge") || word.is(b"+Self") {
                let end = rest.iter().position(|w| w.quoted || w.is(b"Effect:")).unwrap_or(rest.len());
                if let Some([effect, spell, n, ..]) = rest.get(end..) {
                    if effect.is(b"Effect:") && spell.quoted && !n.quoted && all_digits(n.text) {
                        let at = current.and_then(|h| self.item_at.get(h)).and_then(|at| usize::try_from(at).ok());
                        if let (Some(at), Some(items), Some(n)) = (at, self.items.as_mut(), digits(n.text)) {
                            if let Some(d) = items.get_mut(at) {
                                d.charges = i32::try_from(n).unwrap_or(i32::MAX);
                            }
                        }
                    }
                }
            }
        }
        true
    }

    /// events.tbl (the game's events_parse_table): flags, variables and quests. False without a section for the language.
    /// The automap layers are not in it: `set_layers`.
    pub fn events_from_text(&mut self, text: &[u8], language: &[u8]) -> bool {
        let all = tokens(text);
        let Some(mut t) = section(&all, language) else { return false };
        for l in self.levels.iter_mut() {
            *l = LevelDef { layers: l.layers, ..LevelDef::default() };
        }
        self.quests.clear();
        // A name counts once over all levels; a float is dropped when an int has its name, but not remembered itself.
        let (mut known_flags, mut known_ints) = (ByHash::default(), ByHash::default());
        let mut level: Option<usize> = None;
        let mut stopped = false;
        while let [word, rest @ ..] = t {
            if word.is(b"#End") {
                break;
            }
            t = rest;
            let string = rest.first().and_then(Token::string);
            if word.is(b"$Level:") {
                let name = string.unwrap_or(b"");
                level = LEVEL_NAMES.iter().position(|l| same_name(l.as_bytes(), name));
                if level.is_none() {
                    self.warnings.push(cat(&[
                        b"events.tbl: unknown level \"", name, b"\" ends the table (the game stops there too)",
                    ]));
                    stopped = true;
                    break;
                }
                t = rest.get(1..).unwrap_or(&[]);
                continue;
            }
            let (Some(name), Some(l)) = (string, level.and_then(|i| self.levels.get_mut(i))) else { continue };
            let hash = name_hash(name);
            if word.is(b"+Flag:") {
                if known_flags.set(hash, 1) {
                    l.flags.push(FlagDef { hash, name: name.to_vec() });
                }
            } else if word.is(b"+Int:") {
                if known_ints.set(hash, 1) {
                    l.ints = l.ints.saturating_add(1);
                }
            } else if word.is(b"+Float:") {
                if !known_ints.has(hash) {
                    l.floats = l.floats.saturating_add(1);
                }
            } else {
                continue;
            }
            t = rest.get(1..).unwrap_or(&[]);
        }
        if !stopped {
            self.quests_from(t.get(1..).unwrap_or(&[]));
        }
        self.have_events = true;
        true
    }

    fn quests_from(&mut self, mut t: &[Token]) {
        let mut quest: Option<Quest> = None;
        while let [word, rest @ ..] = t {
            if word.is(b"#End") {
                break;
            }
            t = rest;
            let string = rest.first().and_then(Token::string);
            if word.is(b"$Quest:") {
                self.keep(quest.take());
                t = rest.get(1..).unwrap_or(&[]);
                let main = t.first().is_some_and(|w| w.is(b"+Main"));
                if main {
                    t = t.get(2..).unwrap_or(&[]);
                }
                quest = Some(Quest { name: string.unwrap_or(b"").to_vec(), main, ended_by: None });
            } else if word.is(b"+Invalidate:") {
                if let (Some(name), Some(q)) = (string, quest.as_mut()) {
                    // An empty name is no flag.
                    q.ended_by = if name.is_empty() { None } else { Some(name_hash(name)) };
                    t = rest.get(1..).unwrap_or(&[]);
                }
            }
        }
        self.keep(quest);
    }
    fn keep(&mut self, quest: Option<Quest>) {
        if let Some(q) = quest {
            if self.quests.len() < MAX_QUESTS {
                self.quests.push(q);
            }
        }
    }
}

/// The automap layers of a `<level>.tbl`: the largest number after `$AutomapPC:` at the start of its `#Automap` part.
pub fn automap_layers(text: &[u8]) -> u32 {
    let all = tokens(text);
    let Some(at) = all.iter().position(|w| w.is(b"#Automap")) else { return 0 };
    let mut most = 0;
    // $AutomapPC: "picture" <layer number> "picture"
    for entry in all.get(at.saturating_add(1)..).unwrap_or(&[]).chunks(4) {
        let Some(word) = entry.first() else { break };
        let pc = word.is(b"$AutomapPC:");
        if !pc && !word.is(b"$AutomapPSX:") {
            break;
        }
        if let (true, Some(n)) = (pc, entry.get(2)) {
            let n = if n.quoted { None } else { digits(n.text) };
            most = most.max(n.and_then(|n| u32::try_from(n).ok()).unwrap_or(0));
        }
    }
    most
}

struct Token<'a> {
    quoted: bool,
    text: &'a [u8],
}

impl Token<'_> {
    fn is(&self, word: &[u8]) -> bool {
        !self.quoted && self.text == word
    }
    fn string(&self) -> Option<&[u8]> {
        if self.quoted { Some(self.text) } else { None }
    }
}

/// Words and "quoted strings"; a word that begins with // ends its line; a quote that is not closed on its line is a word.
fn tokens(text: &[u8]) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    for line in text.split(|c| *c == b'\n') {
        let mut rest = trim(line);
        while let [first, inside @ ..] = rest {
            if *first == b'"' {
                if let Some(n) = inside.iter().position(|c| *c == b'"') {
                    out.push(Token { quoted: true, text: inside.get(..n).unwrap_or(&[]) });
                    rest = trim(inside.get(n.saturating_add(1)..).unwrap_or(&[]));
                    continue;
                }
            }
            if rest.starts_with(b"//") {
                break;
            }
            let n = rest.iter().position(|c| super::text::is_blank(*c)).unwrap_or(rest.len());
            out.push(Token { quoted: false, text: rest.get(..n).unwrap_or(rest) });
            rest = trim(rest.get(n..).unwrap_or(&[]));
        }
    }
    out
}

/// What follows the word `#<language>`.
fn section<'a, 'b>(all: &'a [Token<'b>], language: &[u8]) -> Option<&'a [Token<'b>]> {
    let want = cat(&[b"#", language]);
    let at = all.iter().position(|w| !w.quoted && same_name(w.text, &want))?;
    all.get(at.checked_add(1)?..)
}
