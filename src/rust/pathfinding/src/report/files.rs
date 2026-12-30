//! The game's own files: which are there, whole, or of another size than in the edition this game was made with. Names only, no paths.
//! Every .vpp says in its first bytes how long it is, so one that was copied only in part is found in any edition of the game (Observed in all
//! eleven of PC v1.40, 2026-12-30: the number is the file's length).
use super::path_in;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, GENERIC_READ, INVALID_HANDLE_VALUE, SYSTEMTIME};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileA, FileTimeToLocalFileTime, GetFileAttributesA, GetFileSizeEx, GetFileTime, ReadFile, FILE_SHARE_READ, FILE_SHARE_WRITE, INVALID_FILE_ATTRIBUTES, OPEN_EXISTING,
};

extern "system" {
    // windows-sys has it behind a feature this crate does not turn on
    fn FileTimeToSystemTime(t: *const FILETIME, out: *mut SYSTEMTIME) -> i32;
}

/// Name, length in PC v1.40 (the English edition from the digital stores).
const PACKS: [(&str, u64); 11] = [
    ("tables.vpp", 10_059_776), ("summoner.vpp", 180_854_784), ("chars.vpp", 128_274_432), ("items.vpp", 15_265_792), ("effects.vpp", 41_525_248), ("music.vpp", 234_172_416),
    ("sounds.vpp", 27_881_472), ("cutscene.vpp", 145_874_944), ("levelm.vpp", 350_576_640), ("levele.vpp", 20_520_960), ("levelt.vpp", 253_894_656),
];
/// The game starts without these; what is missing then is said in the report only.
const OTHERS: [(&str, u64, &str); 5] = [
    ("lch_strings.tbl", 37_773, "texts of the launcher"),
    ("data\\movies\\vlogo.bik", 5_624_172, "a logo movie"),
    ("data\\movies\\eaxlogo.bik", 3_647_968, "a logo movie"),
    ("data\\movies\\geeks.bik", 83_204_708, "a movie"),
    ("summoner.cfg", 64, "the game's own options; written when they are changed"),
];
/// Without these two the game cannot even show its menu (Observed 2026-12-30: a crash, and "Unable to open cursor-walk.vbm").
const NEEDED_FIRST: [&str; 2] = ["tables.vpp", "summoner.vpp"];
const SIGNATURE: u32 = 0x5189_0ace;

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    Good,
    Missing,
    /// There, and Windows does not let it be read.
    Closed,
    /// Its length, and what it should be by its own first bytes (0: they are not a .vpp's).
    Damaged(u64, u64),
    /// Whole, of another length than PC v1.40's.
    Other(u64),
}

fn judge(len: u64, head: &[u8], known: u64) -> State {
    let word = |at: usize| head.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    match word(12) as u64 {
        _ if word(0) != SIGNATURE => State::Damaged(len, 0),
        says if says != len => State::Damaged(len, says),
        _ if len != known => State::Other(len),
        _ => State::Good,
    }
}

/// Length and the first 16 bytes; Err(true): there is no such file.
fn read_head(path: &[u8]) -> Result<(u64, Vec<u8>), bool> {
    unsafe {
        let h = CreateFileA(path.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return Err(GetFileAttributesA(path.as_ptr()) == INVALID_FILE_ATTRIBUTES);
        }
        let (mut len, mut head, mut n) = (0i64, [0u8; 16], 0u32);
        let ok = GetFileSizeEx(h, &mut len) != 0 && ReadFile(h, head.as_mut_ptr(), 16, &mut n, null_mut()) != 0;
        CloseHandle(h);
        if ok { Ok((len as u64, head[..n as usize].to_vec())) } else { Err(false) }
    }
}
fn look(folder: &[u8], name: &str, known: u64) -> State {
    match read_head(&path_in(folder, name.as_bytes())) {
        Ok((len, head)) => judge(len, &head, known),
        Err(true) => State::Missing,
        Err(false) => State::Closed,
    }
}
fn there(folder: &[u8], name: &[u8]) -> bool {
    unsafe { GetFileAttributesA(path_in(folder, name).as_ptr()) != INVALID_FILE_ATTRIBUTES }
}

