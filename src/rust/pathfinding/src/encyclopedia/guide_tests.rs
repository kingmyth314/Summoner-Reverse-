//! All texts here are invented; only names are the game's, where the code looks for them.
use super::*;
use super::super::hints;

fn heard(who: &str, level: i32, place: &str, topic: &str, text: &str) -> Heard {
    Heard {
        who: who.split('#').next().unwrap().into(), who_key: who.into(), level, place: place.into(), script: "invented".into(), topic: format!("\"{topic}\""), question: format!("\"{topic}\""),
        lines: vec![Line { who: String::new(), text: text.into() }], opens: Vec::new(), closes: Vec::new(), inferred: false,
    }
}
fn quest(id: i32, name: &str, main: bool, state: QuestState, text: &str) -> Quest {
    Quest { id, name: name.into(), main, state, text: text.into(), stage: 0, reached: 0 }
}
fn find<'a>(e: &'a [Entry], key: &str) -> &'a Entry {
    e.iter().find(|e| e.key == key).unwrap_or_else(|| panic!("no entry {key}"))
}
fn has(e: &[Entry], key: &str) -> bool {
    e.iter().any(|e| e.key == key)
}
/// Everything an entry shows except its hints.
fn shown(e: &Entry) -> String {
    let mut s = format!("{}\n{}\n", e.title, e.note);
    for p in &e.body {
        match p {
            Para::Heading(t) | Para::Text(t) | Para::Note(t) | Para::Link(_, t) => s += t,
            Para::Said { who, place, question, text } => s += &format!("{who}\n{place}\n{question}\n{text}"),
        }
        s.push('\n');
    }
    s
}
fn town() -> Book {
    let mut wall = heard("Orvil", 1, "North Gate#Act 2", "The wall?", "\"The wall of Masad has a hole. Ask the baker. Nobody knows who made it.\"");
    wall.opens.push(100);
    let mut end = heard("Orvil", 1, "North Gate#Act 2", "It is closed.", "\"Good work.\"");
    end.closes.push(101);
    Book {
        heard: vec![
            heard("Orvil", 1, "North Gate#Act 2", "Hail", "\"Good day.\""),
            wall,
            end,
            heard("Farmer#npc3", 1, "North Gate#Act 2", "Hail", "\"It rains.\""),
            heard("Farmer#npc4", 1, "North Gate#Act 2", "Hail", "\"It rains again.\""),
            heard("Palace Guard", 2, "Random Enc. -- Meadow", "Hail", "\"Move on.\""),
            heard("Old Hermit", 2, "Random Enc. -- Meadow", "Masad?", "\"Far from here.\""),
            heard("Old Hermit", 2, "Random Enc. -- Meadow", "Far?", "\"Very far.\""),
        ],
        quests: vec![quest(100, "The Hole", false, QuestState::Open, "Find the hole at the North Gate."), quest(101, "The Door", false, QuestState::Done, "Close the door.")],
        places: vec![Place { level: 1, name: "North Gate#Act 2".into() }, Place { level: 2, name: "Random Enc. -- Meadow".into() }, Place { level: 3, name: "World Map".into() }],
        here: 1,
        ..Book::default()
    }
}

