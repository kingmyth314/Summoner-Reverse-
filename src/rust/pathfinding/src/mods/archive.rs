//! A mod's .vpp: read and checked as a whole before the game sees any of it. The game's own reader (files.rs, packfile_*) trusts its archives;
//! this one trusts nothing: a header, names or sizes that do not fit the file leave the mod out.
use super::names;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub const SECTOR: usize = 0x800;
const SIGNATURE: u32 = 0x5189_0ace;
const ENTRY: usize = 64;
const NAME: usize = 60;

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub name: Vec<u8>,
    /// Where the file begins, in sectors.
    pub sector: u32,
    pub size: u32,
}

/// A name for a message: what is no plain letter becomes '?'.
pub fn shown(name: &[u8]) -> String {
    name.iter().take(NAME).map(|&c| if (b' '..0x7f).contains(&c) { c as char } else { '?' }).collect()
}

/// `read(at, buffer)` fills the buffer from the file or says false; `len` is the file's length.
pub fn read(len: u64, read: &mut dyn FnMut(u64, &mut [u8]) -> bool) -> Result<Vec<Entry>, String> {
    if len < SECTOR as u64 {
        return Err("it is cut off, or no .vpp at all".into());
    }
    // the game seeks with 32-bit numbers
    if len > i32::MAX as u64 {
        return Err("it is larger than 2 GB".into());
    }
    let unreadable = || String::from("it cannot be read");
    let mut head = [0u8; 16];
    if !read(0, &mut head) {
        return Err(unreadable());
    }
    let word = |b: &[u8], at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
    let count = word(&head, 8) as u64;
    if word(&head, 0) != SIGNATURE || word(&head, 4) == 0 {
        return Err("it is no .vpp of this game (wrong header)".into());
    }
    if count == 0 {
        return Err("there is nothing in it".into());
    }
    let first = 1 + count.div_ceil((SECTOR / ENTRY) as u64);
    if word(&head, 12) as u64 > len || first * SECTOR as u64 > len {
        return Err("it is cut off".into());
    }
    let mut dir = vec![0u8; count as usize * ENTRY]; // no more than the file's length, by the test above
    if !read(SECTOR as u64, &mut dir) {
        return Err(unreadable());
    }
    let mut sector = first;
    let mut out = Vec::with_capacity(count as usize);
    for e in dir.chunks_exact(ENTRY) {
        let Some(n) = e[..NAME].iter().position(|&c| c == 0) else {
            return Err(format!("the name \"{}\" in it is too long", shown(&e[..NAME])));
        };
        let name = &e[..n];
        if !names::file_ok(name) {
            return Err(format!("the name \"{}\" in it is not allowed", shown(name)));
        }
        let size = word(e, NAME);
        if sector * SECTOR as u64 + size as u64 > len {
            return Err(format!("it is cut off: {} goes past its end", shown(name)));
        }
        out.push(Entry { name: name.to_ascii_lowercase(), sector: sector as u32, size });
        sector += (size as u64).div_ceil(SECTOR as u64);
    }
    Ok(out)
}

#[cfg(test)]
pub mod tests {
    extern crate std;
    use super::*;

    /// A .vpp as the game's own are made.
    pub fn make(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut v = vec![0u8; SECTOR];
        for (n, d) in files {
            let mut e = [0u8; ENTRY];
            e[..n.len()].copy_from_slice(n.as_bytes());
            e[NAME..].copy_from_slice(&(d.len() as u32).to_le_bytes());
            v.extend(e);
        }
        v.resize(v.len().next_multiple_of(SECTOR), 0);
        for (_, d) in files {
            v.extend(*d);
            v.resize(v.len().next_multiple_of(SECTOR), 0);
        }
        for (at, w) in [(0, SIGNATURE), (4, 1), (8, files.len() as u32), (12, v.len() as u32)] {
            v[at..at + 4].copy_from_slice(&w.to_le_bytes());
        }
        v
    }

