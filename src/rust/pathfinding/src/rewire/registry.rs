//! What modern/rust_registry.cpp still did for the retired build (`link-build --retire`), as Rust (round 15 stage 2, 2026-12-23): the
//! seven public names with `[Debug] RegistryDump`'s lines, its probe, the module's shims and the three data objects of
//! modern/registry.cpp. Compiled only with `retired_registry`, under which the C++ glue is gone. The probe touches what the C++'s does: the
//! game's fake keys, one real key opened for reading, and at level 2 the ini's [Registry] section (never the real registry).
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments, non_snake_case, non_upper_case_globals, static_mut_refs)]

use crate::host_api::{self, Text};
use crate::registry::{
    rs_registry_RegCloseKey, rs_registry_RegCreateKeyExA, rs_registry_RegDeleteKeyA, rs_registry_RegDeleteValueA, rs_registry_RegOpenKeyExA,
    rs_registry_RegQueryValueExA, rs_registry_RegSetValueExA, FakeKey, FAKE_BASE, MAX_FAKE,
};
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{null, null_mut};

type Hkey = *mut c_void;
const HKCU: Hkey = 0x8000_0001u32 as i32 as isize as Hkey;
const HKLM: Hkey = 0x8000_0002u32 as i32 as isize as Hkey;
const KEY_QUERY_VALUE: u32 = 1;
const KEY_ALL_ACCESS: u32 = 0xf003f;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_BINARY: u32 = 3;
const REG_DWORD: u32 = 4;
const REG_MULTI_SZ: u32 = 7;

extern "system" {
    fn CreateFileA(name: *const u8, access: u32, share: u32, sa: *const c_void, disp: u32, flags: u32, template: *mut c_void) -> *mut c_void;
    fn WriteFile(f: *mut c_void, p: *const u8, n: u32, done: *mut u32, ov: *mut c_void) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn DeleteFileA(name: *const u8) -> i32;
    fn GetPrivateProfileStringA(sec: *const u8, key: *const u8, def: *const u8, out: *mut u8, size: u32, file: *const u8) -> u32;
    fn EnumDisplaySettingsA(dev: *const u8, mode: u32, dm: *mut DevMode) -> i32;
    fn GetSystemMetrics(i: c_int) -> c_int;
}

// ---- The data of modern/registry.cpp ---------------------------------------------------------------------------------

#[repr(C, align(16))]
pub struct FakeKeys([FakeKey; MAX_FAKE]);
/// `registry_fake_key registry_fake[MAX_FAKE];`
#[no_mangle]
pub static mut registry_fake: FakeKeys = FakeKeys(unsafe { core::mem::zeroed() });
/// `int registry_reg_width, registry_reg_height;`
#[no_mangle]
pub static mut registry_reg_width: c_int = 0;
#[no_mangle]
pub static mut registry_reg_height: c_int = 0;

// ---- [Debug] RegistryDump ----------------------------------------------------------------------------------------------

static mut dump_level: c_int = -1; // -1: not read yet
static mut dump_in_probe: bool = false;
static mut dump_lines: c_int = 0;
static mut dump_path: Text<260> = Text::new();

/// `char line[4096]`: at most 4,093 characters of text, then CR LF.
type Line = Text<4094>;

/// dump_write's test, before a line is made: `if (dump_level <= 0 || dump_lines >= 20000) return;`
unsafe fn dump_on() -> bool {
    dump_level > 0 && dump_lines < 20000
}

/// The rest of `dump_write`: the file opened for appending, one line, closed.
unsafe fn dump_line(l: &Line) {
    let mut line = [0u8; 4096];
    let n = l.n;
    line[..n].copy_from_slice(&l.b[..n]);
    line[n] = b'\r';
    line[n + 1] = b'\n';
    // FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, OPEN_ALWAYS
    let f = CreateFileA(dump_path.as_ptr() as *const u8, 4, 3, null(), 4, 0, null_mut());
    if f as isize != -1 {
        let mut w = 0u32;
        WriteFile(f, line.as_ptr(), n as u32 + 2, &mut w, null_mut());
        CloseHandle(f);
    }
    dump_lines += 1;
}

