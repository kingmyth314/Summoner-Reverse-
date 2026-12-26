//! The mods of the running game: read once, when the game sets up its files (vfile.rs file_init), and used by File::find. With no active mod nothing
//! is read, nothing is kept, and `on()` is false.
use super::disk::{self, Mod, Place, Shelf};
use super::{archive, names, order};
use crate::files::{Packfile, PackfileEntry};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_void, CStr};
use core::ptr::null_mut;
use windows_sys::Win32::System::Environment::GetCommandLineA;

/// Packfile::flags of a mod's archive (the game's own have 0, or 1 on the disc). Its `unk24` is then the number of its path in PATHS.
pub const MOD_ARCHIVE: i32 = 0x100;

enum Ready {
    Loose(Vec<u8>),
    Packed(*mut PackfileEntry),
}

struct Run {
    mods: Vec<Mod>,
    index: Vec<order::Hit<Ready>>,
}

static mut ON: bool = false;
static mut RUN: Run = Run { mods: Vec::new(), index: Vec::new() };
static mut PATHS: Vec<Vec<u8>> = Vec::new();
/// Why no mod runs, when the player wants some.
static mut NONE: Option<String> = None;
/// [Mods] as it was at the start.
static mut WANTED: Option<Vec<String>> = None;

const MARKER: &[u8] = b"mods\\starting.txt";
const REPORT: &[u8] = b"mods\\last-start.txt";

/// Is there anything of a mod to find?
#[inline(always)]
pub fn on() -> bool {
    unsafe { ON }
}

unsafe fn run() -> &'static mut Run {
    &mut *(&raw mut RUN)
}

fn root() -> Vec<u8> {
    extern "C" {
        static install_path: [u8; 0x100];
    }
    unsafe { CStr::from_ptr((&raw const install_path).cast()).to_bytes().to_vec() }
}

fn in_root(name: &[u8]) -> Vec<u8> {
    [&root()[..], name].concat()
}

/// From file_init, once the game's own archives are open.
pub unsafe fn start() {
    if crate::host_api::ini_int(c"Mods".as_ptr(), c"Enabled".as_ptr(), 0) == 0 {
        return;
    }
    let root = root();
    let want = Shelf::at(&root).active();
    let off = names::switched_off(CStr::from_ptr(GetCommandLineA().cast()).to_bytes());
    let mods: Vec<Mod> = if off { Vec::new() } else { want.iter().map(|f| disk::read_mod(&root, f)).collect() };
    let mut why = None;
    if off {
        why = Some(String::from("The game was started with -nomods."));
    } else if mods.iter().any(|m| m.fault.is_none()) {
        // A start with mods that never got to the menu leaves the marker behind. The same mods, unchanged, are not tried again.
        let mark = format!("{:016x}", mark(&mods));
        let old = disk::small_file(&in_root(MARKER), 4096);
        if old.is_some_and(|o| o.starts_with(mark.as_bytes())) {
            why = Some(String::from("The last start with these mods did not get to the menu, so the game started without them. It tries again when a mod \
                                     is changed, moved, or turned on or off, or when mods\\starting.txt is deleted."));
        } else {
            let text = format!("{mark}\r\nThe game is starting with mods. If this file stays, the start failed, and the next one leaves the mods out.\r\n");
            let _ = disk::write_file(&in_root(MARKER), text.as_bytes(), false);
            use_mods(mods.into_iter().filter(|m| m.fault.is_none()).collect());
        }
    }
    NONE = why;
    WANTED = Some(want);
    report();
}

/// From the end of GameInit: the tables are read, the menu comes.
pub unsafe fn started() {
    if on() {
        disk::delete_file(&in_root(MARKER));
    }
}

fn mark(mods: &[Mod]) -> u64 {
    mods.iter().filter(|m| m.fault.is_none()).fold(1, |h: u64, m| {
        m.folder.bytes().fold(h.rotate_left(7) ^ m.mark, |h, c| (h ^ c.to_ascii_lowercase() as u64).wrapping_mul(0x100_0000_01b3))
    })
}

/// Makes the index. The game keeps pointers to entries of open files, so entries are never freed (`reread` adds new ones).
unsafe fn use_mods(mods: Vec<Mod>) {
    let paths = &mut *(&raw mut PATHS);
    let mut all = Vec::with_capacity(mods.len());
    for m in &mods {
        let packs: Vec<*mut Packfile> = m.archives.iter().map(|p| {
            let mut name = [0u8; 32]; // for traces only: the path is in PATHS
            let plain = &p[..p.len() - 1];
            let short = names::base(plain);
            let n = short.len().min(31);
            name[..n].copy_from_slice(&short[..n]);
            paths.push(p.clone());
            Box::into_raw(Box::new(Packfile { name, flags: MOD_ARCHIVE, unk24: paths.len() as i32 - 1, num_files: 0, entries: null_mut(), file_size: 0 }))
        }).collect();
        all.push(m.files.iter().map(|(name, place)| {
            let ready = match place {
                Place::Loose(path) => Ready::Loose(path.clone()),
                Place::Packed { archive, sector, size } => {
                    let own: &'static mut [u8] = [&name[..], b"\0"].concat().leak();
                    Ready::Packed(Box::into_raw(Box::new(PackfileEntry {
                        hash: crate::files::hash_bytes(name), name: own.as_mut_ptr(), sector: *sector as i32, size: *size, packfile: packs[*archive],
                        hdd_file: null_mut(), cd_file: null_mut(),
                    })))
                }
            };
            (name.clone(), ready)
        }).collect());
    }
    *run() = Run { mods, index: order::index(all) };
    ON = !run().index.is_empty();
}

