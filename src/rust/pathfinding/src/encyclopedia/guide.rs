//! Makes the entries of the encyclopedia out of the `Book` (round 23, src/rust/notes/r23-guide.md). Pure functions, no game calls. Not in the original.
//!
//! An entry shows only what the book holds. The words that are ours are headings, notes and hints.
use super::hints;
use super::model::*;
use super::subjects::{Finder, Hit, SUBJECTS};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// Words for trades, ranks and kinds. Who is called only by such words has no name of their own.
const ROLES: &[&str] = &[
    "a", "actor", "actress", "advocate", "alchemist", "almsgiver", "ambassador", "angry", "apothecary", "apprentice", "archer", "armorer", "armourer", "arms", "artisan", "aspirant",
    "astrologer", "baker", "baker's", "bandit", "barber", "barkeep", "beast", "beggar", "belligerent", "blacksmith", "bone", "bookseller", "boy", "braggart", "brass", "brewer", "bride",
    "bridge", "buckle", "bureaucrat", "butcher", "butler's", "captain", "carder", "carousing", "carpenter", "carrier", "cartwright", "catcher", "celestial", "chamberlain", "chandler",
    "chandler's", "child", "cider", "city", "cleaner", "cobbler", "coffinmaker", "coffinmaker's", "collector", "commander", "cook", "cooper", "council", "courtier", "crier", "cutler",
    "daughter", "debtor", "deserter", "dock", "dockworker", "drunk", "drunkard", "dyer", "elder", "eleh", "embroiderer", "emperor's", "farmer", "farmer's", "father", "female", "fighting",
    "fisherman", "fishmonger", "fletcher", "footpad", "foreman", "forester", "frightened", "furrier", "gambler", "gambling", "gang", "gate", "gatherer", "gem", "gemcutter", "general",
    "ghimaadi", "ghost", "girl", "glassmaker", "glovemaker", "goldsmith", "golem", "goodwife", "grain", "grave", "gravedigger", "grizzled", "guard", "guardian", "guildmaster", "harlot",
    "hatter", "headsman", "herald", "herbalist", "hermit", "hiding", "high", "hunter", "imperial", "innkeeper", "ironmonger", "jeweler", "journeyman", "khosani", "king", "king's", "knight",
    "laborer", "lady", "laundress", "leader", "legionnaire", "lenele", "limner", "linenmaker", "locksmith", "lodger", "lord", "lute", "maid", "maidservant", "maker", "male", "man", "marshal's",
    "mason", "master", "medevan", "mercenary", "merchant", "messenger", "midwife", "miller", "miner", "minstrel", "moneylender", "monk", "mother", "mourner", "musician", "noble", "nobleman",
    "noblewoman", "northern", "novice", "nursemaid", "of", "officer", "oil", "old", "oni", "orenian", "orphan", "page", "painter", "palace", "pauper", "pawnbroker", "peasant", "peddler",
    "pickpocket", "pilgrim", "pin", "poet", "poor", "potter", "press", "priest", "priestess", "prisoner", "prophet", "queen", "rabble", "rake", "rat", "reading", "refugee", "ropemaker",
    "rouser", "royal", "ruffian", "rug", "saddlemaker", "saddlemaker's", "sailmaker", "sailor", "salt", "samurai", "scabbard", "scavenger", "scholar", "scribe", "seamstress", "seller",
    "sensible", "sentry", "sergeant", "servant", "sewer", "shady", "shieldmaker", "ship", "ship's", "shipwright", "shoemaker", "shopkeep", "shopkeeper", "shrine", "singer", "skinner", "slave",
    "smith", "smithy", "smuggler", "soldier", "southern", "spice", "spirit", "spy", "squire", "stone", "stonecutter", "stranger", "street", "studying", "tailor", "tanner", "tanner's",
    "tavernkeeper", "tax", "temple", "the", "theologian", "thief", "thug", "tinker", "tired", "town", "townsman", "townsperson", "townswoman", "trader", "trading", "training", "trapper",
    "traveling", "travelling", "treasurer", "urchin", "vagabond", "vagrant", "vendor", "villager", "vintner", "wanderer", "warrior", "watchman", "water", "weaponsmith", "weaponsmith's",
    "weaver", "widow", "wife", "wise", "wolong", "woman", "wood", "woodcarver", "wool", "worker", "workman", "worshipper", "wounded", "young",
];

