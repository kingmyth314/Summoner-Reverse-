//! A save and a game with different items. The game loads a save only when its item list is the save's, name for name: a mod with one more item made
//! every older save unreadable, and its own saves unreadable without it. Here a save's items are matched by name when it is read: what the game
//! does not know (any more) is left out of the party's things, of what the members wear and of containers, and the rest loads. With the same items
//! nothing is changed. The file itself never is. What was left out is told on the screen (`lost_text`), because the next save does not have it.
//!
//! The parts of a save that hold items (docs/sum-exe/savegame.md): ITEM, the names' hashes and a bit each (not identified); INVT, by hash; the nine
//! worn items of a member and the items in containers, by their place in the list.
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// item_types' room.
const MAX_ITEMS: usize = 0x209;
/// The sizes in a save's header begin here: the thumbnail's, the levels', the conversations', the items' ...
const SIZES: usize = 0x1b0;
const TAG_ITEM: u32 = 0x4d45_5449;
const TAG_INVT: u32 = 0x5456_4e49;
/// In a member's record.
const WORN: usize = 0x6c;
const MEMBER: u32 = 7;

fn word(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
}
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn items_len(n: usize) -> usize {
    8 + n * 4 + n.div_ceil(8)
}

/// Is this the size of an item list?
pub fn is_items_size(size: i32) -> bool {
    (1..=MAX_ITEMS).any(|n| items_len(n) as i32 == size)
}

/// The size of the item list in a save with this header.
pub fn items_size(header: &[u8]) -> i32 {
    word(header, SIZES + 12) as i32
}

/// The game's items.
pub struct Now<'a> {
    /// The hash of each name, and whether a new game starts with the item not identified.
    pub items: &'a [(u32, bool)],
    /// The index for a hash in a save (older names included), or a negative number.
    pub find: &'a dyn Fn(u32) -> i32,
}

/// For each place in the save's list: the name's hash, and the index now, negative when the game has no such item.
#[derive(Debug, PartialEq)]
pub struct Map(Vec<(u32, i32)>);
impl Map {
    pub fn get(&self, saved: i32) -> i32 {
        self.entry(saved).map_or(-1, |e| e.1)
    }
    /// The hash of the item's name in the save.
    pub fn hash(&self, saved: i32) -> Option<u32> {
        self.entry(saved).map(|e| e.0)
    }
    fn entry(&self, saved: i32) -> Option<(u32, i32)> {
        usize::try_from(saved).ok().and_then(|i| self.0.get(i).copied())
    }
    /// The worn items in the record of a character; only the party's members have them. The hashes of those left out.
    pub fn worn(&self, record: &mut [u8]) -> Vec<u32> {
        let mut lost = Vec::new();
        if word(record, 0) == MEMBER && record.len() >= WORN + 36 {
            for i in 0..9 {
                let t = word(record, WORN + i * 4) as i32;
                let now = if t < 0 { t } else { self.get(t) };
                if t >= 0 && now < 0 {
                    lost.extend(self.hash(t));
                }
                put(record, WORN + i * 4, now as u32);
            }
        }
        lost
    }
}

/// The ITEM part of a save as it would be with the game's items. None: it is the game's list already (or no list: the reader says so).
pub fn items(saved: &[u8], now: &Now) -> Option<(Map, Vec<u8>)> {
    let n = word(saved, 4) as usize;
    if word(saved, 0) != TAG_ITEM || n == 0 || n > MAX_ITEMS || saved.len() != items_len(n) {
        return None;
    }
    let map: Vec<(u32, i32)> = (0..n).map(|i| {
        let h = word(saved, 8 + i * 4);
        (h, if now.items.get(i).is_some_and(|x| x.0 == h) { i as i32 } else { (now.find)(h) })
    }).collect();
    if n == now.items.len() && map.iter().enumerate().all(|(i, t)| i as i32 == t.1) {
        return None;
    }
    let m = now.items.len();
    let mut out = vec![0u8; items_len(m)];
    put(&mut out, 0, TAG_ITEM);
    put(&mut out, 4, m as u32);
    let mut bits: Vec<bool> = now.items.iter().map(|x| x.1).collect();
    for (i, &(_, t)) in map.iter().enumerate() {
        if let Some(b) = usize::try_from(t).ok().and_then(|t| bits.get_mut(t)) {
            *b = saved[8 + n * 4 + i / 8] & (1 << (i % 8)) != 0;
        }
    }
    for (i, x) in now.items.iter().enumerate() {
        put(&mut out, 8 + i * 4, x.0);
        out[8 + m * 4 + i / 8] |= (bits[i] as u8) << (i % 8);
    }
    Some((Map(map), out))
}

