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

// ---- Saves (saves.rs) -----------------------------------------------------------------------------------------------------------------------

/// Of the save that is being read, when its items are not the game's.
static mut SAVE_MAP: Option<super::saves::Map> = None;
/// The names' hashes of what the loaded save has and the game does not, until the player was told.
static mut LOST: Vec<u32> = Vec::new();

unsafe fn lost(more: impl IntoIterator<Item = u32>) {
    let l = &mut *(&raw mut LOST);
    for h in more {
        if !l.contains(&h) {
            l.push(h);
        }
    }
}

/// The rest of a save whose header is read and was accepted: `read(to, n)` reads its next n bytes. The original reads the thumbnail and then all the
/// rest into place; so does this, unless the save's item list has another length.
pub unsafe fn read_save(sg: *mut crate::ls_core::Savegame, read: &dyn Fn(*mut u8, i32)) {
    let (buffer, items, inventory) = ((*sg).buffer, (*sg).items, (*sg).inventory);
    let from = |start: i32, to: i32| read(buffer.offset(start as isize), to - start);
    let start = (*sg).header.size;
    from(start, start + (*sg).thumbnail.size);
    let start = start + (*sg).thumbnail.size;
    let size = super::saves::items_size(core::slice::from_raw_parts((*sg).header.data, (*sg).header.size as usize));
    let mut saved = Vec::new();
    if size == items.size {
        from(start, (*sg).used);
        saved.extend_from_slice(core::slice::from_raw_parts(items.data, size as usize));
    } else {
        // the header's check let only the size of an item list through (at most 2 KB)
        let at = items.data.offset_from(buffer) as i32;
        from(start, at);
        saved.resize(size as usize, 0);
        read(saved.as_mut_ptr(), size);
        from(at + items.size, (*sg).used);
    }

    use crate::rewire::ls_core as r;
    extern "C" {
        fn rs_item_type_find_by_hash(hash: u32) -> i32;
    }
    let hash = |i| crate::ls_core::rs_ls_core_name_hash_nocase(r::rs_ls_core_cb_item_type_name(i)) as u32;
    const NOT_IDENTIFIED_AT_FIRST: i32 = 8;
    let list: Vec<(u32, bool)> = (0..r::rs_ls_core_cb_num_item_types()).map(|i| (hash(i), r::rs_ls_core_cb_item_type_flags(i) & NOT_IDENTIFIED_AT_FIRST != 0)).collect();
    let now = super::saves::Now { items: &list, find: &|h| rs_item_type_find_by_hash(crate::ls_core::remap_item_hash(h)) };
    SAVE_MAP = None;
    LOST = Vec::new();
    if let Some((map, new)) = super::saves::items(&saved, &now) {
        if new.len() == items.size as usize {
            core::ptr::copy_nonoverlapping(new.as_ptr(), items.data, new.len());
        }
        lost(super::saves::inventory(core::slice::from_raw_parts_mut(inventory.data, inventory.size as usize), &now));
        SAVE_MAP = Some(map);
    }
}

/// A character's record before it is read.
pub unsafe fn save_record(record: *mut u8, size: i32) {
    if let Some(m) = &*(&raw const SAVE_MAP) {
        lost(m.worn(core::slice::from_raw_parts_mut(record, size as usize)));
    }
}

/// An item's index in the save as the game's; negative: the game has no such item.
pub unsafe fn saved_item(index: i32) -> i32 {
    match &*(&raw const SAVE_MAP) {
        Some(m) => {
            let now = m.get(index);
            if now < 0 {
                lost(m.hash(index));
            }
            now
        }
        None => index,
    }
}

/// The save has a character that the level does not.
pub unsafe fn lost_character(name_hash: u32) {
    lost([name_hash]);
}

/// Saves the Load screen left out, and whether the quicksave was refused, until the player was told. Both are as in the original, which says nothing.
static mut HIDDEN: usize = 0;
static mut HIDDEN_TOLD: bool = false;
static mut QUICK_REFUSED: bool = false;

/// The list of saves read a header; 1 is a good one, -1 a level the game does not have, 0 other sizes.
pub unsafe fn listed(result: i32) {
    HIDDEN += (result <= 0) as usize;
}
pub unsafe fn quick_loaded(result: i32) {
    QUICK_REFUSED = result <= 0;
}

/// Every frame without an open page: what the player should know of a save. Lost things in the first quiet moment of play, once.
#[inline(always)]
pub unsafe fn tell_player() {
    if !(*(&raw const LOST)).is_empty() {
        tell();
    }
    if HIDDEN != 0 || QUICK_REFUSED {
        tell_refused();
    }
}