/// Names that a passage about a quest holds, by the quest's number. Only quests of the book are looked up.
const QUEST_WORDS: &[(i32, &[&str])] = &[
    (1, &["Ring of Light", "Crypt of Kings"]),
    (3, &["Ring of Stone", "map of the swamp", "map of the Ikaemos swamp"]),
    (4, &["Ring of Fire", "Blade of Tarun"]),
    (5, &["woman in white"]),
    (8, &["onyx carp"]),
    (9, &["Ring of Water"]),
    (10, &["Ring of Jade"]),
    (11, &["Ring of the Four Winds"]),
    (12, &["Ring of the Forest"]),
    (14, &["Pijian"]),
    (15, &["Demon of Light", "Luminar"]),
    (16, &["Demon of Stone", "Titus"]),
    (17, &["Demon of Fire", "Pyrul"]),
    (18, &["Demon of Darkness", "Machival"]),
    (19, &["Forge of Urath"]),
    (21, &["bacite tail", "bacite tails", "bounty"]),
    (23, &["salamanka's tongue", "salamanka"]),
    (24, &["Jinyan"]),
    (25, &["release order"]),
    (27, &["smugglers"]),
    (28, &["doll"]),
    (29, &["Horum"]),
    (30, &["Adeslani"]),
    (31, &["Rhukha", "Tiandi"]),
    (32, &["Prince Yon", "Yon"]),
    (33, &["Nhuvasarim", "Gesualdo", "Mortankas"]),
    (34, &["horn of Vadagar", "Horn of Vadagar"]),
    (40, &["Talas"]),
    (41, &["dragon scale", "dragon scales", "Gongji"]),
    (42, &["locket"]),
    (44, &["Dakhanim"]),
    (45, &["Haenul"]),
    (46, &["Piaobo"]),
    (47, &["Tome of Gahnis", "Iodir"]),
    (48, &["Ahlang"]),
    (49, &["Durgan", "earring"]),
    (50, &["Crone of Savheo", "Stone Rose"]),
    (51, &["Luleva"]),
    (52, &["Ohmedilosi", "Umakil", "Dehilos", "Muhul"]),
    (53, &["Miala", "Amas"]),
    (54, &["Qelah"]),
    (55, &["Tathal", "Bilan"]),
    (56, &["Axe of Ikus", "Ikus"]),
    (57, &["shards", "shard"]),
    (58, &["statue"]),
    (59, &["Korel"]),
    (60, &["Zane"]),
    (61, &["lute"]),
    (62, &["Cerval"]),
    (63, &["Ilion", "Ivane"]),
    (65, &["signet ring"]),
    (66, &["Nandi"]),
    (67, &["Vaesura"]),
    (68, &["Stonefire Lanterns", "lanterns", "Master of Revels"]),
    (69, &["Elodach"]),
    (70, &["seeds"]),
    (71, &["Dust of Aahur", "seeds"]),
    (72, &["Aesik"]),
    (73, &["Encyclopedia of Heresies"]),
    (75, &["Morhan", "Eamon"]),
];

/// The most passages about one quest or subject that are shown whole; the rest is one line each, or a link.
const QUEST_PASSAGES: usize = 12;
/// A passing mention in a longer text shows only its sentence.
const SHORT: usize = 160;