/// The archives a normal start asks about: those that cannot be used. An unpacked game (loose files in `data`) needs none for what is unpacked.
pub fn before_start(folder: &[u8]) -> Vec<(&'static str, State)> {
    let loose = |n: &str| match n {
        "tables.vpp" => there(folder, b"data\\tables\\spells.tbl"),
        // the original's own test for a game whose levels are unpacked (cd_has_level_data)
        "levelm.vpp" | "levele.vpp" | "levelt.vpp" => there(folder, b"data\\models\\levels\\eleh.s3d"),
        _ => false,
    };
    PACKS.iter().map(|p| (p.0, look(folder, p.0, p.1))).filter(|(n, s)| !matches!(s, State::Good | State::Other(_)) && !loose(n)).collect()
}

/// What the player reads before the game starts, and whether it can be started all the same. None: nothing is wrong.
pub fn message(bad: &[(&'static str, State)]) -> Option<(String, bool)> {
    if bad.is_empty() {
        return None;
    }
    let names = |f: &dyn Fn(&State) -> bool| bad.iter().filter(|b| f(&b.1)).map(|b| b.0).collect::<Vec<_>>().join(", ");
    let missing = names(&|s| *s == State::Missing);
    let damaged = names(&|s| matches!(s, State::Damaged(..)));
    let closed = names(&|s| *s == State::Closed);
    let mut t = String::new();
    if bad.len() == PACKS.len() && damaged.is_empty() && closed.is_empty() {
        t.push_str("The game's files are not here.\n\nThis program needs an installed Summoner: copy it into the game's folder, where tables.vpp, summoner.vpp and the other .vpp \
                    files are, and start it there.");
        return Some((t, false));
    }
    t.push_str("Some of the game's files cannot be used.\n");
    for (head, list) in [("Missing", missing), ("Damaged or copied only in part", damaged), ("Windows does not let the game read them", closed)] {
        if !list.is_empty() {
            t.push_str(&format!("\n{head}: {list}"));
        }
    }
    t.push_str("\n\nCopy these files again from the installed game into this folder.");
    let can_go_on = !bad.iter().any(|b| NEEDED_FIRST.contains(&b.0));
    if can_go_on {
        t.push_str(" Without them the game stops or lacks things while you play.\n\nStart the game anyway?");
    } else {
        t.push_str(" The game cannot start without them.");
    }
    Some((t, can_go_on))
}

fn bytes(n: u64) -> String {
    let d = format!("{n}");
    let mut s = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            s.push(',');
        }
        s.push(c);
    }
    s + " bytes"
}

fn describe(s: &State) -> String {
    match s {
        State::Good => "here".into(),
        State::Missing => "MISSING".into(),
        State::Closed => "CANNOT BE READ".into(),
        State::Damaged(len, 0) => format!("DAMAGED: {}, and not an archive of the game", bytes(*len)),
        State::Damaged(len, says) => format!("DAMAGED: {} of {}", bytes(*len), bytes(*says)),
        State::Other(len) => format!("here, {} (another edition or changed)", bytes(*len)),
    }
}

/// The report's list.
pub fn list(folder: &[u8]) -> Vec<String> {
    let packs: Vec<_> = PACKS.iter().map(|p| (p.0, look(folder, p.0, p.1))).collect();
    let mut out = Vec::new();
    if packs.iter().all(|p| p.1 == State::Good) {
        out.push(format!("All {} .vpp files are here and have the right size.", PACKS.len()));
    } else {
        out.extend(packs.iter().map(|(n, s)| format!("{n}: {}", describe(s))));
    }
    for (n, known, what) in OTHERS {
        match read_head(&path_in(folder, n.as_bytes())) {
            Ok((len, _)) if len == known => {}
            Ok((len, _)) => out.push(format!("{n}: here, {} ({what}; {} in PC v1.40)", bytes(len), bytes(known))),
            Err(true) => out.push(format!("{n}: missing ({what})")),
            Err(false) => out.push(format!("{n}: cannot be read ({what})")),
        }
    }
    out
}

