//! The game's side of record.rs: the setting, the two places that write, and the book from the running game.
use super::super::model::{Book, Heard, Line, Place, Quest, QuestState};
use super::super::tables::{self, same, Who};
use super::*;
use crate::ls_core::{QuestInfo, QuestStep, SaveInfo, Savegame, NUM_LEVELS, NUM_SLOTS};
use alloc::string::String;
use core::ffi::CStr;
use core::ptr::{addr_of, addr_of_mut};

extern "C" {
    static mut savegame_state: Savegame;
    static conversation_save_table: [usize; 357 * 4];
    static quest_table: [QuestInfo; 200];
    static quest_count: i32;
    static cur_level_index: i32;
}

/// `[Game] Encyclopedia`, read when it is asked: so seldom that it needs no copy.
pub unsafe fn on() -> bool {
    crate::features::config::ini_int(c"Game".as_ptr(), c"Encyclopedia".as_ptr(), 0) != 0
}

// ---- What is written -------------------------------------------------------------------------------------------------------------------------------

/// conversation.rs: a topic is shown, a greeting or one the player chose. `flags` are its flags; bit 0 goes into the save with the others.
pub unsafe fn spoken(flags: *mut u32) {
    if on() {
        *flags |= SPOKEN as u32;
    }
}

/// ls_core.rs: a quest's bit is about to go from 1 to 0.
pub unsafe fn quest_left(s: *mut Savegame, quest: i32) {
    if let Some(mark) = left_mark(quest, quest_count).filter(|_| on()) {
        *(*s).quest_flags.data.add(mark as usize / 8) |= 1 << (mark % 8);
    }
}

// ---- What is read ----------------------------------------------------------------------------------------------------------------------------------

unsafe fn text<'a>(p: *const u8) -> &'a [u8] {
    if p.is_null() { b"" } else { CStr::from_ptr(p.cast()).to_bytes() }
}
/// Bytes with the closing zero the game's functions want.
fn zero(b: &[u8]) -> Text {
    [b, b"\0"].concat()
}
/// One character for each of the game's: its fonts have their own order above 127, so this is for its fonts only.
fn latin(b: &[u8]) -> String {
    b.iter().map(|&c| if c < 0x20 { ' ' } else { c as char }).collect()
}
fn hash(name: &[u8]) -> u32 {
    let name = zero(name);
    // SAFETY: a text with its zero, on the game's thread.
    unsafe { crate::ls_core::rs_ls_core_name_hash_nocase(name.as_ptr()) as u32 }
}
/// As the game shows a character's name: up to '#', '$' or a number, and in the player's language.
unsafe fn person(name: &[u8]) -> String {
    let end = name.iter().position(|c| matches!(c, b'#' | b'$' | b'0'..=b'9')).filter(|n| *n > 0).unwrap_or(name.len());
    latin(text(crate::localize::rs_localize_script_name(zero(&name[..end]).as_ptr())))
}
unsafe fn place(level: i32) -> String {
    let mut b = [0u8; 256];
    crate::ls_core::rs_ls_core_level_format_display_name(b.as_mut_ptr(), level);
    latin(text(b.as_ptr()))
}
/// A line in the letters of the game's fonts, as its own parser makes it.
unsafe fn line(t: &[u8]) -> String {
    let mut b = zero(t);
    crate::localize::rs_localize_remap_charset(b.as_mut_ptr(), 1);
    latin(text(b.as_ptr()))
}

/// The tables read so far, by script. They stay until the game ends: about 2 MB when every town was visited.
static mut TABLES: BTreeMap<Text, Option<Rc<Table>>> = BTreeMap::new();

unsafe fn table(script: &[u8]) -> Option<Rc<Table>> {
    let known = &mut *addr_of_mut!(TABLES);
    let key = script.to_ascii_lowercase();
    if !known.contains_key(&key) {
        let name = [script, b"_dlg.tbl\0"].concat();
        let file = CStr::from_bytes_until_nul(&name).ok().and_then(|n| crate::save_screen::screen::table(n));
        known.insert(key.clone(), file.and_then(|f| tables::parse(&f)).map(Rc::new));
    }
    known[&key].clone()
}

