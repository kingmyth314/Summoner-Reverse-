//! The only part that touches files. A file that exists is never written to: every new save is made with CREATE_NEW, which
//! Windows refuses when the name is taken, so there is no moment between looking and writing. A save is opened for reading only.
//! Paths are the game's (ANSI bytes, without a closing zero).
use super::text::{cat, num, Text};
use alloc::vec::Vec;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileA, FileDispositionInfo, GetFileSizeEx, ReadFile, SetFileInformationByHandle, WriteFile, CREATE_NEW, DELETE,
    FILE_ATTRIBUTE_NORMAL, FILE_DISPOSITION_INFO, FILE_SHARE_READ, OPEN_EXISTING,
};

/// Far more than any save has.
const MAX_SIZE: i64 = 0x1000_0000;
/// One call moves at most this much.
const PIECE: usize = 0x10_0000;

struct File(HANDLE);
impl Drop for File {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateFileA and is closed here only.
        unsafe { CloseHandle(self.0) };
    }
}

fn last_error() -> u32 {
    // SAFETY: no arguments.
    unsafe { GetLastError() }
}

fn open(path: &[u8], access: u32, share: u32, how: u32) -> Result<File, u32> {
    let name = cat(&[path, b"\0"]);
    // SAFETY: the name ends with a zero and lives through the call.
    let h = unsafe { CreateFileA(name.as_ptr(), access, share, null(), how, FILE_ATTRIBUTE_NORMAL, null_mut()) };
    if h == INVALID_HANDLE_VALUE { Err(last_error()) } else { Ok(File(h)) }
}

/// The whole file.
pub fn read(path: &[u8]) -> Result<Vec<u8>, Text> {
    let f = open(path, GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING)
        .map_err(|e| cat(&[b"cannot read the save (error ", &num(e as i64), b")"]))?;
    let mut size = 0i64;
    // SAFETY: an open handle and a place for the size.
    if unsafe { GetFileSizeEx(f.0, &mut size) } == 0 || !(0..=MAX_SIZE).contains(&size) {
        return Err(cat(&[b"cannot read the save (size)"]));
    }
    let mut data = alloc::vec![0u8; size as usize];
    for piece in data.chunks_mut(PIECE) {
        let mut got = 0u32;
        // SAFETY: the piece is as long as the call is told.
        let ok = unsafe { ReadFile(f.0, piece.as_mut_ptr(), piece.len() as u32, &mut got, null_mut()) };
        if ok == 0 || got as usize != piece.len() {
            return Err(cat(&[b"cannot read the save"]));
        }
    }
    Ok(data)
}

/// Why nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotWritten {
    /// The name is taken; that file was not touched.
    Exists,
    Failed(Text),
}

impl NotWritten {
    pub fn text(&self) -> Text {
        match self {
            NotWritten::Exists => cat(&[b"the output already exists (never overwritten)"]),
            NotWritten::Failed(why) => why.clone(),
        }
    }
}

/// Makes the file and writes it. When the writing fails (a full disk), the file it just made is taken away again.
pub fn write_new(path: &[u8], data: &[u8]) -> Result<(), NotWritten> {
    let f = open(path, GENERIC_WRITE | DELETE, 0, CREATE_NEW).map_err(|e| match e {
        ERROR_FILE_EXISTS | ERROR_ALREADY_EXISTS => NotWritten::Exists,
        _ => NotWritten::Failed(cat(&[b"cannot create the output (error ", &num(e as i64), b")"])),
    })?;
    for piece in data.chunks(PIECE) {
        let mut put = 0u32;
        // SAFETY: the piece is as long as the call is told.
        let ok = unsafe { WriteFile(f.0, piece.as_ptr(), piece.len() as u32, &mut put, null_mut()) };
        if ok == 0 || put as usize != piece.len() {
            let gone = FILE_DISPOSITION_INFO { DeleteFile: true };
            // SAFETY: by the handle, so it is this very file; the structure and its size go together.
            unsafe {
                SetFileInformationByHandle(
                    f.0, FileDispositionInfo, (&raw const gone).cast(), core::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
                )
            };
            return Err(NotWritten::Failed(cat(&[b"cannot write the output"])));
        }
    }
    Ok(())
}

/// Writes the first free `summoner<N>.sav` of the folder, the names the game gives its own saves, and says which it was.
pub fn write_next_slot(folder: &[u8], data: &[u8]) -> Result<Text, NotWritten> {
    let slash: &[u8] = if folder.is_empty() || folder.ends_with(b"\\") || folder.ends_with(b"/") { b"" } else { b"\\" };
    for n in 0..100_000i64 {
        let name = cat(&[b"summoner", &num(n), b".sav"]);
        match write_new(&cat(&[folder, slash, &name]), data) {
            Err(NotWritten::Exists) => {}
            Err(why) => return Err(why),
            Ok(()) => return Ok(name),
        }
    }
    Err(NotWritten::Failed(cat(&[b"no free summoner<N>.sav name"])))
}
