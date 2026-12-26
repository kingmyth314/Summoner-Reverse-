//! Tests of the battle setup's model: played by keys and by clicks, as a player does, with a folder of their own.
extern crate std;
use super::*;
use crate::settings::game_page_layout::field;

const FITS: usize = 14;

struct Temp(std::path::PathBuf);
impl Temp {
    fn new(name: &str) -> Temp {
        Temp(std::env::temp_dir().join(format!("summoner-setup-test-{name}-{}", std::process::id())))
    }
    fn editor(&self) -> Editor {
        Editor::new(Folder::at(&format!("{}\\", self.0.display())))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        // the files made here, by name, then the folder when it is empty
        for f in std::fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(f.path());
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

fn press(e: &mut Editor, k: i32) -> Option<Do> {
    e.event(Ev::Key(k, false), FITS, false)
}
fn keys(e: &mut Editor, k: &[i32]) {
    for &k in k {
        assert_eq!(press(e, k), None);
        e.scroll(FITS);
    }
}
fn write(e: &mut Editor, t: &str) {
    for c in t.bytes() {
        assert_eq!(e.event(Ev::Char(c), FITS, false), None);
    }
}
/// Goes to a row of the open tab.
fn to(e: &mut Editor, f: impl Fn(&Row) -> bool) {
    let i = e.rows().iter().position(f).expect("the row is there");
    e.list_mut().at = i;
    e.scroll(FITS);
}
fn named(e: &Editor, name: &str) -> Row {
    *e.rows().iter().find(|r| e.name(**r) == name).expect("a row of that name")
}
fn question(e: &Editor) -> String {
    e.asking().map_or(String::new(), |d| d.text())
}
fn click(e: &mut Editor, x: i32, y: i32) -> Option<Do> {
    let l = Layout::new(1366, 768, 24, &TAB_SHARES, e.buttons().len());
    e.mouse(&l, (x, y), true, true, 0)
}
fn click_row(e: &mut Editor, r: Row, place: f64) -> Option<Do> {
    to(e, |x| *x == r);
    let l = Layout::new(1366, 768, 24, &TAB_SHARES, e.buttons().len());
    let c = l.control(e.list().at - e.list().first);
    click(e, c.x + (c.w as f64 * place) as i32, c.y + 4)
}

#[test]
fn the_first_battle_is_on_the_table() {
    let t = Temp::new("first");
    let mut e = t.editor();
    assert_eq!((e.setup.clone(), e.changed(), e.tab), (built_in()[0].1.clone(), false, 0));
    assert!(e.marked(e.rows()[1]) && !e.totals().1);
    assert!(e.help().0.ends_with("Enter or another click begins it."), "{}", e.help().0);
    assert_eq!(press(&mut e, key::ENTER), Some(Do::Start));
    // the next one is taken first, then begun
    keys(&mut e, &[key::DOWN, key::ENTER]);
    assert_eq!(e.setup, built_in()[1].1);
    assert_eq!((press(&mut e, key::ENTER), press(&mut e, key::ESC)), (Some(Do::Start), Some(Do::Back)));
}

#[test]
fn a_battle_put_together_by_keys() {
    let t = Temp::new("keys");
    let mut e = t.editor();
    to(&mut e, |r| *r == Row::New);
    keys(&mut e, &[key::ENTER]);
    assert_eq!((e.tab, e.totals().1), (1, true));
    assert!(e.totals().0.starts_with("There is no enemy."));
    // Hills, Jekhar, level 12 typed, Rosalind comes along
    keys(&mut e, &[key::RIGHT, key::DOWN, key::RIGHT, key::DOWN]);
    write(&mut e, "12");
    keys(&mut e, &[key::ENTER]);
    let rosalind = Row::Companion(Hero::Rosalind);
    to(&mut e, |r| *r == rosalind);
    keys(&mut e, &[key::SPACE]);
    assert_eq!((e.setup.level.as_str(), e.setup.hero, e.setup.hero_level, e.setup.companions.clone()), (PLACES[1].level, Hero::Jekhar, 12, vec![Hero::Rosalind]));
    // whom the player leads is no companion: the last leader takes that place
    to(&mut e, |r| *r == Row::Hero);
    keys(&mut e, &[key::LEFT, key::LEFT]);
    assert_eq!((e.setup.hero, e.setup.companions.clone()), (Hero::Rosalind, vec![Hero::Joseph]));
    // an enemy group by search, its number by arrows, its level refused and typed again
    keys(&mut e, &[key::TAB, key::TAB, key::ENTER]);
    assert!(e.choosing() && e.setup.enemies.len() == 1);
    write(&mut e, "bone m");
    assert_eq!((e.rows().len(), e.title().as_str()), (2, "Choose a fighter: bone m_"));
    keys(&mut e, &[key::ENTER, key::RIGHT, key::RIGHT, key::DOWN]);
    write(&mut e, "99");
    keys(&mut e, &[key::ENTER]);
    assert_eq!(e.help(), ("A whole number from 1 to 30.".into(), true));
    write(&mut e, "7");
    keys(&mut e, &[key::ENTER]);
    assert_eq!(e.setup.enemies, vec![Group { kind: "Bone Mage".into(), count: 7, level: 7 }]);
    assert!(!e.totals().1);
    // the next group begins like the last one; Esc takes it away again
    keys(&mut e, &[key::DOWN, key::ENTER]);
    assert_eq!(e.setup.enemies.len(), 2);
    keys(&mut e, &[key::ESC]);
    assert!(e.setup.enemies.len() == 1 && !e.choosing());
    // Delete takes a group away
    to(&mut e, |r| *r == Row::Group(0, What::Level));
    keys(&mut e, &[key::DELETE]);
    assert_eq!((e.setup.enemies.len(), e.rows(), e.list().at), (0, vec![Row::AddGroup], 0));
    // Start says what is missing
    keys(&mut e, &[key::DOWN, key::ENTER]);
    assert_eq!(e.help(), ("There is no enemy.".into(), true));
}

#[test]
fn a_battle_put_together_by_clicks() {
    let t = Temp::new("clicks");
    let mut e = t.editor();
    e.take(Setup { companions: vec![Hero::Flece], ..built_in()[1].1.clone() });
    let l = Layout::new(1366, 768, 24, &TAB_SHARES, 4);
    let mid = |r: crate::settings::game_page_layout::Rect| (r.x + r.w / 2, r.y + r.h / 2);
    let tab = mid(l.tabs[1]);
    click(&mut e, tab.0, tab.1);
    click_row(&mut e, Row::Place, 0.99);
    click_row(&mut e, Row::Hero, 0.01);
    assert_eq!((e.setup.level.as_str(), e.setup.hero, e.setup.companions.clone()), (PLACES[1].level, Hero::Rosalind, vec![Hero::Flece]));
    click_row(&mut e, Row::Companion(Hero::Flece), 0.02);
    assert!(e.setup.companions.is_empty());
    // the slider follows the mouse until the button is let go, also outside its row
    click_row(&mut e, Row::HeroLevel, 0.0);
    assert_eq!(e.setup.hero_level, 1);
    let b = l.bar(2);
    e.mouse(&l, (b.x + b.w + 500, 5), false, true, 0);
    assert_eq!(e.setup.hero_level, 30);
    e.mouse(&l, (b.x, b.y), false, false, 0);
    assert_eq!(e.setup.hero_level, 30);
    // a click on the number begins a field, a click elsewhere ends it
    click_row(&mut e, Row::HeroLevel, 0.97);
    write(&mut e, "99");
    let start = mid(l.buttons[START]);
    assert_eq!((click(&mut e, start.0, start.1), e.help().1), (None, true)); // the number is wrong: nothing begins
    write(&mut e, "9");
    assert_eq!(click(&mut e, start.0, start.1), Some(Do::Start));
    to(&mut e, |r| *r == Row::HeroLevel);
    assert_eq!((e.setup.hero_level, e.entry(2)), (9, None));
    // the arrows of a group step through the kinds, its middle opens them; a click takes one, the first row takes the group away
    let tab = mid(l.tabs[3]);
    click(&mut e, tab.0, tab.1);
    let kind = Row::Group(0, What::Kind);
    click_row(&mut e, kind, 0.99);
    assert_eq!(e.setup.enemies[0].kind, "Orenian Soldier2");
    click_row(&mut e, kind, 0.5);
    assert!(e.choosing());
    click_row(&mut e, Row::Choice("Golem"), 0.5);
    assert_eq!((e.setup.enemies[0].kind.as_str(), e.choosing()), ("Golem", false));
    let n = e.setup.enemies.len();
    click_row(&mut e, kind, 0.5);
    click_row(&mut e, Row::NoGroup, 0.5);
    assert_eq!((e.setup.enemies.len(), e.choosing()), (n - 1, false));
    // the chooser's own buttons
    click_row(&mut e, kind, 0.5);
    let two = Layout::new(1366, 768, 24, &TAB_SHARES, 2);
    let back = mid(two.buttons[1]);
    click(&mut e, back.0, back.1);
    assert!(!e.choosing());
    // a heading does nothing
    let tab = mid(l.tabs[0]);
    click(&mut e, tab.0, tab.1);
    let head = mid(l.row(0));
    let before = e.list();
    assert_eq!((click(&mut e, head.0, head.1), e.list()), (None, before));
    // the battle was changed: another one asks first
    let r = named(&e, "Night of bones");
    click_row(&mut e, r, 0.5);
    assert!(question(&e).contains("are not saved"));
    e.clicked(1);
    assert!(e.changed());
    click_row(&mut e, r, 0.5);
    e.clicked(0);
    assert_eq!(e.setup, built_in().into_iter().find(|b| b.0 == "night-of-bones").unwrap().1);
    // the wheel in the long list
    let tab = mid(l.tabs[3]);
    click(&mut e, tab.0, tab.1);
    click_row(&mut e, kind, 0.5);
    e.scroll(FITS);
    let was = e.list();
    e.mouse(&two, (0, 0), false, false, 3);
    assert_eq!(e.list(), List { at: was.at + 3, first: was.first + 3 });
}

#[test]
fn saved_replaced_deleted() {
    let t = Temp::new("files");
    let mut e = t.editor();
    let down_to_buttons = |e: &mut Editor| {
        let n = e.rows().len();
        e.list_mut().at = n;
    };
    // the game's own cannot be deleted
    down_to_buttons(&mut e);
    keys(&mut e, &[key::RIGHT, key::RIGHT, key::ENTER]);
    assert!(e.help().1 && e.help().0.contains("comes with the game"));
    // Save as: a name with odd characters gets a plain file
    keys(&mut e, &[key::LEFT, key::ENTER]);
    assert_eq!(e.asking().unwrap().field.as_ref().unwrap().0.text, format!("My {}", built_in()[0].1.name).as_bytes());
    write(&mut e, "What? \"A*fight\" <1>/..\\ 100%");
    keys(&mut e, &[key::ENTER]);
    assert!(e.asking().is_none() && !e.changed(), "{}", question(&e));
    assert_eq!((e.setup.name.as_str(), e.from.clone()), ("What? \"A*fight\" <1>/..\\ 100%", Some(("What_ _A_fight_ _1_____ 100_".into(), false))));
    assert!(t.0.join("What_ _A_fight_ _1_____ 100_.txt").is_file());
    // the same name again asks; no goes back to the name
    keys(&mut e, &[key::ENTER, key::ENTER]);
    assert!(question(&e).contains("already"));
    keys(&mut e, &[key::ESC]);
    assert!(question(&e).ends_with("The name of the battle:"));
    // names that cannot be
    write(&mut e, "a#b");
    keys(&mut e, &[key::ENTER]);
    assert!(question(&e).contains("without a #"));
    keys(&mut e, &[key::DELETE, key::ENTER]);
    assert!(question(&e).contains("needs a name"));
    keys(&mut e, &[key::ESC]);
    assert!(e.asking().is_none());
    assert_eq!((file_of("nul"), file_of("Border-Raid"), file_of("x".repeat(40).as_str()).len()), ("battle nul".into(), "battle Border-Raid".into(), 32));
    // it is in the list of the next start, and Delete asks
    let mut e = t.editor();
    let r = named(&e, "What? \"A*fight\" <1>/..\\ 100%");
    to(&mut e, |x| *x == r);
    keys(&mut e, &[key::ENTER, key::DELETE]);
    assert!(question(&e).contains("cannot be undone"));
    keys(&mut e, &[key::ENTER]); // the focus is on "Go back"
    assert_eq!(e.battles.len(), built_in().len() + 1);
    to(&mut e, |x| *x == r);
    keys(&mut e, &[key::DELETE, key::LEFT, key::ENTER]);
    assert_eq!((e.battles.len(), e.from.clone()), (built_in().len(), None));
    assert!(e.help().0.contains("is deleted") && !e.changed());
}

#[test]
fn a_damaged_file_and_a_full_folder() {
    let t = Temp::new("damaged");
    std::fs::create_dir(&t.0).unwrap();
    std::fs::write(t.0.join("bad.txt"), "enemy = 41 x Golem, level 1").unwrap();
    std::fs::write(t.0.join("noise.txt"), [0u8, 255, 3, 200, 10, 61]).unwrap();
    let mut e = t.editor();
    let bad = named(&e, "bad");
    to(&mut e, |x| *x == bad);
    assert!(e.faulty(bad) && e.shown(bad) == "Damaged" && e.help() == ("bad.txt: The enemy has 41 fighters; at most 40.".into(), true));
    assert!(e.faulty(named(&e, "noise")));
    let before = e.setup.clone();
    keys(&mut e, &[key::ENTER, key::ESC]);
    assert!(t.0.join("bad.txt").is_file() && e.setup == before);
    keys(&mut e, &[key::ENTER, key::LEFT, key::ENTER]);
    assert!(!t.0.join("bad.txt").exists() && !e.changed() && e.from.is_some());
    // 500 files: no new one, but an old one can be written over
    let text = before.write();
    for i in 0..MAX_FILES {
        std::fs::write(t.0.join(format!("f{i:03}.txt")), &text).unwrap();
    }
    e.open();
    assert_eq!(e.battles.len(), built_in().len() + MAX_FILES);
    e.press(SAVE_AS);
    write(&mut e, "one more");
    keys(&mut e, &[key::ENTER]);
    assert!(question(&e).contains("500 battles already") && !t.0.join("one more.txt").exists());
    keys(&mut e, &[key::ENTER]);
    e.press(SAVE_AS);
    write(&mut e, "f007");
    keys(&mut e, &[key::ENTER, key::LEFT, key::ENTER]);
    assert!(e.asking().is_none() && e.from == Some(("f007".into(), false)), "{}", question(&e));
}

#[test]
fn what_cannot_be_written_is_said() {
    // a file where the folder should be
    let t = Temp::new("nofolder");
    std::fs::write(&t.0, "").unwrap();
    let mut e = t.editor();
    e.press(SAVE_AS);
    keys(&mut e, &[key::ENTER]);
    assert!(question(&e).starts_with("Could not write") && question(&e).ends_with("The battle is not saved."), "{}", question(&e));
    keys(&mut e, &[key::ENTER]);
    assert!(e.asking().is_none() && e.from == Some((built_in()[0].0.into(), true)));
    std::fs::remove_file(&t.0).unwrap();
}

#[test]
fn a_fought_battle_comes_back() {
    let t = Temp::new("back");
    let mut e = t.editor();
    // unchanged from the screen: still the same battle
    let same = e.setup.clone();
    e.take(same);
    assert_eq!((e.tab, e.from.clone(), e.changed()), (1, Some((built_in()[0].0.into(), true)), false));
    // begun with changes: they are still unsaved changes
    e.setup.hero_level = 3;
    let s = e.setup.clone();
    e.take(s);
    assert!(e.changed());
    // another one (the agent's), known or not
    e.take(built_in()[2].1.clone());
    assert_eq!((e.from.clone(), e.changed()), (Some((built_in()[2].0.into(), true)), false));
    e.take(Setup { hero_level: 2, ..built_in()[2].1.clone() });
    assert_eq!((e.from.clone(), e.setup.hero_level), (None, 2));
}

#[test]
fn limits_are_shown_while_editing() {
    let t = Temp::new("limits");
    let mut e = t.editor();
    e.take(built_in()[1].1.clone());
    assert_eq!(e.totals().0, format!("Party 3, friends {} of 40, enemies {} of 40, together {} of 100.", number(&e.setup.friends), number(&e.setup.enemies), e.setup.total()));
    e.turn_to(3);
    to(&mut e, |r| *r == Row::Group(0, What::Count));
    write(&mut e, "40");
    keys(&mut e, &[key::ENTER, key::RIGHT]);
    assert_eq!(e.setup.enemies[0].count, 40);
    assert!(e.totals().1 && e.totals().0.starts_with("The enemy has "), "{}", e.totals().0);
    let n = e.rows().len();
    e.list_mut().at = n;
    assert_eq!(press(&mut e, key::ENTER), None);
    assert!(e.help().1);
    e.press(SAVE_AS);
    assert!(e.asking().is_none() && e.help().1);
    // five groups are all there is room for
    e.setup.enemies = vec![Group { kind: "Golem".into(), count: 1, level: 1 }; 5];
    assert!(!e.rows().contains(&Row::AddGroup) && e.rows().len() == 15);
}

#[test]
fn every_kind_is_in_the_chooser_once() {
    let all = choices("");
    let kinds: Vec<_> = all.iter().filter_map(|r| if let Row::Choice(k) = r { Some(*k) } else { None }).collect();
    assert_eq!(kinds, KINDS);
    assert_eq!(all.len(), KINDS.len() + FAMILIES.len());
    assert!(FAMILIES.iter().all(|f| KINDS.contains(&f.1)) && matches!(all[0], Row::Head(_)));
    // a family's name finds the family, a kind's its own, in both spellings
    assert_eq!(choices("the dead").len(), 1 + 12);
    assert_eq!(choices(" SOLDIER 1 ").len(), 4);
    assert_eq!(choices("soldier1"), choices("soldier 1"));
    assert!(choices("xyz").is_empty());
    assert_eq!((kind_shown("Bone Servant2").as_str(), kind_shown("Golem").as_str()), ("Bone Servant 2", "Golem"));
    // nothing found: Enter takes nothing
    let t = Temp::new("chooser");
    let mut e = t.editor();
    e.turn_to(2);
    let n = e.setup.friends.len();
    to(&mut e, |r| *r == Row::AddGroup);
    keys(&mut e, &[key::ENTER]);
    write(&mut e, "xyz");
    keys(&mut e, &[key::ENTER]);
    assert!(e.choosing() && e.help().1);
    keys(&mut e, &[key::BACKSPACE, key::BACKSPACE, key::BACKSPACE, key::TAB]);
    assert!(!e.choosing() && e.tab == 3 && e.setup.friends.len() == n);
}

#[test]
fn a_question_with_a_field_has_room() {
    let l = Layout::new(640, 480, 14, &TAB_SHARES, 4);
    let mut d = Dialog::new("x".into(), &["Save", "Go back"], 0);
    d.field = Some((Field::new(b"x"), 32));
    let (r, b) = l.ask(d.rows(3), 2);
    let f = field(r, b[0], l.fh);
    assert!(f.y >= r.y + l.fh * 4 + l.fh / 2, "the field is under three lines of text");
    assert_eq!(d.click(&l, 3, (b[1].x + 3, b[1].y + 3)), Some(1));
}
