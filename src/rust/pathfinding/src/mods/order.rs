//! The list of the mods that are on, and what comes out of it: which mod's file the game gets, and which files more than one mod brings. The later
//! mod wins, whether its file lies in an archive or in the folder. Inside one mod a file in the folder comes before its archives, and of two
//! archives the one later in the alphabet.
use super::names::folder_ok;
use alloc::string::String;
use alloc::vec::Vec;

/// More are not taken: the ini's line has to hold them.
pub const MAX_ON: usize = 100;

/// `[Mods] Active`: folder names with '|' between them, the first mod first. What is no folder name, or comes twice, is dropped.
pub fn parse(line: &[u8]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for w in line.split(|&c| c == b'|') {
        let w = w.trim_ascii();
        if folder_ok(w) && v.len() < MAX_ON {
            let w = String::from_utf8_lossy(w).into_owned();
            if position(&v, &w).is_none() {
                v.push(w);
            }
        }
    }
    v
}

pub fn text(list: &[String]) -> String {
    list.join("|")
}

pub fn position(list: &[String], folder: &str) -> Option<usize> {
    list.iter().position(|f| f.eq_ignore_ascii_case(folder))
}

/// On: at the end, where it wins over the others; false when the list is full or the name is none.
pub fn set_on(list: &mut Vec<String>, folder: &str, on: bool) -> bool {
    match (position(list, folder), on) {
        (Some(i), false) => {
            list.remove(i);
        }
        (None, true) => {
            if list.len() == MAX_ON || !folder_ok(folder.as_bytes()) {
                return false;
            }
            list.push(folder.into());
        }
        _ => {}
    }
    true
}

/// Moves a mod `by` places (down the list = later = stronger), as far as it goes; false when it stays.
pub fn move_by(list: &mut Vec<String>, folder: &str, by: i32) -> bool {
    let Some(from) = position(list, folder) else { return false };
    let to = (from as i64 + by as i64).clamp(0, list.len() as i64 - 1) as usize;
    let f = list.remove(from);
    list.insert(to, f);
    to != from
}

/// One file name with the place the game reads it from.
#[derive(Clone, PartialEq, Debug)]
pub struct Hit<P> {
    pub name: Vec<u8>,
    pub owner: usize,
    pub place: P,
}

/// Every file of the mods once, by name, each from the last mod that has it. Of a mod's files with one name the last counts.
pub fn index<P>(mods: Vec<Vec<(Vec<u8>, P)>>) -> Vec<Hit<P>> {
    let mut v: Vec<Hit<P>> = Vec::new();
    for (owner, files) in mods.into_iter().enumerate() {
        v.extend(files.into_iter().map(|(name, place)| Hit { name, owner, place }));
    }
    v.reverse(); // the strongest first; the sort keeps the order of equals, and the first of them stays
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v.dedup_by(|b, a| a.name == b.name);
    v
}

pub fn find<'a, P>(index: &'a [Hit<P>], name: &[u8]) -> Option<&'a Hit<P>> {
    let small = |c: u8| c.to_ascii_lowercase();
    index.binary_search_by(|h| h.name.iter().copied().cmp(name.iter().copied().map(small))).ok().map(|i| &index[i])
}

/// A file that more than one of the mods has: their places in the list, the last one is the one that counts.
#[derive(Clone, PartialEq, Debug)]
pub struct Shared {
    pub name: Vec<u8>,
    pub mods: Vec<usize>,
}

