//! The page Mods of the settings pages (round 20, src/rust/notes/r20-mods.md), without the game and the disk: the list as it was read, the player's
//! choice until Save, and the texts. The rows stand in the order of the mods, on or off, and only a move changes it: the lower one wins.
use super::game_page_model::Row;
use crate::mods::{order, Entry};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// More files than this in two mods are only counted; mods\last-start.txt has them all.
const SHARED_MAX: usize = 200;

const NONE: &str = "There is no mod yet. Make a folder named mods in the game's folder, beside summonerfix.ini, and put each mod into it as a folder \
                    of its own. Then close these pages and open them again.";

pub struct ModList {
    list: Vec<Entry>,
    /// The names of the files of each.
    files: Vec<Vec<Vec<u8>>>,
    /// The active folders the ini had.
    was: Vec<String>,
    shared: Vec<order::Shared>,
    /// Why the game runs without the mods the player wants.
    why_none: Option<String>,
}

/// The game's font has the plain letters only.
pub fn plain(s: &str) -> String {
    const FROM: &str = "ÀÁÂÃÄÅÇÈÉÊËÌÍÎÏÑÒÓÔÕÖØÙÚÛÜÝàáâãäåçèéêëìíîïñòóôõöøùúûüýÿ‘’“”–—";
    const TO: &[u8] = b"AAAAAACEEEEIIIINOOOOOOUUUUYaaaaaaceeeeiiiinoooooouuuuyy''\"\"--";
    let mut out = String::new();
    for c in s.chars() {
        match c {
            ' '..='~' => out.push(c),
            'ß' => out.push_str("ss"),
            _ => out.push(FROM.chars().position(|f| f == c).map_or('?', |i| TO[i] as char)),
        }
    }
    out
}

fn files(n: usize) -> String {
    format!("{n} file{}", if n == 1 { "" } else { "s" })
}

impl ModList {
    /// `list`: the mods with the names of their files, the active ones first.
    pub fn new(list: Vec<(Entry, Vec<Vec<u8>>)>, why_none: Option<&str>) -> ModList {
        let (list, files): (Vec<_>, Vec<_>) = list.into_iter().unzip();
        let mut m = ModList { list, files, was: Vec::new(), shared: Vec::new(), why_none: why_none.map(String::from) };
        m.was = m.active();
        m.compare();
        m
    }

    /// The folders that are on, the first one first.
    pub fn active(&self) -> Vec<String> {
        self.list.iter().filter(|e| e.on).map(|e| e.folder.clone()).collect()
    }
    pub fn changed(&self) -> bool {
        self.active() != self.was
    }
    pub fn accept(&mut self) {
        self.was = self.active();
    }

    /// The files that more than one mod has, of those that would run.
    fn compare(&mut self) {
        let none = Vec::new();
        let all: Vec<&Vec<Vec<u8>>> = self.list.iter().zip(&self.files).map(|(e, f)| if e.on && e.fault.is_none() { f } else { &none }).collect();
        self.shared = order::shared(&all);
    }

    pub fn rows(&self) -> Vec<Row> {
        if self.list.is_empty() {
            return alloc::vec![Row::Head("Your mods"), Row::NoMods];
        }
        let mut v = alloc::vec![Row::Head("Your mods: a lower one wins over a higher one")];
        v.extend((0..self.list.len()).map(Row::Mod));
        if !self.shared.is_empty() {
            v.push(Row::Head("Files in more than one mod"));
            v.extend((0..self.shared.len().min(SHARED_MAX + 1)).map(Row::Shared));
        }
        v
    }

    fn title(&self, i: usize) -> String {
        plain(&self.list[i].info.name)
    }

    pub fn name(&self, r: Row) -> String {
        match r {
            Row::Mod(i) => self.title(i),
            Row::NoMods => "No mods found".into(),
            Row::Shared(SHARED_MAX) => format!("{} more files", self.shared.len() - SHARED_MAX),
            Row::Shared(i) => String::from_utf8_lossy(&self.shared[i].name).into_owned(),
            _ => String::new(),
        }
    }

