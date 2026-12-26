//! Round 17 (2026-12-25, notes/r17-edsave.md): a Save of the script editor that a player can use. Not in the original.
//!
//! What a Save does here, around the editor's own writers (`editor_files`):
//! 1. **Copies first.** Every file the Save will change goes into `data\editor-backups\<date>_<time>\<level>\`, one new folder per Save.
//!    A file that is still packed in a `.vpp` is taken out of it into `packed\` there.
//! 2. **New files are written whole, aside**, in `data\editor-backups\working\`. The two table writers read and replace the table they find
//!    under `path_tables` / `path_tables_levels`; for the time of the call those two paths point at the working folder (`Redirect`), so a
//!    table that exists only in the `.vpp` needs no loose copy in the game's folders.
//! 3. **Then they are exchanged**, by renames only (no disk space needed). If one fails, the renames are taken back.
//!
//! The results lie where the original's Save puts them: the new files in the game folder itself, the old script beside its place as `.bak`,
//! an old loose table gone. The game reads `data\...` first, then the game folder, then the `.vpp` (`vfile.rs`, `find_in_path`).
//!
//! `data\editor-backups\editor-files.txt` lists what the editor has made and what was there before the first Save, for `undo`:
//! `path <tab> wrote|removed <tab> size <tab> hash <tab> origin`, the origin being a copy in one of the dated folders, or `-`.
//! Undo moves a file only if its size and hash are still what the editor wrote; it deletes nothing.
//!
//! Round 20 (2026-12-26, notes/r20-editor.md): a Save can go into a mod instead (`Place`). Then the new files lie in the mod's folder, what they
//! replace is copied to `<date>_<time>\<level>\mod\`, and neither the game's files nor the list for `undo` are touched.
//!
//! The first half knows nothing of the game (the settings window can call it without one, `cargo test` runs it); `game` has the hooks.

use crate::mods::{disk, names, Info, Shelf};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, SYSTEMTIME};
use windows_sys::Win32::Storage::FileSystem::{
    CopyFileA, CreateDirectoryA, CreateFileA, DeleteFileA, FlushFileBuffers, GetFileAttributesA, GetFileSize, MoveFileExA, ReadFile,
    RemoveDirectoryA, SetFilePointer, WriteFile, CREATE_ALWAYS, CREATE_NEW, DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_READONLY, FILE_BEGIN,
    FILE_FLAG_DELETE_ON_CLOSE, FILE_SHARE_READ, FILE_SHARE_WRITE, INVALID_FILE_ATTRIBUTES, MOVEFILE_WRITE_THROUGH, OPEN_EXISTING,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

type Bytes = Vec<u8>;

/// Where a Save goes.
#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// The game's own folder, as in the original.
    Game,
    /// The mod in this folder of `mods\`.
    Mod(String),
    /// A mod that this Save makes.
    New(String),
}

const BACKUPS: &[u8] = b"data\\editor-backups";
const WORKING: &[u8] = b"data\\editor-backups\\working";
const LIST: &[u8] = b"data\\editor-backups\\editor-files.txt";
/// The temporary table's name: it exists (empty) before the writer opens it, so `File::open` writes it in the working folder.
pub const TEMP_TABLE: &[u8] = b"0.int";

const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_SHARING_VIOLATION: u32 = 32;
const ERROR_LOCK_VIOLATION: u32 = 33;
const ERROR_HANDLE_DISK_FULL: u32 = 39;
const ERROR_DISK_FULL: u32 = 112;
const ERROR_FILE_EXISTS: u32 = 80;
const ERROR_ALREADY_EXISTS: u32 = 183;

/// What a Save could not do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// a copy could not be made
    Backup,
    /// a file could not be exchanged
    Replace,
    /// a new file is not whole
    Incomplete,
    /// the table is neither loose nor packed
    NoTable,
    /// the name typed is no file name
    BadName,
    /// the mod cannot take the file: `file` is the reason, a sentence
    Mod,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Fail {
    pub what: What,
    pub file: Bytes,
    pub error: u32,
    /// false: an old file could not be put back; it lies in the working folder
    pub restored: bool,
}

fn fail<T>(what: What, file: &[u8], error: u32) -> Result<T, Fail> {
    Err(Fail { what, file: file.to_vec(), error, restored: true })
}

pub fn cat(parts: &[&[u8]]) -> Bytes {
    parts.concat()
}

fn same_path(a: &[u8], b: &[u8]) -> bool {
    a.eq_ignore_ascii_case(b)
}

// ---- files -------------------------------------------------------------------------------------------------------------

/// The game's folder, with its closing backslash. Every path below is relative to it.
#[derive(Clone)]
pub struct Root(Bytes);

