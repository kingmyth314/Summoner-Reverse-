//! The mods folder on the disk. A mod is read and checked as a whole; anything wrong with it leaves it out, with the reason in the player's words.
//! Nothing here writes into a mod except `Shelf::create`, and `place` only names a file for the script editor.
use super::info::{self, Info};
use super::names::{self, Kind};
use super::{archive, order};
use crate::settings::ini::{key, z, Ini, Key};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_ACP};
use windows_sys::Win32::Storage::FileSystem::{
    CreateDirectoryW, CreateFileW, DeleteFileW, FindClose, FindFirstFileW, FindNextFileW, GetFileSizeEx, ReadFile, SetFilePointerEx, WriteFile, CREATE_ALWAYS,
    CREATE_NEW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_BEGIN, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, WIN32_FIND_DATAW,
};

/// [Mods] in summonerfix.ini: Enabled=1 is the player's yes to mods at all, Active the folders that are on, in their order.
pub static ENABLED: Key = key!("Mods", "Enabled");
pub static ACTIVE: Key = key!("Mods", "Active");
/// 100 names of 40 letters and the bars between them.
const ACTIVE_ROOM: usize = 4200;

/// The game keeps a file's path in 259 bytes and a sound's in 256.
const PATH_MAX: usize = 250;
const FILES_MAX: usize = 20_000;
const DEPTH_MAX: usize = 8;
const FOLDERS_MAX: usize = 500;

#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// The path, with its closing NUL.
    Loose(Vec<u8>),
    /// In the mod's archive of this number.
    Packed { archive: usize, sector: u32, size: u32 },
}

#[derive(Default)]
pub struct Mod {
    pub folder: String,
    /// `info.name` is the folder's when mod.txt has none.
    pub info: Info,
    /// Name in small letters and place; of two with one name the later counts.
    pub files: Vec<(Vec<u8>, Place)>,
    /// The archives' paths, each with its closing NUL.
    pub archives: Vec<Vec<u8>>,
    /// Why the mod is left out.
    pub fault: Option<String>,
    /// What is no fault but worth saying.
    pub notes: Vec<String>,
    /// Changes when a file of the mod does.
    pub mark: u64,
}

/// A path in the system's letters (what the game uses) as Windows' wide ones, closed.
fn wide(path: &[u8]) -> Vec<u16> {
    let p = z(path);
    unsafe {
        let n = MultiByteToWideChar(CP_ACP, 0, p.as_ptr(), p.len() as i32, null_mut(), 0).max(0);
        let mut w = vec![0u16; n as usize + 1];
        MultiByteToWideChar(CP_ACP, 0, p.as_ptr(), p.len() as i32, w.as_mut_ptr(), n);
        w
    }
}

fn why(e: u32) -> String {
    String::from_utf8_lossy(&crate::editor_backup::reason(e)).into_owned()
}

struct Item {
    /// None: letters outside plain ASCII.
    name: Option<String>,
    /// For a message.
    shown: String,
    folder: bool,
    link: bool,
    size: u64,
    time: u64,
}

fn item(d: &WIN32_FIND_DATAW) -> Item {
    let n = &d.cFileName[..d.cFileName.iter().position(|&c| c == 0).unwrap_or(d.cFileName.len())];
    let ascii: Option<String> = n.iter().map(|&c| if (0x20..0x7f).contains(&c) { Some(c as u8 as char) } else { None }).collect();
    // links and mount points; a file that OneDrive keeps in the cloud also has the attribute, but not this bit of the tag
    let link = d.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && d.dwReserved0 & 0x2000_0000 != 0;
    Item {
        shown: ascii.clone().unwrap_or_else(|| String::from_utf16_lossy(n)),
        name: ascii,
        folder: d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0,
        link,
        size: (d.nFileSizeHigh as u64) << 32 | d.nFileSizeLow as u64,
        time: (d.ftLastWriteTime.dwHighDateTime as u64) << 32 | d.ftLastWriteTime.dwLowDateTime as u64,
    }
}

