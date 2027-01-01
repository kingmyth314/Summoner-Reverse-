//! What the party was told (round 23, 2026-12-31, src/rust/notes/r23-record.md): a topic that is spoken sets its bit 0 in the save, which the original
//! stores and never uses; `book` makes everything the party knows from those bits, the tables and the rest of the save.
//!
//! Saves from before have no bits. `Known` works out what must have been said all the same: only where the save shows a change that one single topic can
//! have made. Those entries say `inferred`. Everything here is plain and tested without the game; `game` (record/game.rs) reads the game.
use super::model::Heard;
use super::tables::{same, Speaker, Table, Text, Topic, ADD, ADD_INITIAL, HIDE, REMOVE_INITIAL, SET_HAIL, UNHIDE};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use alloc::vec::Vec;

/// The bits of a topic in the save.
pub const SPOKEN: u8 = 1;
pub const INITIAL: u8 = 2;
pub const HIDDEN: u8 = 4;

/// A script of a level that the save has conversations of, with its table.
pub struct Script {
    pub level: i32,
    pub name: Text,
    pub table: Rc<Table>,
    /// Of each speaker the important bit and its topics' bits, as the save (or the game's memory, for the script that runs) has them.
    pub now: Vec<(bool, Vec<u8>)>,
    /// The save's list of speakers and topics is this table's. If not (a mod changed it), only spoken bits count.
    pub sure: bool,
}

#[derive(Clone, Debug, Default)]
pub struct QuestNow {
    pub name: Text,
    pub open: bool,
    /// It left the journal while the encyclopedia was on.
    pub left: bool,
    /// The flag that ends it is set.
    pub ended: bool,
}

/// Quests that a level's script puts into the journal or takes out (ls_lenele.rs): the journal does not show who spoke.
const SCRIPT_QUESTS: [&[u8]; 2] = [b"Crazy Iven", b"Find Joseph"];

/// Speakers whose topics are shown or hidden by the levels' scripts (every caller of set_topic_available and script_topic_toggle_by_item).
const SCRIPT_SPEAKERS: [&[u8]; 24] = [
    b"A Beggar With No Eyes", b"Adeslani", b"Apothecary", b"Brother Ovaard", b"Caishi the Sculptor", b"Dagis the Forger", b"Gongji", b"Gorbus the Guard",
    b"Guardian of the Shrine", b"Hierophant", b"Keeper of Lore", b"Khosani Master", b"Khosani Merchant", b"Khosani Priestess", b"Kiva the Priestess",
    b"Krys the Lantern Maker", b"Lord of Logaros", b"Mahri the Crooked", b"Pedrog", b"Queen Galienne", b"Sizhe", b"Starvus the Skulk", b"Varyssa",
    b"Weeping Butcher",
];
/// Yago has three names of this kind; one of them is in ls_temples.rs.
const SCRIPT_YAGO: &[u8] = b"Yago";

