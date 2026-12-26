//! Without game data: the save and the tables are made up here. tools/saveedit-compare.mjs does the rest, with the real ones.
use super::*;
use std::rc::Rc;

const ITEMS_TBL: &[u8] = b"#german\n$Name: \"Falsch\"\n#End\n#english\n$Name: \"Apple\"\n$Name: \"Wand\"\n+Charge Effect: \"fire\" 20 1\n$Name: \"Odd=2\"\n#End\n";
const EVENTS_TBL: &[u8] = b"#english\n$Level: \"Masad\"\n+Flag: \"met_bob\"\n+Flag: \"done\"\n+Int: \"count\"\n#End\n$Quest: \"Find Bob\"\n+Main 1\n+Invalidate: \"done\"\n#End\n";
const LEVEL: usize = 0;

pub(crate) fn tables() -> Rc<Tables> {
    let level = [LEVEL_NAMES[LEVEL].as_bytes(), b".tbl"].concat();
    let events = String::from_utf8(EVENTS_TBL.to_vec()).unwrap().replace("Masad", LEVEL_NAMES[LEVEL]).into_bytes();
    Rc::new(Tables::load(
        &mut |name| match name {
            b"items.tbl" => Some(ITEMS_TBL.to_vec()),
            b"events.tbl" => Some(events.clone()),
            n if n == level => Some(b"#Automap\n$AutomapPC: \"a\" 1 2\n".to_vec()),
            _ => None,
        },
        b"english",
    ))
}

const LIVING_AT: usize = 0x200 + 204 + 513 + 4 + 600 + 8 + 12;

/// Level data, inventory, item types, one party member, one quest byte.
pub(crate) fn save() -> Vec<u8> {
    let w = |n: i32| n.to_le_bytes();
    let mut d = vec![0u8; 0x200];
    d[..4].copy_from_slice(b"SAVg");
    d[4] = 0x27;
    d[0xb0..0xb4].copy_from_slice(b"Here");
    let mut level = vec![0u8; 204 + 513 + 4];
    level[204] = 1; // met_bob
    let mut inv = [&b"INVT"[..], &w(100), &w(2), &name_hash(b"apple").to_le_bytes(), &w(3), &w(0)].concat();
    inv.extend([name_hash(b"Wand").to_le_bytes(), w(1), w(0), w(40)].concat());
    inv.resize(600, 0);
    let types = [&b"ITEM"[..], &w(3), &name_hash(b"Apple").to_le_bytes(), &name_hash(b"Wand").to_le_bytes(), &name_hash(b"Odd=2").to_le_bytes()].concat();
    let mut living = [&b"LENT"[..], &[0; 0x2c], &w(1)].concat();
    let mut member = vec![0u8; 0x188];
    member[..4].copy_from_slice(&name_hash(b"Joseph").to_le_bytes());
    member[4] = 7;
    living.extend(member);
    let quests = [1u8];
    for (i, n) in [(1, level.len()), (4, inv.len()), (3, types.len()), (5, living.len()), (8, 1)] {
        d[0x1b0 + i * 4..][..4].copy_from_slice(&w(n as i32));
    }
    for part in [&level[..], &inv, &types, &living, &quests] {
        d.extend(part);
    }
    assert_eq!(&d[LIVING_AT..][..4], b"LENT");
    d
}

fn changed(a: &[u8], b: &[u8]) -> Vec<usize> {
    assert_eq!(a.len(), b.len());
    (0..a.len()).filter(|i| a[*i] != b[*i]).collect()
}

#[test]
fn a_document_changes_only_what_was_asked() {
    let old = save();
    let mut d = Document::open(old.clone(), tables()).unwrap();
    assert_eq!(d.no_flags_reason(), None);
    assert_eq!(d.members()[0].label, b"Joseph");
    assert_eq!(d.build().unwrap_err().engine, b"there are no changes to save");
    d.set(Field::Gold, b"101").unwrap();
    let new = d.build().unwrap();
    assert_eq!(changed(&old, new.save.bytes()), [0x200 + 204 + 517 + 4]);
    assert_eq!(new.log, [b"gold 100 -> 101".to_vec()]);
    // Back to the old value by hand: nothing to save.
    d.set(Field::Gold, b"100").unwrap();
    assert_eq!(d.changes(), 0);

    let apple = name_hash(b"Apple");
    d.add_item(apple, 2).unwrap();
    d.set(Field::Item(name_hash(b"Odd=2")), b"7").unwrap(); // the count is behind the last "="
    d.set(Field::Stat { member: 0, stat: Stat::Hp }, b"12.5").unwrap();
    d.set(Field::Skill { member: 0, id: 35 }, b"255").unwrap();
    let new = Document::open(d.build().unwrap().save.into_bytes(), tables()).unwrap();
    assert_eq!(new.field(Field::Item(apple)).unwrap().value, b"5");
    assert_eq!(new.field(Field::Item(name_hash(b"Odd=2"))).unwrap().value, b"7");
    assert_eq!(new.field(Field::Stat { member: 0, stat: Stat::Hp }).unwrap().value, b"12.5");
    assert_eq!(new.field(Field::Skill { member: 0, id: 35 }).unwrap().value, b"255");
    assert_eq!(d.save().bytes(), old, "the opened save stays");
}