/// The items `pattern` matches, by name; Err: Windows' error number.
fn dir(pattern: &[u8]) -> Result<Vec<Item>, u32> {
    let mut v = Vec::new();
    unsafe {
        let mut d: WIN32_FIND_DATAW = core::mem::zeroed();
        let h = FindFirstFileW(wide(pattern).as_ptr(), &mut d);
        if h == INVALID_HANDLE_VALUE {
            let e = GetLastError();
            return if e == ERROR_FILE_NOT_FOUND || e == ERROR_PATH_NOT_FOUND { Ok(v) } else { Err(e) };
        }
        loop {
            let i = item(&d);
            if i.shown != "." && i.shown != ".." {
                v.push(i);
            }
            if v.len() > FILES_MAX || FindNextFileW(h, &mut d) == 0 {
                break;
            }
        }
        FindClose(h);
    }
    v.sort_by_cached_key(|i| i.shown.to_ascii_lowercase());
    Ok(v)
}

struct Open(HANDLE);
impl Open {
    fn read(path: &[u8]) -> Result<Open, u32> {
        let h = unsafe { CreateFileW(wide(path).as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut()) };
        if h == INVALID_HANDLE_VALUE { Err(unsafe { GetLastError() }) } else { Ok(Open(h)) }
    }
    fn size(&self) -> Option<u64> {
        let mut n = 0i64;
        if unsafe { GetFileSizeEx(self.0, &mut n) } != 0 { u64::try_from(n).ok() } else { None }
    }
    fn fill(&self, at: u64, b: &mut [u8]) -> bool {
        let mut got = 0u32;
        let Ok(len) = u32::try_from(b.len()) else { return false };
        unsafe {
            SetFilePointerEx(self.0, at as i64, null_mut(), FILE_BEGIN) != 0 && ReadFile(self.0, b.as_mut_ptr(), len, &mut got, null_mut()) != 0 && got == len
        }
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

/// A small file, None when it is not there or larger than `max`.
pub fn small_file(path: &[u8], max: usize) -> Option<Vec<u8>> {
    let f = Open::read(path).ok()?;
    let n = f.size().filter(|&n| n <= max as u64)?;
    let mut b = vec![0u8; n as usize];
    f.fill(0, &mut b).then_some(b)
}

/// `new`: only when no file is there.
pub fn write_file(path: &[u8], text: &[u8], new: bool) -> Result<(), u32> {
    unsafe {
        let h = CreateFileW(wide(path).as_ptr(), GENERIC_WRITE, 0, null(), if new { CREATE_NEW } else { CREATE_ALWAYS }, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return Err(GetLastError());
        }
        let mut n = 0;
        let ok = WriteFile(h, text.as_ptr(), text.len() as u32, &mut n, null_mut()) != 0 && n as usize == text.len();
        let e = GetLastError();
        CloseHandle(h);
        if ok { Ok(()) } else { Err(e) }
    }
}

pub fn delete_file(path: &[u8]) {
    unsafe {
        DeleteFileW(wide(path).as_ptr());
    }
}

impl Mod {
    /// The bytes of one of its files, None when it is larger than `max` or cannot be read.
    pub fn read(&self, place: &Place, max: usize) -> Option<Vec<u8>> {
        match place {
            Place::Loose(p) => small_file(&p[..p.len() - 1], max),
            Place::Packed { archive: a, sector, size } => {
                let mut b = vec![0u8; Some(*size as usize).filter(|&n| n <= max)?];
                let f = Open::read(self.archives.get(*a)?).ok()?;
                f.fill(*sector as u64 * archive::SECTOR as u64, &mut b).then_some(b)
            }
        }
    }
}

fn mix(mark: &mut u64, b: &[u8]) {
    for &c in b {
        *mark = (*mark ^ c as u64).wrapping_mul(0x100_0000_01b3);
    }
}

/// Reads and checks the mod in `<root>mods\<folder>` (`root` with its closing backslash).
pub fn read_mod(root: &[u8], folder: &str) -> Mod {
    let mut m = Mod { folder: folder.into(), mark: 0xcbf2_9ce4_8422_2325, ..Mod::default() };
    m.fault = fill(&mut m, root).err();
    if m.fault.is_some() {
        m.files.clear();
        m.archives.clear();
    }
    if m.info.name.is_empty() {
        m.info.name = folder.into();
    }
    m
}

fn fill(m: &mut Mod, root: &[u8]) -> Result<(), String> {
    if !names::folder_ok(m.folder.as_bytes()) {
        return Err(names::BAD_FOLDER.into());
    }
    let base = [root, b"mods\\", m.folder.as_bytes()].concat();
    match dir(&base).map_err(why)?.first() {
        None => return Err("The folder is not there any more.".into()),
        Some(i) if !i.folder => return Err("This is a file. A mod is a folder.".into()),
        Some(i) if i.link => return Err("The folder is a link to another place. That is not allowed.".into()),
        _ => {}
    }
    if let Some(b) = small_file(&[&base[..], b"\\mod.txt"].concat(), info::MAX_FILE) {
        m.info = info::read(&b);
    }

    let mut loose = Vec::new();
    let mut packs = Vec::new();
    let mut todo = vec![(Vec::new(), 0usize)];
    let (mut seen, mut others) = (0, 0);
    while let Some((sub, depth)) = todo.pop() {
        let here = [&base[..], b"\\", &sub].concat();
        if here.len() > PATH_MAX {
            return Err(format!("The path of its folder {} is too long for the game. Shorter names help.", String::from_utf8_lossy(&sub)));
        }
        for i in dir(&[&here[..], b"*"].concat()).map_err(|e| format!("A folder of it cannot be read: {}", why(e)))? {
            let shown = [&String::from_utf8_lossy(&sub), i.shown.as_str()].concat();
            seen += 1;
            if seen > FILES_MAX {
                return Err(format!("It has more than {FILES_MAX} files."));
            }
            if i.link {
                return Err(format!("{shown} is a link to another place. That is not allowed."));
            }
            let name = i.name.as_deref().unwrap_or("").as_bytes();
            if i.folder {
                if !names::folder_ok(name) {
                    return Err(format!("The name of its folder {shown} has letters that are not allowed, or is too long."));
                }
                if depth == DEPTH_MAX {
                    return Err("It has too many folders inside each other.".into());
                }
                todo.push(([&sub[..], name, b"\\"].concat(), depth + 1));
                continue;
            }
            let kind = names::kind(i.shown.as_bytes());
            if kind == Kind::Other {
                others += (!i.shown.eq_ignore_ascii_case("mod.txt")) as usize;
                continue;
            }
            if !names::file_ok(name) {
                return Err(format!("The name of its file {shown} has letters that are not allowed, or is too long."));
            }
            let path = [&here[..], name].concat();
            if path.len() > PATH_MAX {
                return Err(format!("The path of {shown} is too long for the game. Shorter names help."));
            }
            if i.size == 0 || i.size > i32::MAX as u64 {
                return Err(format!("{shown} is {}.", if i.size == 0 { "empty" } else { "larger than 2 GB" }));
            }
            mix(&mut m.mark, shown.as_bytes());
            mix(&mut m.mark, &[i.size.to_le_bytes(), i.time.to_le_bytes()].concat());
            if kind == Kind::Archive { packs.push((shown, path)) } else { loose.push((shown, path, name.to_ascii_lowercase())) }
        }
    }

    packs.sort_by_cached_key(|p| p.0.to_ascii_lowercase());
    for (shown, path) in packs {
        let f = Open::read(&path).map_err(|e| format!("{shown} cannot be read: {}", why(e)))?;
        let len = f.size().unwrap_or(0);
        let list = archive::read(len, &mut |at, b| f.fill(at, b)).map_err(|e| format!("{shown}: {e}."))?;
        let n = m.archives.len();
        let mut names_in = alloc::collections::BTreeSet::new();
        for e in list {
            match names::kind(&e.name) {
                // the game takes the first of two files of one name in an archive
                Kind::Data if names_in.insert(e.name.clone()) => m.files.push((e.name, Place::Packed { archive: n, sector: e.sector, size: e.size })),
                Kind::Data => {}
                Kind::Movie => m.notes.push(format!("{} is in {shown}. The game plays a movie only as a file of its own.", archive::shown(&e.name))),
                _ => others += 1,
            }
        }
        m.archives.push(z(&path));
    }
    loose.sort_by_cached_key(|l| l.0.to_ascii_lowercase());
    let mut last = alloc::collections::BTreeMap::new();
    for (shown, path, name) in loose {
        Open::read(&path).map_err(|e| format!("{shown} cannot be read: {}", why(e)))?;
        if let Some(first) = last.insert(name.clone(), shown.clone()) {
            m.notes.push(format!("{first} and {shown} have the same name. The game uses {shown}."));
        }
        m.files.push((name, Place::Loose(z(&path))));
    }
    if m.files.is_empty() {
        return Err("There is no file in it that the game can use.".into());
    }
    if others != 0 {
        m.notes.push(format!("{others} other file{} not for the game.", if others == 1 { " is" } else { "s are" }));
    }
    Ok(())
}

/// What a page shows of one mod.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub folder: String,
    pub info: Info,
    pub on: bool,
    pub fault: Option<String>,
    pub notes: Vec<String>,
    /// How many files the game can use.
    pub files: usize,
}

/// A file that more than one active mod has: the folders in their order; the last one's file is the one used.
#[derive(Clone, PartialEq, Debug)]
pub struct Conflict {
    pub file: String,
    pub mods: Vec<String>,
}

/// Writes the folders that are on into the ini.
pub fn store(ini: &Ini, list: &[String]) -> Result<(), u32> {
    ini.set(&ACTIVE, order::text(list).as_bytes())
}

/// The mods of one game folder and the player's choice of them. Every call reads the disk, so what it says is what is there now; a running game
/// follows at its next start (`super::game::restart_needed`).
pub struct Shelf {
    root: Vec<u8>,
    ini: Ini,
}

impl Shelf {
    /// `root`: the game's folder with its closing backslash.
    pub fn at(root: &[u8]) -> Shelf {
        let ini = Ini::new();
        ini.set_path(&[root, b"summonerfix.ini"].concat());
        Shelf { root: root.into(), ini }
    }

