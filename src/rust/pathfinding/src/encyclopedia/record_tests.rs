//! Invented tables only: no text of the game.
use super::super::model::Line;
use super::*;
use crate::encyclopedia::tables::parse;
use alloc::format;
use alloc::string::String;

fn hash(n: &[u8]) -> u32 {
    crate::save_edit::name_hash(n)
}

/// A town: `flags` of the elder, whose greeting nothing changes; the smith's opens a quest.
fn town(elder: &str) -> String {
    let say = |name: &str, more: &str| format!("+Topic: {{{name}}}\r\n+NPCText: {{\"{name}, he says.\"}}\r\n{more}\r\n");
    [
        &format!("$Character: \"Elder\"\r\n+Flags: {elder}\r\n"),
        &say("Hail", "+Add topic: {Well}"),
        &say("Well", "+Add initial topic: {Rope}\r\n+Unhide topic: {Bucket} From: \"Smith\"\r\n+Set important: \"Smith\""),
        &say("Rope", "+Unhide quest: {\"Deep Water\"}"),
        "$Initial topics: {Hail}\r\n",
        "$Character: \"Smith\"\r\n",
        &say("Hail", "+Add topic: {Iron}"),
        "+Topic: {Bucket} +Hidden\r\n+NPCText: {\"Here.\"}\r\n",
        &say("Iron", "+Hide quest: {\"Deep Water\"}\r\n+Remove initial topic: {Bucket}"),
        &say("Coal", "+Hide topic: {Iron}"),
        "$Initial topics: {Hail} {Bucket} {Coal}\r\n$End",
    ].map(String::from).concat()
}
fn script(level: i32, name: &str, text: &str) -> Script {
    let table = Rc::new(parse(text.as_bytes()).expect("the invented table"));
    let bits = |t: &Topic| if t.initial { INITIAL } else { 0 } | if t.hidden { HIDDEN } else { 0 };
    let now = table.speakers.iter().map(|s| (s.important, s.topics.iter().map(bits).collect())).collect();
    Script { level, name: name.as_bytes().to_vec(), table, now, sure: true }
}
fn set(s: &mut Script, speaker: &str, topic: &str, on: u8, off: u8) {
    let i = s.table.speakers.iter().position(|p| p.name == speaker.as_bytes()).unwrap();
    let t = crate::encyclopedia::tables::topic_at(&s.table.speakers[i].topics, topic.as_bytes()).unwrap();
    let b = &mut s.now[i].1[t];
    *b = *b & !off | on;
}
fn quest(open: bool, left: bool, ended: bool) -> QuestNow {
    QuestNow { name: b"Deep Water".to_vec(), open, left, ended }
}
/// "speaker/topic" of everything known, a '?' behind what was worked out.
fn known(scripts: &[Script], quests: &[QuestNow], flags: &[&str]) -> Vec<String> {
    let k = Known::new(scripts, quests, &|_, f| flags.iter().any(|x| x.as_bytes() == f));
    let mut out = Vec::new();
    for (f, how) in k.how.iter().enumerate() {
        let (p, t) = k.topic(k.place(f));
        let name = |b: &[u8]| String::from_utf8(b.to_vec()).unwrap();
        out.extend(how.map(|h| format!("{}/{}{}", name(&p.name), name(&t.name), if h == How::Inferred { "?" } else { "" })));
    }
    out
}

#[test]
fn nothing_said_nothing_known() {
    assert!(known(&[script(1, "a", &town(""))], &[quest(false, false, false)], &[]).is_empty());
    assert!(known(&[], &[], &[]).is_empty());
}

#[test]
fn a_bit_is_a_word_spoken_and_what_led_to_it() {
    let mut s = script(1, "a", &town(""));
    set(&mut s, "Elder", "Well", SPOKEN, 0);
    // only the greeting offers the well
    assert_eq!(known(&[s], &[], &[]), ["Elder/Hail?", "Elder/Well"]);
}

