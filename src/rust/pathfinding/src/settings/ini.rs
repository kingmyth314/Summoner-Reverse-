//! summonerfix.ini as the settings window reads and writes it: the same Win32 calls as SummonerFixConfig (config.c), so the files come
//! out the same byte for byte. Every key the window writes is named with `key!` (or is a whole section, `set_section`): tools/check.mjs
//! reads those names and fails when the game does not read one of them.
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::ffi::CStr;
use core::ptr::null;
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Storage::FileSystem::{GetFileAttributesA, INVALID_FILE_ATTRIBUTES};
use windows_sys::Win32::System::WindowsProgramming::{
    GetPrivateProfileIntA, GetPrivateProfileSectionA, GetPrivateProfileStringA, WritePrivateProfileSectionA, WritePrivateProfileStringA,
};

pub struct Key {
    pub section: &'static CStr,
    pub name: &'static CStr,
}

/// `key!("Section", "Key")`: one setting.
macro_rules! key {
    ($s:literal, $k:literal) => {
        $crate::settings::ini::Key {
            section: unsafe { core::ffi::CStr::from_bytes_with_nul_unchecked(concat!($s, "\0").as_bytes()) },
            name: unsafe { core::ffi::CStr::from_bytes_with_nul_unchecked(concat!($k, "\0").as_bytes()) },
        }
    };
}
pub(crate) use key;

/// The bytes with a closing NUL, for the Win32 calls.
pub fn z(s: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend(s.iter().take_while(|&&c| c != 0));
    v.push(0);
    v
}

const PATH_ROOM: usize = 300;

/// The file. Its path is set once, before the first window.
pub struct Ini {
    path: UnsafeCell<[u8; PATH_ROOM]>,
}

impl Ini {
    pub const fn new() -> Ini {
        Ini { path: UnsafeCell::new([0; PATH_ROOM]) }
    }

    pub fn set_path(&self, path: &[u8]) {
        let p = unsafe { &mut *self.path.get() };
        let n = path.len().min(PATH_ROOM - 1);
        p[..n].copy_from_slice(&path[..n]);
        p[n..].fill(0);
    }

    fn ptr(&self) -> *const u8 {
        self.path.get() as *const u8
    }

    pub fn path(&self) -> &[u8] {
        let p = unsafe { &*self.path.get() };
        &p[..p.iter().position(|&c| c == 0).unwrap_or(PATH_ROOM)]
    }

    pub fn exists(&self) -> bool {
        unsafe { GetFileAttributesA(self.ptr()) != INVALID_FILE_ATTRIBUTES }
    }

    /// The value, or `def`; cut to `room` - 1 bytes as config.c's buffers cut it.
    pub fn str(&self, k: &Key, def: &str, room: usize) -> Vec<u8> {
        let mut b = alloc::vec![0u8; room];
        let def = z(def.as_bytes());
        let n = unsafe {
            GetPrivateProfileStringA(k.section.as_ptr() as _, k.name.as_ptr() as _, def.as_ptr(), b.as_mut_ptr(), room as u32, self.ptr())
        };
        b.truncate(n as usize);
        b
    }

    pub fn int(&self, k: &Key, def: i32) -> i32 {
        unsafe { GetPrivateProfileIntA(k.section.as_ptr() as _, k.name.as_ptr() as _, def, self.ptr()) as i32 }
    }

    /// A whole section: NUL-separated lines and two NULs at the end.
    pub fn section(&self, name: &CStr) -> Vec<u8> {
        let mut b = alloc::vec![0u8; 8192];
        let n = unsafe { GetPrivateProfileSectionA(name.as_ptr() as _, b.as_mut_ptr(), b.len() as u32, self.ptr()) };
        b.truncate(n as usize);
        b.extend_from_slice(&[0, 0]);
        b
    }

    /// Err: the Windows error number.
    pub fn set(&self, k: &Key, value: &[u8]) -> Result<(), u32> {
        let v = z(value);
        done(unsafe { WritePrivateProfileStringA(k.section.as_ptr() as _, k.name.as_ptr() as _, v.as_ptr(), self.ptr()) })
    }

    /// Takes a line away.
    pub fn remove(&self, k: &Key) -> Result<(), u32> {
        done(unsafe { WritePrivateProfileStringA(k.section.as_ptr() as _, k.name.as_ptr() as _, null(), self.ptr()) })
    }

    /// Takes a section away with its header.
    pub fn remove_section(&self, name: &CStr) -> Result<(), u32> {
        done(unsafe { WritePrivateProfileStringA(name.as_ptr() as _, null(), null(), self.ptr()) })
    }