    /// The folder of the running exe; also right for the settings window, which runs without the game.
    pub fn of_game() -> Shelf {
        Shelf::at(&crate::settings::folder())
    }

    /// Is there a mods folder?
    pub fn is_there(&self) -> bool {
        dir(&[&self.root[..], b"mods"].concat()).is_ok_and(|d| d.first().is_some_and(|i| i.folder))
    }

    /// [Mods] Enabled, the one switch for all of them.
    pub fn enabled(&self) -> bool {
        self.ini.int(&ENABLED, 0) != 0
    }

    pub fn enable(&self, on: bool) -> Result<(), String> {
        self.ini.set(&ENABLED, if on { b"1" } else { b"0" }).map_err(why)
    }

    /// The folders that are on, the first one first.
    pub fn active(&self) -> Vec<String> {
        order::parse(&self.ini.str(&ACTIVE, "", ACTIVE_ROOM))
    }

    fn store(&self, list: &[String]) -> Result<(), String> {
        store(&self.ini, list).map_err(why)
    }

    /// Puts a mod on (at the end of the order) or off.
    pub fn set_on(&self, folder: &str, on: bool) -> Result<(), String> {
        let mut l = self.active();
        if !order::set_on(&mut l, folder, on) {
            return Err(if names::folder_ok(folder.as_bytes()) { format!("At most {} mods can be on.", order::MAX_ON) } else { names::BAD_FOLDER.into() });
        }
        self.store(&l)
    }