unsafe fn save_info(level: usize, slot: usize) -> &'static SaveInfo {
    &*addr_of!(conversation_save_table[(level * NUM_SLOTS + slot) * 4]).cast::<SaveInfo>()
}
/// The scripts of a level; the ones for several players ("_m1") have no room in the save.
unsafe fn slots(level: usize) -> impl Iterator<Item = (usize, &'static SaveInfo, &'static [u8])> {
    let all = (0..NUM_SLOTS).map(move |i| (i, save_info(level, i))).take_while(|s| !s.1.name.is_null()).map(|(i, s)| (i, s, text(s.name)));
    all.filter(|s| !s.2.to_ascii_lowercase().ends_with(b"_m1"))
}

unsafe fn scripts() -> Vec<Script> {
    let s = addr_of_mut!(savegame_state);
    let mut out: Vec<Script> = Vec::new();
    let mut all_read = true;
    if (*s).conversation_data.is_null() {
        return out;
    }
    for level in 0..NUM_LEVELS {
        if crate::ls_core::rs_ls_core_get_visit_count(s, level as i32) <= 0 {
            continue;
        }
        for (slot, info, name) in slots(level) {
            let part = (*s).conversations[level][slot];
            if part.data.is_null() || part.size < 4 || info.num_speakers < 0 || info.num_topics < 0 {
                continue;
            }
            let Some(table) = table(name) else {
                all_read &= info.num_speakers == 0; // a script without conversations has no table
                continue;
            };
            let data = core::slice::from_raw_parts(part.data, part.size as usize);
            let Some((mut now, sure)) = block(data, info.num_speakers as usize, info.num_topics as usize, &table, &hash) else { continue };
            // what was said since the last save is in the running conversations only
            crate::conversation::running(level as i32, slot as i32, &mut |speaker, important, topic, flags| {
                let Some(p) = table.speakers.iter().position(|p| same(&p.name, speaker)) else { return };
                now[p].0 = important;
                if let Some(t) = tables::topic_at(&table.speakers[p].topics, topic) {
                    now[p].1[t] = [(1, SPOKEN), (8, INITIAL), (0x20, HIDDEN)].iter().filter(|b| flags & b.0 != 0).map(|b| b.1).sum();
                }
            });
            out.push(Script { level: level as i32, name: name.to_vec(), table, now, sure });
        }
    }
    if !all_read {
        out.iter_mut().for_each(|s| s.sure = false); // "only this topic can have done it" needs every table
    }
    out
}

unsafe fn quest_bit(i: i32) -> bool {
    crate::ls_core::rs_ls_core_get_quest_bit(addr_of_mut!(savegame_state), i) != 0
}
unsafe fn quests() -> Vec<(&'static QuestInfo, QuestNow)> {
    let one = |i: i32| {
        let q = &*addr_of!(quest_table).cast::<QuestInfo>().add(i as usize);
        let now = QuestNow {
            name: text(q.name).to_vec(),
            open: quest_bit(i),
            left: left_mark(i, quest_count).is_some_and(|m| quest_bit(m)),
            ended: end_flag(q).is_some_and(|h| flag_set(h)),
        };
        (q, now)
    };
    (0..quest_count.clamp(0, 200)).map(|i| one(i)).collect()
}
unsafe fn flag_set(hash: u32) -> bool {
    crate::ls_core::rs_ls_core_find_flag_level(addr_of_mut!(savegame_state), hash) != 0
}
fn steps(q: &QuestInfo) -> &[QuestStep] {
    &q.steps[..(q.num_steps as usize).min(q.steps.len())]
}
fn end_flag(q: &QuestInfo) -> Option<u32> {
    usize::try_from(q.invalidate_step).ok().and_then(|n| q.steps.get(n)).map(|s| s.flag_hash)
}
/// The journal's rule (rs_ls_core_quest_get_current_step) for a quest that is not in it any more too: the last stage whose flag, and every one before, is set.
unsafe fn stage(q: &QuestInfo) -> Option<usize> {
    let end = usize::try_from(q.invalidate_step).unwrap_or(usize::MAX);
    let on = steps(q).iter().take(end).take_while(|s| s.flag_hash == 0 || flag_set(s.flag_hash)).count();
    on.checked_sub(1)
}