/// The game marks versions of a name with "#...", and random places with a word of its own.
pub(super) fn clean(name: &str) -> String {
    let name = name.split('#').next().unwrap_or("").trim();
    match name.split_once(" -- ") {
        Some((_, land)) => format!("On the road: {land}"),
        None => name.to_string(),
    }
}
/// A greeting or a farewell says nothing as a question.
fn asked(h: &Heard) -> &str {
    let bare = h.question.trim_matches(|c| c == '"' || c == ' ');
    if ["hail", "farewell"].iter().any(|w| bare.eq_ignore_ascii_case(w)) || bare.is_empty() { "" } else { &h.question }
}
fn answer(h: &Heard) -> String {
    let mut out = String::with_capacity(h.lines.iter().map(|l| l.text.len() + 1).sum());
    for l in &h.lines {
        let t = l.text.trim();
        if t.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        if !l.who.is_empty() && !t.contains(l.who.as_str()) {
            out.push_str(&l.who);
            out.push_str(": ");
        }
        out.push_str(t);
    }
    out
}
fn nameless(who: &str) -> bool {
    who.split([' ', '-']).filter(|w| !w.is_empty()).all(|w| ROLES.binary_search(&w.to_ascii_lowercase().as_str()).is_ok())
}
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
/// By the alphabet, without "The".
fn sorted(title: &str) -> String {
    let t = title.to_lowercase();
    t.strip_prefix("the ").map(ToString::to_string).unwrap_or(t)
}
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The sentences of `text` that hold one of `at`. Left out parts show as "...".
fn excerpt(text: &str, at: &[usize]) -> String {
    let b = text.as_bytes();
    let mut out = String::new();
    let (mut start, mut i, mut gap) = (0, 0, false);
    while i < b.len() {
        i += 1;
        if i < b.len() && !(b[i] == b' ' && (b".!?".contains(&b[i - 1]) || i > 1 && b"\"')".contains(&b[i - 1]) && b".!?".contains(&b[i - 2]))) {
            continue;
        }
        if at.iter().any(|a| (start..i).contains(a)) {
            if !out.is_empty() {
                out.push(' ');
            }
            if gap {
                out.push_str("... ");
            }
            out.push_str(text[start..i].trim());
            gap = false;
        } else {
            gap = true;
        }
        start = i;
    }
    if gap {
        out.push_str(" ...");
    }
    out
}

/// One thing heard, as the entries need it.
struct Talk<'a> {
    h: &'a Heard,
    place: String,
    text: String,
    opens: Vec<i32>,
    closes: Vec<i32>,
    /// Number of the speaker in `Work::people`.
    person: usize,
    subjects: Vec<Hit>,
    in_question: Vec<Hit>,
}
struct Person<'a> {
    name: &'a str,
    /// Only for the nameless: they are counted by the place.
    place: String,
    nameless: bool,
    talks: Vec<usize>,
    /// Quests they gave or ended.
    quests: BTreeSet<i32>,
}

struct Draft {
    entry: Entry,
    order: (u8, String),
}

/// All entries: quests, people, places, lore. `Para::Link` counts in this list.
pub fn entries(book: &Book) -> Vec<Entry> {
    // ---- what was heard, once each ----
    let finder = Finder::new();
    let mut talks: Vec<Talk> = Vec::with_capacity(book.heard.len());
    let mut people: Vec<Person> = Vec::new();
    let mut person_at: BTreeMap<(&str, i32), usize> = BTreeMap::new();
    let mut said_before: BTreeMap<(usize, u64), usize> = BTreeMap::new();
    // several levels can share a name: the first of them stands for all
    let mut places: BTreeMap<i32, (i32, String)> = BTreeMap::new();
    for h in &book.heard {
        let text = answer(h);
        if !places.contains_key(&h.level) {
            let name = clean(&h.place);
            let same = places.values().find(|p| p.1 == name).map_or(h.level, |p| p.0);
            places.insert(h.level, (same, name));
        }
        let (place_id, place) = places[&h.level].clone();
        let gone = nameless(&h.who);
        let person = *person_at.entry((h.who.as_str(), if gone { place_id } else { i32::MIN })).or_insert_with(|| {
            people.push(Person { name: &h.who, place: place.clone(), nameless: gone, talks: Vec::new(), quests: BTreeSet::new() });
            people.len() - 1
        });
        people[person].quests.extend(h.opens.iter().chain(&h.closes));
        if text.is_empty() {
            continue;
        }
        // the versions of a level repeat what their people say
        let print = (person, hash(&text));
        if let Some(&old) = said_before.get(&print).filter(|o| talks[**o].text == text) {
            talks[old].opens.extend(&h.opens);
            talks[old].closes.extend(&h.closes);
            continue;
        }
        said_before.insert(print, talks.len());
        let (mut subjects, mut in_question) = (Vec::new(), Vec::new());
        finder.find(&h.script, &text, &mut subjects);
        finder.find(&h.script, asked(h), &mut in_question);
        people[person].talks.push(talks.len());
        talks.push(Talk { h, place, text, opens: h.opens.clone(), closes: h.closes.clone(), person, subjects, in_question });
    }
    let mut w = Work { finder, book, talks, people, drafts: Vec::new(), quest: BTreeMap::new(), person: BTreeMap::new(), place: BTreeMap::new(), lore: BTreeMap::new(), next: hints::next(book) };
    // first every entry, then what stands in it: a link can only go to an entry that is there
    w.quests_open();
    w.people_open();
    w.places_open();
    w.lore_open();
    w.quests_fill();
    w.people_fill();
    w.places_fill();
    w.lore_fill();
    w.finish()
}