    /// Moves an active mod down (`by` > 0: stronger) or up; Ok(false) when it is at the end already.
    pub fn move_by(&self, folder: &str, by: i32) -> Result<bool, String> {
        let mut l = self.active();
        Ok(order::move_by(&mut l, folder, by) && self.store(&l).map(|_| true)?)
    }

    /// Every mod, on or off, one after the other: `f` ends it with false.
    pub fn each(&self, f: &mut dyn FnMut(Mod) -> bool) {
        for i in dir(&[&self.root[..], b"mods\\*"].concat()).unwrap_or_default().iter().filter(|i| i.folder).take(FOLDERS_MAX) {
            if !f(read_mod(&self.root, &i.shown)) {
                return;
            }
        }
    }

    /// The active mods in their order, then the others by name.
    pub fn list(&self) -> Vec<Entry> {
        self.list_with_files().into_iter().map(|e| e.0).collect()
    }

    /// The same, each with the names of its files.
    pub fn list_with_files(&self) -> Vec<(Entry, Vec<Vec<u8>>)> {
        let active = self.active();
        let mut v: Vec<_> = active.iter().map(|f| self.entry(f, true)).collect();
        for i in dir(&[&self.root[..], b"mods\\*"].concat()).unwrap_or_default().iter().filter(|i| i.folder).take(FOLDERS_MAX) {
            if order::position(&active, &i.shown).is_none() {
                v.push(self.entry(&i.shown, false));
            }
        }
        v
    }