/// The flags that nothing but one topic sets (checked against every table and level script, 2026-12-31): set, the topic was spoken. Flags that a level's
/// script, an item or another table names are not here, even where they only read them.
const TOPIC_FLAGS: [&[u8]; 69] = [
    b"act3_finished", b"ahlang_quest_over", b"brissa_unhide_brewer", b"catacombs_st_riddle_spheres", b"caverns_mq_talked_to_tiandi",
    b"caverns_mq_threw_box", b"crone_mq_need_rose", b"durgan1", b"eleh_st_slave_talk", b"evien_unhide_tor", b"found_king_of_talas", b"gesualdo_done",
    b"got_apothecary_quest", b"got_dagger", b"got_map_quest", b"iar_unhide_grudge", b"iar_unhide_ivane", b"iar_unhide_tor", b"ionaext_mq_gave_to_eamon",
    b"ionaext_mq_gave_to_morhan", b"ionaext_mq_sama_book", b"ionaext_st_got_ovaard_key", b"ivane_quest_over", b"ivane_unhide_news", b"jek_ros",
    b"khosani_st_got_fire_ring", b"khosani_st_got_light_and_stone", b"khosanistrng_mq_talked_about_tiandi", b"khosanistrng_st_meet_guardian",
    b"khosanistrng_st_ordeal", b"lenele1aa_mq_charm_merchant4", b"lenele1aa_mq_charm_mistress5", b"lenele1aa_mq_gave_blood", b"lenele1aa_mq_need_blood",
    b"lenele1aa_st_talked_to_jekhar", b"lenele1ab_charm_jeweler6", b"lenele1ab_charm_ratcatch7", b"lenele1b_mq_charm_gambler2", b"lenele1b_mq_charm_pawn3",
    b"lenele1d_mq_drego_dead", b"lenele1d_mq_gave_amulet", b"lenele_mq_need_volume67", b"liangshan_mq_placed_coin_locket", b"lpalaceint_mq_need_lanterns",
    b"lpalaceint_st_servant_talk", b"luvela_found", b"madog_mq_talked_to_madog_1", b"madog_mq_talked_to_madog_2", b"madog_mq_talked_to_madog_3",
    b"miala_found", b"need_joke", b"need_vol28", b"no_khosani_stone", b"qelah_talk", b"revel_talk", b"sewers_st_gate_riddle", b"talas_talked_to_uligo",
    b"templeint_mq_got_necklace", b"tor_unhide_brewer", b"tor_unhide_evidence", b"tor_unhide_evien", b"tor_unhide_investigation", b"torvel_quest",
    b"unhide_madog2", b"wc_balis_friend", b"wolong2_oniquest", b"wolong_mq_charm_likai9", b"wolong_mq_need_bark", b"wolong_st_gatherer_quest",
];

fn bare(name: &[u8]) -> &[u8] {
    &name[..name.iter().position(|c| *c == b'#').unwrap_or(name.len())]
}
fn scripted(speaker: &[u8]) -> bool {
    let b = bare(speaker);
    same(b, SCRIPT_YAGO) || SCRIPT_SPEAKERS.iter().any(|s| same(b, s))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    Inferred,
    Recorded,
}

/// A topic in one script: script, speaker, topic.
pub type At = (usize, usize, usize);

/// What was spoken. A `fact` is one topic of one speaker of one level with one text: the same in several scripts of the level is one fact.
pub struct Known<'a> {
    scripts: &'a [Script],
    /// Every topic of every script, and its fact.
    all: Vec<(At, usize)>,
    start: Vec<Vec<usize>>,
    /// Of each fact the places in `all`.
    pub facts: Vec<Vec<usize>>,
    pub how: Vec<Option<How>>,
    /// The places in `all` of the same name in the scripts of a level.
    names: BTreeMap<(i32, Text, Text), Vec<usize>>,
}

/// Who can have changed a topic: of each topic the facts that ...
#[derive(Clone, Default)]
struct By {
    adds: Vec<usize>,
    makes_initial: Vec<usize>,
    ends_initial: Vec<usize>,
    hides: Vec<usize>,
    shows: Vec<usize>,
}

/// The one thing in the list, if it is always the same.
fn one(list: impl IntoIterator<Item = usize>) -> Option<usize> {
    let mut it = list.into_iter();
    let first = it.next()?;
    it.all(|n| n == first).then_some(first)
}

impl<'a> Known<'a> {
    pub fn topic(&self, at: At) -> (&'a Speaker, &'a Topic) {
        let s = &self.scripts[at.0].table.speakers[at.1];
        (s, &s.topics[at.2])
    }
    pub fn at(&self, i: usize) -> At {
        self.all[i].0
    }
    fn index(&self, at: At) -> usize {
        self.start[at.0][at.1] + at.2
    }
    fn bits(&self, at: At) -> u8 {
        self.scripts[at.0].now[at.1].1[at.2]
    }
    fn know(&mut self, fact: usize) -> bool {
        let new = self.how[fact].is_none();
        if new {
            self.how[fact] = Some(How::Inferred);
        }
        new
    }

