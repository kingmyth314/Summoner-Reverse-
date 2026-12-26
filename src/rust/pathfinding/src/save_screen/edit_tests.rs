//! The save editor's screen played by keys and clicks, as a player does, with the made-up save of save_edit/tests.rs.
use super::*;
use crate::save_edit::{name_hash, tests as made};

const FITS: usize = 14;

fn editor() -> Editor {
    let names = Names { levels: vec![b"Wolong Village".to_vec()], items: vec![(name_hash(b"Wand"), b"Stab#Zauberstab \xfc".to_vec())] };
    Editor::new(Document::open(made::save(), made::tables()).unwrap(), names, b"summoner3.sav")
}
fn key_(e: &mut Editor, k: i32) -> Option<Do> {
    let d = e.event(Ev::Key(k, false), FITS, false);
    e.scroll(FITS);
    d
}
fn keys(e: &mut Editor, ks: &[i32]) {
    for k in ks {
        assert_eq!(key_(e, *k), None);
    }
}
fn write(e: &mut Editor, t: &str) {
    for c in t.bytes() {
        assert_eq!(e.event(Ev::Char(c), FITS, false), None);
    }
}
fn names(e: &Editor) -> Vec<String> {
    e.rows().into_iter().map(|r| e.name(r)).collect()
}
/// By keys to the row with this name.
fn to(e: &mut Editor, name: &str) {
    for _ in 0..60 {
        if e.row().is_some_and(|r| e.name(r) == name) {
            return;
        }
        keys(e, &[key::DOWN]);
    }
    panic!("no row {name} in {:?}", names(e));
}
fn now(e: &Editor) -> String {
    e.shown(e.row().unwrap())
}
fn asks(e: &Editor) -> String {
    e.asking().map_or(String::new(), |d| d.text())
}
fn layout(e: &Editor) -> Layout {
    Layout::new(1366, 768, 24, &TAB_SHARES, e.buttons().len())
}
fn click(e: &mut Editor, name: &str, place: f64) -> Option<Do> {
    let l = layout(e);
    let i = names(e).iter().position(|n| n == name).unwrap() - e.list().first;
    let c = l.control(i);
    e.mouse(&l, (c.x + (c.w as f64 * place) as i32, c.y + 2), true, 0)
}
fn click_button(e: &mut Editor, b: usize) -> Option<Do> {
    let l = layout(e);
    e.mouse(&l, (l.buttons[b].x + 5, l.buttons[b].y + 5), true, 0)
}

#[test]
fn gold_typed_and_saved_as_new() {
    let mut e = editor();
    assert_eq!((e.title().as_str(), names(&e)[0].as_str()), ("Edit a copy of summoner3.sav", "Description"));
    assert_eq!(click_button(&mut e, 0), None);
    assert!(e.help().1 && e.help().0.contains("nothing to save") && e.asking().is_none());
    to(&mut e, "Party gold");
    write(&mut e, "5000");
    assert_eq!(e.entry(1).unwrap(), "5000_");
    keys(&mut e, &[key::ENTER]);
    assert_eq!((now(&e).as_str(), e.under().0.as_str()), ("5000", "Before: 100. 1 change for a new save."));
    keys(&mut e, &[key::ENTER]);
    write(&mut e, "12x");
    keys(&mut e, &[key::ENTER]); // refused: the field stays, and says why
    assert!(e.help().1 && e.entry(1).is_some() && e.sound == Some(SOUND_NO));
    keys(&mut e, &[key::ESC, key::RIGHT]);
    assert_eq!(now(&e), "5001");
    assert_eq!(e.event(Ev::Key(key::LEFT, true), FITS, true), None); // held, with Shift: ten at a time
    assert_eq!(now(&e), "4991");

    // Cancel asks first
    assert_eq!(click_button(&mut e, 2), None);
    assert!(asks(&e).contains("1 change without a new save"));
    keys(&mut e, &[key::ENTER]); // Go back has the focus
    assert_eq!(click_button(&mut e, 0), None);
    assert!(e.tab == CHANGES && asks(&e).contains("1 change") && asks(&e).contains("summoner3.sav stays"));
    assert_eq!((names(&e), e.shown(e.rows()[0]).as_str()), (vec!["Party gold".to_string()], "100 -> 4991"));
    assert_eq!(key_(&mut e, key::ENTER), Some(Do::Save));

    // full; not writable; written
    let mut wrote = Vec::new();
    e.save(32, &mut |_| panic!("the folder is full"));
    assert!(asks(&e).contains("full: 32 saves") && asks(&e).contains("still here"));
    assert_eq!(key_(&mut e, key::ENTER), None);
    e.save(31, &mut |_| Err(b"cannot create the output (error 5)".to_vec()));
    assert!(asks(&e).contains("error 5") && key_(&mut e, key::ENTER).is_none() && e.changes() == 1);
    e.save(31, &mut |b| {
        wrote = b.to_vec();
        Ok(b"summoner4.sav".to_vec())
    });
    assert!(asks(&e).contains("summoner4.sav"));
    assert_eq!(key_(&mut e, key::ENTER), Some(Do::Saved));
    let new = Document::open(wrote, made::tables()).unwrap();
    assert_eq!((new.changed_fields().len(), new.field(At::Gold).unwrap().value), (0, b"4991".to_vec()));
    assert_eq!(e.document().save().bytes(), made::save());
}