/// `%lx` of a 32-bit value.
fn hex(l: &mut Line, v: u32) {
    let mut started = false;
    for k in (0..8).rev() {
        let d = (v >> (4 * k)) & 15;
        if d != 0 || started || k == 0 {
            started = true;
            l.s(&[b"0123456789abcdef"[d as usize]]);
        }
    }
}

/// `dump_h`: a handle as text, the same in every run: the fake handles by index, the predefined keys by name, others "real".
fn put_h(l: &mut Line, h: Hkey) {
    let v = h as usize;
    if h.is_null() {
        l.s(b"NULL");
    } else if (FAKE_BASE..FAKE_BASE + 16).contains(&v) {
        l.s(b"fake#").u((v - FAKE_BASE) as u64);
    } else if h == HKCU {
        l.s(b"HKCU");
    } else if h == HKLM {
        l.s(b"HKLM");
    } else {
        l.s(b"real");
    }
}

/// `dump_s`: `s ? s : "(null)"`.
unsafe fn put_s(l: &mut Line, s: *const u8) {
    if s.is_null() {
        l.s(b"(null)");
    } else {
        l.cstr(s as *const c_char);
    }
}

/// `dump_hex`: bytes as hex, at most 96, then "...".
unsafe fn put_hex(l: &mut Line, p: *const u8, n: u32) {
    if p.is_null() {
        l.s(b"(null)");
        return;
    }
    for i in 0..n.min(96) as usize {
        let b = *p.add(i);
        l.s(&[b"0123456789abcdef"[(b >> 4) as usize], b"0123456789abcdef"[(b & 15) as usize]]);
    }
    if n > 96 {
        l.s(b"...");
    }
}

/// `"%s <what> ..."` with dump_who() (probe or game).
unsafe fn head(what: &[u8]) -> Line {
    let mut l = Line::new();
    l.s(if dump_in_probe { b"probe" } else { b"game" }).s(what);
    l
}

unsafe fn text_line(t: &[u8]) {
    if dump_on() {
        let mut l = Line::new();
        l.s(t);
        dump_line(&l);
    }
}

unsafe fn dump_start() {
    if dump_level >= 0 {
        return;
    }
    dump_level = host_api::ini_int(c"Debug".as_ptr(), c"RegistryDump".as_ptr(), 0);
    if dump_level <= 0 {
        return;
    }
    dump_path.n = 0;
    dump_path.cstr(host_api::dir()).s(b"\\registry-dump.txt");
    DeleteFileA(dump_path.as_ptr() as *const u8);
    if dump_on() {
        let mut l = Line::new();
        l.s(b"registry dump level ").d(dump_level as i64).s(b" (modern/rust_registry.cpp)");
        dump_line(&l);
    }
    dump_in_probe = true;
    dump_probe();
    dump_in_probe = false;
    text_line(b"probe end");
}

// ---- The public names ----------------------------------------------------------------------------------------------------

/// `dump_write("%s open %s \"%s\" opt %lu sam %lx -> %ld %s", ..., r == ERROR_SUCCESS && out ? dump_h(*out) : "-");`
#[export_name = "_Z20modern_RegOpenKeyExAP6HKEY__PKcmmPS0_"]
pub unsafe extern "system" fn modern_RegOpenKeyExA(h: Hkey, sub: *const u8, opt: u32, sam: u32, out: *mut Hkey) -> i32 {
    dump_start();
    let r = rs_registry_RegOpenKeyExA(h, sub, opt, sam, out);
    if dump_on() {
        let mut l = head(b" open ");
        put_h(&mut l, h);
        l.s(b" \"");
        put_s(&mut l, sub);
        l.s(b"\" opt ").u(opt as u64).s(b" sam ");
        hex(&mut l, sam);
        l.s(b" -> ").d(r as i64).s(b" ");
        if r == 0 && !out.is_null() { put_h(&mut l, *out) } else { l.s(b"-"); }
        dump_line(&l);
    }
    r
}