struct Work<'a> {
    finder: Finder,
    book: &'a Book,
    talks: Vec<Talk<'a>>,
    people: Vec<Person<'a>>,
    drafts: Vec<Draft>,
    /// Drafts by the quest, the number of the person, the place's name, the subject.
    quest: BTreeMap<i32, usize>,
    person: BTreeMap<usize, usize>,
    place: BTreeMap<String, usize>,
    lore: BTreeMap<usize, usize>,
    next: Option<hints::Next>,
}

impl<'a> Work<'a> {
    fn open(&mut self, part: Part, key: String, title: String, note: String, group: u8, order: String) -> usize {
        self.drafts.push(Draft { entry: Entry { part, key, title, note, body: Vec::new(), hints: Vec::new() }, order: (group, order) });
        self.drafts.len() - 1
    }
    fn link(&self, to: usize) -> Para {
        Para::Link(to, self.drafts[to].entry.title.clone())
    }
    /// Links under a heading; nothing if there are none. A place and what is said of it can have one title: then the place, which leads on.
    fn links(&self, body: &mut Vec<Para>, heading: &str, to: impl IntoIterator<Item = usize>) {
        let mut list: Vec<usize> = to.into_iter().collect();
        if list.is_empty() {
            return;
        }
        list.sort_by(|a, b| (self.drafts[*a].entry.part, &self.drafts[*a].order).cmp(&(self.drafts[*b].entry.part, &self.drafts[*b].order)));
        let mut seen = BTreeSet::new();
        list.retain(|t| seen.insert(&self.drafts[*t].entry.title));
        body.push(Para::Heading(heading.into()));
        body.extend(list.into_iter().map(|t| self.link(t)));
    }
    fn said(&self, t: &Talk, text: String) -> Para {
        Para::Said { who: t.h.who.clone(), place: t.place.clone(), question: asked(t.h).into(), text }
    }