impl Root {
    pub fn new(dir: &[u8]) -> Root {
        let mut r = dir.to_vec();
        if r.last() != Some(&b'\\') {
            r.push(b'\\');
        }
        Root(r)
    }
    fn z(&self, rel: &[u8]) -> Bytes {
        cat(&[&self.0, rel, b"\0"])
    }
    fn shelf(&self) -> Shelf {
        Shelf::at(&self.0)
    }
    fn attributes(&self, rel: &[u8]) -> u32 {
        unsafe { GetFileAttributesA(self.z(rel).as_ptr()) }
    }
    fn write_protected(&self, rel: &[u8]) -> bool {
        self.exists(rel) && self.attributes(rel) & FILE_ATTRIBUTE_READONLY != 0
    }
    fn exists(&self, rel: &[u8]) -> bool {
        let a = self.attributes(rel);
        a != INVALID_FILE_ATTRIBUTES && a & FILE_ATTRIBUTE_DIRECTORY == 0
    }
    /// Every folder on the way to `rel` (a file).
    fn make_dirs_for(&self, rel: &[u8]) {
        for (i, c) in rel.iter().enumerate() {
            if *c == b'\\' {
                unsafe { CreateDirectoryA(self.z(&rel[..i]).as_ptr(), core::ptr::null()) };
            }
        }
    }
    /// Never over an existing file.
    fn rename(&self, from: &[u8], to: &[u8]) -> Result<(), u32> {
        self.make_dirs_for(to);
        if unsafe { MoveFileExA(self.z(from).as_ptr(), self.z(to).as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
            return Err(unsafe { GetLastError() });
        }
        Ok(())
    }
    /// Never over an existing file; the copy is not write-protected.
    fn copy(&self, from: &[u8], to: &[u8]) -> Result<(), u32> {
        self.make_dirs_for(to);
        if unsafe { CopyFileA(self.z(from).as_ptr(), self.z(to).as_ptr(), 1) } == 0 {
            return Err(unsafe { GetLastError() });
        }
        self.flush(to)
    }
    fn delete(&self, rel: &[u8]) {
        unsafe { DeleteFileA(self.z(rel).as_ptr()) };
    }
    fn remove_dir(&self, rel: &[u8]) -> bool {
        unsafe { RemoveDirectoryA(self.z(rel).as_ptr()) != 0 }
    }
    /// The bytes on the disk, not in the cache only.
    fn flush(&self, rel: &[u8]) -> Result<(), u32> {
        unsafe {
            let h = CreateFileA(self.z(rel).as_ptr(), GENERIC_WRITE, FILE_SHARE_READ, core::ptr::null(), OPEN_EXISTING, 0, core::ptr::null_mut());
            // a write-protected copy cannot be opened for writing; it is complete all the same
            if h == INVALID_HANDLE_VALUE {
                let e = GetLastError();
                return if e == ERROR_ACCESS_DENIED { Ok(()) } else { Err(e) };
            }
            let ok = FlushFileBuffers(h) != 0;
            let e = GetLastError();
            CloseHandle(h);
            if ok { Ok(()) } else { Err(e) }
        }
    }
    fn read(&self, rel: &[u8]) -> Result<Bytes, u32> {
        read_at(&self.z(rel), 0, None)
    }
    fn write(&self, rel: &[u8], data: &[u8]) -> Result<(), u32> {
        self.make_dirs_for(rel);
        unsafe {
            let h = CreateFileA(self.z(rel).as_ptr(), GENERIC_WRITE, 0, core::ptr::null(), CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
            if h == INVALID_HANDLE_VALUE {
                return Err(GetLastError());
            }
            let mut n = 0u32;
            let ok = WriteFile(h, data.as_ptr(), data.len() as u32, &mut n, core::ptr::null_mut()) != 0 && FlushFileBuffers(h) != 0;
            let e = GetLastError();
            CloseHandle(h);
            if !ok {
                return Err(e);
            }
            if n as usize != data.len() {
                return Err(ERROR_DISK_FULL);
            }
        }
        Ok(())
    }
    /// Whether the folder of the file `rel` takes a new file: a folder can let its files go and take none, and then the old file could not come back.
    fn takes_a_file(&self, rel: &[u8]) -> Result<(), u32> {
        unsafe {
            let h = CreateFileA(self.z(&cat(&[rel, b".new"])).as_ptr(), DELETE, 0, core::ptr::null(), CREATE_NEW, FILE_FLAG_DELETE_ON_CLOSE, core::ptr::null_mut());
            if h == INVALID_HANDLE_VALUE {
                let e = GetLastError();
                return if e == ERROR_FILE_EXISTS { Ok(()) } else { Err(e) };
            }
            CloseHandle(h);
        }
        Ok(())
    }
    fn stamp_of(&self, rel: &[u8]) -> Option<Stamp> {
        self.read(rel).ok().map(|d| Stamp::of(&d))
    }
}

fn read_at(path_z: &[u8], offset: i32, size: Option<u32>) -> Result<Bytes, u32> {
    unsafe {
        let h: HANDLE = CreateFileA(path_z.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, core::ptr::null(), OPEN_EXISTING, 0, core::ptr::null_mut());
        if h == INVALID_HANDLE_VALUE {
            return Err(GetLastError());
        }
        let want = size.unwrap_or_else(|| GetFileSize(h, core::ptr::null_mut()));
        let mut data = alloc::vec![0u8; want as usize];
        let mut n = 0u32;
        SetFilePointer(h, offset, core::ptr::null_mut(), FILE_BEGIN);
        let ok = ReadFile(h, data.as_mut_ptr(), want, &mut n, core::ptr::null_mut()) != 0;
        let e = GetLastError();
        CloseHandle(h);
        if !ok {
            return Err(e);
        }
        if n != want {
            return Err(ERROR_HANDLE_DISK_FULL); // shorter than its directory says
        }
        Ok(data)
    }
}

/// Size and FNV-1a of a file: whether it is still what the editor wrote.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stamp {
    pub size: u64,
    pub hash: u64,
}
impl Stamp {
    pub fn of(data: &[u8]) -> Stamp {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in data {
            h = (h ^ *b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Stamp { size: data.len() as u64, hash: h }
    }
}

/// "2026-12-25_14-30-05", local time.
pub fn time_stamp() -> Bytes {
    let mut t: SYSTEMTIME = unsafe { core::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond).into_bytes()
}

/// A new folder `data\editor-backups\<stamp><suffix>`, never one that is there already.
fn new_folder(root: &Root, stamp: &[u8], suffix: &[u8]) -> Result<Bytes, u32> {
    root.make_dirs_for(&cat(&[BACKUPS, b"\\x"]));
    for i in 1..1000 {
        let n = if i == 1 { Bytes::new() } else { format!("_{i}").into_bytes() };
        let dir = cat(&[BACKUPS, b"\\", stamp, suffix, &n]);
        if unsafe { CreateDirectoryA(root.z(&dir).as_ptr(), core::ptr::null()) } != 0 {
            return Ok(dir);
        }
        let e = unsafe { GetLastError() };
        if e != ERROR_ALREADY_EXISTS {
            return Err(e);
        }
    }
    Err(ERROR_ALREADY_EXISTS)
}

// ---- the list of what the editor made ------------------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
struct Entry {
    path: Bytes,
    /// what the editor left there; None: it took the file away
    wrote: Option<Stamp>,
    /// the copy of what was there before the editor's first Save
    origin: Option<Bytes>,
}

fn parse_list(text: &[u8]) -> Vec<Entry> {
    let mut v = Vec::new();
    for line in text.split(|c| *c == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || line[0] == b';' {
            continue;
        }
        let f: Vec<&[u8]> = line.split(|c| *c == b'\t').collect();
        if f.len() != 5 {
            continue;
        }
        let num = |s: &[u8], radix| core::str::from_utf8(s).ok().and_then(|s| u64::from_str_radix(s, radix).ok());
        let wrote = match (f[1], num(f[2], 10), num(f[3], 16)) {
            (b"wrote", Some(size), Some(hash)) => Some(Stamp { size, hash }),
            (b"removed", ..) => None,
            _ => continue,
        };
        v.push(Entry { path: f[0].to_vec(), wrote, origin: if f[4] == b"-" { None } else { Some(f[4].to_vec()) } });
    }
    v
}

fn list_text(list: &[Entry]) -> Bytes {
    let mut t = b"; The files Summoner's script editor made or took away, so that they can be undone (the settings window's\r\n; \"undo\" button). \
Please leave this file alone. path, wrote or removed, size, hash, copy of the file that was there before\r\n"
        .to_vec();
    for e in list {
        t.extend_from_slice(&e.path);
        match e.wrote {
            Some(s) => t.extend_from_slice(format!("\twrote\t{}\t{:016x}\t", s.size, s.hash).as_bytes()),
            None => t.extend_from_slice(b"\tremoved\t0\t0\t"),
        }
        t.extend_from_slice(e.origin.as_deref().unwrap_or(b"-"));
        t.extend_from_slice(b"\r\n");
    }
    t
}

fn read_list(root: &Root) -> Result<Vec<Entry>, u32> {
    match root.read(LIST) {
        Ok(t) => Ok(parse_list(&t)),
        Err(ERROR_FILE_NOT_FOUND) | Err(3) => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

// ---- one Save ------------------------------------------------------------------------------------------------------------

/// Where a packed file lies: the archive's path (with its NUL), the offset in it, the size.
pub struct Pack {
    pub archive_z: Bytes,
    pub offset: i32,
    pub size: u32,
}

/// What the game reads now under a file's name.
#[derive(Default)]
pub struct Found {
    /// its path (with its NUL), when it is a loose file
    pub loose_z: Option<Bytes>,
    pub pack: Option<Pack>,
}

struct Target {
    name: Bytes,
    /// where the new file goes, relative to the game folder
    out: Bytes,
    /// `data\scripts`, `data\tables` ...: where the game looks first
    dir: &'static [u8],
    table: bool,
    /// the old file ends with "#End" (a script always does)
    has_end: bool,
}

pub struct Save {
    root: Root,
    /// never `New`
    place: Place,
    /// this Save made the mod's folder, and also `mods` itself
    made_mod: Option<bool>,
    level: Bytes,
    folder: Bytes,
    /// (the file's path, its copy)
    copies: Vec<(Bytes, Bytes)>,
    /// every file made in the dated folder, for a Save that comes to nothing
    made: Vec<Bytes>,
    targets: Vec<Target>,
    /// the renames done, to take back
    moves: Vec<(Bytes, Bytes)>,
    held: Vec<Bytes>,
}

/// Round 20: where a Save puts a file, relative to the game folder: the ONE place that decides it. `dir` is the folder the game knows the file by
/// (`data\scripts`, `data\tables\levels`, `data\tables`). The original's Save puts all of them in the game folder itself. In a mod it is the file
/// of that name the mod has already, else a new one in its folder; Err: why the mod cannot take it.
pub fn output_path(root: &Root, place: &Place, _dir: &[u8], name: &[u8]) -> Result<Bytes, String> {
    let folder = match place {
        Place::Game => return Ok(name.to_vec()),
        Place::Mod(f) | Place::New(f) => f,
    };
    let path = root.shelf().place(folder, &String::from_utf8_lossy(name))?;
    path.strip_prefix(&root.0[..]).map(|p| p.to_vec()).ok_or_else(|| "The mod is not in the game's folder.".into())
}
/// Is the file that a Save would replace write-protected?
pub fn write_protected(root: &Root, place: &Place, dir: &[u8], name: &[u8]) -> bool {
    match place {
        Place::Game => root.write_protected(name) || root.write_protected(&cat(&[dir, b"\\", name])),
        Place::Mod(_) => output_path(root, place, dir, name).is_ok_and(|p| root.write_protected(&p)),
        Place::New(_) => false,
    }
}
/// Has this place a file of its own of this name? For the game's folder only a loose one counts.
pub fn has_file(root: &Root, place: &Place, dir: &[u8], name: &[u8]) -> bool {
    match place {
        Place::Game => root.exists(name) || root.exists(&cat(&[dir, b"\\", name])),
        Place::Mod(f) => {
            let small = name.to_ascii_lowercase();
            disk::read_mod(&root.0, f).files.iter().any(|x| x.0 == small)
        }
        Place::New(_) => false,
    }
}
fn no_mod<T>(folder: &str, why: &str) -> Result<T, Fail> {
    let why: String = if why.chars().count() > 120 { why.chars().take(118).chain("..".chars()).collect() } else { why.into() };
    let stop = if why.ends_with(['.', '!', '?']) { "" } else { "." };
    fail(What::Mod, format!("the mod \"{folder}\" cannot take it. {why}{stop}").as_bytes(), 0)
}

fn working(name: &[u8]) -> Bytes {
    cat(&[WORKING, b"\\", name])
}

fn good_name(name: &[u8]) -> bool {
    !name.is_empty() && !name.iter().any(|c| *c < 32 || b"\\/:*?\"<>|".contains(c))
}

fn ends_with_end(data: &[u8]) -> bool {
    let line = data.split(|c| *c == b'\n').rev().map(|l| l.trim_ascii()).find(|l| !l.is_empty());
    line.is_some_and(|l| l.starts_with(b"#End"))
}

impl Save {
    pub fn begin(root: Root, level: &[u8], stamp: &[u8], place: Place) -> Result<Save, Fail> {
        root.make_dirs_for(&working(b"x"));
        // A game that stopped in the middle of a Save leaves files here: they are kept, under a name of their own. (An empty folder goes.)
        if !root.remove_dir(WORKING) {
            let to = new_folder(&root, stamp, b"_unfinished").map_err(|e| Fail { what: What::Backup, file: WORKING.to_vec(), error: e, restored: true })?;
            root.remove_dir(&to);
            if let Err(e) = root.rename(WORKING, &to) {
                return fail(What::Backup, WORKING, e);
            }
        }
        root.make_dirs_for(&working(b"x"));
        let folder = match new_folder(&root, stamp, b"") {
            Ok(f) => f,
            Err(e) => return fail(What::Backup, BACKUPS, e),
        };
        let level = if good_name(level) { level.to_vec() } else { b"level".to_vec() };
        let mut s = Save { root, place, made_mod: None, level, folder, copies: Vec::new(), made: Vec::new(), targets: Vec::new(), moves: Vec::new(), held: Vec::new() };
        if let Place::New(name) = s.place.clone() {
            // last, so that nothing after it fails without `abort`
            let first = !s.root.shelf().is_there();
            let r = s.root.shelf().create(&name, &Info { name: name.clone(), text: "Made with the game's script editor.".into(), ..Info::default() });
            if let Err(why) = r {
                if first {
                    s.root.remove_dir(b"mods");
                }
                s.abort();
                return no_mod(&name, &why);
            }
            s.made_mod = Some(first);
            s.place = Place::Mod(name);
        }
        Ok(s)
    }
    pub fn place(&self) -> &Place {
        &self.place
    }
    /// After `commit`: the text of a file as it was written.
    pub fn written(&self, name: &[u8]) -> Option<Bytes> {
        self.targets.iter().find(|t| same_path(&t.name, name)).and_then(|t| self.root.read(&t.out).ok())
    }

    fn keep(&mut self, rel: &[u8]) -> Result<(), Fail> {
        if !self.root.exists(rel) {
            return Ok(());
        }
        // of a mod's file only the name: its path can be so long that a longer one is none for Windows
        let to = match self.place {
            Place::Game => cat(&[&self.folder, b"\\", &self.level, b"\\", rel]),
            _ => cat(&[&self.folder, b"\\", &self.level, b"\\mod\\", names::base(rel)]),
        };
        self.made.push(to.clone());
        if let Err(e) = self.root.copy(rel, &to) {
            return fail(What::Backup, rel, e);
        }
        self.copies.push((rel.to_vec(), to));
        Ok(())
    }

    /// A file the Save will write. Its copies are made here; for a table also the working copy the writer reads.
    pub fn add(&mut self, name: &[u8], dir: &'static [u8], table: bool, found: Found) -> Result<(), Fail> {
        if !good_name(name) {
            return fail(What::BadName, name, 0);
        }
        let first = cat(&[dir, b"\\", name]);
        let out = match output_path(&self.root, &self.place, dir, name) {
            Ok(o) => o,
            Err(why) => return no_mod(self.folder_of_mod(), &why),
        };
        let packed = cat(&[&self.folder, b"\\", &self.level, b"\\packed\\", name]);
        let bad = |e| Fail { what: What::Backup, file: name.to_vec(), error: e, restored: true };
        let unpack = |p: &Pack| read_at(&p.archive_z, p.offset, Some(p.size)).map_err(bad);
        // what a table is written from
        let mut now = None;
        if let Place::Mod(folder) = self.place.clone() {
            self.keep(&out)?;
            if self.root.exists(&out) {
                now = Some(self.root.read(&out).map_err(bad)?);
            } else {
                // the mod's own file in one of its archives: the new one lies beside the archive and wins
                let m = disk::read_mod(&self.root.0, &folder);
                let small = name.to_ascii_lowercase();
                if let Some((_, p)) = m.files.iter().rev().find(|f| f.0 == small) {
                    let Some(d) = m.read(p, 64 << 20) else { return Err(bad(ERROR_HANDLE_DISK_FULL)) };
                    self.made.push(packed.clone());
                    self.root.write(&packed, &d).map_err(bad)?;
                    now = Some(d);
                } else if table {
                    now = match found {
                        Found { loose_z: Some(p), .. } => Some(read_at(&p, 0, None).map_err(bad)?),
                        Found { pack: Some(p), .. } => Some(unpack(&p)?),
                        _ => None,
                    };
                }
            }
        } else {
            self.keep(&first)?;
            self.keep(&out)?;
            if !table {
                self.keep(&cat(&[&first, b".bak"]))?;
                self.keep(&cat(&[&out, b".bak"]))?;
            }
            // what the game reads now
            if let Some(r) = [&first[..], &out].into_iter().find(|r| self.root.exists(r)) {
                if table {
                    now = Some(self.root.read(r).map_err(bad)?);
                }
            } else if let Some(p) = found.pack {
                self.made.push(packed.clone());
                let d = unpack(&p)?;
                self.root.write(&packed, &d).map_err(bad)?;
                now = Some(d);
            }
        }
        let mut has_end = true;
        if table {
            let Some(data) = now else { return fail(What::NoTable, name, 0) };
            has_end = ends_with_end(&data);
            if let Err(e) = self.root.write(&working(name), &data).and_then(|_| self.root.write(&working(TEMP_TABLE), b"")) {
                return fail(What::Backup, name, e);
            }
        }
        self.targets.push(Target { name: name.to_vec(), out, dir, table, has_end });
        Ok(())
    }
    fn folder_of_mod(&self) -> &str {
        match &self.place {
            Place::Game => "",
            Place::Mod(f) | Place::New(f) => f,
        }
    }

    /// Another empty temporary file for the second table (the first writer renamed the first one).
    pub fn new_temp(&self) -> bool {
        self.root.write(&working(TEMP_TABLE), b"").is_ok()
    }

    /// The new script lies in the game folder under a temporary name: into the working folder.
    pub fn take_script(&mut self, temp: &[u8]) -> Result<(), Fail> {
        let name = self.targets.iter().find(|t| !t.table).map(|t| t.name.clone()).unwrap_or_default();
        match self.root.rename(temp, &working(&name)) {
            Ok(()) => Ok(()),
            Err(e) => {
                self.root.delete(temp);
                fail(What::Incomplete, &name, e)
            }
        }
    }

    fn do_move(&mut self, from: &[u8], to: &[u8], name: &[u8]) -> Result<(), Fail> {
        if let Err(e) = self.root.rename(from, to) {
            return fail(What::Replace, name, e);
        }
        self.moves.push((from.to_vec(), to.to_vec()));
        Ok(())
    }
    fn hold(&mut self, rel: &[u8], name: &[u8]) -> Result<(), Fail> {
        if !self.root.exists(rel) {
            return Ok(());
        }
        let to = working(&cat(&[format!("old{}-", self.held.len()).as_bytes(), rel.rsplit(|c| *c == b'\\').next().unwrap_or(rel)]));
        self.do_move(rel, &to, name)?;
        self.held.push(to);
        Ok(())
    }

    /// Every new file is there and whole: exchange them. After an error, `abort`.
    pub fn commit(&mut self) -> Result<(), Fail> {
        let mut changes: Vec<(Bytes, Option<Stamp>)> = Vec::new();
        for t in &self.targets {
            let w = working(&t.name);
            let whole = self.root.flush(&w).and_then(|_| self.root.read(&w));
            let data = whole.or_else(|e| fail(What::Incomplete, &t.name, e))?;
            if data.is_empty() || (t.has_end && !ends_with_end(&data)) {
                return fail(What::Incomplete, &t.name, ERROR_DISK_FULL);
            }
            let first = cat(&[t.dir, b"\\", &t.name]);
            let out = t.out.clone();
            for old in [&first, &out] {
                if (self.place == Place::Game || *old == out) && self.root.exists(old) {
                    self.root.takes_a_file(old).or_else(|e| fail(What::Replace, &t.name, e))?;
                }
            }
            if self.place != Place::Game {
                continue;
            }
            let (has_first, has_root) = (self.root.exists(&first), self.root.exists(&out));
            if has_first {
                changes.push((first.clone(), None));
            }
            if !t.table && (has_first || has_root) {
                let old = if has_first { first } else { out.clone() };
                let stamp = self.copy_of(&old).and_then(|c| self.root.stamp_of(&c));
                changes.push((cat(&[&old, b".bak"]), stamp));
            }
            changes.push((out, Some(Stamp::of(&data))));
        }
        if self.place == Place::Game {
            self.commit_list(changes)?;
        }
        for i in 0..self.targets.len() {
            let (name, table) = (self.targets[i].name.clone(), self.targets[i].table);
            let first = cat(&[self.targets[i].dir, b"\\", &name]);
            let out = self.targets[i].out.clone();
            if self.place != Place::Game {
                // a mod's folder gets no .bak: the copy is in the dated folder
            } else if table {
                self.hold(&first, &name)?;
            } else {
                // the original's backup: the old script beside its place
                let old = [&first[..], &out[..]].into_iter().find(|r| self.root.exists(r)).map(|r| r.to_vec());
                if let Some(old) = old {
                    let bak = cat(&[&old, b".bak"]);
                    self.hold(&bak, &name)?;
                    self.do_move(&old, &bak, &name)?;
                }
            }
            self.hold(&out, &name)?;
            self.do_move(&working(&name), &out, &name)?;
        }
        // Done. The files held back all have their copy in the dated folder.
        self.about();
        for h in core::mem::take(&mut self.held) {
            self.root.delete(&h);
        }
        self.clean_working();
        self.moves.clear();
        self.made_mod = None;
        Ok(())
    }

    /// The list for `undo`, before the files: after a stop between here and the last rename it names files that do not match, which undo leaves alone.
    fn commit_list(&mut self, changes: Vec<(Bytes, Option<Stamp>)>) -> Result<(), Fail> {
        let mut list = read_list(&self.root).or_else(|e| fail(What::Replace, LIST, e))?;
        for (path, wrote) in changes {
            let before = self.copy_of(&path);
            match list.iter_mut().find(|e| same_path(&e.path, &path)) {
                Some(e) => {
                    // a file put there by someone else since the last Save is an original of its own
                    if before.is_some() && before.as_ref().and_then(|c| self.root.stamp_of(c)) != e.wrote {
                        e.origin = before;
                    }
                    e.wrote = wrote;
                }
                None => list.push(Entry { path, wrote, origin: before }),
            }
        }
        list.retain(|e| e.wrote.is_some() || e.origin.is_some());
        let new_list = working(b"list.new");
        if let Err(e) = self.root.write(&new_list, &list_text(&list)) {
            return fail(What::Replace, LIST, e);
        }
        self.hold(LIST, LIST)?;
        self.do_move(&new_list, LIST, LIST)
    }

    fn copy_of(&self, rel: &[u8]) -> Option<Bytes> {
        self.copies.iter().find(|(p, _)| same_path(p, rel)).map(|(_, c)| c.clone())
    }

    /// A note for whoever opens the dated folder.
    fn about(&self) {
        if let Place::Mod(folder) = &self.place {
            let t = format!("Files of the mod \"{folder}\" as they were before this Save of Summoner's script editor.\r\nTo put them back by hand, copy what is inside \
                             \"mod\" into the mod's folder, over the files of the same names (not the folder \"packed\": those files are still in\r\nthe mod's .vpp \
                             archive; to use them again, take the editor's file of that name out of the mod's folder).\r\nNo such folders here: the files were new.\r\n");
            let _ = self.root.write(&cat(&[&self.folder, b"\\about.txt"]), t.as_bytes());
            return;
        }
        let t = cat(&[b"The files as they were before this Save of Summoner's script editor.\r\nTo put them back by hand, copy what is inside the folder \"", &self.level,
            b"\" over the game folder (not the folder \"packed\": those files are still in the game's .vpp archives;\r\nto use them again, take the editor's file of that name out of the game folder).\r\n"]);
        let _ = self.root.write(&cat(&[&self.folder, b"\\about.txt"]), &t);
    }

    fn clean_working(&self) {
        for t in &self.targets {
            self.root.delete(&working(&t.name));
        }
        self.root.delete(&working(TEMP_TABLE));
        self.root.delete(&working(b"list.new"));
        self.root.remove_dir(WORKING);
    }

    /// Nothing was saved: take the renames back and the copies away. False: an old file could not go back; everything stays where it is.
    pub fn abort(mut self) -> bool {
        while let Some((from, to)) = self.moves.pop() {
            if self.root.rename(&to, &from).is_err() {
                return false;
            }
        }
        self.clean_working();
        for m in &self.made {
            self.root.delete(m);
        }
        // the folders, the deepest first; one that is not empty stays
        for m in &self.made {
            for i in (self.folder.len()..m.len()).rev().filter(|i| m[*i] == b'\\') {
                self.root.remove_dir(&m[..i]);
            }
        }
        self.root.remove_dir(&self.folder);
        // a mod made for nothing: its mod.txt, then the empty folders
        if let (Some(first), Place::Mod(f)) = (self.made_mod, &self.place) {
            let dir = cat(&[b"mods\\", f.as_bytes()]);
            self.root.delete(&cat(&[&dir, b"\\mod.txt"]));
            self.root.remove_dir(&dir);
            if first {
                self.root.remove_dir(b"mods");
            }
        }
        true
    }
}

// ---- undo ------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Undone {
    /// editor files moved into the last backup folder
    pub moved: i32,
    /// files from before the editor put back
    pub restored: i32,
    /// files changed by someone else since: left alone
    pub left: i32,
    /// files that could not be moved or put back (still listed)
    pub failed: i32,
}

/// Something undo would do for this entry.
fn pending(root: &Root, e: &Entry) -> bool {
    match e.wrote {
        Some(w) => root.exists(&e.path) && root.stamp_of(&e.path).is_none_or(|s| s == w),
        None => e.origin.is_some() && !root.exists(&e.path),
    }
}

/// How many files undo would touch.
pub fn count(root: &Root) -> i32 {
    read_list(root).map(|l| l.iter().filter(|e| pending(root, e)).count() as i32).unwrap_or(1)
}

/// Every editor file goes into a last dated folder; what was there before the editor comes back.
pub fn undo(root: &Root, stamp: &[u8]) -> Result<Undone, u32> {
    let mut u = Undone::default();
    let list = read_list(root)?;
    if list.is_empty() {
        return Ok(u);
    }
    let folder = new_folder(root, stamp, b"_undone")?;
    let mut still = Vec::new();
    // first every editor file out of the way, then the old ones back
    let mut back = Vec::new();
    for e in list {
        if e.wrote.is_none() {
            back.push(e);
        } else if pending(root, &e) {
            match root.rename(&e.path, &cat(&[&folder, b"\\", &e.path])) {
                Ok(()) => {
                    u.moved += 1;
                    back.push(Entry { wrote: None, ..e });
                }
                Err(_) => {
                    u.failed += 1;
                    still.push(e);
                }
            }
        } else if root.exists(&e.path) {
            u.left += 1;
        } else {
            back.push(Entry { wrote: None, ..e }); // the player deleted it: only the old file is missing
        }
    }
    for e in back {
        let Some(origin) = &e.origin else { continue };
        if root.exists(&e.path) {
            u.left += 1;
        } else if root.copy(origin, &e.path).is_ok() {
            u.restored += 1;
        } else {
            u.failed += 1;
            still.push(e);
        }
    }
    // The old list goes into the folder too. A file still listed keeps its line.
    let old = cat(&[&folder, b"\\editor-files.txt"]);
    if root.rename(LIST, &old).is_err() {
        u.failed += 1; // it stays: what is done is not pending any more
    } else if !still.is_empty() && root.write(LIST, &list_text(&still)).is_err() {
        root.delete(LIST);
        let _ = root.copy(&old, LIST);
    }
    Ok(u)
}

/// The reason of a Windows error, in the player's words.
pub fn reason(error: u32) -> Bytes {
    match error {
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION => b"another program has it open".to_vec(),
        ERROR_ACCESS_DENIED => b"it is write-protected or another program has it open".to_vec(),
        ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL => b"the disk is full".to_vec(),
        e => format!("Windows error {e}").into_bytes(),
    }
}

/// The text of the editor's "Error!" box.
pub fn message(f: &Fail) -> Bytes {
    let r = reason(f.error);
    let head = match f.what {
        What::Backup => cat(&[b"Not saved: no backup copy of \"", &f.file, b"\" could be made (", &r, b")."]),
        What::Replace => cat(&[b"Not saved: \"", &f.file, b"\" could not be replaced (", &r, b")."]),
        What::Incomplete => cat(&[b"Not saved: the new \"", &f.file, b"\" could not be written completely (", &r, b")."]),
        What::NoTable => cat(&[b"Not saved: the game has no file \"", &f.file, b"\"."]),
        What::BadName => cat(&[b"Not saved: \"", &f.file, b"\" is not a file name."]),
        What::Mod => cat(&[b"Not saved: ", &f.file]),
    };
    if f.restored {
        cat(&[&head, b" The old files are unchanged."])
    } else {
        cat(&[&head, b" An old file could not be put back either: it is in data\\editor-backups\\working."])
    }
}

// ---- the settings window's two calls (no game needed) ----------------------------------------------------------------------

#[cfg(not(test))]
mod api {
    use super::*;
    use core::ffi::{c_char, c_int, CStr};

    extern "C" {
        fn rs_host_display_dir() -> *const c_char;
    }

    unsafe fn root_of(game_dir: *const c_char) -> Root {
        Root::new(CStr::from_ptr(if game_dir.is_null() { rs_host_display_dir() } else { game_dir }).to_bytes())
    }

    /// How many files of the script editor there are to undo (0: none). `game_dir` NULL: the exe's folder.
    #[no_mangle]
    pub unsafe extern "C" fn rs_editor_backup_count(game_dir: *const c_char) -> c_int {
        count(&root_of(game_dir))
    }

    /// Undoes all files of the script editor: they move into `data\editor-backups\<date>_undone\`, the files from before the editor come
    /// back, nothing is deleted. Returns 0, or 1 if a file could not be moved (try again once no program has it open). `text` (`size` bytes,
    /// may be NULL) gets what was done, for a message box.
    #[no_mangle]
    pub unsafe extern "C" fn rs_editor_backup_undo(game_dir: *const c_char, text: *mut c_char, size: c_int) -> c_int {
        let (line, r) = match undo(&root_of(game_dir), &time_stamp()) {
            Ok(u) if u == Undone::default() => (format!("There are no files of the script editor."), 0),
            Ok(u) => {
                let mut s = format!("Moved {} file(s) of the script editor to data\\editor-backups; put {} older file(s) back.", u.moved, u.restored);
                if u.left > 0 {
                    s += &format!(" {} file(s) were changed since and were left alone.", u.left);
                }
                if u.failed > 0 {
                    s += &format!(" {} file(s) could not be moved: close the programs that use them and try again.", u.failed);
                }
                (s, (u.failed > 0) as c_int)
            }
            Err(e) => (format!("Nothing was undone: {}.", core::str::from_utf8(&reason(e)).unwrap_or("error")), 1),
        };
        if !text.is_null() && size > 0 {
            let n = line.len().min(size as usize - 1);
            core::ptr::copy_nonoverlapping(line.as_ptr(), text as *mut u8, n);
            *text.add(n) = 0;
        }
        r
    }
}

// ---- the hooks of editor_files ---------------------------------------------------------------------------------------------

#[cfg(not(test))]
pub mod game {
    use super::*;
    use crate::files::{Packfile, PackfileEntry};
    use core::ffi::{c_char, c_int, c_void, CStr};
    use core::ptr::addr_of_mut;

    /// script_save_files' result when the message is ours (LAST_FAIL); the original's are 0 to 6.
    pub const RESULT_BACKUP: c_int = 100;
    /// TEMP_TABLE for the C++-style calls.
    pub const TEMP_NAME: &CStr = c"0.int";

    static mut LAST_FAIL: Option<Fail> = None;
    /// The search path of the working folder while a table is written.
    static mut REDIRECTED: c_int = -1;

    extern "C" {
        static mut Packfiles: [Packfile; crate::files::MAX_PACKFILES];
        static mut Num_packfiles: c_int;
        static mut path_tables: c_int;
        static mut path_tables_levels: c_int;
        #[link_name = "rs_vfile_file_make_path"] fn file_make_path(path_id: c_int, name: *const c_char, out: *mut c_char) -> *mut c_char;
        #[link_name = "rs_vfile_file_add_path"] fn file_add_path(dir: *const c_char, exts: *const c_char) -> c_int;
        #[link_name = "rs_vfile_file_remove_path"] fn file_remove_path(path_id: c_int);
        #[link_name = "rs_vfile_File_get_packfile_path"] fn File_get_packfile_path(f: *mut c_void, out: *mut c_char, offset: *mut c_int, max: c_int) -> bool;
    }
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn File_size(f: *mut c_void, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_size(f.cast(), name.cast(), path_id) }

    /// The game folder, as the virtual files have it.
    pub unsafe fn game_root() -> Root {
        let mut p = [0 as c_char; 512];
        file_make_path(0, core::ptr::null(), p.as_mut_ptr());
        Root::new(CStr::from_ptr(p.as_ptr()).to_bytes())
    }

    pub unsafe fn begin(level: *const c_char, place: Place) -> Result<Save, Fail> {
        Save::begin(game_root(), CStr::from_ptr(level).to_bytes(), &time_stamp(), place)
    }

    /// What a Save of this file starts from. `f` found it (or not) as the game does. For the game's folder a running mod does not count: the
    /// file in the game's own archives does.
    pub unsafe fn found(f: *mut c_void, found: bool, name: &CStr, place: &Place) -> Found {
        if !crate::mods::game::on() {
            return Found { loose_z: None, pack: pack_of(f, found) };
        }
        if *place == Place::Game {
            return Found { loose_z: None, pack: game_pack(name.to_bytes()) };
        }
        let pack = pack_of(f, found);
        let loose_z = (found && pack.is_none()).then(|| CStr::from_ptr(addr_of_mut!((*(f as *mut crate::vfile::File)).full_path) as *const c_char).to_bytes_with_nul().to_vec());
        Found { loose_z, pack }
    }
    /// The file in the game's own archives; the first archive that has it wins, as in the game.
    unsafe fn game_pack(name: &[u8]) -> Option<Pack> {
        for i in 0..Num_packfiles as usize {
            let pf = (addr_of_mut!(Packfiles) as *mut Packfile).add(i);
            for j in 0..(*pf).num_files as usize {
                let e: *mut PackfileEntry = (*pf).entries.add(j);
                if !(*e).name.is_null() && CStr::from_ptr((*e).name as *const c_char).to_bytes().eq_ignore_ascii_case(name) {
                    let archive = CStr::from_ptr((*pf).name.as_ptr() as *const c_char).to_bytes();
                    return Some(Pack { archive_z: cat(&[&game_root().0, archive, b"\0"]), offset: (*e).sector << 11, size: (*e).size });
                }
            }
        }
        None
    }
    /// A table while `Redirect` stands: the working copy, which a running mod's file of the same name would hide from the game's own reader.
    pub unsafe fn working_text(name: &CStr, path_id: c_int) -> Option<Option<Bytes>> {
        (path_id == REDIRECTED && crate::mods::game::on()).then(|| game_root().read(&working(name.to_bytes())).ok())
    }

    /// `f`: a File that was looked for (`found`: File::find's answer); packed if its attributes are those of a packfile entry.
    pub unsafe fn pack_of(f: *mut c_void, found: bool) -> Option<Pack> {
        let mut path = [0 as c_char; 512];
        let mut offset = 0;
        if !found || !File_get_packfile_path(f, path.as_mut_ptr(), &mut offset, 512) {
            return None;
        }
        Some(Pack { archive_z: CStr::from_ptr(path.as_ptr()).to_bytes_with_nul().to_vec(), offset, size: File_size(f, core::ptr::null(), 9999999) as u32 })
    }

    pub unsafe fn delete_in_root(name: &CStr) {
        game_root().delete(name.to_bytes());
    }

    /// While it lives the table writers find and write their tables in the working folder.
    pub struct Redirect {
        id: c_int,
        tables: c_int,
        levels: c_int,
    }
    impl Redirect {
        pub unsafe fn new() -> Option<Redirect> {
            let id = file_add_path(c"data\\editor-backups\\working".as_ptr(), c".none".as_ptr());
            if id < 0 {
                return None;
            }
            let r = Redirect { id, tables: path_tables, levels: path_tables_levels };
            path_tables = id;
            path_tables_levels = id;
            REDIRECTED = id;
            Some(r)
        }
    }
    impl Drop for Redirect {
        fn drop(&mut self) {
            unsafe {
                path_tables = self.tables;
                path_tables_levels = self.levels;
                REDIRECTED = -1;
                file_remove_path(self.id);
            }
        }
    }

    /// Takes the Save back and keeps the message for `last_message`.
    pub unsafe fn failed(save: Option<Save>, mut f: Fail) -> c_int {
        f.restored = save.is_none_or(|s| s.abort());
        LAST_FAIL = Some(f);
        RESULT_BACKUP
    }
    /// The text for RESULT_BACKUP, with its NUL.
    pub unsafe fn last_message() -> Bytes {
        let m = (*addr_of_mut!(LAST_FAIL)).as_ref().map(message).unwrap_or_default();
        cat(&[&m, b"\0"])
    }

    /// The names of the packed level and cutscene scripts, for the Load window (file_find_files sees loose files only).
    pub unsafe fn packed_scripts(mut each: impl FnMut(*mut c_char)) {
        // round 20: the scripts of the running mods, which the game's lists of files do not have
        let is_script = |n: &[u8]| n.to_ascii_lowercase().ends_with(b"script.tbl");
        let mut of_mods: Vec<Bytes> = crate::mods::game::running().iter().flat_map(|m| &m.files).filter(|f| is_script(&f.0)).map(|f| cat(&[&f.0, b"\0"])).collect();
        of_mods.sort();
        of_mods.dedup();
        for n in &mut of_mods {
            each(n.as_mut_ptr() as *mut c_char);
        }
        for i in 0..Num_packfiles as usize {
            let pf = (addr_of_mut!(Packfiles) as *mut Packfile).add(i);
            for j in 0..(*pf).num_files as usize {
                let e: *mut PackfileEntry = (*pf).entries.add(j);
                let name = (*e).name as *mut c_char;
                if !name.is_null() && is_script(CStr::from_ptr(name).to_bytes())
                    && !of_mods.iter().any(|m| m.eq_ignore_ascii_case(CStr::from_ptr(name).to_bytes_with_nul())) {
                    each(name);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("editor-backup-test-{}-{name}", std::process::id()));
            fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
        fn root(&self) -> Root {
            Root::new(self.0.to_str().unwrap().as_bytes())
        }
        fn put(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        fn get(&self, rel: &str) -> Option<String> {
            fs::read_to_string(self.0.join(rel)).ok()
        }
        /// Every file, with its text.
        fn all(&self) -> Vec<(String, String)> {
            fn walk(d: &std::path::Path, base: &std::path::Path, v: &mut Vec<(String, String)>) {
                for e in fs::read_dir(d).unwrap() {
                    let p = e.unwrap().path();
                    if p.is_dir() {
                        walk(&p, base, v);
                    } else {
                        v.push((p.strip_prefix(base).unwrap().to_str().unwrap().into(), String::from_utf8_lossy(&fs::read(&p).unwrap()).into_owned()));
                    }
                }
            }
            let mut v = Vec::new();
            walk(&self.0, &self.0, &mut v);
            v.sort();
            v
        }
        /// The archive's stand-in: 3 bytes, then the file.
        fn pack(&self, text: &str) -> Option<Pack> {
            self.put("x.vpp", &format!("abc{text}"));
            Some(Pack { archive_z: self.root().z(b"x.vpp"), offset: 3, size: text.len() as u32 })
        }
        /// A Save of m_script.tbl and level_items.tbl, as script_save_files does it.
        fn save(&self, stamp: &str, script: &str, items: Option<&str>) -> Result<(), Fail> {
            self.save_to(Place::Game, stamp, script, items)
        }
        fn save_to(&self, place: Place, stamp: &str, script: &str, items: Option<&str>) -> Result<(), Fail> {
            let mut s = Save::begin(self.root(), b"m", stamp.as_bytes(), place)?;
            let r = (|| {
                s.add(b"m_script.tbl", b"data\\scripts", false, Found { loose_z: None, pack: self.pack("packed script\r\n#End\r\n") })?;
                if items.is_some() {
                    s.add(b"level_items.tbl", b"data\\tables", true, Found { loose_z: None, pack: self.pack("packed items\r\n#End\r\n") })?;
                }
                self.put("7.int", script);
                s.take_script(b"7.int")?;
                if let Some(t) = items {
                    self.put("data/editor-backups/working/level_items.tbl", t);
                }
                s.commit()
            })();
            r.map_err(|f| Fail { restored: s.abort(), ..f })
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            // Only the files of this test, one by one, then its empty folders.
            for (f, _) in self.all() {
                let _ = fs::remove_file(self.0.join(f));
            }
            fn prune(d: &std::path::Path) {
                for e in fs::read_dir(d).into_iter().flatten().flatten() {
                    prune(&e.path());
                }
                let _ = fs::remove_dir(d);
            }
            prune(&self.0);
        }
    }

    #[test]
    fn packed_saved_twice_undone() {
        let d = Dir::new("packed");
        assert_eq!(count(&d.root()), 0);
        d.save("s1", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap();
        assert_eq!(d.get("m_script.tbl").unwrap(), "one\r\n#End\r\n");
        assert_eq!(d.get("level_items.tbl").unwrap(), "items1\r\n#End\r\n");
        assert_eq!(d.get("data/editor-backups/s1/m/packed/m_script.tbl").unwrap(), "packed script\r\n#End\r\n");
        assert_eq!(d.get("data/editor-backups/s1/m/packed/level_items.tbl").unwrap(), "packed items\r\n#End\r\n");
        assert_eq!(count(&d.root()), 2);
        d.save("s1", "two\r\n#End\r\n", Some("items2\r\n#End\r\n")).unwrap(); // the same second: a folder of its own
        assert_eq!(d.get("data/editor-backups/s1/m/packed/m_script.tbl").unwrap(), "packed script\r\n#End\r\n");
        assert_eq!(d.get("data/editor-backups/s1_2/m/m_script.tbl").unwrap(), "one\r\n#End\r\n");
        assert_eq!(d.get("m_script.tbl.bak").unwrap(), "one\r\n#End\r\n");
        assert_eq!(d.get("m_script.tbl").unwrap(), "two\r\n#End\r\n");
        d.save("s3", "three\r\n#End\r\n", None).unwrap();
        assert_eq!(d.get("data/editor-backups/s3/m/m_script.tbl.bak").unwrap(), "one\r\n#End\r\n");
        assert!(!d.0.join("data/editor-backups/working").exists());
        assert_eq!(count(&d.root()), 3);
        let u = undo(&d.root(), b"s4").unwrap();
        assert_eq!(u, Undone { moved: 3, ..Default::default() });
        assert!(d.all().iter().all(|(f, _)| f.starts_with("data\\editor-backups\\") || f == "x.vpp"), "{:?}", d.all());
        assert_eq!(d.get("data/editor-backups/s4_undone/m_script.tbl").unwrap(), "three\r\n#End\r\n");
        assert_eq!(count(&d.root()), 0);
        assert_eq!(undo(&d.root(), b"s5").unwrap(), Undone::default());
    }

    #[test]
    fn loose_files_come_back() {
        let d = Dir::new("loose");
        d.put("data/scripts/m_script.tbl", "mod\r\n#End\r\n");
        d.put("data/scripts/m_script.tbl.bak", "older mod");
        d.put("data/tables/level_items.tbl", "mod items\r\n#End\r\n");
        d.put("level_items.tbl", "hidden items\r\n#End\r\n");
        let before = d.all();
        d.save("s1", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap();
        // the original's places
        assert_eq!(d.get("m_script.tbl").unwrap(), "one\r\n#End\r\n");
        assert_eq!(d.get("data/scripts/m_script.tbl"), None);
        assert_eq!(d.get("data/scripts/m_script.tbl.bak").unwrap(), "mod\r\n#End\r\n");
        assert_eq!(d.get("data/tables/level_items.tbl"), None);
        assert_eq!(d.get("level_items.tbl").unwrap(), "items1\r\n#End\r\n");
        d.save("s2", "two\r\n#End\r\n", None).unwrap();
        let u = undo(&d.root(), b"s3").unwrap();
        assert_eq!((u.left, u.failed), (0, 0));
        let after: Vec<_> = d.all().into_iter().filter(|(f, _)| !f.starts_with("data\\editor-backups\\") && f != "x.vpp").collect();
        assert_eq!(after, before);
    }

    #[test]
    fn failure_changes_nothing() {
        let d = Dir::new("fail");
        d.put("data/scripts/m_script.tbl", "mod\r\n#End\r\n");
        d.put("level_items.tbl", "mod items\r\n#End\r\n");
        d.pack("packed items\r\n#End\r\n");
        let before = d.all();
        // the last file of the Save is held open by another program, without the right to delete
        use std::os::windows::fs::OpenOptionsExt;
        let lock = fs::OpenOptions::new().read(true).share_mode(1).open(d.0.join("level_items.tbl")).unwrap();
        let f = d.save("s1", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap_err();
        assert_eq!((f.what, f.error, f.restored), (What::Replace, ERROR_SHARING_VIOLATION, true));
        drop(lock);
        assert_eq!(d.all(), before);
        // a script without its end (a full disk)
        let f = d.save("s2", "on", Some("items1\r\n#End\r\n")).unwrap_err();
        assert_eq!(f.what, What::Incomplete);
        let f = d.save("s3", "one\r\n#End\r\n", Some("items1")).unwrap_err();
        assert_eq!((f.what, &f.file[..]), (What::Incomplete, &b"level_items.tbl"[..]));
        assert_eq!(d.all(), before);
        assert_eq!(count(&d.root()), 0);
        // and then it works
        d.save("s4", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap();
        assert_eq!(count(&d.root()), 4);
    }

    #[test]
    fn undo_leaves_other_files_alone() {
        let d = Dir::new("other");
        d.save("s1", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap();
        d.put("m_script.tbl", "the player's own"); // written over the editor's
        assert_eq!(count(&d.root()), 1);
        let u = undo(&d.root(), b"s2").unwrap();
        assert_eq!(u, Undone { moved: 1, left: 1, ..Default::default() });
        assert_eq!(d.get("m_script.tbl").unwrap(), "the player's own");
        // a Save over it: that file is an original now
        d.save("s3", "three\r\n#End\r\n", None).unwrap();
        undo(&d.root(), b"s4").unwrap();
        assert_eq!(d.get("m_script.tbl").unwrap(), "the player's own");
    }

    #[test]
    fn undo_of_a_locked_file_can_be_repeated() {
        let d = Dir::new("undolock");
        d.save("s1", "one\r\n#End\r\n", Some("items1\r\n#End\r\n")).unwrap();
        use std::os::windows::fs::OpenOptionsExt;
        let lock = fs::OpenOptions::new().read(true).share_mode(1).open(d.0.join("level_items.tbl")).unwrap();
        assert_eq!(undo(&d.root(), b"s2").unwrap(), Undone { moved: 1, failed: 1, ..Default::default() });
        drop(lock);
        assert_eq!(count(&d.root()), 1);
        assert_eq!(undo(&d.root(), b"s3").unwrap(), Undone { moved: 1, ..Default::default() });
        assert_eq!(count(&d.root()), 0);
    }

    #[test]
    fn a_stopped_save_is_kept_aside() {
        let d = Dir::new("stopped");
        d.put("data/editor-backups/working/old0-m_script.tbl", "the only copy");
        d.save("s1", "one\r\n#End\r\n", None).unwrap();
        assert_eq!(d.get("data/editor-backups/s1_unfinished/old0-m_script.tbl").unwrap(), "the only copy");
        assert_eq!(d.get("m_script.tbl").unwrap(), "one\r\n#End\r\n");
    }

    /// By hand: undo in a real game folder. EDITOR_UNDO_DIR=<folder> cargo test undo_in_folder -- --ignored --nocapture
    const S1: &str = "one\r\n#End\r\n";
    const I1: &str = "items1\r\n#End\r\n";
    impl Dir {
        /// Every file outside data\editor-backups and the test's archive.
        fn seen(&self) -> Vec<(String, String)> {
            self.all().into_iter().filter(|(f, _)| !f.starts_with("data\\editor-backups\\") && f != "x.vpp").collect()
        }
        /// An archive of one file, as mods/archive.rs wants it.
        fn vpp(&self, rel: &str, name: &str, text: &str) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, crate::mods::archive::tests::make(&[(name, text.as_bytes())])).unwrap();
        }
    }

    #[test]
    fn into_a_mod() {
        let d = Dir::new("mod");
        d.put("data/scripts/m_script.tbl", "the game's\r\n#End\r\n");
        d.put("mods/A/mod.txt", "name = A\r\n");
        d.put("mods/A/sub/M_Script.tbl", "old\r\n#End\r\n");
        let game = d.get("data/scripts/m_script.tbl");
        let a = Place::Mod("A".into());
        assert!(has_file(&d.root(), &a, b"data\\scripts", b"m_script.tbl") && !has_file(&d.root(), &a, b"data\\tables", b"level_items.tbl"));
        d.save_to(a.clone(), "s1", S1, Some(I1)).unwrap();
        // the file it has is replaced where it lies, a new one goes into its folder; no .bak, no list, the game's files alone
        assert_eq!(d.seen().iter().map(|f| f.0.as_str()).collect::<Vec<_>>(),
                   ["data\\scripts\\m_script.tbl", "mods\\A\\level_items.tbl", "mods\\A\\mod.txt", "mods\\A\\sub\\M_Script.tbl"]);
        assert_eq!((d.get("mods/A/sub/M_Script.tbl").as_deref(), d.get("mods/A/level_items.tbl").as_deref()), (Some(S1), Some(I1)));
        assert_eq!(d.get("data/scripts/m_script.tbl"), game);
        assert_eq!(d.get("data/editor-backups/s1/m/mod/M_Script.tbl").unwrap(), "old\r\n#End\r\n");
        assert!(d.get("data/editor-backups/s1/about.txt").unwrap().contains("the mod \"A\""));
        assert!(!d.0.join("data/editor-backups/working").exists() && !d.0.join("data/editor-backups/editor-files.txt").exists());
        // undo knows nothing of it, also beside a Save into the game's folder
        assert_eq!(count(&d.root()), 0);
        d.save("s2", "two\r\n#End\r\n", None).unwrap();
        assert_eq!(count(&d.root()), 3); // the new one, the old one gone from data\scripts, its .bak
        assert_eq!(undo(&d.root(), b"s3").unwrap().failed, 0);
        assert_eq!(d.get("data/scripts/m_script.tbl"), game);
        assert_eq!(d.get("mods/A/sub/M_Script.tbl").as_deref(), Some(S1));
    }

    #[test]
    fn beside_the_mods_archive() {
        let d = Dir::new("modvpp");
        d.vpp("mods/A/a.vpp", "m_script.tbl", "packed in the mod\r\n#End\r\n");
        d.save_to(Place::Mod("a".into()), "s1", S1, None).unwrap();
        assert_eq!(d.get("mods/A/m_script.tbl").as_deref(), Some(S1));
        assert_eq!(d.get("data/editor-backups/s1/m/packed/m_script.tbl").unwrap(), "packed in the mod\r\n#End\r\n");
        // the loose one counts
        let m = disk::read_mod(&d.root().0, "A");
        assert!(matches!(m.files.iter().rev().find(|f| f.0 == b"m_script.tbl").unwrap().1, disk::Place::Loose(_)));
    }

    #[test]
    fn a_new_mod_only_with_its_files() {
        let d = Dir::new("newmod");
        let f = d.save_to(Place::New("My Mod".into()), "s1", "cut of", None).unwrap_err();
        assert_eq!((f.what, f.restored), (What::Incomplete, true));
        for bad in ["a/b", "..", "nul", "", &"x".repeat(41)] {
            assert_eq!(d.save_to(Place::New(bad.into()), "s1", S1, None).unwrap_err().what, What::Mod, "{bad}");
        }
        assert_eq!(d.seen(), []);
        assert!(!d.0.join("mods").exists());
        d.save_to(Place::New("My Mod".into()), "s1", S1, None).unwrap();
        assert_eq!(d.get("mods/My Mod/m_script.tbl").as_deref(), Some(S1));
        assert!(d.get("mods/My Mod/mod.txt").unwrap().starts_with("name = My Mod\r\n"));
        // a second one of the same name is refused and harms nothing
        let before = d.seen();
        assert_eq!(d.save_to(Place::New("my mod".into()), "s2", "two\r\n#End\r\n", None).unwrap_err().what, What::Mod);
        assert_eq!(d.seen(), before);
    }

    #[test]
    fn a_mod_that_cannot_take_it() {
        let d = Dir::new("modfail");
        d.put("mods/Broken/m_script.tbl", S1);
        d.put("mods/Broken/b.vpp", "no archive");
        d.put("mods/A/m_script.tbl", "old\r\n#End\r\n");
        d.put("mods/A/level_items.tbl", "old items\r\n#End\r\n");
        d.pack("packed items\r\n#End\r\n");
        let before = d.all();
        let f = d.save_to(Place::Mod("Broken".into()), "s1", S1, None).unwrap_err();
        assert!(f.what == What::Mod && String::from_utf8(message(&f)).unwrap().starts_with("Not saved: the mod \"Broken\" cannot take it. b.vpp"), "{f:?}");
        assert_eq!(d.save_to(Place::Mod("Not there".into()), "s1", S1, None).unwrap_err().what, What::Mod);
        // the second file is held: the first one comes back
        use std::os::windows::fs::OpenOptionsExt;
        let lock = fs::OpenOptions::new().read(true).share_mode(1).open(d.0.join("mods/A/level_items.tbl")).unwrap();
        let f = d.save_to(Place::Mod("A".into()), "s1", S1, Some(I1)).unwrap_err();
        assert_eq!((f.what, f.restored), (What::Replace, true));
        drop(lock);
        assert_eq!(d.all(), before);
        // write-protected
        let p = d.0.join("mods/A/m_script.tbl");
        let set = |on| { let mut a = fs::metadata(&p).unwrap().permissions(); a.set_readonly(on); fs::set_permissions(&p, a).unwrap() };
        set(true);
        assert!(write_protected(&d.root(), &Place::Mod("A".into()), b"data\\scripts", b"m_script.tbl"));
        set(false);
        assert!(!write_protected(&d.root(), &Place::Mod("A".into()), b"data\\scripts", b"m_script.tbl"));
    }

    #[test]
    #[ignore]
    fn undo_in_folder() {
        let Ok(dir) = std::env::var("EDITOR_UNDO_DIR") else { return };
        let root = Root::new(dir.as_bytes());
        std::println!("before: {} to undo", count(&root));
        std::println!("{:?}", undo(&root, &time_stamp()));
        std::println!("after: {} to undo", count(&root));
    }

    #[test]
    fn names() {
        let d = Dir::new("names");
        let mut s = Save::begin(d.root(), b"m", b"s1", Place::Game).unwrap();
        for n in [&b"*** INVALID FILENAME ***"[..], b"..\\x_cscript.tbl", b""] {
            assert_eq!(s.add(n, b"data\\scripts", false, Found::default()).unwrap_err().what, What::BadName);
        }
        assert_eq!(s.add(b"none.tbl", b"data\\tables", true, Found::default()).unwrap_err().what, What::NoTable);
        // a new cutscene script: nothing to copy
        s.add(b"new_cscript.tbl", b"data\\scripts", false, Found::default()).unwrap();
        assert!(s.abort());
        assert_eq!(d.all(), []);
    }
}