#[test]
fn nothing_known_nothing_shown() {
    assert!(entries(&Book::default()).is_empty());
}
#[test]
fn links_lead_to_the_entry_they_name() {
    for b in [sample(), town()] {
        let e = entries(&b);
        let mut links = 0;
        for x in &e {
            for p in &x.body {
                if let Para::Link(to, text) = p {
                    assert_eq!(&e[*to].title, text);
                    assert_ne!(e[*to].key, x.key, "a link to itself");
                    links += 1;
                }
            }
        }
        assert!(links > 3);
        assert!(e.windows(2).all(|w| w[0].part <= w[1].part));
        let mut keys: Vec<_> = e.iter().map(|e| &e.key).collect();
        keys.sort();
        assert!(keys.windows(2).all(|w| w[0] != w[1]), "a key twice");
    }
}
/// Every word with a capital that an entry shows is in the book, or one of our own few.
#[test]
fn nothing_is_named_that_the_book_does_not_hold() {
    let b = town();
    let mut known = String::from("Quests Heard Settled What Others See Speaks Also Open People Voices On One This Nobody Where The ");
    for h in &b.heard {
        known += &format!("{} {} {} {} ", h.who, h.place, h.question, h.lines[0].text);
    }
    for q in &b.quests {
        known += &format!("{} {} ", q.name, q.text);
    }
    for p in &b.places {
        known += &format!("{} ", p.name);
    }
    let known: BTreeSet<&str> = known.split(|c: char| !c.is_alphanumeric()).collect();
    for e in entries(&b) {
        for w in shown(&e).split(|c: char| !c.is_alphanumeric()) {
            assert!(!w.starts_with(|c: char| c.is_uppercase()) || known.contains(w), "{w} in {}", e.key);
        }
    }
}
#[test]
fn marks_of_the_tables_do_not_show() {
    for e in entries(&town()) {
        let s = shown(&e);
        assert!(!s.contains('#') && !s.contains(" -- ") && !s.contains("Hail"), "{}", e.key);
    }
}
#[test]
fn who_only_greets_stands_with_the_voices() {
    let e = entries(&town());
    let v = find(&e, "voices:North Gate");
    assert!(shown(v).contains("It rains.") && shown(v).contains("It rains again."));
    assert!(!has(&e, "who:Farmer@North Gate"));
    // no name of his own, but something to say
    assert!(has(&e, "who:Old Hermit@On the road: Meadow"));
    let at = |k: &str| e.iter().position(|e| e.key == k).unwrap();
    assert!(at("who:Orvil") < at("voices:North Gate"));
}
#[test]
fn the_same_line_in_two_versions_of_a_place_shows_once() {
    let mut b = town();
    b.heard.push(heard("Orvil", 7, "North Gate#Act 4", "Hail", "\"Good day.\""));
    let e = entries(&b);
    assert_eq!(shown(find(&e, "who:Orvil")).matches("Good day.").count(), 1);
}
#[test]
fn a_quest_knows_who_gave_it_and_who_ended_it() {
    let e = entries(&town());
    let open = shown(find(&e, "quest:100"));
    assert!(open.contains("Heard of it from\nOrvil") && open.contains("The wall of Masad") && !open.contains("Settled with"));
    let done = find(&e, "quest:101");
    assert!(done.note == "finished" && shown(done).contains("Settled with\nOrvil") && done.hints.is_empty());
    assert!(shown(find(&e, "place:North Gate")).contains("Open quests\nThe Hole"));
}
#[test]
fn a_subject_gathers_every_teller() {
    let e = entries(&town());
    let m = find(&e, "lore:masad");
    let s = shown(m);
    assert!(m.title == "Masad" && s.contains("Orvil") && s.contains("Old Hermit"));
    assert!(e.iter().filter(|e| e.part == Part::Lore).count() == 1);
}
/// "the Order" says which order only by its place: alone it is no entry.
#[test]
fn a_name_that_needs_its_place_makes_no_entry() {
    let mut b = Book { heard: vec![heard("Orvil", 1, "Hill", "Who?", "\"I serve the Order.\"")], ..Book::default() };
    b.heard[0].script = "ionaext".into();
    assert!(!has(&entries(&b), "lore:order-iona"));
    b.heard.push(heard("Orvil", 1, "Hill", "Which?", "\"The Order of Iona.\""));
    let e = entries(&b);
    assert_eq!(find(&e, "lore:order-iona").title, "Order of Iona");
    assert!(shown(find(&e, "lore:order-iona")).contains("I serve the Order."));
}
/// The title is a name that was heard, not the best one of the list.
#[test]
fn a_title_gives_no_other_name_away() {
    let b = Book { heard: vec![heard("Orvil", 1, "Hill", "Who?", "\"The Usurper rules.\"")], ..Book::default() };
    let e = entries(&b);
    assert_eq!(find(&e, "lore:murod").title, "The Usurper");
}
#[test]
fn an_excerpt_keeps_whole_sentences() {
    let t = "One is here. \"Two is there!\" Three is gone. Four.";
    assert_eq!(excerpt(t, &[14]), "... \"Two is there!\" ...");
    assert_eq!(excerpt(t, &[0, 45]), "One is here. ... Four.");
    assert_eq!(excerpt("No end", &[3]), "No end");
}
#[test]
fn where_next_follows_the_main_story() {
    let mut b = town();
    assert!(!has(&entries(&b), "next"));
    b.quests.push(quest(6, "Late", true, QuestState::Open, "Wait."));
    b.quests.push(quest(2, "Soon", true, QuestState::Open, "Go."));
    b.flags.push("talked_to_yago");
    let e = entries(&b);
    assert!(e[0].key == "next" && e[0].note == "Soon" && e[0].hints == hints::steps(&b, 2) && !e[0].hints.is_empty());
    let s = shown(&e[0]);
    assert!(s.contains("Go.") && s.contains("Late") && s.contains("Open in North Gate\nThe Hole"));
    // the story has passed the journal's text: it stays with its quest only
    b.quests.last_mut().unwrap().reached = 2;
    let e = entries(&b);
    assert!(!shown(&e[0]).contains("Go.") && shown(find(&e, "quest:2")).contains("Go."));
}
#[test]
fn where_next_without_an_open_quest_names_none() {
    let mut b = town();
    b.quests.push(quest(10, "Over", true, QuestState::Done, "Gone."));
    b.flags.push("got_ring_of_jade");
    let e = entries(&b);
    assert!(e[0].key == "next" && e[0].note.is_empty() && !e[0].hints.is_empty() && !e[0].body.is_empty() && !shown(&e[0]).contains("Over"));
}
#[test]
fn a_page_links_to_an_entry_once() {
    let mut b = town();
    // open here, part of the main story, and what leads: three reasons for one link
    b.quests.push(quest(2, "Soon", true, QuestState::Open, "Go to the North Gate."));
    b.quests.push(quest(6, "Late", true, QuestState::Open, "Wait at the North Gate."));
    b.flags.push("talked_to_yago");
    let e = entries(&b);
    for x in &e {
        let mut to: Vec<usize> = x.body.iter().filter_map(|p| if let Para::Link(t, _) = p { Some(*t) } else { None }).collect();
        let n = to.len();
        to.sort();
        to.dedup();
        assert_eq!(to.len(), n, "{}", x.key);
        let heads = |p: &Para| matches!(p, Para::Heading(_));
        assert!(!x.body.windows(2).any(|w| heads(&w[0]) && (heads(&w[1]) || matches!(w[1], Para::Note(_)))) && !x.body.last().is_some_and(heads), "{}: an empty heading", x.key);
    }
    let mut body = vec![Para::Heading("A".into()), Para::Link(1, "x".into()), Para::Heading("B".into()), Para::Link(1, "x".into()), Para::Heading("C".into()), Para::Link(2, "y".into()), Para::Heading("D".into()), Para::Link(1, "x".into()), Para::Note("N".into()), Para::Heading("E".into()), Para::Link(2, "y".into())];
    once(&mut body);
    assert_eq!(body, [Para::Heading("A".into()), Para::Link(1, "x".into()), Para::Heading("C".into()), Para::Link(2, "y".into()), Para::Note("N".into())]);
}
#[test]
fn the_roles_are_sorted() {
    assert!(ROLES.windows(2).all(|w| w[0] < w[1]));
    assert!(nameless("Palace Guard") && nameless("Old Woman") && !nameless("Brother Ovaard") && !nameless("Orvil"));
}
