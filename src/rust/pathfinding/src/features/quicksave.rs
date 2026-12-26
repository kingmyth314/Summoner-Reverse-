//! Several quicksaves in turn (round 20, 2026-12-26, src/rust/notes/r20-saves.md): `[Game] QuicksaveSlots`, 1 to 10, default 3. Not in the original.
//!
//! The files are quicksave.sav, quicksave2.sav ... quicksave10.sav. A quicksave takes the first missing one, else the oldest; quick load takes the
//! newest. With 1 there is only quicksave.sav, as in the original, and neither the Load screen nor the Save screen shows anything of this.
//!
//! Two fixes of the original are here too and always on: a quicksave that replaces a file does not need room for one more save, and the old
//! quicksave stays whole until the new one is complete (`write`).
//!
//! The choices are plain functions, tested without the game; `game` has the rest.

/// The most quicksaves in turn.
pub const MAX: usize = 10;
/// What the Load screen lists: a new file is refused beyond this (0x40e7c0).
pub const FULL: i32 = 32;
/// Per slot (1 first) the time of its file, None for a missing one.
pub type Times = [Option<i64>; MAX];

/// QuicksaveSlots as the game uses it.
pub fn slots(ini: i32) -> usize {
    ini.clamp(1, MAX as i32) as usize
}

/// The slot of a file's name (any case): "quicksave.sav" is 1, "quicksave2.sav" 2 ... "quicksave10.sav" 10.
pub fn slot_of(name: &[u8]) -> Option<usize> {
    let cut = |s: &[u8]| s.len().checked_sub(4).filter(|&n| s[n..].eq_ignore_ascii_case(b".sav"));
    let base = &name[..cut(name)?];
    if base.len() < 9 || !base[..9].eq_ignore_ascii_case(b"quicksave") {
        return None;
    }
    (1..=MAX).find(|&n| base[9..] == *number(n).as_bytes())
}

/// What stands behind "quicksave" in a slot's file name.
pub fn number(slot: usize) -> &'static str {
    ["", "2", "3", "4", "5", "6", "7", "8", "9", "10"][slot - 1]
}

/// The slot with the smallest time (`last`: the largest). Of equal times (copied files) the one that the turn 1, 2, 3 ... 1 wrote first (last).
fn end(times: &Times, last: bool) -> Option<usize> {
    let there: Vec<(usize, i64)> = times.iter().enumerate().filter_map(|(i, t)| t.map(|t| (i + 1, t))).collect();
    let all = there.iter().map(|f| f.1);
    let t = if last { all.max() } else { all.min() }?;
    let n = there.len();
    // the neighbour in turn that is not of the same time: the one before the first, the one behind the last
    let edge = |i: &usize| there[*i].1 == t && there[(i + if last { 1 } else { n - 1 }) % n].1 != t;
    Some(there[(0..n).find(edge).unwrap_or(if last { n - 1 } else { 0 })].0)
}

/// The slot a quicksave writes, None when it is refused: `count` saves are in the folder.
pub fn to_write(times: &Times, count: i32, slots: usize) -> Option<usize> {
    let mut turn = *times;
    turn[slots..].fill(None);
    match turn[..slots].iter().position(|t| t.is_none()) {
        Some(i) if count < FULL => Some(i + 1),
        None => end(&turn, false),
        // no room for one more: any quicksave of the turn there was, also from more slots; the original has only the one
        Some(_) => end(if slots == 1 { &turn } else { times }, false),
    }
}

/// The slots in the order quick load tries them, the newest first; those of `cut` (files that a failed write cut short) behind the others.
/// Slots left from a higher setting count too, but not for 1, the original.
pub fn to_load(times: &Times, cut: &[bool; MAX], slots: usize) -> Vec<usize> {
    if slots == 1 {
        return vec![1];
    }
    let mut left = *times;
    let mut all: Vec<usize> = core::iter::from_fn(|| {
        let s = end(&left, true)?;
        left[s - 1] = None;
        Some(s)
    })
    .collect();
    all.sort_by_key(|&s| cut[s - 1]);
    all
}