/// This program: its length and date.
pub fn exe() -> Vec<String> {
    let folder = crate::settings::folder();
    let path = crate::settings::exe_path();
    let name = String::from_utf8_lossy(&path[folder.len()..path.len() - 1]).into_owned();
    unsafe {
        let h = CreateFileA(path.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return Vec::from([name]);
        }
        let (mut len, mut t, mut local): (i64, FILETIME, FILETIME) = (0, core::mem::zeroed(), core::mem::zeroed());
        let mut d: SYSTEMTIME = core::mem::zeroed();
        GetFileSizeEx(h, &mut len);
        GetFileTime(h, null_mut(), null_mut(), &mut t);
        CloseHandle(h);
        FileTimeToLocalFileTime(&t, &mut local);
        FileTimeToSystemTime(&local, &mut d);
        Vec::from([format!("{name}, {}, written {:04}-{:02}-{:02} {:02}:{:02}", bytes(len as u64), d.wYear, d.wMonth, d.wDay, d.wHour, d.wMinute)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(sig: u32, len: u32) -> Vec<u8> {
        [sig, 1, 5, len].iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    #[test]
    fn archives() {
        assert_eq!(judge(4096, &head(SIGNATURE, 4096), 4096), State::Good);
        assert_eq!(judge(4096, &head(SIGNATURE, 4096), 6144), State::Other(4096));
        assert_eq!(judge(4000, &head(SIGNATURE, 4096), 4096), State::Damaged(4000, 4096));
        assert_eq!(judge(4096, &head(1, 4096), 4096), State::Damaged(4096, 0));
        assert_eq!(judge(0, &[], 4096), State::Damaged(0, 0));
        assert_eq!((describe(&State::Damaged(4000, 350_576_640)), bytes(12)), ("DAMAGED: 4,000 bytes of 350,576,640 bytes".into(), "12 bytes".into()));
    }

    #[test]
    fn messages() {
        assert_eq!(message(&[]), None);
        let all: Vec<_> = PACKS.iter().map(|p| (p.0, State::Missing)).collect();
        let (t, go) = message(&all).unwrap();
        assert!(!go && t.contains("needs an installed Summoner") && !t.contains("anyway"));
        let (t, go) = message(&[("tables.vpp", State::Missing), ("chars.vpp", State::Damaged(1, 2))]).unwrap();
        assert!(!go && t.contains("\nMissing: tables.vpp\n") && t.contains("in part: chars.vpp\n") && t.ends_with("cannot start without them."));
        let (t, go) = message(&[("levelm.vpp", State::Missing), ("levelt.vpp", State::Missing), ("music.vpp", State::Closed)]).unwrap();
        assert!(go && t.contains("Missing: levelm.vpp, levelt.vpp\n") && t.contains("read them: music.vpp\n") && t.ends_with("Start the game anyway?"));
    }

    #[test]
    fn a_folder() {
        let dir = std::env::temp_dir().join(std::format!("summoner-report-files-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let folder = std::format!("{}\\", dir.display()).into_bytes();
        assert_eq!(before_start(&folder).len(), 11);
        std::fs::write(dir.join("music.vpp"), [head(SIGNATURE, 2048), std::vec![0; 2032]].concat()).unwrap(); // another edition: no question
        std::fs::write(dir.join("sounds.vpp"), head(SIGNATURE, 2048)).unwrap();
        let b = before_start(&folder);
        assert!(b.len() == 10 && b.contains(&("sounds.vpp", State::Damaged(16, 2048))) && !b.iter().any(|b| b.0 == "music.vpp"));
        std::fs::create_dir_all(dir.join("data\\models\\levels")).unwrap();
        std::fs::write(dir.join("data\\models\\levels\\eleh.s3d"), "").unwrap();
        assert_eq!(before_start(&folder).iter().filter(|b| b.0.starts_with("level")).count(), 0);
        for f in ["music.vpp", "sounds.vpp", "data\\models\\levels\\eleh.s3d"] {
            std::fs::remove_file(dir.join(f)).unwrap();
        }
        for d in ["data\\models\\levels", "data\\models", "data", ""] {
            std::fs::remove_dir(dir.join(d)).unwrap(); // only empty folders go
        }
    }
}