    // ---- quests ----
    fn quests_open(&mut self) {
        if let Some(n) = &self.next {
            let hints = n.steps.clone();
            let name = n.quest.and_then(|id| self.book.quests.iter().find(|q| q.id == id)).map_or(String::new(), |q| q.name.clone());
            let i = self.open(Part::Quests, "next".into(), "Where next".into(), name, 0, String::new());
            self.drafts[i].entry.hints = hints;
        }
        for q in &self.book.quests {
            let (open, note) = match (q.state, q.main) {
                (QuestState::Open, true) => (1, "main story"),
                (QuestState::Open, false) => (2, ""),
                (QuestState::Done, true) => (3, "finished"),
                (QuestState::Done, false) => (4, "finished"),
            };
            // the main story in its own order, the others by name
            let order = if q.main { format!("{:03}", q.id) } else { sorted(&q.name) };
            let i = self.open(Part::Quests, format!("quest:{}", q.id), q.name.clone(), note.into(), open, order);
            if q.state == QuestState::Open {
                self.drafts[i].entry.hints = hints::steps(self.book, q.id);
            }
            self.quest.insert(q.id, i);
        }
    }
    fn open_quests(&self, main: bool) -> impl Iterator<Item = &'a Quest> + use<'a> {
        self.book.quests.iter().filter(move |q| q.state == QuestState::Open && q.main == main)
    }
    fn quests_fill(&mut self) {
        let words = Finder::of(QUEST_WORDS.iter().map(|(_, n)| *n), &[]);
        let mut about: BTreeMap<i32, Vec<(u8, usize)>> = BTreeMap::new();
        let mut hits = Vec::new();
        for (i, t) in self.talks.iter().enumerate() {
            let mut rank: BTreeMap<i32, u8> = BTreeMap::new();
            for (text, r) in [(asked(t.h), 1), (t.text.as_str(), 2)] {
                words.find("", text, &mut hits);
                for h in &hits {
                    rank.entry(QUEST_WORDS[h.subject].0).or_insert(r);
                }
            }
            for q in t.opens.iter().chain(&t.closes) {
                rank.insert(*q, 0);
            }
            // who gave the quest knows best what it is about
            for (q, r) in &mut rank {
                if *r == 2 && self.people[t.person].quests.contains(q) {
                    *r = 1;
                }
            }
            for (q, r) in rank {
                if self.quest.contains_key(&q) {
                    about.entry(q).or_default().push((r, i));
                }
            }
        }
        for q in &self.book.quests {
            let me = self.quest[&q.id];
            let mut body = Vec::new();
            if q.state == QuestState::Done {
                body.push(Para::Note("This is finished.".into()));
            }
            if !q.text.is_empty() {
                body.push(Para::Text(q.text.clone()));
            }
            let mut list = about.remove(&q.id).unwrap_or_default();
            let who = |which: for<'t> fn(&'t Talk<'a>) -> &'t Vec<i32>| -> Vec<usize> {
                list.iter().filter(|(r, i)| *r == 0 && which(&self.talks[*i]).contains(&q.id)).filter_map(|(_, i)| self.person_draft(self.talks[*i].person)).collect()
            };
            let (from, to) = (who(|t| &t.opens), who(|t| &t.closes));
            if q.state == QuestState::Done && from == to {
                self.links(&mut body, "Heard of it from, and settled with", from);
            } else {
                self.links(&mut body, "Heard of it from", from);
                if q.state == QuestState::Done {
                    self.links(&mut body, "Settled with", to);
                }
            }
            // the nearest first when there are too many, but told in the order of the book
            list.sort();
            let rest = list.split_off(list.len().min(QUEST_PASSAGES));
            list.sort_by_key(|(_, i)| *i);
            if !list.is_empty() {
                body.push(Para::Heading("What was said".into()));
                body.extend(list.iter().map(|(_, i)| self.said(&self.talks[*i], self.talks[*i].text.clone())));
            }
            self.links(&mut body, "Others who speak of it", rest.iter().map(|(_, i)| self.talks[*i].person).filter(|p| list.iter().all(|(_, i)| self.talks[*i].person != *p)).filter_map(|p| self.person_draft(p)));
            let mut found = Vec::new();
            self.finder.find("", &q.text, &mut found);
            let near: Vec<usize> = found.iter().filter_map(|h| self.lore.get(&h.subject).copied()).chain(self.places_in(&q.text)).collect();
            self.links(&mut body, "See also", near);
            self.drafts[me].entry.body = body;
        }
        self.next_fill();
    }
    fn next_fill(&mut self) {
        let Some(next) = &self.next else { return };
        let mut body = Vec::new();
        match next.quest.and_then(|id| self.book.quests.iter().find(|q| q.id == id)) {
            Some(q) => {
                // the journal stands still where a talk was left out: what it says then is old
                if !q.text.is_empty() && !hints::behind(q) {
                    body.push(Para::Text(q.text.clone()));
                }
                body.push(self.link(self.quest[&q.id]));
            }
            None => body.push(Para::Note("The journal has no quest for the next step of the story.".into())),
        }
        self.links(&mut body, "Can be done as well", next.also.iter().map(|q| self.quest[q]));
        self.links(&mut body, "Also part of the main story", self.open_quests(true).map(|o| self.quest[&o.id]));
        let here = self.place_name(self.book.here);
        if let Some(here) = here {
            let near = self.quests_at(&here);
            self.links(&mut body, &format!("Open in {here}"), near);
        }
        let n = self.open_quests(false).count();
        if n > 0 {
            body.push(Para::Note(if n == 1 { "One other quest is open.".into() } else { format!("{n} other quests are open.") }));
        }
        self.drafts[0].entry.body = body;
    }