/// Takes the things the game does not know out of the INVT part; the hashes of their names.
pub fn inventory(d: &mut [u8], now: &Now) -> Vec<u32> {
    let mut lost = Vec::new();
    let n = word(d, 8) as usize;
    if word(d, 0) != TAG_INVT || n > MAX_ITEMS || 16 + n * 12 > d.len() {
        return lost;
    }
    let mut kept = 0;
    for i in 0..n {
        let at = 12 + i * 12;
        if (now.find)(word(d, at)) >= 0 {
            d.copy_within(at..at + 12, 12 + kept * 12);
            kept += 1;
        } else {
            lost.push(word(d, at));
        }
    }
    if kept != n {
        put(d, 8, kept as u32);
        put(d, 12 + kept * 12, (16 + kept * 12) as u32);
    }
    lost
}

/// The values of the lines `$Name:` of a table: items, and the characters of a level script.
pub fn names(table: &[u8]) -> impl Iterator<Item = &[u8]> {
    table.split(|&c| c == b'\n' || c == b'\r').filter_map(|l| {
        let l = l.trim_ascii_start();
        let (key, v) = (l.get(..6)?, l.get(6..)?.trim_ascii());
        if !key.eq_ignore_ascii_case(b"$Name:") {
            return None;
        }
        let v = match v.strip_prefix(b"\"") {
            Some(v) => v.split(|&c| c == b'"').next()?,
            None => v,
        };
        (!v.is_empty() && v.len() < 128).then_some(v)
    })
}

/// For about ten lines on the screen.
const TEXT_MAX: usize = 400;

/// What the player reads: the names that are known, and how many more.
pub fn lost_text(names: &[String], unknown: usize) -> String {
    let (all, one) = (names.len() + unknown, names.len() + unknown == 1);
    let rest = if one {
        "This saved game has it, but the game does not know it, perhaps because a mod was turned on or off. If you save over this saved game now, it is gone for good."
    } else {
        "This saved game has them, but the game does not know them, perhaps because a mod was turned on or off. If you save over this saved game now, they are gone for good."
    };
    // as many names as there is room for
    let text = |n: usize| {
        let more = all - n;
        let mut s = names[..n].join(", ");
        if n == 0 {
            s = format!("{more} thing{}", if more == 1 { "" } else { "s" });
        } else if more != 0 {
            s += &format!(" and {more} more");
        }
        format!("Missing now: {s}. {rest}")
    };
    (0..=names.len()).rev().map(text).find(|t| t.len() <= TEXT_MAX).unwrap_or_default()
}

/// Saves that the list of the Load screen leaves out without a word.
pub fn hidden_text(n: usize) -> String {
    let (is, was, it) = if n == 1 { ("game is", "It was", "It is") } else { ("games are", "They were", "They are") };
    format!("{n} saved {is} not in this list. {was} made with other mods than those that are on now, or cannot be read. {it} not deleted.")
}

pub const QUICK_TEXT: &str = "The quicksave cannot be loaded. It was made with other mods than those that are on now, or cannot be read. It is not deleted.";

#[cfg(test)]
mod tests {
    use super::*;

    fn save(list: &[(u32, bool)]) -> Vec<u8> {
        let mut v = vec![0u8; items_len(list.len())];
        put(&mut v, 0, TAG_ITEM);
        put(&mut v, 4, list.len() as u32);
        for (i, x) in list.iter().enumerate() {
            put(&mut v, 8 + i * 4, x.0);
            v[8 + list.len() * 4 + i / 8] |= (x.1 as u8) << (i % 8);
        }
        v
    }
    fn with<R>(list: &[(u32, bool)], f: impl Fn(&Now) -> R) -> R {
        // 999 is an old name of 10
        f(&Now { items: list, find: &|h| list.iter().position(|x| x.0 == if h == 999 { 10 } else { h }).map_or(-1, |i| i as i32) })
    }

    #[test]
    fn sizes() {
        assert!(is_items_size(8 + 4 + 1) && is_items_size(8 + 521 * 4 + 66) && !is_items_size(0) && !is_items_size(8 + 522 * 4 + 66) && !is_items_size(-5));
        let all: alloc::collections::BTreeSet<_> = (1..=MAX_ITEMS).map(items_len).collect();
        assert_eq!(all.len(), MAX_ITEMS);
        let mut h = vec![0u8; 0x200];
        put(&mut h, 0x1bc, 77);
        assert_eq!((items_size(&h), items_size(&[])), (77, 0));
    }

    #[test]
    fn same_items_change_nothing() {
        let l = [(10, true), (20, false), (30, true)];
        assert!(with(&l, |n| items(&save(&l), n)).is_none());
        assert!(with(&l, |n| items(&save(&[(999, true), (20, true), (30, false)]), n)).is_none(), "an old name in its place");
    }

