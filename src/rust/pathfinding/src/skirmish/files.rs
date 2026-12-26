//! The player's battle setups on the disk: `skirmish\NAME.txt` beside summonerfix.ini. A name is checked before it becomes part of a path
//! (`setup::name_ok`); a file of the player's hides the built-in setup of the same name, and removing it brings that one back.
use super::setup::{built_in, name_ok, number, Setup};
use crate::settings::ini::z;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::CStr;
use core::mem::zeroed;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateDirectoryA, CreateFileA, DeleteFileA, FindClose, FindFirstFileA, FindNextFileA, GetFileAttributesA, MoveFileExA, ReadFile, WriteFile, CREATE_ALWAYS,
    FILE_SHARE_READ, INVALID_FILE_ATTRIBUTES, MOVEFILE_REPLACE_EXISTING, OPEN_EXISTING, WIN32_FIND_DATAA,
};

/// A setup's text is well under 2 KB; what is longer is no setup.
const MAX_FILE: usize = 16 * 1024;
/// More are not listed.
pub const MAX_FILES: usize = 500;
const BAD_NAME: &str = "A file name may have letters, digits, spaces, - and _, 32 at most.";

/// One row of the list: the file name without ending, what the player reads, whether it comes with the game, and what is wrong with it.
pub struct Entry {
    pub file: String,
    pub name: String,
    pub built_in: bool,
    pub fault: Option<String>,
    /// The battle in a sentence, and how many fight on each side.
    pub text: String,
    pub sides: (usize, usize),
}

/// The folder with its closing backslash.
pub struct Folder(Vec<u8>);

/// Windows' error number in the player's words (the script editor's).
fn why(e: u32) -> String {
    String::from_utf8_lossy(&crate::editor_backup::reason(e)).into_owned()
}

impl Folder {
    /// Beside the game's exe.
    pub fn of_game() -> Folder {
        Folder([&crate::settings::folder()[..], b"skirmish\\"].concat())
    }

    fn path(&self, name: &str, ending: &str) -> Vec<u8> {
        z(&[&self.0, name.as_bytes(), ending.as_bytes()].concat())
    }

    /// For the check of the texts: no folder can have this name.
    pub fn nowhere() -> Folder {
        Folder(b"?\\".to_vec())
    }
    #[cfg(test)]
    pub fn at(path: &str) -> Folder {
        Folder(path.as_bytes().to_vec())
    }

    pub fn has(&self, name: &str) -> bool {
        unsafe { GetFileAttributesA(self.path(name, ".txt").as_ptr()) != INVALID_FILE_ATTRIBUTES }
    }

    fn read(&self, name: &str) -> Result<Setup, String> {
        let fail = |e: u32| format!("Could not read {name}.txt: {}.", why(e));
        let mut b = alloc::vec![0u8; MAX_FILE + 1];
        let mut n = 0;
        unsafe {
            let h = CreateFileA(self.path(name, ".txt").as_ptr(), GENERIC_READ, FILE_SHARE_READ, null(), OPEN_EXISTING, 0, null_mut());
            if h == INVALID_HANDLE_VALUE {
                return Err(fail(GetLastError()));
            }
            let ok = ReadFile(h, b.as_mut_ptr(), b.len() as u32, &mut n, null_mut());
            let e = GetLastError();
            CloseHandle(h);
            if ok == 0 {
                return Err(fail(e));
            }
        }
        if n as usize > MAX_FILE {
            return Err(format!("{name}.txt is too long to be a battle."));
        }
        b.truncate(n as usize);
        Setup::parse(&String::from_utf8_lossy(&b)).map_err(|e| format!("{name}.txt: {e}"))
    }

    /// The setup of that name: the player's file, else the built-in one.
    pub fn load(&self, name: &str) -> Result<Setup, String> {
        if !name_ok(name) {
            return Err(BAD_NAME.into());
        }
        if self.has(name) {
            return self.read(name);
        }
        built_in().into_iter().find(|b| b.0.eq_ignore_ascii_case(name)).map(|b| b.1).ok_or_else(|| format!("There is no battle \"{name}\"."))
    }

    /// Writes the setup as the player's file (the folder is made when it is not there). The old file stays whole until the new one is.
    pub fn save(&self, name: &str, setup: &Setup) -> Result<(), String> {
        if !name_ok(name) {
            return Err(BAD_NAME.into());
        }
        setup.check()?;
        let text = setup.write();
        let (new, path) = (self.path(name, ".tmp"), self.path(name, ".txt"));
        let mut n = 0;
        unsafe {
            let fail = |e: u32| Err(format!("Could not write {name}.txt: {}.", why(e)));
            if CreateDirectoryA(z(&self.0).as_ptr(), null()) == 0 && GetLastError() != ERROR_ALREADY_EXISTS {
                return fail(GetLastError());
            }
            let h = CreateFileA(new.as_ptr(), GENERIC_WRITE, 0, null(), CREATE_ALWAYS, 0, null_mut());
            if h == INVALID_HANDLE_VALUE {
                return fail(GetLastError());
            }
            let ok = WriteFile(h, text.as_ptr(), text.len() as u32, &mut n, null_mut()) != 0 && n as usize == text.len();
            let mut e = GetLastError();
            CloseHandle(h);
            if ok && MoveFileExA(new.as_ptr(), path.as_ptr(), MOVEFILE_REPLACE_EXISTING) != 0 {
                return Ok(());
            }
            if ok {
                e = GetLastError();
            }
            DeleteFileA(new.as_ptr());
            fail(e)
        }
    }