#[test]
fn description_keeps_its_text() {
    let mut e = editor();
    keys(&mut e, &[key::ENTER]);
    write(&mut e, " 2nd");
    keys(&mut e, &[key::ENTER]);
    assert_eq!(now(&e), "Here 2nd");
    write(&mut e, "7"); // a digit does not begin a new description
    assert_eq!(e.entry(0), None);
    keys(&mut e, &[key::DELETE]);
    assert_eq!((now(&e).as_str(), e.changes()), ("Here", 0));
}

#[test]
fn items_added_counted_taken_out() {
    let mut e = editor();
    keys(&mut e, &[key::TAB, key::TAB, key::TAB]);
    assert_eq!(names(&e), ["Another item", "The party's things", "Apple", "Zauberstab \u{fc}"]);
    keys(&mut e, &[key::ENTER]);
    assert_eq!((e.title().as_str(), names(&e).len(), e.buttons().len()), ("Which item?", 3, 2));
    write(&mut e, "dd=");
    assert_eq!((e.title().as_str(), names(&e)), ("Which item? dd=_", vec!["Odd=2".to_string()]));
    write(&mut e, "q");
    assert!(names(&e).is_empty() && e.help().1);
    keys(&mut e, &[key::ENTER, key::BACKSPACE, key::ENTER]);
    // it is in the list with one, and waits for the number
    assert_eq!((names(&e).len(), now(&e).as_str(), e.entry(e.list().at).unwrap().as_str()), (5, "1", "1_"));
    write(&mut e, "7");
    keys(&mut e, &[key::ENTER]);
    assert_eq!(now(&e), "7");
    // a wand has 20 charges: a second one is refused
    keys(&mut e, &[key::HOME, key::ENTER]);
    write(&mut e, "zaub");
    keys(&mut e, &[key::ENTER]);
    assert!(e.help().1 && e.help().0.contains("does not stack") && now(&e) == "1" && e.changes() == 1);
    // taken out, it stays in its place and can come back
    let at = e.list().at;
    keys(&mut e, &[key::DELETE]);
    assert_eq!((now(&e).as_str(), e.list().at, e.changes()), ("0", at, 2));
    keys(&mut e, &[key::DELETE]);
    assert_eq!((now(&e).as_str(), e.changes()), ("1", 1));
    // an added one is gone altogether
    to(&mut e, "Odd=2");
    keys(&mut e, &[key::DELETE]);
    assert_eq!((names(&e).len(), e.changes()), (4, 0));
    // Esc leaves the chooser, not the screen
    keys(&mut e, &[key::HOME, key::ENTER, key::ESC]);
    assert!(e.buttons() == BUTTONS);
}