    /// Replaces a section (`text`: its lines, each ended by a NUL; the closing NUL is added here).
    pub fn set_section(&self, name: &CStr, text: &[u8]) -> Result<(), u32> {
        let mut v = text.to_vec();
        v.extend_from_slice(&[0, 0]);
        done(unsafe { WritePrivateProfileSectionA(name.as_ptr() as _, v.as_ptr(), self.ptr()) })
    }
}

fn done(ok: i32) -> Result<(), u32> {
    if ok != 0 { Ok(()) } else { Err(unsafe { GetLastError() }) }
}

/// What a window would write for one key. Keys of the same `group` other than 0 belong together (a width and its height).
pub struct Value {
    pub key: &'static Key,
    pub text: Vec<u8>,
    pub group: u8,
}

pub fn value(key: &'static Key, text: &[u8]) -> Value {
    Value { key, text: text.to_vec(), group: 0 }
}

/// Writes the values that differ from `shown`, what the window showed when it was filled, and the rest of their groups; returns how many. A setting
/// nobody touched is not written: an ini without the key keeps following the game's default. (config.c writes every key of a window.)
pub fn save_changed(ini: &Ini, shown: &[Value], now: &[Value]) -> Result<usize, u32> {
    let differs = |v: &Value| !shown.iter().any(|s| core::ptr::eq(s.key, v.key) && s.text == v.text);
    let mut n = 0;
    for v in now {
        if differs(v) || (v.group != 0 && now.iter().any(|o| o.group == v.group && differs(o))) {
            ini.set(v.key, &v.text)?;
            n += 1;
        }
    }
    Ok(n)
}

/// C's atoi (digits after blanks and a sign; the largest int when there are too many).
pub fn atoi(s: &[u8]) -> i32 {
    let mut i = s.iter().take_while(|c| matches!(c, b' ' | b'\t'..=b'\r')).count();
    let neg = s.get(i) == Some(&b'-');
    if neg || s.get(i) == Some(&b'+') {
        i += 1;
    }
    let mut v = 0i64;
    for c in s[i..].iter().take_while(|c| c.is_ascii_digit()) {
        v = (v * 10 + (c - b'0') as i64).min(i32::MAX as i64 + 1);
    }
    if neg { -v as i32 } else { v.min(i32::MAX as i64) as i32 }
}

/// The game's own atof.
pub fn atof(s: &[u8]) -> f64 {
    unsafe { crate::glue::cfmt::atof(z(s).as_ptr() as *const _) }
}

#[cfg(test)]
mod tests {
    use super::*;

    static W: Key = key!("Display", "WindowWidth");
    static H: Key = key!("Display", "WindowHeight");
    static M: Key = key!("Display", "Mode");

    fn file(name: &str, text: &str) -> (Ini, std::path::PathBuf) {
        let p = std::env::temp_dir().join(format!("summoner-settings-{}-{name}.ini", std::process::id()));
        let _ = std::fs::remove_file(&p);
        if !text.is_empty() {
            std::fs::write(&p, text).unwrap();
        }
        let ini = Ini::new();
        ini.set_path(p.to_str().unwrap().as_bytes());
        (ini, p)
    }

    #[test]
    fn untouched_settings_are_not_written() {
        let (ini, p) = file("untouched", "");
        let shown = [value(&M, b"Fullscreen"), value(&W, b"1600")];
        assert_eq!(save_changed(&ini, &shown, &[value(&M, b"Fullscreen"), value(&W, b"1600")]), Ok(0));
        assert!(!p.exists() && !ini.exists());
        assert_eq!(save_changed(&ini, &shown, &[value(&M, b"Window"), value(&W, b"1600")]), Ok(1));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "[Display]\r\nMode=Window\r\n");
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn a_group_is_written_together() {
        let (ini, p) = file("group", "; mine\r\n[Display]\r\nWindowHeight=77\r\nMode=Window\r\n");
        let pair = |w: &[u8]| [Value { key: &W, text: w.to_vec(), group: 1 }, Value { key: &H, text: b"1200".to_vec(), group: 1 }, value(&M, b"Window")];
        assert_eq!(save_changed(&ini, &pair(b"1600"), &pair(b"1920")), Ok(2));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "; mine\r\n[Display]\r\nWindowHeight=1200\r\nMode=Window\r\nWindowWidth=1920\r\n");
        assert_eq!((ini.int(&W, 0), ini.str(&M, "x", 4)), (1920, b"Win".to_vec()));
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn numbers_as_c_reads_them() {
        assert_eq!([atoi(b" 12x"), atoi(b"-7"), atoi(b"+5"), atoi(b""), atoi(b"x"), atoi(b"99999999999"), atoi(b"-99999999999")], [12, -7, 5, 0, 0, i32::MAX, i32::MIN]);
        assert_eq!((atof(b"0.77"), atof(b""), atof(b"1.5x")), (0.77, 0.0, 1.5));
    }
}