    #[test]
    fn other_items() {
        let saved = [(10, true), (20, true), (30, false), (40, true)];
        let now = [(5, true), (30, true), (6, false), (10, false), (40, false)];
        let (map, out) = with(&now, |n| items(&save(&saved), n)).unwrap();
        assert_eq!(map, Map(vec![(10, 3), (20, -1), (30, 1), (40, 4)]));
        assert_eq!([map.hash(1), map.hash(4), map.hash(-1)], [Some(20), None, None]);
        // 5 and 6 as in a new game, the others as saved
        assert_eq!(out, save(&[(5, true), (30, false), (6, false), (10, true), (40, true)]));
        assert_eq!([map.get(-1), map.get(4), map.get(i32::MAX)], [-1, -1, -1]);
        // the same number of items in another order is another list too
        assert_eq!(with(&[(20, true), (10, true)], |n| items(&save(&[(10, true), (20, false)]), n)).unwrap().0, Map(vec![(10, 1), (20, 0)]));

        let mut r = vec![0u8; 0x17c];
        put(&mut r, 0, 7);
        for (i, t) in [-1i32, 0, 1, 2, 3, 4, 500, -1, 0].iter().enumerate() {
            put(&mut r, WORN + i * 4, *t as u32);
        }
        let before = r.clone();
        assert_eq!(map.worn(&mut r), [20]);
        assert_eq!((0..9).map(|i| word(&r, WORN + i * 4) as i32).collect::<Vec<_>>(), [-1, 3, -1, 1, 4, -1, -1, -1, 3]);
        assert_eq!((&r[..WORN], &r[WORN + 36..]), (&before[..WORN], &before[WORN + 36..]));
        let mut other = before.clone();
        put(&mut other, 0, 4);
        let o = other.clone();
        assert!(map.worn(&mut other).is_empty());
        assert_eq!(other, o);
    }

    #[test]
    fn the_inventory() {
        let mut d = vec![0xeeu8; 0x20a0];
        for (i, v) in [TAG_INVT, 500, 3, 10, 1, 0, 20, 2, 5, 999, 3, 0, 52].iter().enumerate() {
            put(&mut d, i * 4, *v);
        }
        let same = d.clone();
        assert_eq!(with(&[(10, false), (20, false)], |n| inventory(&mut d.clone(), n)), []);
        assert_eq!(with(&[(10, false)], |n| { let mut d = d.clone(); (inventory(&mut d, n), d[..44].to_vec()) }), (vec![20], {
            let mut e = vec![0u8; 44];
            for (i, v) in [TAG_INVT, 500, 2, 10, 1, 0, 999, 3, 0, 40].iter().enumerate() {
                put(&mut e, i * 4, *v);
            }
            e[40..44].copy_from_slice(&same[40..44]);
            e
        }));
        put(&mut d, 8, 5000);
        assert_eq!(with(&[], |n| inventory(&mut d.clone(), n)), []);
    }

    #[test]
    fn what_the_player_reads() {
        let t = b"#Items\r\n$Name:\t\t\"Red Sword\" // $Name: \"no\"\r\n  $name: Plain One \n$Named: \"x\"\n// $Name: \"y\"\n$Name:\n$Name: \"open";
        assert_eq!(names(t).collect::<Vec<_>>(), [&b"Red Sword"[..], b"Plain One", b"open"]);
        let n = |k: usize| (0..k).map(|i| format!("The Sword {i}")).collect::<Vec<_>>();
        assert!(lost_text(&n(1), 0).starts_with("Missing now: The Sword 0. This saved game has it,"));
        assert!(lost_text(&n(2), 0).starts_with("Missing now: The Sword 0, The Sword 1. This saved game has them,"));
        assert!(lost_text(&n(2), 1).starts_with("Missing now: The Sword 0, The Sword 1 and 1 more. "));
        assert!(lost_text(&[], 1).starts_with("Missing now: 1 thing. This saved game has it,") && lost_text(&[], 7).starts_with("Missing now: 7 things. "));
        let many = lost_text(&n(300), 20);
        assert!(many.len() <= TEXT_MAX && many.contains("The Sword 15") && many.contains(" more. "), "{many}");
        assert!(lost_text(&["x".repeat(500)], 0).starts_with("Missing now: 1 thing. "));
        assert!(hidden_text(1).starts_with("1 saved game is not in this list. It was ") && hidden_text(3).starts_with("3 saved games are not in this list. They were "));
    }

    #[test]
    fn nonsense() {
        let mut seed = 11u32;
        let now = [(10, true), (20, false), (30, true)];
        let good = save(&[(10, true), (40, false), (30, true), (50, true)]);
        for _ in 0..20_000 {
            let mut b = good.clone();
            for _ in 0..3 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let at = (seed >> 8) as usize % b.len();
                b[at] = (seed >> 24) as u8;
            }
            b.truncate((seed >> 4) as usize % (good.len() + 1));
            with(&now, |n| {
                items(&b, n);
                inventory(&mut b.clone(), n);
                is_items_size(items_size(&b));
            });
        }
    }
}