/// `dump_write("%s create %s \"%s\" class \"%s\" opt %lu sam %lx -> %ld %s disp %s %lx", ..., disp ? "set" : "NULL", disp ? *disp : 0);`
#[export_name = "_Z22modern_RegCreateKeyExAP6HKEY__PKcmPcmmP20_SECURITY_ATTRIBUTESPS0_Pm"]
pub unsafe extern "system" fn modern_RegCreateKeyExA(h: Hkey, sub: *const u8, res: u32, cls: *mut u8, opt: u32, sam: u32, sa: *const c_void,
                                                     out: *mut Hkey, disp: *mut u32) -> i32 {
    dump_start();
    let r = rs_registry_RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp);
    if dump_on() {
        let mut l = head(b" create ");
        put_h(&mut l, h);
        l.s(b" \"");
        put_s(&mut l, sub);
        l.s(b"\" class \"");
        put_s(&mut l, cls);
        l.s(b"\" opt ").u(opt as u64).s(b" sam ");
        hex(&mut l, sam);
        l.s(b" -> ").d(r as i64).s(b" ");
        if r == 0 && !out.is_null() { put_h(&mut l, *out) } else { l.s(b"-"); }
        l.s(b" disp ").s(set(disp)).s(b" ");
        hex(&mut l, if disp.is_null() { 0 } else { *disp });
        dump_line(&l);
    }
    r
}

fn set<T>(p: *const T) -> &'static [u8] {
    if p.is_null() { b"NULL" } else { b"set" }
}

/// `dump_write("%s query %s \"%s\" type %s data %s cb %s cap %lu -> %ld type %lu cb %lu data %s", ...,
/// r == ERROR_SUCCESS && data ? dump_hex(data, got < cap ? got : cap) : "-");`
#[export_name = "_Z23modern_RegQueryValueExAP6HKEY__PKcPmS3_PhS3_"]
pub unsafe extern "system" fn modern_RegQueryValueExA(h: Hkey, name: *const u8, reserved: *mut u32, ty: *mut u32, data: *mut u8, cb: *mut u32) -> i32 {
    dump_start();
    let cap = if cb.is_null() { 0 } else { *cb };
    let r = rs_registry_RegQueryValueExA(h, name, reserved, ty, data, cb);
    let got = if cb.is_null() { 0 } else { *cb };
    if dump_on() {
        let mut l = head(b" query ");
        put_h(&mut l, h);
        l.s(b" \"");
        put_s(&mut l, name);
        l.s(b"\" type ").s(set(ty)).s(b" data ").s(set(data)).s(b" cb ").s(set(cb)).s(b" cap ").u(cap as u64);
        l.s(b" -> ").d(r as i64).s(b" type ").u(if ty.is_null() { 0 } else { *ty } as u64).s(b" cb ").u(got as u64).s(b" data ");
        if r == 0 && !data.is_null() { put_hex(&mut l, data, got.min(cap)) } else { l.s(b"-"); }
        dump_line(&l);
    }
    r
}