#[test]
fn story_flags_warn_first() {
    let mut e = editor();
    keys(&mut e, &[key::TAB, key::TAB, key::TAB, key::TAB]);
    assert_eq!(names(&e)[2..], ["met_bob", "done"]);
    assert_eq!(e.shown(Row::Level), "Wolong Village (Wolong)");
    assert!(e.help().1);
    to(&mut e, "done");
    assert!(e.help().1 && now(&e) == "Not set");
    keys(&mut e, &[key::ENTER]);
    assert!(asks(&e).contains("Change it?") && e.changes() == 0);
    keys(&mut e, &[key::ENTER]); // Go back
    assert_eq!(now(&e), "Not set");
    keys(&mut e, &[key::SPACE, key::LEFT, key::ENTER]);
    assert_eq!((now(&e).as_str(), e.changes(), e.faulty(e.row().unwrap())), ("Set", 1, true));
    to(&mut e, "met_bob");
    keys(&mut e, &[key::RIGHT]); // asked once only
    assert_eq!((now(&e).as_str(), asks(&e).as_str()), ("Not set", ""));
    // the chooser of levels, by a click in the middle of the row
    click(&mut e, "Level", 0.5);
    assert_eq!(names(&e), ["Wolong Village (Wolong)"]);
    keys(&mut e, &[key::ENTER, key::TAB]);
    assert_eq!(names(&e), ["met_bob", "done"]);
    assert_eq!(now(&e), "Set -> Not set");
    keys(&mut e, &[key::DOWN, key::ENTER]); // goes to the flag
    assert_eq!((e.tab, e.name(e.row().unwrap()).as_str()), (STORY, "done"));
    keys(&mut e, &[key::TAB, key::DELETE, key::DELETE]);
    assert_eq!((names(&e)[0].as_str(), e.changes()), ("Nothing is changed yet.", 0));
}

#[test]
fn a_member_and_undo() {
    let mut e = editor();
    keys(&mut e, &[key::TAB]);
    assert_eq!((now(&e).as_str(), names(&e)[1].as_str()), ("Joseph", "Level"));
    to(&mut e, "HP");
    write(&mut e, "12.5");
    keys(&mut e, &[key::ENTER, key::TAB, key::DOWN]);
    assert_eq!(names(&e)[1..].len(), 36);
    write(&mut e, "15");
    keys(&mut e, &[key::ENTER]);
    assert_eq!((now(&e).as_str(), e.changes()), ("15  (1.5)", 2));
    write(&mut e, "256");
    keys(&mut e, &[key::ENTER]);
    assert!(e.help().1);
    // a click elsewhere ends the field as Enter does: refused, so nothing else happens
    assert!(click_button(&mut e, 1).is_none() && e.asking().is_none());
    keys(&mut e, &[key::ESC]);
    click_button(&mut e, 1);
    assert!(asks(&e).contains("(2)"));
    assert_eq!(e.clicked(0), None);
    assert_eq!((e.changes(), click_button(&mut e, 2)), (0, Some(Do::Close)));
}

#[test]
fn every_row_can_be_shown_and_clicked() {
    let mut e = editor();
    for tab in 0..TABS.len() {
        let l = layout(&e);
        e.mouse(&l, (l.tabs[tab].x + 3, l.tabs[tab].y + 3), true, 0);
        assert_eq!(e.tab, tab);
        for i in 0..e.rows().len() {
            let r = e.rows()[i];
            assert!(!e.name(r).is_empty() && e.buttons() == BUTTONS);
            for place in [0.01, 0.5, 0.99] {
                if let Some(r) = e.rows().get(i).copied().filter(|r| !matches!(r, Row::Head(_))) {
                    let name = e.name(r);
                    if names(&e).iter().position(|n| *n == name) == Some(i) && i < layout(&e).rows {
                        click(&mut e, &name, place);
                    }
                }
                e.ask = None;
                e.field = None;
                e.chooser = None;
                e.tab = tab;
            }
        }
        e.mouse(&layout(&e), (0, 0), false, 3);
        e.mouse(&layout(&e), (0, 0), false, -3);
    }
    let (names, values, helps) = e.all_texts();
    assert!(names.len() > 40 && values.len() > 40 && helps.iter().all(|h| h.is_ascii()));
}

#[test]
fn a_list_of_other_items() {
    let older = |h| if h == 7 { 70 } else { h };
    assert!(same_items(&[1, 2, 3], &[1, 2, 3], older) && same_items(&[1, 7], &[1, 70], older));
    for other in [&[1, 2][..], &[1, 2, 3, 4], &[2, 1, 3], &[1, 2, 9], &[]] {
        assert!(!same_items(other, &[1, 2, 3], older));
    }
}