#[test]
fn a_flag_ends_its_quest() {
    let mut d = Document::open(save(), tables()).unwrap();
    assert!(d.save().quest(0));
    d.set(Field::Flag { level: LEVEL, index: 1 }, b"1").unwrap();
    let new = d.build().unwrap();
    assert!(!new.save.quest(0));
    assert_eq!(new.log.len(), 2);
}

#[test]
fn a_refusal_changes_nothing() {
    let mut d = Document::open(save(), tables()).unwrap();
    let hp = Field::Stat { member: 0, stat: Stat::Hp };
    for (field, text) in [
        (Field::Gold, &b"2147483648"[..]),
        (Field::Gold, b"x"),
        (hp, b""),
        (hp, b"999999999999999999999999999999999999999999999"), // the C engine writes infinity
        (Field::Stat { member: 1, stat: Stat::Hp }, b"1"),
        (Field::Stat { member: 0, stat: Stat::Level }, b"32768"),
        (Field::Skill { member: 0, id: 0 }, b"256"),
        (Field::Skill { member: 0, id: 36 }, b"1"),
        (Field::Item(12345), b"1"),
        (Field::Flag { level: LEVEL, index: 0 }, b"2"),
        (Field::Flag { level: 99, index: 0 }, b"1"),
        (Field::Description, &[b'x'; 256]),
        (Field::Description, b"a\0b"),
    ] {
        let why = d.set(field, text).unwrap_err();
        assert!(!why.engine.is_empty() && !why.plain.is_empty());
        assert_eq!(d.changes(), 0, "{field:?}");
    }
    assert!(d.add_item(name_hash(b"Apple"), i64::MAX).is_err());
    assert_eq!(d.changes(), 0);
}

#[test]
fn sections_do_not_overlap() {
    // The C engine takes this one: the sum is right, but one section is negative.
    let mut d = save();
    let size = |d: &mut [u8], i: usize, add: i32| {
        let at = 0x1b0 + i * 4;
        let n = i32::from_le_bytes(d[at..at + 4].try_into().unwrap()) + add;
        d[at..at + 4].copy_from_slice(&n.to_le_bytes());
    };
    size(&mut d, 6, -40);
    size(&mut d, 7, 40);
    assert!(Save::from_bytes(d).unwrap_err().starts_with(b"the size table is damaged (section camera"));
    // A record count that is too high, with something like a member behind the living things: the C engine shows it.
    let mut d = save();
    d[LIVING_AT + 0x30] = 2;
    let at = d.len();
    d.resize(at + 0x188, 0);
    d[at - 1 + 4] = 7;
    size(&mut d, 9, 0x188);
    assert_eq!(Save::from_bytes(d).unwrap().party().unwrap().len(), 1);
}

#[test]
fn damaged_saves_never_panic() {
    let good = save();
    let t = tables();
    let mut seed = 1u32;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(0x41c6_4e6d).wrapping_add(12345);
        (seed >> 8) as usize % n
    };
    for round in 0..20_000 {
        let mut d = good.clone();
        if round < good.len() {
            d.truncate(round);
        } else {
            for _ in 0..1 + random(6) {
                let at = random(d.len());
                d[at] = [0, 1, 0x7f, 0x80, 0xff, random(256) as u8][random(6)];
            }
        }
        let Ok(mut doc) = Document::open(d, t.clone()) else { continue };
        for g in doc.groups() {
            doc.group_label(g);
            for f in doc.fields(g) {
                let _ = doc.set(f.field, b"1");
            }
        }
        let _ = doc.add_item(name_hash(b"Wand"), 2);
        doc.repair_charges(true);
        let _ = doc.build();
    }
}

#[test]
fn a_file_is_never_overwritten() {
    let dir = std::env::temp_dir().join(format!("save_edit_test_{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let folder = dir.to_str().unwrap().as_bytes();
    std::fs::write(dir.join("summoner0.sav"), b"old").unwrap();
    std::fs::write(dir.join("Summoner1.SAV"), b"old").unwrap();
    assert_eq!(files::write_new(&[folder, b"\\summoner0.sav"].concat(), b"new"), Err(files::NotWritten::Exists));
    assert_eq!(files::write_next_slot(folder, b"new").unwrap(), b"summoner2.sav");
    assert_eq!(std::fs::read(dir.join("summoner0.sav")).unwrap(), b"old");
    assert_eq!(std::fs::read(dir.join("Summoner1.SAV")).unwrap(), b"old");
    assert_eq!(files::read(&[folder, b"\\summoner2.sav"].concat()).unwrap(), b"new");
    assert!(files::read(&[folder, b"\\none.sav"].concat()).is_err());
    assert!(matches!(files::write_new(&[folder, b"\\no\\x.sav"].concat(), b"new"), Err(files::NotWritten::Failed(_))));
    for name in ["summoner0.sav", "Summoner1.SAV", "summoner2.sav"] {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    std::fs::remove_dir(&dir).unwrap();
}