/// `dump_write("%s set %s \"%s\" type %lu cb %lu data %s -> %ld", ..., dump_hex(data, cb), r);`
#[export_name = "_Z21modern_RegSetValueExAP6HKEY__PKcmmPKhm"]
pub unsafe extern "system" fn modern_RegSetValueExA(h: Hkey, name: *const u8, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32 {
    dump_start();
    let r = rs_registry_RegSetValueExA(h, name, reserved, ty, data, cb);
    if dump_on() {
        let mut l = head(b" set ");
        put_h(&mut l, h);
        l.s(b" \"");
        put_s(&mut l, name);
        l.s(b"\" type ").u(ty as u64).s(b" cb ").u(cb as u64).s(b" data ");
        put_hex(&mut l, data, cb);
        l.s(b" -> ").d(r as i64);
        dump_line(&l);
    }
    r
}

/// `dump_write("%s delete value %s \"%s\" -> %ld", ...);`
#[export_name = "_Z22modern_RegDeleteValueAP6HKEY__PKc"]
pub unsafe extern "system" fn modern_RegDeleteValueA(h: Hkey, name: *const u8) -> i32 {
    dump_start();
    let r = rs_registry_RegDeleteValueA(h, name);
    named(b" delete value ", h, name, r);
    r
}

/// `dump_write("%s delete key %s \"%s\" -> %ld", ...);`
#[export_name = "_Z20modern_RegDeleteKeyAP6HKEY__PKc"]
pub unsafe extern "system" fn modern_RegDeleteKeyA(h: Hkey, sub: *const u8) -> i32 {
    dump_start();
    let r = rs_registry_RegDeleteKeyA(h, sub);
    named(b" delete key ", h, sub, r);
    r
}

unsafe fn named(what: &[u8], h: Hkey, name: *const u8, r: i32) {
    if dump_on() {
        let mut l = head(what);
        put_h(&mut l, h);
        l.s(b" \"");
        put_s(&mut l, name);
        l.s(b"\" -> ").d(r as i64);
        dump_line(&l);
    }
}

/// `dump_write("%s close %s -> %ld", ...);`
#[export_name = "_Z18modern_RegCloseKeyP6HKEY__"]
pub unsafe extern "system" fn modern_RegCloseKey(h: Hkey) -> i32 {
    dump_start();
    let r = rs_registry_RegCloseKey(h);
    if dump_on() {
        let mut l = head(b" close ");
        put_h(&mut l, h);
        l.s(b" -> ").d(r as i64);
        dump_line(&l);
    }
    r
}

// ---- The probe -------------------------------------------------------------------------------------------------------------

unsafe fn dump_buffer(p: *const u8, n: u32) {
    if dump_on() {
        let mut l = Line::new();
        l.s(b"probe   buffer ");
        put_hex(&mut l, p, n);
        dump_line(&l);
    }
}

/// probe_query: one value in five buffer shapes; the whole buffer (filled with 0xCC first) is written.
unsafe fn probe_query(h: Hkey, name: *const u8) {
    let mut buf = [0xCCu8; 64];
    let p = buf.as_mut_ptr();
    let mut ty = 0xCCCC_CCCCu32;
    let mut cb = 64u32;
    modern_RegQueryValueExA(h, name, null_mut(), &mut ty, p, &mut cb);
    dump_buffer(p, 64);
    cb = 0;
    modern_RegQueryValueExA(h, name, null_mut(), &mut ty, null_mut(), &mut cb); // the size
    core::ptr::write_bytes(p, 0xCC, 64);
    cb = 4;
    modern_RegQueryValueExA(h, name, null_mut(), null_mut(), p, &mut cb); // short
    dump_buffer(p, 8);
    modern_RegQueryValueExA(h, name, null_mut(), &mut ty, p, null_mut()); // data without a size
    modern_RegQueryValueExA(h, name, null_mut(), &mut ty, null_mut(), null_mut()); // the type alone
}

unsafe fn probe_set_get(h: Hkey, name: *const u8, ty: u32, data: *const u8, cb: u32) {
    modern_RegSetValueExA(h, name, 0, ty, data, cb);
    probe_query(h, name);
}

/// `modern_RegOpenKeyExA(h, sub, 0, sam, out) == ERROR_SUCCESS`
unsafe fn open(h: Hkey, sub: *const u8, sam: u32, out: *mut Hkey) -> bool {
    modern_RegOpenKeyExA(h, sub, 0, sam, out) == 0
}

unsafe fn dump_probe() {
    let (mut k, mut v, mut w): (Hkey, Hkey, Hkey) = (null_mut(), null_mut(), null_mut());
    open(HKCU, b"Software\\Volition\\Summoner\0".as_ptr(), KEY_QUERY_VALUE, &mut k);
    let names: [*const u8; 13] = [
        b"Resolution Width\0".as_ptr(), b"Resolution Height\0".as_ptr(), b"Selected Video Card\0".as_ptr(), b"Video Card 0\0".as_ptr(),
        b"Soundcard\0".as_ptr(), b"InstallPath\0".as_ptr(), b"RESOLUTION width\0".as_ptr(), b"soundCARD\0".as_ptr(),
        b"Unknown Value\0".as_ptr(), b"\0".as_ptr(), null(), b"Version\\Major\0".as_ptr(), b"Version\0".as_ptr(),
    ];
    for n in names {
        probe_query(k, n);
    }

    // Every [Registry] key of the ini: from the root key, and from its sub key.
    static mut keys: [u8; 32768] = [0; 32768];
    let ini = registry_ini_path();
    GetPrivateProfileStringA(b"Registry\0".as_ptr(), null(), b"\0".as_ptr(), &raw mut keys as *mut u8, 32768, ini);
    let mut p = &raw const keys as *const u8;
    while *p != 0 {
        let len = core::ffi::CStr::from_ptr(p as *const c_char).to_bytes().len();
        if dump_on() {
            let mut l = Line::new();
            l.s(b"probe ini key \"");
            put_s(&mut l, p);
            l.s(b"\"");
            dump_line(&l);
        }
        probe_query(k, p);
        let text = core::slice::from_raw_parts(p, len);
        if let Some(bs) = text.iter().rposition(|&c| c == b'\\') {
            let mut sub = Text::<256>::new();
            sub.s(&text[..bs]);
            if open(k, sub.as_ptr() as *const u8, KEY_QUERY_VALUE, &mut v) {
                probe_query(v, p.add(bs + 1));
                modern_RegCloseKey(v);
            }
        }
        p = p.add(len + 1);
    }

    // Sub keys: from the root key, from a fake parent, nested, the marker anywhere, a long path.
    let paths: [*const u8; 7] = [
        b"Software\\Volition\\Summoner\\Version\0".as_ptr(), b"SOFTWARE\\VOLITION\\SUMMONER\0".as_ptr(),
        b"Other\\Volition\\SummonerX\\Deep\0".as_ptr(), b"volition\\summoner\\\0".as_ptr(), b"volition\\summone\0".as_ptr(),
        b"Software\\Volition\0".as_ptr(), b"\0".as_ptr(),
    ];
    for p in paths {
        if open(HKCU, p, KEY_QUERY_VALUE, &mut v) {
            probe_query(v, b"Major\0".as_ptr());
            modern_RegCloseKey(v);
        }
    }
    if open(HKLM, b"SOFTWARE\\Volition\\Summoner\0".as_ptr(), KEY_QUERY_VALUE, &mut v) {
        modern_RegCloseKey(v);
    }
    open(k, null(), KEY_QUERY_VALUE, &mut v);
    probe_query(v, b"Resolution Width\0".as_ptr()); // a sub of "" again: still the root
    modern_RegCloseKey(v);
    if open(k, b"Version\0".as_ptr(), KEY_QUERY_VALUE, &mut v) {
        probe_query(v, b"Minor\0".as_ptr());
        probe_query(v, b"Resolution Width\0".as_ptr()); // not the root: [Registry] "Version\Resolution Width"
        if open(v, b"Deeper\\Still\0".as_ptr(), KEY_QUERY_VALUE, &mut w) {
            probe_query(w, b"Value\0".as_ptr());
            modern_RegCloseKey(w);
        }
        open(v, null(), KEY_QUERY_VALUE, &mut w);
        modern_RegCloseKey(w);
        modern_RegCloseKey(v);
    }
    let mut longp = [b'L'; 400];
    longp[..27].copy_from_slice(b"Software\\Volition\\Summoner\\");
    longp[150] = b'\\';
    longp[399] = 0;
    let lp = longp.as_ptr();
    if open(HKCU, lp, KEY_QUERY_VALUE, &mut v) {
        probe_query(v, lp.add(300));
        if open(v, lp.add(200), KEY_QUERY_VALUE, &mut w) {
            probe_query(w, b"x\0".as_ptr());
            modern_RegCloseKey(w);
        }
        modern_RegCloseKey(v);
    }

    // The table full: 15 more handles fit beside k, the 16th fails.
    let mut many: [Hkey; 17] = [null_mut(); 17];
    let mut got = 0;
    for _ in 0..17 {
        if open(HKCU, b"Software\\Volition\\Summoner\0".as_ptr(), KEY_QUERY_VALUE, &mut many[got]) {
            got += 1;
        }
    }
    for h in &many[..got] {
        modern_RegCloseKey(*h);
    }

    // Create (with and without a disposition) and delete key: answered without the registry.
    let mut disp = 0u32;
    if modern_RegCreateKeyExA(HKCU, b"Software\\Volition\\Summoner\\Probe\0".as_ptr(), 0, b"\0".as_ptr() as *mut u8, 0, KEY_ALL_ACCESS, null(),
                              &mut v, &mut disp) == 0 {
        modern_RegCloseKey(v);
    }
    if modern_RegCreateKeyExA(k, b"Probe2\0".as_ptr(), 0, null_mut(), 0, KEY_ALL_ACCESS, null(), &mut v, null_mut()) == 0 {
        modern_RegCloseKey(v);
    }
    modern_RegDeleteKeyA(HKCU, b"Software\\Volition\\Summoner\\Probe\0".as_ptr());
    modern_RegDeleteKeyA(k, b"Probe2\0".as_ptr());

    // One key outside the game's (read only): the real registry.
    if open(HKCU, b"Control Panel\\Desktop\0".as_ptr(), KEY_QUERY_VALUE, &mut v) {
        let (mut ty, mut cb) = (0u32, 0u32);
        modern_RegQueryValueExA(v, b"WheelScrollLines\0".as_ptr(), null_mut(), &mut ty, null_mut(), &mut cb);
        modern_RegCloseKey(v);
    }

    if dump_level >= 2 {
        // Writes into [Registry] (the caller restores the ini), read back, deleted, read again.
        let wn: [*const u8; 9] = [
            b"RegDumpProbe\\Dword\0".as_ptr(), b"RegDumpProbe\\Short\0".as_ptr(), b"RegDumpProbe\\Sz\0".as_ptr(),
            b"RegDumpProbe\\SzNoTerm\0".as_ptr(), b"RegDumpProbe\\Expand\0".as_ptr(), b"RegDumpProbe\\Bin\0".as_ptr(),
            b"RegDumpProbe\\Empty\0".as_ptr(), b"RegDumpProbe\\Multi\0".as_ptr(), b"RegDumpProbe\\Long\0".as_ptr(),
        ];
        let dw = 0x1234_5678u32.to_le_bytes();
        let mut longs = [b'z'; 1500];
        longs[1499] = 0;
        probe_set_get(k, wn[0], REG_DWORD, dw.as_ptr(), 4);
        probe_set_get(k, wn[1], REG_DWORD, dw.as_ptr(), 2);
        probe_set_get(k, wn[2], REG_SZ, b"hello\0".as_ptr(), 6);
        probe_set_get(k, wn[3], REG_SZ, b"hello\0".as_ptr(), 5);
        probe_set_get(k, wn[4], REG_EXPAND_SZ, b"%PATH%x\0".as_ptr(), 8);
        probe_set_get(k, wn[5], REG_BINARY, [0x00u8, 0x01, 0x7f, 0x80, 0xff].as_ptr(), 5);
        probe_set_get(k, wn[6], REG_SZ, b"\0".as_ptr(), 0);
        probe_set_get(k, wn[7], REG_MULTI_SZ, b"a\0b\0\0".as_ptr(), 5);
        probe_set_get(k, wn[8], REG_BINARY, longs.as_ptr(), 1500);
        for n in wn {
            modern_RegDeleteValueA(k, n);
            probe_query(k, n);
        }
        if open(k, b"RegDumpProbe\0".as_ptr(), KEY_ALL_ACCESS, &mut v) {
            probe_set_get(v, b"Nested\0".as_ptr(), REG_DWORD, dw.as_ptr(), 4);
            probe_query(k, b"RegDumpProbe\\Nested\0".as_ptr());
            modern_RegDeleteValueA(v, b"Nested\0".as_ptr());
            probe_query(v, b"Nested\0".as_ptr());
            modern_RegCloseKey(v);
        }
    }
    modern_RegCloseKey(k);
}

// ---- The module's shims --------------------------------------------------------------------------------------------------------

/// `bool registry_host() { return modern_host(); }`
#[no_mangle]
pub unsafe extern "C" fn registry_host() -> bool {
    host_api::host() != 0
}
/// `modern_ini_str(section, key, def, out, size);`
#[no_mangle]
pub unsafe extern "C" fn registry_ini_str(section: *const u8, key: *const u8, def: *const u8, out: *mut u8, size: c_int) {
    host_api::ini_str(section as *const c_char, key as *const c_char, def as *const c_char, out as *mut c_char, size)
}
/// `return modern_ini_int(section, key, def);`
#[no_mangle]
pub unsafe extern "C" fn registry_ini_int(section: *const u8, key: *const u8, def: c_int) -> c_int {
    host_api::ini_int(section as *const c_char, key as *const c_char, def)
}
/// `return modern_dir();`
#[no_mangle]
pub unsafe extern "C" fn registry_dir() -> *const u8 {
    host_api::dir() as *const u8
}
/// `return modern_ini_path();`
#[no_mangle]
pub unsafe extern "C" fn registry_ini_path() -> *const u8 {
    extern "C" {
        #[cfg_attr(feature = "retired_host_display", link_name = "rs_host_display_ini_path")]
        #[cfg_attr(not(feature = "retired_host_display"), link_name = "_Z15modern_ini_pathv")]
        fn modern_ini_path() -> *const u8;
    }
    modern_ini_path()
}
/// `modern_log("%s", text);`
#[no_mangle]
pub unsafe extern "C" fn registry_log(text: *const u8) {
    host_api::log(text as *const c_char)
}
/// Check mode's recorder: the retired build has none, and `rs_registry_dry` stays 0, so nothing calls it.
#[no_mangle]
pub unsafe extern "C" fn registry_rec(_side: c_int, _kind: c_int, _h: *const c_void, _a: *const u8, _b: *const u8, _x: u32, _y: u32,
                                      _data: *const u8, _cb: u32) {
}

/// DEVMODEA: 156 bytes; dmSize at 36, dmPelsWidth at 108, dmPelsHeight at 112.
#[repr(C)]
struct DevMode {
    device_name: [u8; 32],
    spec_version: u16,
    driver_version: u16,
    size: u16,
    driver_extra: u16,
    fields: u32,
    rest: [u32; 16],
    pels_width: u32,
    pels_height: u32,
    tail: [u32; 10],
}
const _: () = assert!(core::mem::size_of::<DevMode>() == 156 && core::mem::offset_of!(DevMode, pels_width) == 108);

/// summonerfix/screensize.h: `scale ? DisplaySizeForScreenScaled(scale, w, h) : DisplaySizeForScreen(w, h)` (which is the scaled one at 100).
#[no_mangle]
pub unsafe extern "C" fn registry_display_size(scale: c_int, w: *mut c_int, h: *mut c_int) {
    // DisplayDesktopSize
    let mut dm: DevMode = core::mem::zeroed();
    dm.size = 156;
    let (sw, sh) = if EnumDisplaySettingsA(null(), 0xffff_ffff, &mut dm) != 0 && dm.pels_width != 0 && dm.pels_height != 0 {
        (dm.pels_width as i32, dm.pels_height as i32)
    } else {
        (GetSystemMetrics(0), GetSystemMetrics(1))
    };
    // DisplaySizeForAspectScaled
    let percent = match if scale != 0 { scale } else { 100 } {
        p if p <= 0 || p > 100 => 100,
        p if p < 50 => 50,
        p => p,
    };
    let gh = ((768.0 * 100.0 / percent as f64) / 2.0 + 0.5) as i32 * 2;
    let minw = ((1024.0 * gh as f64 / 768.0) / 2.0 + 0.5) as i32 * 2;
    let mut gw = minw;
    if sw > 0 && sh > 0 {
        gw = ((gh as f64 * sw as f64 / sh as f64) / 2.0 + 0.5) as i32 * 2;
    }
    *w = gw.max(minw);
    *h = gh;
}