unsafe fn hit(name: *const u8) -> Option<&'static order::Hit<Ready>> {
    if !ON || name.is_null() {
        return None;
    }
    order::find(&run().index, names::base(CStr::from_ptr(name.cast()).to_bytes()))
}

/// For File::find: the path (closed by a NUL, 250 bytes at most) and the archive's entry, or a null entry for a loose file. A packed file's path
/// is only for show, as in the game.
pub unsafe fn find(name: *const u8) -> Option<(*const u8, *mut PackfileEntry)> {
    hit(name).map(|h| match &h.place {
        Ready::Loose(p) => (p.as_ptr(), null_mut()),
        Ready::Packed(e) => (c"".as_ptr().cast(), *e),
    })
}

/// For the two readers that open a path themselves (a movie, a level's loose .eax). Some(""): the mod has it in an archive, where they cannot read;
/// the game's own file must not come before it.
pub unsafe fn loose(name: *const u8) -> Option<*const u8> {
    find(name).map(|(p, _)| p)
}

/// The path of a mod's archive; None for one of the game's.
pub unsafe fn archive_path(flags: i32, number: i32) -> Option<*const u8> {
    if flags & MOD_ARCHIVE == 0 {
        return None;
    }
    let paths = &*(&raw const PATHS);
    paths.get(number as usize).map(|p| p.as_ptr())
}

/// Does this path lie in the mods folder? Such a file is never deleted, renamed or written by the game.
pub unsafe fn is_in_mods(path: *const u8) -> bool {
    if !ON {
        return false;
    }
    let (p, m) = (CStr::from_ptr(path.cast()).to_bytes(), in_root(b"mods\\"));
    p.len() >= m.len() && p[..m.len()].eq_ignore_ascii_case(&m)
}

// ---- For a page and the script editor -------------------------------------------------------------------------------------------------------

/// The mods this game runs with, the first one first.
pub fn running() -> &'static [Mod] {
    unsafe { &run().mods }
}

/// Why it runs with none although the player wants some.
pub fn why_none() -> Option<&'static str> {
    unsafe { (*(&raw const NONE)).as_deref() }
}

/// Does the player's choice differ from what this game started with?
pub fn restart_needed(shelf: &Shelf) -> bool {
    let now = shelf.enabled().then(|| shelf.active());
    let then = unsafe { &*(&raw const WANTED) };
    now.as_deref().unwrap_or(&[]) != then.as_deref().unwrap_or(&[])
}

/// The folder of the mod whose file of this name the game uses; None: the game's own.
pub fn owner_of(file: &CStr) -> Option<&'static str> {
    unsafe { hit(file.as_ptr().cast()).map(|h| run().mods[h.owner].folder.as_str()) }
}

/// Reads the running mods again, after a file was written into one of them: a new file is found from now on. The mods and their order stay those
/// of the start; one that has a fault now keeps what it had.
pub fn reread() {
    unsafe {
        let root = root();
        let old = core::mem::take(&mut run().mods);
        use_mods(old.into_iter().map(|o| {
            let new = disk::read_mod(&root, &o.folder);
            if new.fault.is_none() { new } else { o }
        }).collect());
    }
}

/// mods\last-start.txt: what the game made of the mods, until and beside a page that shows it.
unsafe fn report() {
    let shelf = Shelf::at(&root());
    let mut s = String::from("The mods at the last start of the game. The later mod in the list wins over the earlier one.\r\n\r\n");
    if let Some(w) = why_none() {
        s += &format!("Without mods: {w}\r\n\r\n");
    }
    for (i, e) in shelf.list().iter().enumerate() {
        let state = match (&e.fault, e.on) {
            (Some(f), true) => format!("LEFT OUT: {f}"),
            (Some(f), false) => format!("off (and it would be left out: {f})"),
            (None, true) => format!("on, {} file{}", e.files, if e.files == 1 { "" } else { "s" }),
            (None, false) => String::from("off"),
        };
        s += &format!("{}. {} (mods\\{}): {state}\r\n", i + 1, e.info.name, e.folder);
        for n in &e.notes {
            s += &format!("   {n}\r\n");
        }
    }
    let both = disk::conflicts(running());
    if !both.is_empty() {
        s += "\r\nFiles that more than one mod has:\r\n";
        for c in both {
            s += &format!("{}: {} (used: {})\r\n", c.file, c.mods.join(", "), c.mods.last().map_or("", |m| m));
        }
    }
    let _ = disk::write_file(&in_root(REPORT), s.as_bytes(), false);
}

const _: () = assert!(archive::SECTOR == crate::files::SECTOR as usize && core::mem::size_of::<*mut c_void>() == 8);