    fn entry(&self, folder: &str, on: bool) -> (Entry, Vec<Vec<u8>>) {
        let m = read_mod(&self.root, folder);
        let e = Entry { folder: m.folder, info: m.info, on, fault: m.fault, notes: m.notes, files: m.files.len() };
        (e, m.files.into_iter().map(|f| f.0).collect())
    }

    /// The files that two or more of the active, sound mods bring.
    pub fn conflicts(&self) -> Vec<Conflict> {
        conflicts(&self.active().iter().map(|f| read_mod(&self.root, f)).filter(|m| m.fault.is_none()).collect::<Vec<_>>())
    }

    /// Makes the folder of a new mod with its mod.txt. Err when there is one of that name.
    pub fn create(&self, folder: &str, info: &Info) -> Result<(), String> {
        if !names::folder_ok(folder.as_bytes()) {
            return Err(names::BAD_FOLDER.into());
        }
        let mods = [&self.root[..], b"mods"].concat();
        let new = [&mods[..], b"\\", folder.as_bytes()].concat();
        let make = |p: &[u8]| if unsafe { CreateDirectoryW(wide(p).as_ptr(), null()) } != 0 { Ok(()) } else { Err(unsafe { GetLastError() }) };
        make(&mods).or_else(|e| if e == ERROR_ALREADY_EXISTS { Ok(()) } else { Err(why(e)) })?;
        make(&new).map_err(|e| if e == ERROR_ALREADY_EXISTS { "There is a mod in a folder of this name.".into() } else { why(e) })?;
        write_file(&[&new[..], b"\\mod.txt"].concat(), info::write(info).as_bytes(), true).map_err(why)
    }

    /// Where a program may write the data file `file` of a mod (the script editor's Save): the file of that name the mod has already, else a new
    /// one in its folder. The path is inside the mod's folder, without a link on the way. Err also for a mod with a fault, except an empty one.
    pub fn place(&self, folder: &str, file: &str) -> Result<Vec<u8>, String> {
        if !names::file_ok(file.as_bytes()) || names::kind(file.as_bytes()) != Kind::Data {
            return Err(format!("\"{}\" is no name for a file of a mod.", archive::shown(file.as_bytes())));
        }
        let m = read_mod(&self.root, folder);
        let new = [&self.root[..], b"mods\\", folder.as_bytes(), b"\\", file.as_bytes()].concat();
        match m.fault {
            // the first file of a new mod
            Some(_) if names::folder_ok(folder.as_bytes()) && self.only_mod_txt(folder) => {}
            Some(e) => return Err(e),
            None => {}
        }
        let name = file.to_ascii_lowercase().into_bytes();
        let have = m.files.iter().rev().find_map(|(n, p)| match p {
            Place::Loose(p) if *n == name => Some(p[..p.len() - 1].to_vec()),
            _ => None,
        });
        let path = have.unwrap_or(new);
        if path.len() > PATH_MAX { Err("The path is too long for the game.".into()) } else { Ok(path) }
    }

    /// A real folder with no more in it than files the game does not use.
    fn only_mod_txt(&self, folder: &str) -> bool {
        let base = [&self.root[..], b"mods\\", folder.as_bytes()].concat();
        dir(&base).is_ok_and(|d| d.first().is_some_and(|i| i.folder && !i.link))
            && dir(&[&base[..], b"\\*"].concat()).is_ok_and(|d| d.iter().all(|i| !i.folder && !i.link && names::kind(i.shown.as_bytes()) == Kind::Other))
    }
}

/// The files that two or more of these mods bring.
pub fn conflicts(mods: &[Mod]) -> Vec<Conflict> {
    let files: Vec<Vec<Vec<u8>>> = mods.iter().map(|m| m.files.iter().map(|f| f.0.clone()).collect()).collect();
    order::shared(&files)
        .into_iter()
        .map(|s| Conflict { file: String::from_utf8_lossy(&s.name).into_owned(), mods: s.mods.iter().map(|&i| mods[i].folder.clone()).collect() })
        .collect()
}