#[cold]
unsafe fn tell_refused() {
    let hidden = core::mem::take(&mut *(&raw mut HIDDEN));
    let quick = core::mem::take(&mut *(&raw mut QUICK_REFUSED));
    // without a mods folder it is what it always was
    if !Shelf::at(&root()).is_there() || !quick && HIDDEN_TOLD {
        return;
    }
    HIDDEN_TOLD |= !quick;
    crate::settings::game_page::tell(if quick { super::saves::QUICK_TEXT.into() } else { super::saves::hidden_text(hidden) });
}

#[cold]
unsafe fn tell() {
    extern "C" {
        static game_flags: i32;
        static interface_cur_screen: i32;
        #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
    }
    const SCREEN_MAIN_MENU: i32 = 14;
    /// A cutscene, the editor, a conversation, no input, the party is dead.
    const NOT_NOW: i32 = 0x20 | 0x80 | 0x100 | 0x10000 | 0x40000;
    if interface_cur_screen == SCREEN_MAIN_MENU {
        LOST = Vec::new(); // the load did not work, or the game was left
        return;
    }
    /// So long the game has to run first: the HUD shows the party after its own first frames.
    const FRAMES: i32 = 20;
    static mut RAN: i32 = 0;
    if gameseq_get_state() != 4 || interface_cur_screen != 0 || game_flags & NOT_NOW != 0 || crate::ui_core::rs_ui_core_ui_message_box_is_active() {
        RAN = 0;
        return;
    }
    RAN += 1;
    if RAN < FRAMES {
        return;
    }
    RAN = 0;
    let all = core::mem::take(&mut *(&raw mut LOST));
    let known = names_of(&all);
    let text = super::saves::lost_text(&known, all.len() - known.len());
    crate::settings::game_page::log(&text);
    crate::settings::game_page::tell(text);
}

/// A save has only the hashes of names. The names are looked for in the mods, on or off, and in the game's own item table and level script.
unsafe fn names_of(hashes: &[u32]) -> Vec<String> {
    extern "C" {
        static level_info: u8;
    }
    /// The script's name in level_info (retired_data.rs).
    const SCRIPT_NAME: usize = 32;
    const TABLE_MAX: usize = 4 << 20;
    let mut found: Vec<Option<String>> = alloc::vec![None; hashes.len()];
    let mut look = |table: &[u8]| {
        for n in super::saves::names(table) {
            let h = crate::ls_core::rs_ls_core_name_hash_nocase([n, b"\0"].concat().as_ptr()) as u32;
            if let Some(f) = hashes.iter().position(|&x| x == h).map(|i| &mut found[i]).filter(|f| f.is_none()) {
                // the game shows no more of "Trader#dock1" than "Trader"
                let n = n.split(|&c| c == b'#').next().unwrap_or(n);
                *f = Some(n.iter().map(|&c| if (0x20..0x7f).contains(&c) { c as char } else { '?' }).collect());
            }
        }
        found.iter().any(|f| f.is_none())
    };
    let script = [CStr::from_ptr((&raw const level_info).add(SCRIPT_NAME).cast()).to_bytes(), b"_script.tbl\0"].concat();
    let mut go_on = true;
    for name in [&b"items.tbl\0"[..], &script] {
        if let Some(t) = packed(name, TABLE_MAX).filter(|_| go_on) {
            go_on = look(&t);
        }
    }
    if go_on {
        Shelf::at(&root()).each(&mut |m| m.files.iter().filter(|f| f.0.ends_with(b".tbl")).all(|f| m.read(&f.1, TABLE_MAX).is_none_or(|t| look(&t))));
    }
    found.into_iter().flatten().collect()
}

/// A file from the game's own archives, whatever a mod has under its name.
unsafe fn packed(name: &[u8], max: usize) -> Option<Vec<u8>> {
    let e = crate::files::rs_files_packfile_find(name.as_ptr());
    if e.is_null() || (*e).size as usize > max || crate::files::rs_files_packfile_fopen(e) == 0 {
        return None;
    }
    let mut b = alloc::vec![0u8; (*e).size as usize];
    let n = crate::files::rs_files_packfile_fread(b.as_mut_ptr().cast(), 1, b.len() as i32, e, 0);
    crate::files::rs_files_packfile_fclose(e);
    (n as usize == b.len()).then_some(b)
}

/// The save's buffer has a fixed size, and more items, events or conversations need more of it: the original wrote past its end.
pub unsafe fn save_room(used: i32, size: i32) {
    if used > size {
        no_room(c"The game's tables have more items, events and conversations than a save can hold.\nA mod may be the cause: start the game with -nomods.");
    }
}

/// The names of all events of events.tbl go into 4,096 places; with more the original wrote past them and crashed.
pub unsafe fn events_room(used: i32, size: i32) {
    if used > size {
        no_room(c"events.tbl has more flags and numbers than the game can hold (4096).\nA mod may be the cause: start the game with -nomods.");
    }
}

#[cold]
unsafe fn no_room(text: &core::ffi::CStr) {
    crate::mem_time::rs_mem_time_DebugError(c"mods".as_ptr(), 0, text.as_ptr());
}