/// The last stage whose flag is set, whatever is missing before it.
unsafe fn reached(q: &QuestInfo) -> usize {
    let end = usize::try_from(q.invalidate_step).unwrap_or(usize::MAX);
    steps(q).iter().take(end).rposition(|s| s.flag_hash != 0 && flag_set(s.flag_hash)).unwrap_or(0)
}
/// A flag of this name is set in some level: two have the name in more than one.
unsafe fn flag_anywhere(name: &str) -> bool {
    let name = zero(name.as_bytes());
    (0..NUM_LEVELS as i32).any(|l| crate::ls_core::rs_ls_core_get_flag(addr_of_mut!(savegame_state), l, name.as_ptr()) != 0)
}
unsafe fn carried(name: &str) -> bool {
    crate::ls_common::common::rs_ls_common_party_count_item_by_name(zero(name.as_bytes()).as_ptr().cast()) > 0
}

/// Everything the party knows now.
pub unsafe fn book() -> Book {
    make(false).0
}
/// `blind`: as if nothing had been recorded, to compare what is worked out with what was said.
unsafe fn make(blind: bool) -> (Book, usize, usize) {
    let mut scripts = scripts();
    let mut quests = quests();
    if blind {
        scripts.iter_mut().flat_map(|s| &mut s.now).flat_map(|n| &mut n.1).for_each(|b| *b &= !SPOKEN);
        quests.iter_mut().for_each(|q| q.1.left = false);
    }
    let now: Vec<QuestNow> = quests.iter().map(|q| q.1.clone()).collect();
    let known = Known::new(&scripts, &now, &|level, name| {
        crate::ls_core::rs_ls_core_get_flag(addr_of_mut!(savegame_state), level, zero(name).as_ptr()) != 0
    });
    let ids = |names: &[Text]| names.iter().filter_map(|n| now.iter().position(|q| same(&q.name, n))).map(|i| i as i32).collect::<Vec<_>>();
    let mut heard = Vec::new();
    for (fact, how) in known.how.iter().enumerate() {
        let Some(how) = how else { continue };
        let at = known.place(fact);
        let script = &scripts[at.0];
        let (p, t) = known.topic(at);
        let mut closes = ids(&t.hide_quests);
        let events: Vec<u32> = t.events.iter().map(|e| hash(e)).collect();
        closes.extend(quests.iter().enumerate().filter(|q| end_flag(q.1 .0).is_some_and(|h| events.contains(&h))).map(|q| q.0 as i32));
        closes.sort_unstable();
        closes.dedup();
        let who = person(&p.name);
        let lines = t.lines.iter().map(|l| {
            let by = match &l.who {
                Who::Speaker => String::new(),
                Who::Leader => person(b"Joseph"),
                Who::Member(n) => person(n.as_bytes()),
                Who::Other(n) => person(n),
            };
            Line { who: if by == who { String::new() } else { by }, text: line(&l.text) }
        });
        heard.push(Heard {
            who_key: latin(&p.name),
            level: script.level,
            place: place(script.level),
            script: latin(&script.name),
            topic: latin(&t.name),
            question: latin(text(crate::localize::rs_localize_topic_name(zero(t.question()).as_ptr()))),
            lines: lines.collect(),
            opens: ids(&t.unhide_quests),
            closes,
            inferred: *how == How::Inferred,
            who,
        });
    }
    let quests = quests.iter().enumerate().filter(|q| q.1 .1.open || known.done(&q.1 .1)).map(|(i, (q, now))| {
        let stage = stage(q);
        Quest {
            id: i as i32,
            name: latin(text(crate::localize::rs_localize_quest_name(q.name))),
            main: q.side_quest == 0,
            state: if now.open { QuestState::Open } else { QuestState::Done },
            text: stage.map_or(String::new(), |n| latin(text(q.steps[n].text))),
            stage: stage.unwrap_or(0),
            reached: reached(q),
        }
    });
    let quests = quests.collect();
    let nowhere = place(-1);
    let places = (0..NUM_LEVELS as i32).filter(|l| crate::ls_core::rs_ls_core_get_visit_count(addr_of_mut!(savegame_state), *l) > 0);
    let places = places.map(|level| Place { level, name: place(level) }).filter(|p| p.name != nowhere).collect();
    let unsure = scripts.iter().filter(|s| !s.sure).count();
    let (mut flags, mut items) = crate::encyclopedia::hints::asks();
    flags.retain(|f| flag_anywhere(f));
    items.retain(|i| carried(i));
    (Book { heard: merge(heard), quests, places, here: cur_level_index, flags, items }, scripts.len(), unsure)
}