    fn of(v: &[u8]) -> Result<Vec<Entry>, String> {
        read(v.len() as u64, &mut |at, b| match v.get(at as usize..at as usize + b.len()) {
            Some(s) => {
                b.copy_from_slice(s);
                true
            }
            None => false,
        })
    }

    #[test]
    fn good() {
        let big = [7u8; 5000];
        let mut files = vec![("A.tbl", &b"one"[..]), ("b.tga", &big[..]), ("empty.tbl", b"")];
        let many: Vec<String> = (0..40).map(|i| format!("f{i}.wav")).collect();
        files.extend(many.iter().map(|n| (n.as_str(), &b"x"[..])));
        let v = make(&files);
        let got = of(&v).unwrap();
        assert_eq!(got.len(), 43);
        for (e, (n, d)) in got.iter().zip(&files) {
            assert_eq!(e.name, n.to_ascii_lowercase().as_bytes());
            let at = e.sector as usize * SECTOR;
            assert_eq!(&v[at..at + e.size as usize], *d);
        }
    }

    #[test]
    fn bad() {
        let v = make(&[("a.tbl", b"one"), ("b.tbl", &[1; 3000])]);
        let with = |at: usize, b: &[u8]| {
            let mut w = v.clone();
            w[at..at + b.len()].copy_from_slice(b);
            of(&w).unwrap_err()
        };
        assert!(with(0, b"x").contains("wrong header") && with(4, &[0]).contains("wrong header"));
        assert!(with(8, &[0]).contains("nothing in it"));
        assert!(with(8, &[255, 255, 255, 255]).contains("cut off") && with(11, &[128]).contains("cut off"));
        assert!(with(SECTOR + 60, &[255, 255, 255, 255]).contains("a.tbl goes past"));
        assert!(with(SECTOR + 64 + 60, &0x7fff_ffffu32.to_le_bytes()).contains("b.tbl goes past"));
        assert!(with(SECTOR, &[b'a'; 60]).contains("too long"));
        assert!(with(SECTOR, b"..\\a.tbl\0").contains("\"..\\a.tbl\" in it is not allowed"));
        assert!(with(SECTOR, b"C:x\0").contains("not allowed") && with(SECTOR, b"nul.tbl\0").contains("not allowed") && with(SECTOR, b"\0").contains("not allowed"));
        assert!(of(b"").is_err() && of(&v[..2047]).is_err());
        for n in 0..v.len() {
            assert!(of(&v[..n]).is_err(), "cut at {n}");
        }
        assert_eq!(read(3 << 30, &mut |_, _| true).unwrap_err(), "it is larger than 2 GB");
        assert_eq!(read(4096, &mut |_, _| false).unwrap_err(), "it cannot be read");
    }

    /// Whatever the damage: no panic, and what is accepted lies inside the file under a plain name.
    #[test]
    fn random_damage() {
        let v = make(&[("items.tbl", &[1; 100]), ("sword.tga", &[2; 9000]), ("hit.wav", &[3; 2048]), ("x.mvf", b"")]);
        let mut seed = 20u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize
        };
        let (mut taken, mut refused) = (0, 0);
        for _ in 0..200_000 {
            let mut w = v.clone();
            if next() % 4 == 0 {
                w.truncate(next() % (v.len() + 1));
            }
            for _ in 0..next() % 4 + 1 {
                // mostly the header and the names
                let at = match next() % 4 { 0 => next() % 16, 1 | 2 => SECTOR + next() % 256, _ => next() % v.len() };
                if at < w.len() {
                    w[at] = next() as u8;
                }
            }
            match of(&w) {
                Ok(l) => {
                    taken += 1;
                    for e in l {
                        assert!(names::file_ok(&e.name) && e.sector as usize * SECTOR + e.size as usize <= w.len());
                    }
                }
                Err(_) => refused += 1,
            }
        }
        assert!(taken > 1000 && refused > 1000, "{taken} {refused}");
    }
}