    // ---- people ----
    /// Without a name, a quest or a talk of more than one question: one voice among many.
    fn voice(&self, p: &Person) -> bool {
        p.nameless && !p.quests.iter().any(|q| self.quest.contains_key(q)) && p.talks.iter().filter(|t| !asked(self.talks[**t].h).is_empty()).count() < 2
    }
    fn people_open(&mut self) {
        for i in 0..self.people.len() {
            let p = &self.people[i];
            if p.talks.is_empty() {
                continue;
            }
            let place = self.talks[p.talks[0]].place.clone();
            if self.voice(p) {
                let key = format!("voices:{place}");
                let at = match self.drafts.iter().position(|d| d.entry.key == key) {
                    Some(at) => at,
                    None => self.open(Part::People, key, format!("Voices: {place}"), String::new(), 1, sorted(&place)),
                };
                self.person.insert(i, at);
                continue;
            }
            // two of one trade: the place tells them apart
            let twice = p.nameless && self.people.iter().enumerate().any(|(j, o)| j != i && o.name == p.name && !self.voice(o));
            let title = if twice { format!("{} ({})", p.name, p.place) } else { p.name.to_string() };
            let key = if p.nameless { format!("who:{}@{}", p.name, p.place) } else { format!("who:{}", p.name) };
            let at = self.open(Part::People, key, title.clone(), if twice { String::new() } else { place }, 0, sorted(&title));
            self.person.insert(i, at);
        }
    }
    /// The entry of a person. Who has only a line among the voices of a place has none.
    fn person_draft(&self, person: usize) -> Option<usize> {
        self.person.get(&person).copied()
    }
    fn alone(&self, person: usize) -> bool {
        self.person.get(&person).is_some_and(|d| self.drafts[*d].order.0 == 0)
    }
    fn people_fill(&mut self) {
        for i in 0..self.people.len() {
            let Some(me) = self.person_draft(i) else { continue };
            let p = &self.people[i];
            let mut body = Vec::new();
            if !self.alone(i) {
                body.extend(p.talks.iter().map(|t| Para::Said { who: p.name.into(), place: String::new(), question: asked(self.talks[*t].h).into(), text: self.talks[*t].text.clone() }));
                self.drafts[me].entry.body.extend(body);
                continue;
            }
            self.links(&mut body, "Quests", p.quests.iter().filter_map(|q| self.quest.get(q).copied()));
            let many = p.talks.iter().any(|t| self.talks[*t].place != self.talks[p.talks[0]].place);
            let mut last = "";
            let mut others: BTreeMap<usize, usize> = BTreeMap::new();
            for t in &p.talks {
                let t = &self.talks[*t];
                if t.place != last {
                    last = &t.place;
                    // links stand before: the talk needs a heading of its own
                    if many || !body.is_empty() || p.nameless {
                        body.push(Para::Heading(t.place.clone()));
                    }
                }
                body.push(Para::Said { who: String::new(), place: String::new(), question: asked(t.h).into(), text: t.text.clone() });
                for h in t.subjects.iter().chain(&t.in_question) {
                    if let Some(l) = self.lore.get(&h.subject) {
                        *others.entry(*l).or_default() += 1;
                    }
                }
            }
            self.links(&mut body, "Speaks of", most(others, 8));
            self.drafts[me].entry.body = body;
        }
    }

