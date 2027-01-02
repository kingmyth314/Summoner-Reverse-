//! Installing and removing. Nothing of the original game is changed or deleted: the new game is one more file beside it, or a copy of the
//! game's files is made in a folder of its own. What was put where stands in the record, and only that is removed again.
use crate::{check::{self, Found, ARCHIVES, ORIGINAL}, win};
use std::{fs, io::{Read, Write}, path::{Component, Path, PathBuf}, sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}};

const GAME: &str = "Summoner-x64.exe";
const RECORD: &str = "Summoner-x64-setup.txt";
/// The error of a copy the player stopped.
pub const STOPPED: &str = "The copy was stopped, and what was copied so far is removed again.";
const README: &str = "Summoner-x64-readme.txt";
const NOTICES: &str = include_str!("../notices.txt");
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/game.pack"));

/// Bytes copied so far, bytes in all, and the wish to stop: for the window while the work runs on its own thread.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub all: AtomicU64,
    pub stop: AtomicBool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Absent,
    Older,
    Same,
}

/// The new game in `dir` compared with the one in this program.
pub fn state(dir: &Path) -> State {
    match fs::read(dir.join(GAME)) {
        Err(_) => State::Absent,
        Ok(b) if PACK.get(8..40) == Some(&win::sha256(&b)[..]) => State::Same,
        Ok(_) => State::Older,
    }
}

/// Where a separate copy goes if the player does not say: Games\Summoner in the user's own folder.
pub fn own_folder() -> Option<PathBuf> {
    win::profile().map(|p| p.join(r"Games\Summoner"))
}

/// The game writes its saves and settings into its folder, so a folder it may not write to will not do.
pub fn writable(dir: &Path) -> bool {
    let p = dir.join("summoner-setup-test.tmp");
    let ok = fs::OpenOptions::new().write(true).create_new(true).open(&p).is_ok();
    if ok {
        let _ = fs::remove_file(&p);
    }
    ok
}

#[derive(Default, Debug, PartialEq)]
pub struct Record {
    pub separate: bool,
    pub unfinished: bool,
    pub shortcut: Option<PathBuf>,
    /// Files of a separate copy: size and path below the folder.
    pub files: Vec<(u64, PathBuf)>,
}

