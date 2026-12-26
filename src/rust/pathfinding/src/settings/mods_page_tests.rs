use super::*;
use crate::mods::Info;
use alloc::vec;

fn entry(folder: &str, on: bool, files: &[&str]) -> (Entry, Vec<Vec<u8>>) {
    let info = Info { name: format!("The {folder}"), author: "Somebody".into(), version: "1.2".into(), text: "What it does.".into() };
    (Entry { folder: folder.into(), info, on, fault: None, notes: Vec::new(), files: files.len() }, files.iter().map(|f| f.as_bytes().to_vec()).collect())
}
fn list() -> ModList {
    ModList::new(vec![entry("a", true, &["x.tbl", "y.tbl"]), entry("b", true, &["x.tbl"]), entry("c", false, &["y.tbl", "x.tbl"])], None)
}
fn shared(m: &ModList) -> Vec<(String, String)> {
    m.rows().into_iter().filter(|r| matches!(r, Row::Shared(_))).map(|r| (m.name(r), m.text(r))).collect()
}

#[test]
fn choosing_and_moving() {
    let mut m = list();
    assert!(!m.changed() && m.active() == ["a", "b"]);
    assert_eq!(shared(&m), [("x.tbl".into(), "from The b".into())]);
    // a mod turned on stays where it stands, and wins over those above it
    assert_eq!(m.toggle(2, true), Ok(String::new()));
    assert!(m.changed() && m.active() == ["a", "b", "c"] && m.row_changed(2) && !m.row_changed(0));
    assert_eq!(shared(&m), [("x.tbl".into(), "from The c".into()), ("y.tbl".into(), "from The c".into())]);
    // up to the top, and no farther
    assert_eq!((m.shift(2, -1), m.shift(1, -1), m.shift(0, -1), m.shift(2, 1)), (Some(1), Some(0), None, None));
    assert_eq!(m.active(), ["c", "a", "b"]);
    assert_eq!(shared(&m), [("x.tbl".into(), "from The b".into()), ("y.tbl".into(), "from The a".into())]);
    assert!([0, 1, 2].iter().all(|&i| m.row_changed(i)));
    m.accept();
    assert!(!m.changed() && !m.row_changed(0));
    // over a mod that is off nothing changes for the game
    m.toggle(1, true).unwrap();
    m.accept();
    assert_eq!((m.shift(0, 1), m.changed()), (Some(1), false));
    assert_eq!(m.active(), ["c", "b"]);
    // and back again is no change
    m.shift(1, 1);
    assert!(m.changed());
    m.shift(2, -1);
    assert!(!m.changed());
}

#[test]
fn what_it_says() {
    let mut l = vec![entry("a", true, &["x.tbl"]), entry("b", true, &[]), entry("c", false, &["x.tbl"])];
    l[1].0.fault = Some("bad.vpp is empty.".into());
    let mut m = ModList::new(l, None);
    assert_eq!(m.help(Row::Mod(0), true), "The a 1.2 by Somebody (folder a, 1 file)\nWhat it does.");
    assert!(m.help(Row::Mod(0), false).contains("Mods are off as a whole") && !m.help(Row::Mod(2), false).contains("as a whole"));
    assert_eq!(m.help(Row::Mod(1), true), "This mod is left out. bad.vpp is empty.\nThe b 1.2 by Somebody (folder b)\nWhat it does.");
    assert_eq!((m.text(Row::Mod(0)), m.text(Row::Mod(1)), m.left_out(Row::Mod(1)), m.left_out(Row::Mod(0))), ("1.2 by Somebody".into(), "Left out".into(), true, false));
    m.toggle(1, true).unwrap();
    assert!(m.toggle(1, true).unwrap_err().contains("bad.vpp") && m.is_on(1));
    m.toggle(2, true).unwrap();
    assert!(m.help(Row::Mod(0), true).contains("Files that other mods have too: 1. This mod wins with none of them.") && m.help(Row::Mod(2), true).contains("with all of them"));
    assert!(m.help(Row::Shared(0), true).starts_with("In \"The a\", \"The c\". The game takes the file of the lowest one, \"The c\"."));
    assert!(ModList::new(vec![entry("a", true, &["x"])], Some("Why.")).help(Row::Mod(0), true).contains("\nWhy.\n"));
    assert_eq!(plain("Größe “é” – 日\u{7}"), "Grosse \"e\" - ??");
}

#[test]
fn none_many_and_too_many() {
    let m = ModList::new(Vec::new(), None);
    assert!(matches!(m.rows()[..], [Row::Head(_), Row::NoMods]) && !m.changed() && m.help(Row::NoMods, true).contains("folder named mods"));
    let names: Vec<String> = (0..300).map(|i| format!("f{i:03}.tga")).collect();
    let files: Vec<&str> = names.iter().map(|s| &s[..]).collect();
    let mut m = ModList::new((0..101).map(|i| entry(&format!("m{i}"), i < 100, if i < 2 { &files } else { &[] })).collect(), None);
    assert_eq!(m.toggle(100, true), Err("At most 100 mods can be on.".into()));
    assert!(!m.is_on(100) && !m.changed());
    let r = m.rows();
    assert_eq!((r.len(), m.name(r[r.len() - 1])), (1 + 101 + 1 + 201, "100 more files".into()));
    for r in r {
        m.name(r);
        m.text(r);
        m.help(r, true);
    }
}