    // ---- places ----
    fn place_name(&self, level: i32) -> Option<String> {
        self.book.places.iter().find(|p| p.level == level).map(|p| clean(&p.name))
    }
    fn places_open(&mut self) {
        for p in &self.book.places {
            let name = clean(&p.name);
            if name.is_empty() || name == "World Map" || self.place.contains_key(&name) {
                continue;
            }
            let road = name.starts_with("On the road: ");
            // a field where nobody spoke is no place to read about
            if road && p.level != self.book.here && self.talks.iter().all(|t| t.place != name) {
                continue;
            }
            let at = self.open(Part::Places, format!("place:{name}"), name.clone(), String::new(), road as u8, sorted(&name));
            self.place.insert(name, at);
        }
        if let Some(at) = self.place_name(self.book.here).and_then(|n| self.place.get(&n).copied()) {
            self.drafts[at].entry.note = "you are here".into();
        }
    }
    /// Places of the book that a text names, whole words only.
    fn places_in<'b>(&'b self, text: &'b str) -> impl Iterator<Item = usize> + 'b {
        self.place.iter().filter(move |(name, _)| names(text, name)).map(|(_, at)| *at)
    }
    /// Open quests that began at a place or whose journal text names it.
    fn quests_at(&self, place: &str) -> Vec<usize> {
        let mut out: Vec<usize> = self.book.quests.iter().filter(|q| q.state == QuestState::Open && names(&q.text, place)).map(|q| self.quest[&q.id]).collect();
        for t in self.talks.iter().filter(|t| t.place == place) {
            out.extend(self.book.quests.iter().filter(|q| q.state == QuestState::Open && t.opens.contains(&q.id)).map(|q| self.quest[&q.id]));
        }
        out
    }
    fn places_fill(&mut self) {
        let mut met: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
        for t in &self.talks {
            met.entry(&t.place).or_default().insert(t.person);
        }
        let mut done = Vec::new();
        for (name, &at) in &self.place {
            let mut body = Vec::new();
            self.links(&mut body, "Open quests", self.quests_at(name));
            let none = BTreeSet::new();
            let here = met.get(name.as_str()).unwrap_or(&none);
            self.links(&mut body, "People met here", here.iter().filter_map(|p| self.person_draft(*p)));
            let lore: Vec<usize> = SUBJECTS.iter().enumerate().filter(|(_, s)| s.names.iter().any(|n| names(name, n))).filter_map(|(i, _)| self.lore.get(&i).copied()).collect();
            self.links(&mut body, "See also", lore);
            if body.is_empty() {
                body.push(Para::Note("Nobody has told you anything here yet.".into()));
            }
            done.push((at, body));
        }
        for (at, body) in done {
            self.drafts[at].entry.body = body;
        }
    }

    // ---- lore ----
    fn lore_open(&mut self) {
        let mut best: BTreeMap<usize, usize> = BTreeMap::new();
        for t in &self.talks {
            for h in t.subjects.iter().chain(&t.in_question) {
                // "the Order" alone does not say which one
                if !SUBJECTS[h.subject].names[h.rank].contains(':') {
                    let b = best.entry(h.subject).or_insert(h.rank);
                    *b = h.rank.min(*b);
                }
            }
        }
        for (s, rank) in best {
            let title = capital(SUBJECTS[s].names[rank]);
            let order = sorted(&title);
            let at = self.open(Part::Lore, format!("lore:{}", SUBJECTS[s].key), title, SUBJECTS[s].kind.into(), 0, order);
            self.lore.insert(s, at);
        }
    }
    fn lore_fill(&mut self) {
        // of every subject: how much a passage is about it (0 most), and the passage
        let mut about: BTreeMap<usize, Vec<(u8, usize)>> = BTreeMap::new();
        for (i, t) in self.talks.iter().enumerate() {
            let mut mine: BTreeMap<usize, u8> = BTreeMap::new();
            for h in &t.in_question {
                mine.insert(h.subject, 0);
            }
            for h in &t.subjects {
                let early = h.at < 60 || t.subjects.iter().filter(|o| o.subject == h.subject).count() > 1;
                let r = mine.entry(h.subject).or_insert(2);
                *r = (*r).min(if early { 1 } else { 2 });
            }
            for (s, r) in mine {
                about.entry(s).or_default().push((r, i));
            }
        }
        for (&s, &me) in &self.lore {
            let mut list = about.remove(&s).unwrap_or_default();
            list.sort();
            let mut body = Vec::new();
            let mut near: BTreeMap<usize, usize> = BTreeMap::new();
            let mut passing = false;
            let mut told = BTreeSet::new();
            for (rank, i) in list {
                let t = &self.talks[i];
                if !told.insert(&t.text) {
                    continue;
                }
                if rank == 2 && !passing {
                    passing = true;
                    if !body.is_empty() {
                        body.push(Para::Heading("Also mentioned".into()));
                    }
                }
                let text = if rank == 2 && t.text.len() > SHORT {
                    let at: Vec<usize> = t.subjects.iter().filter(|h| h.subject == s).map(|h| h.at).collect();
                    excerpt(&t.text, &at)
                } else {
                    t.text.clone()
                };
                body.push(self.said(t, text));
                if rank < 2 {
                    for h in t.subjects.iter().filter(|h| h.subject != s) {
                        if let Some(l) = self.lore.get(&h.subject) {
                            *near.entry(*l).or_default() += 1;
                        }
                    }
                }
            }
            let title = &self.drafts[me].entry.title;
            let mut other: Vec<usize> = self.person.iter().filter(|(p, _)| self.alone(**p) && SUBJECTS[s].names.contains(&self.people[**p].name)).map(|(_, d)| *d).collect();
            other.extend(self.place.get(title));
            other.extend(most(near, 6));
            self.links(&mut body, "See also", other);
            self.drafts[me].entry.body = body;
        }
    }