/// A path that stays below its folder: names only, no drive, no "..".
fn inside(p: &Path) -> bool {
    p.components().next().is_some() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

impl Record {
    pub fn text(&self) -> String {
        let mut t = format!("The record of Summoner's setup program: what it put here, for updating and removing. Please keep it.\r\nversion={}\r\nseparate={}\r\n", env!("SETUP_VERSION"), self.separate as u8);
        if self.unfinished {
            t += "unfinished=1\r\n";
        }
        if let Some(s) = self.shortcut.as_ref().and_then(|s| s.to_str()) {
            t += &format!("shortcut={s}\r\n");
        }
        for (n, p) in &self.files {
            // A name that is no text cannot be recorded; that file is then simply left behind on removal.
            if let Some(p) = p.to_str() {
                t += &format!("file={n} {p}\r\n");
            }
        }
        t
    }
    pub fn parse(t: &str) -> Record {
        let mut r = Record::default();
        for l in t.lines() {
            match l.trim_end().split_once('=') {
                Some(("separate", v)) => r.separate = v == "1",
                Some(("unfinished", v)) => r.unfinished = v == "1",
                Some(("shortcut", v)) => r.shortcut = Some(PathBuf::from(v)),
                Some(("file", v)) => {
                    if let Some((Ok(n), p)) = v.split_once(' ').map(|(n, p)| (n.parse(), PathBuf::from(p))) {
                        if inside(&p) {
                            r.files.push((n, p));
                        }
                    }
                }
                _ => {}
            }
        }
        r
    }
    pub fn read(dir: &Path) -> Option<Record> {
        fs::read_to_string(dir.join(RECORD)).ok().map(|t| Record::parse(&t))
    }
    fn write(&self, dir: &Path) -> Result<(), String> {
        fs::write(dir.join(RECORD), self.text()).map_err(|e| format!("The record could not be written:\n{e}"))
    }
}

pub fn separate(dir: &Path) -> bool {
    Record::read(dir).is_some_and(|r| r.separate)
}

/// A separate copy that was begun here and not finished.
pub fn unfinished(dir: &Path) -> bool {
    Record::read(dir).is_some_and(|r| r.separate && r.unfinished)
}

/// Every file below `dir`/`sub`, with its size; links to other places are left out.
fn tree(dir: &Path, sub: &Path, out: &mut Vec<(u64, PathBuf)>) {
    for e in fs::read_dir(dir.join(sub)).into_iter().flatten().flatten() {
        let (Ok(t), p) = (e.file_type(), sub.join(e.file_name())) else { continue };
        if t.is_dir() {
            tree(dir, &p, out);
        } else if t.is_file() {
            out.push((e.metadata().map_or(0, |m| m.len()), p));
        }
    }
}

/// What a separate copy needs: the archives, the original program (an update asks for it again), data\.
pub fn needed(dir: &Path) -> Vec<(u64, PathBuf)> {
    let mut v: Vec<_> = ARCHIVES.iter().chain([&ORIGINAL]).map(|a| (fs::metadata(dir.join(a)).map_or(0, |m| m.len()), PathBuf::from(a))).collect();
    tree(dir, Path::new("data"), &mut v);
    v
}

fn copy(from: &Path, to: &Path, pr: &Progress) -> Result<(), String> {
    let name = |e: std::io::Error| format!("{} could not be copied:\n{e}", from.display());
    if let Some(d) = to.parent() {
        fs::create_dir_all(d).map_err(name)?;
    }
    let (mut a, mut b) = (fs::File::open(from).map_err(name)?, fs::File::create(to).map_err(name)?);
    let mut buf = vec![0u8; 4 << 20];
    loop {
        if pr.stop.load(Relaxed) {
            return Err(STOPPED.into());
        }
        let n = a.read(&mut buf).map_err(name)?;
        if n == 0 {
            return b.sync_all().map_err(name);
        }
        b.write_all(&buf[..n]).map_err(name)?;
        pr.done.fetch_add(n as u64, Relaxed);
    }
}

/// Puts the game's exe into `dir`: written under another name, read back, then renamed, so that a failure never leaves half a program.
fn put_game(dir: &Path) -> Result<(), String> {
    let game = win::unpack(PACK).ok_or("This setup program is damaged. Please download it again.")?;
    let (new, exe) = (dir.join("Summoner-x64.exe.new"), dir.join(GAME));
    let r = fs::File::create(&new).and_then(|mut f| f.write_all(&game).and_then(|()| f.sync_all())).map_err(|e| format!("The game could not be written to\n{}\n\n{e}", dir.display()));
    let r = r.and_then(|()| match fs::read(&new) {
        Ok(b) if b == game => Ok(()),
        _ => Err("The game was written, but reads back differently. Is the disk in order, or did a virus scanner stop it?".into()),
    });
    let r = r.and_then(|()| fs::rename(&new, &exe).map_err(|e| format!("{} could not be replaced. If the game is running, close it and try again.\n\n{e}", exe.display())));
    if r.is_err() {
        let _ = fs::remove_file(&new);
    }
    r
}

pub struct Done {
    pub exe: PathBuf,
    /// Something that went wrong but does not matter for playing.
    pub note: Option<String>,
}

/// `to`: None for beside the original, else the folder for a separate copy. `link_dir`: where the shortcut goes, None for none.
/// A separate copy that fails or is stopped leaves nothing behind.
pub fn install(from: &Found, to: Option<&Path>, link_dir: Option<&Path>, pr: &Progress) -> Result<Done, String> {
    let r = try_install(from, to, link_dir, pr);
    if let Some(to) = to.filter(|to| r.is_err() && unfinished(to)) {
        let _ = remove(to);
    }
    r
}

fn try_install(from: &Found, to: Option<&Path>, link_dir: Option<&Path>, pr: &Progress) -> Result<Done, String> {
    let old = Record::read(to.unwrap_or(&from.dir));
    let dir = to.unwrap_or(&from.dir).to_path_buf();
    let mut rec = Record { separate: to.is_some() || old.as_ref().is_some_and(|r| r.separate), ..Default::default() };
    if let Some(to) = to {
        let real = |p: &Path| p.ancestors().find_map(|a| fs::canonicalize(a).ok().map(|c| c.join(p.strip_prefix(a).unwrap_or(Path::new("")))));
        let (a, b) = (real(&from.dir), real(to));
        if a.is_none() || b.is_none() || b.as_ref().is_some_and(|b| a.as_ref().is_some_and(|a| b.starts_with(a) || a.starts_with(b))) {
            return Err("The separate copy needs a folder outside the original game's.".into());
        }
        // A folder with something in it is only taken when this program began a copy there.
        if fs::read_dir(to).is_ok_and(|mut d| d.next().is_some()) && !old.as_ref().is_some_and(|r| r.separate && r.unfinished) {
            return Err(format!("There is something in this folder already:\n{}", to.display()));
        }
        rec.files = needed(&from.dir);
        let mut saves = Vec::new();
        tree(&from.dir, Path::new("savegame"), &mut saves);
        let all: u64 = rec.files.iter().chain(&saves).map(|f| f.0).sum();
        if win::free_bytes(to).is_some_and(|n| n < all + (200 << 20)) {
            return Err(format!("There is not enough room on that drive: {} are needed.", size(all + (200 << 20))));
        }
        pr.all.store(all, Relaxed);
        fs::create_dir_all(to).map_err(|e| format!("{} could not be made:\n{e}", to.display()))?;
        // The copied saves stand in the record only until the copy is whole: from then on they are the player's.
        let whole = rec.files.len();
        rec.files.extend(saves);
        rec.unfinished = true;
        rec.write(to)?;
        for (_, p) in &rec.files {
            copy(&from.dir.join(p), &to.join(p), pr)?;
        }
        rec.files.truncate(whole);
        check::look(to).map_err(|e| format!("The copy is not complete.\n\n{e}"))?;
    } else if let Some(o) = old {
        rec.files = o.files;
        rec.shortcut = o.shortcut;
    }
    put_game(&dir)?;
    rec.unfinished = false;
    let (exe, mut note) = (dir.join(GAME), None);
    let _ = fs::write(dir.join(README), NOTICES.replace("\r\n", "\n").replace('\n', "\r\n"));
    if let Some(d) = link_dir {
        let lnk = d.join("Summoner (64-bit).lnk");
        match win::shortcut(&lnk, &exe, &dir.join(ORIGINAL)) {
            Ok(()) => rec.shortcut = Some(lnk),
            Err(e) => note = Some(format!("The shortcut could not be made ({e}). You can start the game with the file named above.")),
        }
    }
    rec.write(&dir)?;
    Ok(Done { exe, note })
}

/// Removes what the record names, and nothing else: saves, settings, mods and the original stay.
pub fn remove(dir: &Path) -> Result<String, String> {
    let rec = Record::read(dir).unwrap_or_default();
    let exe = dir.join(GAME);
    if exe.exists() {
        fs::remove_file(&exe).map_err(|e| format!("{} could not be removed. If the game is running, close it and try again.\n\n{e}", exe.display()))?;
    }
    let _ = fs::remove_file(dir.join(README));
    if let Some(l) = rec.shortcut.as_ref().filter(|l| l.extension().is_some_and(|e| e == "lnk")) {
        let _ = fs::remove_file(l);
    }
    if rec.separate {
        let mut dirs = Vec::new();
        for (n, p) in rec.files.iter().filter(|f| inside(&f.1)) {
            let f = dir.join(p);
            // A file of another size was changed by the player (a texture pack, for example). Half a copy is this program's own.
            if fs::metadata(&f).is_ok_and(|m| m.len() == *n || rec.unfinished) {
                let _ = fs::remove_file(&f);
            }
            dirs.extend(p.ancestors().skip(1).filter(|d| !d.as_os_str().is_empty()).map(|d| dir.join(d)));
        }
        dirs.sort_by_key(|d| std::cmp::Reverse(d.as_os_str().len()));
        dirs.dedup();
        for d in dirs {
            let _ = fs::remove_dir(d); // only when empty
        }
    }
    let _ = fs::remove_file(dir.join(RECORD));
    if rec.separate && fs::remove_dir(dir).is_ok() {
        return Ok("The new game and its folder are gone.".into());
    }
    Ok(format!("The new game is gone. {} still there:\n{}", if rec.separate { "What you made yourself (saves, settings) is" } else { "The original game, your saves and your settings are" }, dir.display()))
}

pub fn size(n: u64) -> String {
    if n >= 1 << 30 { format!("{:.1} GB", n as f64 / (1u64 << 30) as f64) } else { format!("{} MB", n.div_ceil(1 << 20)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records() {
        let r = Record { separate: true, unfinished: true, shortcut: Some(r"C:\Users\x\Desktop\a b.lnk".into()), files: vec![(5, "a b.vpp".into()), (0, r"data\movies\m.bik".into())] };
        assert_eq!(Record::parse(&r.text()), r);
        assert_eq!(Record::parse("rubbish\nfile=x y\nfile=3"), Record::default());
    }
    #[test]
    fn a_record_cannot_reach_outside() {
        for p in [r"..\a", r"C:\a", r"\a", r"a\..\..\b", "", r"C:a", r"\\server\share\a"] {
            assert!(!inside(Path::new(p)), "{p}");
            assert!(Record::parse(&format!("file=1 {p}")).files.is_empty(), "{p}");
        }
        assert!(inside(Path::new(r"data\movies\a.bik")));
    }
    #[test]
    fn sizes() {
        assert_eq!(size(1), "1 MB");
        assert_eq!(size(3 << 29), "1.5 GB");
    }
}