    pub fn is_on(&self, i: usize) -> bool {
        self.list[i].on
    }
    pub fn left_out(&self, r: Row) -> bool {
        matches!(r, Row::Mod(i) if self.list[i].fault.is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Beside the box: version and author.
    pub fn text(&self, r: Row) -> String {
        match r {
            Row::Mod(i) if self.list[i].fault.is_some() => "Left out".into(),
            Row::Mod(i) => {
                let n = &self.list[i].info;
                let by = if n.author.is_empty() { String::new() } else { format!("by {}", n.author) };
                plain(format!("{} {by}", n.version).trim())
            }
            Row::Shared(i) if i < SHARED_MAX => self.shared[i].mods.last().map_or(String::new(), |&w| format!("from {}", self.title(w))),
            _ => String::new(),
        }
    }

    /// Paragraphs; of a mod that is left out the first one says why.
    pub fn help(&self, r: Row, enabled: bool) -> String {
        match r {
            Row::NoMods => NONE.into(),
            Row::Shared(SHARED_MAX) => "The file last-start.txt in the mods folder names them all after the next start.".into(),
            Row::Shared(i) => {
                let s = &self.shared[i];
                let all: Vec<String> = s.mods.iter().map(|&m| format!("\"{}\"", self.title(m))).collect();
                format!("In {}. The game takes the file of the lowest one, {}. Two such mods may not work together.", all.join(", "), all.last().map_or("", |s| s))
            }
            Row::Mod(i) => {
                let e = &self.list[i];
                let mut v = Vec::new();
                if let Some(f) = &e.fault {
                    v.push(format!("This mod is left out. {f}"));
                }
                let n = &e.info;
                let by = if n.author.is_empty() { String::new() } else { format!(" by {}", n.author) };
                let count = if e.fault.is_none() { format!(", {}", files(e.files)) } else { String::new() };
                v.push(format!("{} {}", n.name, n.version).trim_end().into());
                *v.last_mut().unwrap() += &format!("{by} (folder {}{count})", e.folder);
                if e.on && !enabled {
                    v.push("Mods are off as a whole: \"Use mods\" at the top turns them on.".into());
                } else if let (Some(w), true) = (&self.why_none, e.on) {
                    v.push(w.clone());
                }
                v.push(n.text.clone());
                v.extend(self.both(i));
                v.extend(e.notes.iter().cloned());
                v.iter().filter(|p| !p.is_empty()).map(|p| plain(p)).collect::<Vec<_>>().join("\n")
            }
            _ => String::new(),
        }
    }

    /// What mod `i` has in common with others.
    fn both(&self, i: usize) -> Option<String> {
        let mine = || self.shared.iter().filter(|s| s.mods.contains(&i));
        let (n, won) = (mine().count(), mine().filter(|s| s.mods.last() == Some(&i)).count());
        (n != 0).then(|| format!("Files that other mods have too: {n}. This mod wins with {}.", if won == n { "all of them".into() } else if won == 0 { "none of them".into() } else { format!("{won} of them") }))
    }

    pub fn row_changed(&self, i: usize) -> bool {
        let e = &self.list[i];
        let place = |l: &[String]| order::position(l, &e.folder);
        place(&self.active()) != place(&self.was)
    }

    /// On or off. Ok: what the page says.
    pub fn toggle(&mut self, i: usize, enabled: bool) -> Result<String, String> {
        let on = !self.list[i].on;
        if on && self.list.iter().filter(|e| e.on).count() >= order::MAX_ON {
            return Err(format!("At most {} mods can be on.", order::MAX_ON));
        }
        self.list[i].on = on;
        self.compare();
        Ok(match &self.list[i].fault {
            Some(f) if on => return Err(plain(&format!("This mod is left out. {f}"))),
            _ if on && !enabled => format!("{} is on, but mods are off as a whole: \"Use mods\" at the top turns them on.", self.title(i)),
            _ => String::new(), // the box shows it
        })
    }

    /// One place up (-1) or down (1); the new row of the mod, None at the end.
    pub fn shift(&mut self, i: usize, by: i32) -> Option<usize> {
        let to = usize::try_from(i as i32 + by).ok().filter(|&t| t < self.list.len())?;
        self.list.swap(i, to);
        self.files.swap(i, to);
        self.compare();
        Some(to)
    }
}

#[cfg(test)]
#[path = "mods_page_tests.rs"]
mod tests;