    /// `flag`: a flag of a level, by its name.
    pub fn new(scripts: &'a [Script], quests: &[QuestNow], flag: &dyn Fn(i32, &[u8]) -> bool) -> Known<'a> {
        let mut k = Known { scripts, all: Vec::new(), start: Vec::new(), facts: Vec::new(), how: Vec::new(), names: BTreeMap::new() };
        for (i, s) in scripts.iter().enumerate() {
            let mut start = Vec::new();
            for (j, p) in s.table.speakers.iter().enumerate() {
                start.push(k.all.len());
                for (n, t) in p.topics.iter().enumerate() {
                    let name = (s.level, p.name.to_ascii_lowercase(), t.name.to_ascii_lowercase());
                    let me = k.all.len();
                    let others = k.names.entry(name).or_default();
                    // the facts of this name: rarely more than one or two
                    let fact = others.iter().find(|o| {
                        let ((a, b, c), _) = k.all[**o];
                        scripts[a].table.speakers[b].topics[c].lines == t.lines
                    });
                    let fact = fact.map_or(k.facts.len(), |o| k.all[*o].1);
                    others.push(me);
                    if fact == k.facts.len() {
                        k.facts.push(Vec::new());
                        k.how.push(None);
                    }
                    k.facts[fact].push(me);
                    k.all.push(((i, j, n), fact));
                    if k.scripts[i].now[j].1[n] & SPOKEN != 0 {
                        k.how[fact] = Some(How::Recorded);
                    }
                }
            }
            k.start.push(start);
        }
        k.work_out(quests, flag);
        k
    }

    fn by(&self) -> Vec<By> {
        let mut by = alloc::vec![By::default(); self.all.len()];
        for &((i, j, n), fact) in &self.all {
            let t = self.topic((i, j, n)).1;
            for (kind, list) in t.refs.iter().enumerate() {
                for &(s, to) in list {
                    let b = &mut by[self.index((i, s, to))];
                    match kind {
                        ADD => b.adds.push(fact),
                        ADD_INITIAL | SET_HAIL => {
                            b.adds.push(fact);
                            b.makes_initial.push(fact);
                        }
                        REMOVE_INITIAL => b.ends_initial.push(fact),
                        HIDE => b.hides.push(fact),
                        UNHIDE => b.shows.push(fact),
                        _ => {}
                    }
                }
            }
            for name in &t.toggles {
                if let Some(to) = super::tables::topic_at(&self.scripts[i].table.speakers[j].topics, name) {
                    let b = &mut by[self.index((i, j, to))];
                    b.hides.push(fact);
                    b.shows.push(fact);
                }
            }
        }
        by
    }

    fn work_out(&mut self, quests: &[QuestNow], flag: &dyn Fn(i32, &[u8]) -> bool) {
        let by = self.by();
        let sure = self.scripts.iter().all(|s| s.sure);
        let mut found: Vec<usize> = Vec::new();

        // Bits that are not what the table begins with. A persistent speaker's bits come from any script of the level, and the original can lose them
        // (all of them 0): for such a one only a bit that is there and in no table at first says something.
        for (i, &((s, j, n), _)) in self.all.iter().enumerate() {
            let script = &self.scripts[s];
            let (p, t) = self.topic((s, j, n));
            if !script.sure || (p.persistent && !sure) {
                continue;
            }
            let places = if p.persistent { &self.names[&(script.level, p.name.to_ascii_lowercase(), t.name.to_ascii_lowercase())] } else { &alloc::vec![i] };
            let first = |want: &dyn Fn(&Topic) -> bool| places.iter().any(|o| want(self.topic(self.at(*o)).1));
            let who = |f: &dyn Fn(&By) -> &Vec<usize>| one(places.iter().flat_map(|o| f(&by[*o]).iter().copied()));
            let bits = self.bits((s, j, n));
            let script_does = scripted(&p.name);
            if bits & INITIAL != 0 && !first(&|t| t.initial) {
                found.extend(who(&|b| &b.makes_initial));
            }
            if bits & HIDDEN != 0 && !first(&|t| t.hidden) && !script_does {
                found.extend(who(&|b| &b.hides));
            }
            if !p.persistent {
                if bits & INITIAL == 0 && t.initial {
                    found.extend(who(&|b| &b.ends_initial));
                }
                if bits & HIDDEN == 0 && t.hidden && !script_does {
                    found.extend(who(&|b| &b.shows));
                }
            }
        }
        // the mark over a speaker's head
        for (s, script) in self.scripts.iter().enumerate().filter(|s| s.1.sure) {
            for (j, _) in script.table.speakers.iter().enumerate().filter(|p| !p.1.persistent && script.now[p.0].0 != p.1.important) {
                let set = script.now[j].0;
                let does = |t: &Topic| if set { &t.set_important } else { &t.clear_important }.contains(&j);
                found.extend(one(self.all.iter().filter(|a| a.0 .0 == s && does(self.topic(a.0).1)).map(|a| a.1)));
            }
        }
        // flags
        let mut setters: BTreeMap<(i32, Text), Vec<usize>> = BTreeMap::new();
        for &(at, fact) in &self.all {
            for f in &self.topic(at).1.events {
                setters.entry((self.scripts[at.0].level, f.to_ascii_lowercase())).or_default().push(fact);
            }
        }
        for ((level, name), facts) in setters {
            if sure && TOPIC_FLAGS.contains(&name.as_slice()) && flag(level, &name) {
                found.extend(one(facts));
            }
        }
        // quests
        for q in quests.iter().filter(|q| sure && !SCRIPT_QUESTS.iter().any(|s| same(s, &q.name))) {
            if q.open || q.left {
                found.extend(one(self.touching(&q.name, true)));
            }
            if q.left && !q.open && !q.ended {
                found.extend(one(self.touching(&q.name, false)));
            }
        }
        for f in found {
            self.know(f);
        }

        // What must have been said before it.
        let mut hail: BTreeSet<(i32, Text)> = BTreeSet::new();
        for &(at, _) in &self.all {
            let table = &self.scripts[at.0].table;
            for &(s, _) in &self.topic(at).1.refs[SET_HAIL] {
                hail.insert((self.scripts[at.0].level, table.speakers[s].name.to_ascii_lowercase()));
            }
        }
        while sure {
            let mut more = Vec::new();
            for fact in (0..self.facts.len()).filter(|f| self.how[*f].is_some()) {
                let places = &self.facts[fact];
                let mut every = |f: &dyn Fn(usize, &Speaker, &Topic) -> Option<Vec<usize>>| {
                    let lists: Option<Vec<_>> = places.iter().map(|i| self.topic(self.at(*i))).zip(places).map(|((p, t), i)| f(*i, p, t)).collect();
                    more.extend(lists.and_then(|l| one(l.into_iter().flatten())));
                };
                // it was not offered from the start: one topic brought it
                every(&|i, _, t| (!t.initial).then(|| by[i].adds.clone()).filter(|l| !l.is_empty()));
                every(&|i, p, t| (t.hidden && !scripted(&p.name)).then(|| by[i].shows.clone()).filter(|l| !l.is_empty()));
                // a conversation begins with the greeting; here nothing can have changed it
                every(&|i, p, _| {
                    let (s, j, _) = self.at(i);
                    let g = self.index((s, j, p.greeting?));
                    let t = self.topic(self.at(g)).1;
                    let same_always = !t.hidden && by[g].hides.is_empty() && by[g].ends_initial.is_empty() && !scripted(&p.name)
                        && !hail.contains(&(self.scripts[s].level, p.name.to_ascii_lowercase()));
                    same_always.then(|| alloc::vec![self.all[g].1])
                });
            }
            let mut any = false;
            for f in more {
                any |= self.know(f);
            }
            if !any {
                break;
            }
        }
    }

    /// The facts that open (or close) a quest.
    pub fn touching(&self, quest: &[u8], opens: bool) -> Vec<usize> {
        let of = |t: &'a Topic| if opens { &t.unhide_quests } else { &t.hide_quests };
        self.all.iter().filter(|a| of(self.topic(a.0).1).iter().any(|q| same(q, quest))).map(|a| a.1).collect()
    }
    /// It is not in the journal; was it once?
    pub fn done(&self, q: &QuestNow) -> bool {
        !q.open && (q.left || self.touching(&q.name, true).iter().any(|f| self.how[*f].is_some()))
    }
    /// Where a fact was heard: a place with its bit, else the first.
    pub fn place(&self, fact: usize) -> At {
        let list = &self.facts[fact];
        self.at(*list.iter().find(|i| self.bits(self.at(**i)) & SPOKEN != 0).unwrap_or(&list[0]))
    }
}

/// The same words of the same name in the same place are one entry (the script of a level changes with the story, and a crowd has one voice).
pub fn merge(list: Vec<Heard>) -> Vec<Heard> {
    let mut out: Vec<Heard> = Vec::new();
    for h in list {
        if h.lines.is_empty() && h.opens.is_empty() && h.closes.is_empty() {
            continue; // a farewell or a shop without a word
        }
        match out.iter_mut().find(|o| (&o.who, &o.place, &o.question, &o.lines) == (&h.who, &h.place, &h.question, &h.lines)) {
            Some(o) => {
                for (to, from) in [(&mut o.opens, h.opens), (&mut o.closes, h.closes)] {
                    to.extend(from);
                    to.sort_unstable();
                    to.dedup();
                }
                o.inferred &= h.inferred;
            }
            None => out.push(h),
        }
    }
    out
}

/// A conversation block of the save (savegame.md): a list of speaker and topic hashes, then their bits.
/// Of each speaker of `table` the important bit and its topics' bits, and whether the lists are the same.
pub fn block(data: &[u8], num_speakers: usize, num_topics: usize, table: &Table, hash: &dyn Fn(&[u8]) -> u32) -> Option<(Vec<(bool, Vec<u8>)>, bool)> {
    let word = |i: usize| data.get(i * 4..i * 4 + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let bit = |from: usize, n: usize| data.get(from + n / 8).map_or(0, |b| b >> (n % 8) & 1);
    if word(0)? == 0 {
        return None;
    }
    let speaker_bits = 4 + 8 * num_speakers + 4 * num_topics;
    let topic_bits = speaker_bits + (num_speakers + 7) / 8 * 8;
    // each speaker's name and the first of its topics
    let mut speakers = Vec::new();
    let mut first = 0usize;
    for i in 0..num_speakers {
        let n = word(1 + num_speakers + i)? as usize;
        speakers.push((word(1 + i)?, first, n));
        first = first.saturating_add(n);
        if first > num_topics {
            return None;
        }
    }
    let topic = |i: usize| word(1 + 2 * num_speakers + i);
    let mut sure = table.speakers.len() == num_speakers;
    // the game has the speakers in another order than the table
    let now = table.speakers.iter().map(|s| {
        let h = hash(&s.name);
        let at = speakers.iter().position(|p| p.0 == h);
        let Some(at) = at else {
            sure = false;
            return (s.important, alloc::vec![0; s.topics.len()]);
        };
        let (_, first, n) = speakers[at];
        sure &= n == s.topics.len();
        let topics = s.topics.iter().enumerate().map(|(j, t)| {
            let h = hash(&t.name);
            let found = (0..n).find(|k| topic(first + k) == Some(h));
            sure &= found == Some(j);
            found.map_or(0, |k| (0..3).map(|b| bit(topic_bits, 4 * (first + k) + b) << b).sum())
        });
        (bit(speaker_bits, at) != 0, topics.collect())
    });
    let now = now.collect();
    Some((now, sure))
}

/// The place in the save's 200 quest bits that says "it left the journal while the encyclopedia was on". The game has 76 quests and asks for none
/// behind them; a table with more than 100 gets no marks.
pub fn left_mark(quest: i32, count: i32) -> Option<i32> {
    (count <= 100 && (0..count).contains(&quest)).then_some(100 + quest)
}

#[cfg(not(test))]
#[path = "record_game.rs"]
mod game;
#[cfg(not(test))]
pub use game::*;

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
