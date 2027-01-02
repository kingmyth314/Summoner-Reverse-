//! Windows' part: registry (reading only), hashes, unpacking, known folders, the shortcut.
use core::ffi::c_void;
use std::{ffi::{OsStr, OsString}, os::windows::ffi::{OsStrExt, OsStringExt}, path::{Path, PathBuf}, ptr::{null, null_mut}};
use windows_sys::{core::GUID, Win32::{Security::Cryptography::*, Storage::{Compression::*, FileSystem::*}, System::{Com::*, Registry::*}, UI::Shell::*}};

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

fn from_wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
}

pub fn reg_string(hive: HKEY, key: &str, name: &str) -> Option<String> {
    let (k, n) = (wide(key), wide(name));
    let mut b = [0u16; 2048];
    let mut size = core::mem::size_of_val(&b) as u32;
    let r = unsafe { RegGetValueW(hive, k.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr().cast(), &mut size) };
    (r == 0).then(|| from_wide(&b)).filter(|s| !s.is_empty())
}

pub fn reg_keys(hive: HKEY, key: &str) -> Vec<String> {
    let mut v = Vec::new();
    unsafe {
        let mut h: HKEY = null_mut();
        if RegOpenKeyExW(hive, wide(key).as_ptr(), 0, KEY_READ, &mut h) != 0 {
            return v;
        }
        loop {
            let mut b = [0u16; 256];
            let mut n = b.len() as u32;
            if RegEnumKeyExW(h, v.len() as u32, b.as_mut_ptr(), &mut n, null(), null_mut(), null_mut(), null_mut()) != 0 {
                break;
            }
            v.push(from_wide(&b));
        }
        RegCloseKey(h);
    }
    v
}

pub fn fixed_drives() -> Vec<PathBuf> {
    let bits = unsafe { GetLogicalDrives() };
    const FIXED: u32 = 3; // DRIVE_FIXED
    (0..26u8).filter(|i| bits >> i & 1 != 0).map(|i| format!("{}:\\", (b'A' + i) as char)).filter(|d| unsafe { GetDriveTypeW(wide(d).as_ptr()) } == FIXED).map(PathBuf::from).collect()
}

pub fn sha256(b: &[u8]) -> [u8; 32] {
    let mut h = [0u8; 32];
    let r = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, b.as_ptr(), b.len() as u32, h.as_mut_ptr(), 32) };
    assert_eq!(r, 0, "BCryptHash");
    h
}

pub fn sha256_hex(b: &[u8]) -> String {
    sha256(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// The packed game (build.rs). None when it is not whole.
pub fn unpack(pack: &[u8]) -> Option<Vec<u8>> {
    let size = u64::from_le_bytes(pack.get(..8)?.try_into().ok()?) as usize;
    let (sha, small) = (pack.get(8..40)?, pack.get(40..)?);
    let mut out = vec![0u8; size];
    let mut n = 0;
    unsafe {
        let mut h: DECOMPRESSOR_HANDLE = core::mem::zeroed();
        if CreateDecompressor(COMPRESS_ALGORITHM_LZMS, null(), &mut h) == 0 {
            return None;
        }
        let ok = Decompress(h, small.as_ptr().cast(), small.len(), out.as_mut_ptr().cast(), size, &mut n) != 0;
        CloseDecompressor(h);
        if !ok {
            return None;
        }
    }
    (n == size && sha256(&out) == sha).then_some(out)
}

pub fn free_bytes(dir: &Path) -> Option<u64> {
    // The folder may not exist yet: the nearest one above it that does.
    let d = dir.ancestors().find(|p| p.is_dir())?;
    let mut n = 0;
    (unsafe { GetDiskFreeSpaceExW(wide(d).as_ptr(), &mut n, null_mut(), null_mut()) } != 0).then_some(n)
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let mut p: *mut u16 = null_mut();
        let r = SHGetKnownFolderPath(id, 0, null_mut(), &mut p);
        let out = (r == 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            PathBuf::from(OsString::from_wide(core::slice::from_raw_parts(p, n)))
        });
        CoTaskMemFree(p.cast());
        out
    }
}

pub fn desktop() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop)
}

pub fn profile() -> Option<PathBuf> {
    known_folder(&FOLDERID_Profile)
}

const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
const IID_SHELL_LINK_W: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
const IID_PERSIST_FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);

/// The function at `slot` of a COM object's table, called with the object and two more arguments (or one: the callee does not look at the other).
unsafe fn call(o: *mut c_void, slot: usize, a: usize, b: usize) -> i32 {
    let f: unsafe extern "system" fn(*mut c_void, usize, usize) -> i32 = core::mem::transmute(*(*(o as *const *const *const c_void)).add(slot));
    f(o, a, b)
}

/// A shortcut file to `exe`, started in the exe's folder, with the picture of `icon`'s first icon if that file is there.
pub fn shortcut(lnk: &Path, exe: &Path, icon: &Path) -> Result<(), String> {
    const RELEASE: usize = 2;
    const SET_DESCRIPTION: usize = 7;
    const SET_FOLDER: usize = 9;
    const SET_ICON: usize = 17;
    const SET_PATH: usize = 20;
    const SAVE: usize = 6;
    let step = |r: i32| if r < 0 { Err(format!("Windows' error {r:#010x}")) } else { Ok(()) };
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let mut link: *mut c_void = null_mut();
        step(CoCreateInstance(&CLSID_SHELL_LINK, null_mut(), CLSCTX_INPROC_SERVER, &IID_SHELL_LINK_W, &mut link))?;
        let (p, d, t) = (wide(exe), wide(exe.parent().unwrap_or(exe)), wide("Summoner, the 64-bit game"));
        let mut r = step(call(link, SET_PATH, p.as_ptr() as usize, 0)).and_then(|()| step(call(link, SET_FOLDER, d.as_ptr() as usize, 0)))
            .and_then(|()| step(call(link, SET_DESCRIPTION, t.as_ptr() as usize, 0)));
        if icon.is_file() {
            let i = wide(icon);
            r = r.and_then(|()| step(call(link, SET_ICON, i.as_ptr() as usize, 0)));
        }
        if r.is_ok() {
            let mut file: *mut c_void = null_mut();
            r = step(call(link, 0, &IID_PERSIST_FILE as *const GUID as usize, &mut file as *mut _ as usize));
            if r.is_ok() {
                let l = wide(lnk);
                r = step(call(file, SAVE, l.as_ptr() as usize, 1));
                call(file, RELEASE, 0, 0);
            }
        }
        call(link, RELEASE, 0, 0);
        r
    }
}