    /// Deletes the player's file of that name; a built-in setup stays.
    pub fn remove(&self, name: &str) -> Result<(), String> {
        if !name_ok(name) {
            return Err(BAD_NAME.into());
        }
        if unsafe { DeleteFileA(self.path(name, ".txt").as_ptr()) } == 0 {
            return Err(format!("Could not delete {name}.txt: {}.", why(unsafe { GetLastError() })));
        }
        Ok(())
    }

    /// The built-in setups, then the player's in the order of their names. A file with a mistake is listed with it, not hidden.
    pub fn list(&self) -> Vec<Entry> {
        let mut own: Vec<String> = Vec::new();
        unsafe {
            let mut d: WIN32_FIND_DATAA = zeroed();
            let h = FindFirstFileA(self.path("*", ".txt").as_ptr(), &mut d);
            if h != INVALID_HANDLE_VALUE {
                loop {
                    let file = CStr::from_ptr(d.cFileName.as_ptr().cast()).to_string_lossy();
                    if let Some(name) = file.len().checked_sub(4).and_then(|n| file.get(..n)).filter(|n| name_ok(n)) {
                        own.push(name.into());
                    }
                    if own.len() == MAX_FILES || FindNextFileA(h, &mut d) == 0 {
                        break;
                    }
                }
                FindClose(h);
            }
        }
        own.sort_by_key(|n| n.to_ascii_lowercase());
        let entry = |file: &str, built_in: bool| match self.load(file) {
            Ok(s) => Entry { file: file.into(), text: s.describe(), sides: (s.total() - number(&s.enemies), number(&s.enemies)), name: s.name, built_in, fault: None },
            Err(e) => Entry { file: file.into(), name: file.into(), built_in, fault: Some(e), text: String::new(), sides: (0, 0) },
        };
        let mut all: Vec<Entry> = built_in().iter().map(|b| entry(b.0, !self.has(b.0))).collect();
        all.extend(own.iter().filter(|n| !built_in().iter().any(|b| b.0.eq_ignore_ascii_case(n))).map(|n| entry(n, false)));
        all
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    #[test]
    fn files() {
        // a folder of this test's own; only the files made here are deleted, by name
        let dir = std::env::temp_dir().join(std::format!("summoner-skirmish-test-{}", std::process::id()));
        let f = Folder(std::format!("{}\\", dir.display()).into_bytes());
        assert_eq!(f.list().iter().filter(|e| e.built_in && e.fault.is_none()).count(), built_in().len());
        let mut s = f.load("border-raid").unwrap();
        s.name = "Mine".into();
        f.save("mine", &s).unwrap();
        assert_eq!(f.load("MINE"), Ok(s.clone()));
        // over a file that is there, and a built-in one hidden
        s.hero_level = 9;
        f.save("mine", &s).unwrap();
        f.save("border-raid", &s).unwrap();
        assert_eq!((f.load("mine").unwrap().hero_level, f.load("border-raid").unwrap().hero_level), (9, 9));
        std::fs::write(dir.join("wrong.txt"), "enemy = 41 x Golem, level 1").unwrap();
        std::fs::write(dir.join("not.a.name.txt"), "").unwrap();
        std::fs::write(dir.join("long.txt"), std::vec![b'#'; MAX_FILE + 1]).unwrap();
        let l = f.list();
        assert_eq!(l.iter().skip(built_in().len()).map(|e| e.file.as_str()).collect::<Vec<_>>(), ["long", "mine", "wrong"]);
        assert!(!l[1].built_in && l[1].file == "border-raid" && l[1].name == "Mine");
        assert_eq!(l.last().unwrap().fault.as_deref(), Some("wrong.txt: The enemy has 41 fighters; at most 40."));
        assert!(f.load("long").unwrap_err().contains("too long"));
        // nothing outside the folder, nothing unsound written
        for bad in ["..\\mine", "a/b", "", "nul"] {
            assert!(f.save(bad, &s).is_err() && f.load(bad).is_err() && f.remove(bad).is_err());
        }
        s.hero_level = 99;
        assert!(f.save("bad", &s).is_err() && !f.has("bad"));
        for n in ["border-raid", "mine", "wrong", "long"] {
            f.remove(n).unwrap();
        }
        assert_eq!(f.load("border-raid").unwrap().name, "Border raid");
        std::fs::remove_file(dir.join("not.a.name.txt")).unwrap();
        std::fs::remove_dir(&dir).unwrap(); // only an empty folder goes
    }
}