pub fn shared<M: AsRef<[Vec<u8>]>>(mods: &[M]) -> Vec<Shared> {
    let mut all: Vec<(&[u8], usize)> = mods.iter().enumerate().flat_map(|(i, m)| m.as_ref().iter().map(move |n| (&n[..], i))).collect();
    all.sort();
    all.dedup();
    all.chunk_by(|a, b| a.0 == b.0).filter(|c| c.len() > 1).map(|c| Shared { name: c[0].0.to_vec(), mods: c.iter().map(|x| x.1).collect() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn the_list() {
        let mut l = parse(b" Alpha |beta||..\\x|BETA|c:|gamma ");
        assert_eq!(text(&l), "Alpha|beta|gamma");
        assert_eq!(parse(text(&l).as_bytes()), l);
        assert!(set_on(&mut l, "delta", true) && set_on(&mut l, "alpha", true) && set_on(&mut l, "BETA", false) && !set_on(&mut l, "../x", true));
        assert_eq!(text(&l), "Alpha|gamma|delta");
        assert!(move_by(&mut l, "DELTA", -1) && move_by(&mut l, "alpha", 99) && !move_by(&mut l, "alpha", 1) && !move_by(&mut l, "nobody", 1));
        assert_eq!(text(&l), "delta|gamma|Alpha");
        assert!(move_by(&mut l, "alpha", i32::MIN) && !move_by(&mut l, "alpha", -1));
        assert_eq!(text(&l), "Alpha|delta|gamma");
        let long = parse((0..200).map(|i| alloc::format!("m{i}|")).collect::<String>().as_bytes());
        assert_eq!(long.len(), MAX_ON);
        assert!(!set_on(&mut long.clone(), "more", true));
        assert!(parse(b"").is_empty() && !move_by(&mut Vec::new(), "a", 1));
    }

    #[test]
    fn the_later_mod_wins() {
        // (name, "folder" or "archive")
        let m = |l: &[(&str, &'static str)]| l.iter().map(|&(n, p)| (n.as_bytes().to_vec(), p)).collect::<Vec<_>>();
        let a = m(&[("x.tbl", "a.vpp"), ("only-a.tbl", "a.vpp"), ("x.tbl", "a loose")]);
        let b = m(&[("x.tbl", "b.vpp"), ("only-b.tbl", "b loose")]);
        let got = |v: &[Hit<&'static str>], n: &str| find(v, n.as_bytes()).map(|h| (h.owner, h.place));
        let ab = index(vec![a.clone(), b.clone()]);
        assert_eq!((got(&ab, "X.TBL"), got(&ab, "only-a.tbl"), got(&ab, "only-b.tbl"), got(&ab, "y.tbl")), (Some((1, "b.vpp")), Some((0, "a.vpp")), Some((1, "b loose")), None));
        let ba = index(vec![b.clone(), a.clone()]);
        assert_eq!(got(&ba, "x.tbl"), Some((1, "a loose")));
        assert_eq!((ab.len(), ba.len()), (3, 3));
        assert!(find::<u8>(&[], b"x").is_none());

        let names = |l: &[(Vec<u8>, &str)]| l.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
        assert_eq!(shared(&[names(&a), names(&b), names(&b)]),
            [Shared { name: b"only-b.tbl".to_vec(), mods: vec![1, 2] }, Shared { name: b"x.tbl".to_vec(), mods: vec![0, 1, 2] }]);
        assert!(shared(&[names(&a)]).is_empty() && shared::<Vec<_>>(&[]).is_empty());
    }

    /// Against a slow, plain answer.
    #[test]
    fn random_lists() {
        let mut seed = 3u32;
        let mut next = move |n: u32| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 8) % n };
        for _ in 0..500 {
            let mods: Vec<Vec<(Vec<u8>, u32)>> = (0..next(5)).map(|_| (0..next(12)).map(|_| (vec![b'a' + next(8) as u8, b'a' + next(2) as u8], next(1000))).collect()).collect();
            let ix = index(mods.clone());
            for a in b'a'..=b'i' {
                for b in b'a'..=b'c' {
                    let slow = mods.iter().enumerate().rev().find_map(|(i, m)| m.iter().rev().find(|f| f.0 == [a, b]).map(|f| (i, f.1)));
                    assert_eq!(find(&ix, &[a, b]).map(|h| (h.owner, h.place)), slow);
                }
            }
        }
    }
}