#[test]
fn changed_topics() {
    let all = ["Elder/Hail?", "Elder/Well?"];
    let with = |f: &dyn Fn(&mut Script)| {
        let mut s = script(1, "a", &town(""));
        f(&mut s);
        known(&[s], &[], &[])
    };
    assert_eq!(with(&|s| set(s, "Elder", "Rope", INITIAL, 0)), all);
    assert_eq!(with(&|s| set(s, "Smith", "Bucket", 0, HIDDEN)), all);
    assert_eq!(with(&|s| s.now[1].0 = true), all);
    assert_eq!(with(&|s| set(s, "Smith", "Bucket", 0, INITIAL)), ["Smith/Hail?", "Smith/Iron?"]);
    // hidden by the coal, which is offered from the start; the smith was talked to
    assert_eq!(with(&|s| set(s, "Smith", "Iron", HIDDEN, 0)), ["Smith/Hail?", "Smith/Coal?"]);
    // a list that is not the table's says nothing but its bits
    assert!(with(&|s| { set(s, "Elder", "Rope", INITIAL, 0); s.sure = false; }).is_empty());
}

#[test]
fn quests_tell_who_gave_them() {
    let t = || [script(1, "a", &town(""))];
    let chain = ["Elder/Hail?", "Elder/Well?", "Elder/Rope?"];
    assert_eq!(known(&t(), &[quest(true, false, false)], &[]), chain);
    // it left the journal by its flag: nobody closed it; without the flag it was the smith
    assert_eq!(known(&t(), &[quest(false, true, true)], &[]), chain);
    assert_eq!(known(&t(), &[quest(false, true, false)], &[]).len(), 5);
    // two people give it: no telling who did
    let two = [script(1, "a", &town("")), script(2, "b", &town(""))];
    assert!(known(&two, &[quest(true, false, false)], &[]).is_empty());
    // two scripts of one level with the same words are one
    let same = [script(1, "a", &town("")), script(1, "b", &town(""))];
    assert_eq!(known(&same, &[quest(true, false, false)], &[]), chain);
}

#[test]
fn done_is_not_never_met() {
    let done = |bit: bool, q: &QuestNow| {
        let mut s = script(1, "a", &town(""));
        if bit {
            set(&mut s, "Elder", "Rope", SPOKEN, 0);
        }
        Known::new(&[s], &[], &|_, _| false).done(q)
    };
    assert!(!done(false, &quest(false, false, false)));
    assert!(!done(false, &quest(false, false, true))); // its last flag alone does not say that the party had it
    assert!(done(true, &quest(false, false, false)));
    assert!(done(false, &quest(false, true, false)));
    assert!(!done(true, &quest(true, true, false)));
}

#[test]
fn persistent_speakers() {
    let p = "\"Cflag_Persistent\"";
    // lost bits (all 0) say nothing about such a speaker
    let mut s = script(1, "a", &town(p));
    set(&mut s, "Elder", "Hail", 0, INITIAL);
    assert!(known(&[s], &[], &[]).is_empty());
    // a bit that came from another script of the level says who made it, there or here
    let mut two = [script(1, "a", &town(p)), script(1, "b", &town(p))];
    set(&mut two[1], "Elder", "Rope", INITIAL, 0);
    assert_eq!(known(&two, &[], &[]), ["Elder/Hail?", "Elder/Well?"]);
}

#[test]
fn flags_and_scripts() {
    let t = "$Character: \"Elder\"\r\n+Topic: {Hail}\r\n+NPCText: {A}\r\n+Event: \"FLAG\"\r\n+Topic: {B}\r\n+NPCText: {B}\r\n$Initial topics: {Hail}\r\n$End";
    let with = |flag: &str| known(&[script(1, "a", &t.replace("FLAG", flag))], &[], &[flag]);
    assert_eq!(with("torvel_quest"), ["Elder/Hail?"]);
    assert!(with("some_other_flag").is_empty());
    // a speaker whose topics the level's script shows: a topic that is not hidden any more says nothing
    let mut s = script(1, "a", &town("").replace("Smith", "Pedrog"));
    set(&mut s, "Pedrog", "Bucket", 0, HIDDEN);
    assert!(known(&[s], &[], &[]).is_empty());
    for list in [&TOPIC_FLAGS[..], &SCRIPT_SPEAKERS] {
        assert!(list.windows(2).all(|w| w[0] < w[1]), "in order, none twice");
    }
}