    /// In the order of the list, with the links counted anew.
    fn finish(mut self) -> Vec<Entry> {
        for d in &mut self.drafts {
            once(&mut d.entry.body);
        }
        let mut order: Vec<usize> = (0..self.drafts.len()).collect();
        order.sort_by(|a, b| {
            let k = |i: usize| (self.drafts[i].entry.part, &self.drafts[i].order, i);
            k(*a).cmp(&k(*b))
        });
        let mut new = vec![0; order.len()];
        for (n, old) in order.iter().enumerate() {
            new[*old] = n;
        }
        let mut drafts: Vec<Option<Entry>> = self.drafts.into_iter().map(|d| Some(d.entry)).collect();
        order.iter().filter_map(|i| drafts[*i].take()).map(|mut e| {
            for p in &mut e.body {
                if let Para::Link(to, _) = p {
                    *to = new[*to];
                }
            }
            e
        }).collect()
    }
}

/// One link to each entry on a page, the first; a heading goes when all that stood under it goes.
fn once(body: &mut Vec<Para>) {
    let mut seen = BTreeSet::new();
    let mut kept: Vec<Para> = Vec::with_capacity(body.len());
    // a link was dropped since the last paragraph that stayed
    let mut dropped = false;
    for p in body.drain(..) {
        if matches!(&p, Para::Link(to, _) if !seen.insert(*to)) {
            dropped = true;
            continue;
        }
        if dropped && !matches!(p, Para::Link(..)) && matches!(kept.last(), Some(Para::Heading(_))) {
            kept.pop();
        }
        dropped = false;
        kept.push(p);
    }
    if dropped && matches!(kept.last(), Some(Para::Heading(_))) {
        kept.pop();
    }
    *body = kept;
}

/// The `n` most counted.
fn most(count: BTreeMap<usize, usize>, n: usize) -> Vec<usize> {
    let mut v: Vec<(usize, usize)> = count.into_iter().map(|(what, times)| (times, what)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(n).map(|(_, what)| what).collect()
}
/// Is `name` in `text` as whole words?
fn names(text: &str, name: &str) -> bool {
    let edge = |b: Option<&u8>| !b.is_some_and(|b| b.is_ascii_alphanumeric() || *b >= 0x80);
    let t = text.as_bytes();
    !name.is_empty() && text.match_indices(name).any(|(i, _)| edge(i.checked_sub(1).and_then(|i| t.get(i))) && edge(t.get(i + name.len())))
}

#[cfg(test)]
#[path = "guide_tests.rs"]
mod tests;