use alloc::{vec, vec::Vec};

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::features::{config, sys::*};
    use alloc::{ffi::CString, format};
    use core::ffi::{c_char, c_int, c_void, CStr};
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION};
    use windows_sys::Win32::Storage::FileSystem::{DeleteFileA, GetFileAttributesExA, GetFileExInfoStandard, MoveFileExA, MOVEFILE_REPLACE_EXISTING,
        WIN32_FILE_ATTRIBUTE_DATA};
    use windows_sys::Win32::System::Threading::Sleep;

    extern "C" {
        static path_savegame: c_int;
        static mut savegame_state: u8;
    }

    /// The setting, read at each use: a change takes effect at once.
    pub unsafe fn setting() -> usize {
        slots(config::ini_int(c"Game".as_ptr(), c"QuicksaveSlots".as_ptr(), 3))
    }

    pub fn file_name(slot: usize) -> CString {
        CString::new(format!("quicksave{}.sav", number(slot))).unwrap_or_default()
    }

    /// A save's description: the original's for the first.
    pub fn description(slot: usize) -> CString {
        CString::new(if slot == 1 { "Quick save".into() } else { format!("Quick save {slot}") }).unwrap_or_default()
    }

    /// A file of the save folder with its path, None when that is too long for the game's buffers.
    unsafe fn path(name: &CStr, more: usize) -> Option<CString> {
        let mut out = [0u8; 1024];
        if crate::vfile::rs_vfile_file_make_path(path_savegame, name.as_ptr().cast(), out.as_mut_ptr()).is_null() {
            return None;
        }
        let p = CStr::from_bytes_until_nul(&out).ok()?;
        (p.count_bytes() + more < 256).then(|| p.into())
    }

    /// When a file was last written, in units of 100 ns (two quicksaves in one second have different times), and its size.
    unsafe fn file(slot: usize) -> Option<(i64, i64)> {
        let mut d: WIN32_FILE_ATTRIBUTE_DATA = core::mem::zeroed();
        let p = path(&file_name(slot), 0)?;
        let ok = GetFileAttributesExA(p.as_ptr().cast(), GetFileExInfoStandard, (&raw mut d).cast()) != 0;
        let long = |high, low| (high as i64) << 32 | low as i64;
        ok.then(|| (long(d.ftLastWriteTime.dwHighDateTime, d.ftLastWriteTime.dwLowDateTime), long(d.nFileSizeHigh, d.nFileSizeLow)))
    }

    unsafe extern "C" fn found(ctx: *mut c_void, name: *const c_char, time: i64) {
        if let Some(s) = slot_of(CStr::from_ptr(name).to_bytes()) {
            (*ctx.cast::<Times>())[s - 1] = Some(file(s).map_or(time * 10_000_000 + 116_444_736_000_000_000, |f| f.0));
        }
    }

    /// The quicksaves in the save folder, and how many saves it holds in all.
    pub unsafe fn scan() -> (Times, i32) {
        let mut t: Times = [None; MAX];
        let n = ft_find_saves(found, (&raw mut t).cast());
        (t, n)
    }

    /// What quick load tries. The game reads a header from a file without one as well (it is the last header it had), so the size decides.
    pub unsafe fn load_order(slots: usize) -> Vec<usize> {
        let whole = crate::console_saves::savegame_size() as i64;
        let cut = core::array::from_fn(|i| file(i + 1).is_some_and(|f| f.1 < whole));
        to_load(&scan().0, &cut, slots)
    }

    /// Writes a quicksave under another name first and gives it its own when it is complete: the original empties the old file, then writes, so a full
    /// disk or a file in use left no quicksave at all. The other name is no *.sav: the game never lists it, and the next quicksave writes over it.
    pub unsafe fn write(name: *const c_char, desc: *const c_char) -> bool {
        use crate::console_saves::{rs_console_saves_savegame_write, savegame_write_file};
        let sg = &raw mut savegame_state;
        let Some(to) = path(CStr::from_ptr(name), 4) else {
            return rs_console_saves_savegame_write(sg.cast(), name, 0, desc) != 0;
        };
        let new = CString::new([to.as_bytes(), b".tmp"].concat()).unwrap_or_default();
        let ok = savegame_write_file(sg.cast(), new.as_ptr(), desc) != 0 && rename(&new, &to);
        if !ok {
            DeleteFileA(new.as_ptr().cast());
        }
        ok
    }

    /// A virus scanner or a backup program may hold the old file for a moment: up to a quarter of a second.
    unsafe fn rename(from: &CStr, to: &CStr) -> bool {
        for _ in 0..6 {
            if MoveFileExA(from.as_ptr().cast(), to.as_ptr().cast(), MOVEFILE_REPLACE_EXISTING) != 0 {
                return true;
            }
            if !matches!(GetLastError(), ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION) {
                break;
            }
            Sleep(50);
        }
        false
    }

    /// Does the list of saves mark the quicksaves? Asked when the list is read (saveload.rs).
    static mut MARKED: bool = false;

    pub unsafe fn list_read() {
        MARKED = setting() > 1;
    }

    /// Is this save one that a coming quicksave may replace? The Load screen marks it, the Save screen leaves it out.
    pub unsafe fn in_turn(name: *const c_char) -> bool {
        MARKED && slot_of(CStr::from_ptr(name).to_bytes()).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(v: &[i64]) -> Times {
        core::array::from_fn(|i| v.get(i).copied().filter(|&t| t > 0))
    }

    #[test]
    fn names() {
        for n in 1..=MAX {
            assert_eq!(slot_of(alloc::format!("QuickSave{}.SAV", number(n)).as_bytes()), Some(n));
        }
        for n in ["quicksave1.sav", "quicksave02.sav", "quicksave11.sav", "quicksave 2.sav", "quicksave2.sav.tmp", "quicksave2", "quicksav.sav", "myquicksave.sav", ".sav", ""] {
            assert_eq!(slot_of(n.as_bytes()), None, "{n}");
        }
        assert_eq!([-1, 0, 1, 3, 10, 11].map(slots), [1, 1, 1, 3, 10, 10]);
    }

    fn to_load(times: &Times, slots: usize) -> Vec<usize> {
        super::to_load(times, &[false; MAX], slots)
    }

    #[test]
    fn files_cut_short_come_last() {
        let cut = |n: &[usize]| core::array::from_fn(|i| n.contains(&(i + 1)));
        let times = t(&[5, 7, 6]);
        assert_eq!((super::to_load(&times, &cut(&[2]), 3), super::to_load(&times, &cut(&[1, 2, 3]), 3)), (vec![3, 1, 2], vec![2, 3, 1]));
        assert_eq!(super::to_load(&times, &cut(&[1]), 1), vec![1]);
    }

    #[test]
    fn the_turn() {
        // empty, then one after the other, then the oldest
        let mut times = t(&[]);
        let mut order = vec![];
        for now in 1..=8 {
            let s = to_write(&times, times.iter().flatten().count() as i32, 3).unwrap();
            times[s - 1] = Some(now);
            assert_eq!(to_load(&times, 3)[0], s);
            order.push(s);
        }
        assert_eq!(order, [1, 2, 3, 1, 2, 3, 1, 2]);
        // a deleted one comes first
        assert_eq!((to_write(&t(&[5, 0, 7]), 9, 3), to_load(&t(&[5, 0, 7]), 3)), (Some(2), vec![3, 1]));
    }

    #[test]
    fn a_full_folder() {
        // one that replaces needs no room
        assert_eq!((to_write(&t(&[5]), 32, 1), to_write(&t(&[5]), 40, 1), to_write(&t(&[5, 4, 6]), 32, 3)), (Some(1), Some(1), Some(2)));
        // a new one does: then the oldest there is, else no save
        assert_eq!((to_write(&t(&[5]), 31, 3), to_write(&t(&[5]), 32, 3), to_write(&t(&[0, 9, 8]), 33, 3)), (Some(2), Some(1), Some(3)));
        assert_eq!((to_write(&t(&[]), 32, 3), to_write(&t(&[]), 32, 1), to_write(&t(&[]), 31, 1)), (None, None, Some(1)));
        // from a higher setting
        assert_eq!((to_write(&t(&[0, 0, 0, 7]), 32, 3), to_write(&t(&[0, 7]), 32, 1)), (Some(4), None));
    }

    #[test]
    fn slots_changed() {
        // 3 to 1: the original's file, whatever else is there
        assert_eq!((to_write(&t(&[9, 1, 2]), 5, 1), to_load(&t(&[1, 9, 8]), 1), to_load(&t(&[]), 1)), (Some(1), vec![1], vec![1]));
        // 3 to 2: the third is not written again, but still loaded
        assert_eq!((to_write(&t(&[8, 7, 1]), 5, 2), to_load(&t(&[1, 2, 9]), 2)), (Some(2), vec![3, 2, 1]));
        // and up again
        assert_eq!((to_write(&t(&[9, 1, 2]), 5, 3), to_write(&t(&[9, 1, 2]), 5, 4)), (Some(2), Some(4)));
    }

    #[test]
    fn equal_times() {
        assert_eq!((to_write(&t(&[5, 5, 5]), 3, 3), to_load(&t(&[5, 5, 5]), 3)), (Some(1), vec![3, 2, 1]));
        // 3 is old: 1 and 2 were written after it, 2 last
        assert_eq!((to_write(&t(&[5, 5, 4]), 3, 3), to_load(&t(&[5, 5, 4]), 3)), (Some(3), vec![2, 1, 3]));
        // 2 is the oldest: 3, then 1
        assert_eq!((to_write(&t(&[5, 4, 5]), 3, 3), to_load(&t(&[5, 4, 5]), 3)[0]), (Some(2), 1));
        // 2 is the newest: 3 was written before 1
        assert_eq!((to_write(&t(&[4, 5, 4]), 3, 3), to_load(&t(&[4, 5, 4]), 3)[0]), (Some(3), 2));
        assert_eq!(to_load(&t(&[]), 3), Vec::<usize>::new());
    }
}