/// The block the save has, made as ls_core.rs makes it: the last speaker of the table first.
fn made(s: &Script) -> Vec<u8> {
    let t: Vec<_> = s.table.speakers.iter().rev().collect();
    let now: Vec<_> = s.now.iter().rev().collect();
    let mut b = Vec::new();
    let mut put = |n: u32| b.extend(n.to_le_bytes());
    put(1);
    t.iter().for_each(|p| put(hash(&p.name)));
    t.iter().for_each(|p| put(p.topics.len() as u32));
    t.iter().flat_map(|p| &p.topics).for_each(|t| put(hash(&t.name)));
    let bits = |all: &[u8], width: usize, bytes: usize| {
        let mut out = alloc::vec![0u8; bytes];
        for (i, v) in all.iter().enumerate() {
            let at = i * width;
            out[at / 8] |= v << (at % 8);
        }
        out
    };
    let imp: Vec<u8> = now.iter().map(|n| n.0 as u8).collect();
    let all: Vec<u8> = now.iter().flat_map(|n| n.1.clone()).collect();
    b.extend(bits(&imp, 1, (t.len() + 7) & !7));
    b.extend(bits(&all, 4, (all.len() * 4 + 7) & !7));
    b
}

#[test]
fn the_block_of_a_save() {
    let mut s = script(1, "a", &town(""));
    set(&mut s, "Smith", "Iron", SPOKEN, 0);
    s.now[1].0 = true;
    let topics: usize = s.table.speakers.iter().map(|p| p.topics.len()).sum();
    let data = made(&s);
    assert_eq!(block(&data, 2, topics, &s.table, &hash), Some((s.now.clone(), true)));
    // never entered
    assert_eq!(block(&alloc::vec![0; data.len()], 2, topics, &s.table, &hash), None);
    // another table: what is still there is found by its name
    let other = parse(town("").replace("Coal", "Ash").as_bytes()).unwrap();
    let (now, sure) = block(&data, 2, topics, &other, &hash).unwrap();
    assert!(!sure && now[1].1[2] & SPOKEN != 0 && now[1].1[3] == 0);
    // cut or senseless data stops nothing
    for n in 0..data.len() {
        block(&data[..n], 2, topics, &s.table, &hash);
        let mut d = data.clone();
        d[n] = 0xff;
        block(&d, 2, topics, &s.table, &hash);
    }
}

#[test]
fn heard_twice_is_one_entry() {
    let h = |who: &str, place: &str, text: &str| Heard {
        who: who.into(), who_key: who.into(), level: 1, place: place.into(), script: "a".into(), topic: "Hail".into(), question: "Hail".into(),
        lines: alloc::vec![Line { who: String::new(), text: text.into() }], opens: Vec::new(), closes: Vec::new(), inferred: true,
    };
    let mut again = h("Elder", "Town", "x");
    (again.inferred, again.opens) = (false, alloc::vec![3]);
    let mut silent = h("Elder", "Town", "x");
    silent.lines.clear();
    let out = merge(alloc::vec![h("Elder", "Town", "x"), silent, again, h("Elder", "Hill", "x"), h("Elder", "Town", "y"), h("Smith", "Town", "x")]);
    assert_eq!(out.len(), 4);
    assert_eq!((out[0].inferred, out[0].opens.as_slice()), (false, &[3][..]));
}

#[test]
fn marks_of_quests() {
    assert_eq!((left_mark(0, 76), left_mark(75, 76), left_mark(99, 100)), (Some(100), Some(175), Some(199)));
    assert_eq!((left_mark(76, 76), left_mark(-1, 76), left_mark(5, 101)), (None, None, None));
}