// ---- For checks: the agent command `book` ----------------------------------------------------------------------------------------------------------

/// `book`: the counts. `book list`: also every entry into agent\book.txt (the game's texts: never for the repository). `book blind`: the same as if nothing
/// had been recorded. `book entries`: the finished entries with all their hints, into the same file. `book tables`: reads every table anew.
pub unsafe fn command(what: &str, out: &mut dyn FnMut(&str), file: &mut dyn FnMut(&str)) {
    use crate::features::sys::GetTickCount;
    let begin = GetTickCount();
    if what == "tables" {
        (*addr_of_mut!(TABLES)).clear();
        let (mut good, mut none, mut topics) = (0, 0, 0);
        for level in 0..NUM_LEVELS {
            for (_, info, name) in slots(level).filter(|s| s.1.num_speakers > 0) {
                match table(name) {
                    Some(t) => {
                        let n: usize = t.speakers.iter().map(|s| s.topics.len()).sum();
                        if (t.speakers.len(), n) != (info.num_speakers as usize, info.num_topics as usize) {
                            out(&alloc::format!("book: {} has {} speakers, {n} topics; the save has room for {}, {}", latin(name), t.speakers.len(), info.num_speakers, info.num_topics));
                        }
                        (good, topics) = (good + 1, topics + n);
                    }
                    None => {
                        out(&alloc::format!("book: {} not read", latin(name)));
                        none += 1;
                    }
                }
            }
        }
        return out(&alloc::format!("book: {good} tables with {topics} topics, {none} not read, {} ms", GetTickCount().wrapping_sub(begin)));
    }
    let (b, scripts, unsure) = make(what == "blind");
    let ms = GetTickCount().wrapping_sub(begin);
    let inferred = b.heard.iter().filter(|h| h.inferred).count();
    let people = b.heard.iter().map(|h| h.who.as_str()).collect::<BTreeSet<_>>().len();
    let count = |s, main| b.quests.iter().filter(|q| q.state == s && q.main == main).count();
    out(&alloc::format!("book: on {}, heard {} ({} recorded, {inferred} inferred), people {people}, quests open {}+{} done {}+{} (main+side), places {}, scripts {scripts} ({unsure} unsure), {ms} ms",
        on() as i32, b.heard.len(), b.heard.len() - inferred, count(QuestState::Open, true), count(QuestState::Open, false), count(QuestState::Done, true), count(QuestState::Done, false), b.places.len()));
    if what == "entries" {
        let begin = GetTickCount();
        let all = crate::encyclopedia::guide::entries(&b);
        out(&alloc::format!("book: {} entries, {} ms", all.len(), GetTickCount().wrapping_sub(begin)));
        let mut t = alloc::format!("flags {}\nitems {}\n", b.flags.join(" "), b.items.join(", "));
        for e in &all {
            t += &alloc::format!("\n==== {:?}: {} [{}]\n", e.part, e.title, e.note);
            for p in &e.body {
                t += &alloc::format!("  {p:?}\n");
            }
            for (n, h) in e.hints.iter().enumerate() {
                t += &alloc::format!("  HINT {} {h}\n", n + 1);
            }
        }
        file(&t);
    }
    if matches!(what, "list" | "blind") {
        let mut t = String::new();
        for p in &b.places {
            t += &alloc::format!("place {} {}\n", p.level, p.name);
        }
        for q in &b.quests {
            t += &alloc::format!("quest {} {:?} {} stage {} {} | {}\n", q.id, q.state, if q.main { "main" } else { "side" }, q.stage, q.name, q.text);
        }
        for h in &b.heard {
            let lines: Vec<String> = h.lines.iter().map(|l| if l.who.is_empty() { l.text.clone() } else { alloc::format!("[{}] {}", l.who, l.text) }).collect();
            t += &alloc::format!("{} {} ({}) {} {} | {} | {} | opens {:?} closes {:?}\n", if h.inferred { "inferred" } else { "recorded" }, h.who, h.who_key, h.place, h.script,
                h.topic, lines.join(" / "), h.opens, h.closes);
        }
        file(&t);
    }
}
