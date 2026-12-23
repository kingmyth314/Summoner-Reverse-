//! Round 5 of the Rust port (2026-12-15), the pilot `registry`: the first host unit in Rust and the first crate
//! dependency. modern/registry.cpp (the game's registry key Software\Volition\Summoner answered from
//! summonerfix.ini [Display] / [Sound] / [Registry]) for `tools/link-build.mjs --rust` (RUST_REGISTRY) and
//! `--rust-check` (RUST_REGISTRY_CHECK). Notes: src/rust/notes/registry.md.
//!
//! The unit has no Sum.exe original: the reference is the C++ host (modern/registry.cpp), and the port keeps its
//! behaviour, quirks included (the `sz:` value loses its last byte when the caller's size has no terminator; the
//! marker "volition\summoner" is found anywhere in the path; `*lp_type` and `*lp_cb` are written before the size
//! check; sub paths are cut to 127 bytes and value keys to 255).
//!
//! Data stays C++'s (the fake key table and the cached game size, `registry_fake` / `registry_reg_width` /
//! `registry_reg_height`, defined by registry.cpp under RUST_REGISTRY). The Win32 calls:
//! - through `windows-sys` 0.61.2 (features Win32_System_Registry, Win32_System_WindowsProgramming): RegOpenKeyExA,
//!   RegQueryValueExA, RegSetValueExA, RegDeleteValueA, RegDeleteKeyA, RegCloseKey, WritePrivateProfileStringA;
//! - declared here by hand, because the crate's features for them are not enabled (the notes list the features the
//!   lead would add): RegCreateKeyExA (windows-sys gates it on Win32_Security), lstrcpynA (Win32_Globalization),
//!   CharLowerA (Win32_UI_WindowsAndMessaging).
//! The host's own functions (modern_ini_str / modern_ini_int / modern_dir / modern_ini_path / modern_host /
//! modern_log, and summonerfix/screensize.h's screen size) are C++: called through the glue's `registry_*` shims.
//!
//! The CRT functions the C++ calls (`_snprintf` with its truncation, `_stricmp`, `strstr`, `atoi`, `strtoul`,
//! `sscanf("%2x")`) are written out in Rust; tools/rust-registry-difftest.mjs compares each against the CRT.
//!
//! Check mode (RUST_REGISTRY_CHECK): the glue sets `rs_registry_dry`; the Rust then makes no call that changes the
//! world (the real registry, the ini writes, the log) but hands each to the glue's recorder, which compares the
//! Rust's list with the C++'s (the C++ unit's calls go through the same recorder there).
#![allow(non_upper_case_globals, non_snake_case, clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int, c_void};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, ERROR_NOT_ENOUGH_MEMORY, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteKeyA, RegDeleteValueA, RegOpenKeyExA, RegQueryValueExA, RegSetValueExA, HKEY, REG_BINARY, REG_DWORD,
    REG_EXPAND_SZ, REG_OPENED_EXISTING_KEY, REG_SZ,
};
use windows_sys::Win32::System::WindowsProgramming::WritePrivateProfileStringA;

// ---- Counters (public functions first, as the glue's report lists them) -------------------------------------------
pub const C_OPEN: usize = 0;
pub const C_CREATE: usize = 1;
pub const C_QUERY: usize = 2;
pub const C_SET: usize = 3;
pub const C_DELETE_VALUE: usize = 4;
pub const C_DELETE_KEY: usize = 5;
pub const C_CLOSE: usize = 6;
pub const C_READ_SIZE: usize = 7;
pub const C_FAKE_INDEX: usize = 8;
pub const C_RESOLVE: usize = 9;
pub const C_MAKE_FAKE: usize = 10;
pub const C_STORE_NAME: usize = 11;
pub const C_RETURN_VALUE: usize = 12;
pub const C_RETURN_DWORD: usize = 13;
pub const C_RETURN_STRING: usize = 14;
pub const C_QUERY_CONFIG: usize = 15;
pub const C_QUERY_STORED: usize = 16;
pub const C_COUNT: usize = 17;
rs_counters!(rs_registry_counters, RegistryCounters, C_COUNT);

// ---- The C++ data (modern/registry.cpp under RUST_REGISTRY) --------------------------------------------------------
pub const FAKE_BASE: usize = 0x5EED0000;
pub const MAX_FAKE: usize = 16;
const SUB_LEN: usize = 128;

#[repr(C)]
pub struct FakeKey {
    pub used: bool,
    pub sub: [u8; SUB_LEN],
}
const _: () = assert!(core::mem::size_of::<FakeKey>() == 129);
const _: () = assert!(core::mem::align_of::<FakeKey>() == 1);
const _: () = assert!(core::mem::offset_of!(FakeKey, sub) == 1);

#[cfg(not(test))]
extern "C" {
    static mut registry_fake: [FakeKey; MAX_FAKE];
    static mut registry_reg_width: c_int;
    static mut registry_reg_height: c_int;
}

// ---- The glue's shims (modern/rust_registry.cpp) --------------------------------------------------------------------
#[cfg(test)]
use test_env::*;
#[cfg(not(test))]
extern "C" {
    fn registry_host() -> bool;
    fn registry_ini_str(section: *const u8, key: *const u8, def: *const u8, out: *mut u8, size: c_int);
    fn registry_ini_int(section: *const u8, key: *const u8, def: c_int) -> c_int;
    fn registry_dir() -> *const u8;
    fn registry_ini_path() -> *const u8;
    fn registry_log(text: *const u8);
    fn registry_display_size(scale: c_int, w: *mut c_int, h: *mut c_int); // scale 0: DisplaySizeForScreen
    // Check mode: one call the Rust did not make (kind: the REC_* below), for the comparison with the C++'s.
    fn registry_rec(side: c_int, kind: c_int, h: *const c_void, a: *const u8, b: *const u8, x: u32, y: u32, data: *const u8, cb: u32);
}
pub const REC_OPEN: c_int = 1;
pub const REC_CREATE: c_int = 2;
pub const REC_QUERY: c_int = 3;
pub const REC_SET: c_int = 4;
pub const REC_DELETE_VALUE: c_int = 5;
pub const REC_DELETE_KEY: c_int = 6;
pub const REC_CLOSE: c_int = 7;
pub const REC_WRITE_INI: c_int = 8;
pub const REC_LOG: c_int = 9;

/// Check mode: nonzero while the glue runs the Rust side of a comparison.
#[no_mangle]
pub static mut rs_registry_dry: c_int = 0;
/// What a call that went to the real registry returns in check mode (the C++ side makes the call).
pub const DRY_RESULT: i32 = 0x7EED_0001;

// Hand-declared Win32 (the features are not enabled in Cargo.toml; see the module comment).
#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExA(h: HKEY, sub: *const u8, res: u32, cls: *const u8, opt: u32, sam: u32, sa: *const c_void, out: *mut HKEY,
                       disp: *mut u32) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn lstrcpynA(d: *mut u8, s: *const u8, n: c_int) -> *mut u8;
}
#[link(name = "user32")]
extern "system" {
    fn CharLowerA(s: *mut u8) -> *mut u8;
}

// ---- Small C helpers ------------------------------------------------------------------------------------------------

unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}

/// The bytes of a NUL-terminated string (without the NUL).
unsafe fn cs<'a>(s: *const u8) -> &'a [u8] {
    core::slice::from_raw_parts(s, strlen(s))
}

fn lower(c: u8) -> u8 {
    if c.is_ascii_uppercase() { c + 32 } else { c }
}

/// `_stricmp(a, b) == 0` in the "C" locale (the game never calls setlocale).
pub unsafe fn stricmp_eq(a: *const u8, b: &[u8]) -> bool {
    let mut i = 0;
    loop {
        let x = *a.add(i);
        let y = if i < b.len() { b[i] } else { 0 };
        if lower(x) != lower(y) {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// `strncmp(s, prefix, prefix.len()) == 0`.
unsafe fn starts_with(s: *const u8, prefix: &[u8]) -> bool {
    for (i, &c) in prefix.iter().enumerate() {
        if *s.add(i) != c {
            return false;
        }
    }
    true
}

/// MSVC `_snprintf(out, cap, "%s%s%s", ...)` followed by `out[cap - 1] = 0`: the parts' bytes, cut to cap - 1, then a
/// NUL (`_snprintf` writes no NUL when the text fills the buffer), and the last byte always 0 (the caller's store).
/// Nothing else is written. Returns the length written.
unsafe fn cat_into(out: *mut u8, cap: usize, parts: &[&[u8]]) -> usize {
    let mut n = 0;
    'all: for p in parts {
        for &c in p.iter() {
            if n >= cap - 1 {
                break 'all;
            }
            *out.add(n) = c;
            n += 1;
        }
    }
    *out.add(n) = 0;
    *out.add(cap - 1) = 0;
    n
}

/// A fixed text buffer for the log lines and the ini values (never past its end; `cut` bytes kept at most).
struct Buf<const N: usize> {
    b: [u8; N],
    n: usize,
}
impl<const N: usize> Buf<N> {
    fn new() -> Self {
        Buf { b: [0; N], n: 0 }
    }
    fn push(&mut self, c: u8) {
        if self.n < N - 1 {
            self.b[self.n] = c;
            self.n += 1;
        }
    }
    fn s(&mut self, t: &[u8]) -> &mut Self {
        for &c in t {
            self.push(c);
        }
        self
    }
    fn int(&mut self, v: i32) -> &mut Self {
        let mut d = [0u8; 12];
        let mut k = 0;
        let mut u = (v as i64).unsigned_abs();
        loop {
            d[k] = b'0' + (u % 10) as u8;
            k += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        if v < 0 {
            self.push(b'-');
        }
        while k > 0 {
            k -= 1;
            self.push(d[k]);
        }
        self
    }
    /// `%0<w>X` / `%0<w>x` of a 32-bit value.
    fn hex(&mut self, v: u32, width: usize, upper: bool) -> &mut Self {
        let digits = if upper { b"0123456789ABCDEF" } else { b"0123456789abcdef" };
        let mut d = [0u8; 8];
        let mut k = 0;
        let mut u = v;
        loop {
            d[k] = digits[(u & 15) as usize];
            k += 1;
            u >>= 4;
            if u == 0 {
                break;
            }
        }
        for _ in k..width {
            self.push(b'0');
        }
        while k > 0 {
            k -= 1;
            self.push(d[k]);
        }
        self
    }
    fn z(&mut self) -> *const u8 {
        self.b[self.n] = 0;
        self.b.as_ptr()
    }
}

fn is_space(c: u8) -> bool {
    c == b' ' || (0x09..=0x0d).contains(&c)
}

fn hex_digit(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'f' => Some((c - b'a' + 10) as u32),
        b'A'..=b'F' => Some((c - b'A' + 10) as u32),
        _ => None,
    }
}

/// The CRT's `atoi` (UCRT: leading white space, a sign, decimal digits; out of range gives INT_MAX / INT_MIN).
#[no_mangle]
pub unsafe extern "C" fn rs_registry_atoi(s: *const u8) -> c_int {
    let mut p = s;
    while is_space(*p) {
        p = p.add(1);
    }
    let neg = *p == b'-';
    if *p == b'-' || *p == b'+' {
        p = p.add(1);
    }
    let mut v: i64 = 0;
    let mut over = false;
    while (*p).is_ascii_digit() {
        v = v * 10 + (*p - b'0') as i64;
        if v > 0x8000_0000 {
            over = true;
            v = 0x8000_0000;
        }
        p = p.add(1);
    }
    if neg {
        if over || v > 0x8000_0000 { i32::MIN } else { (-v) as i32 }
    } else if over || v > 0x7fff_ffff {
        i32::MAX
    } else {
        v as i32
    }
}

/// The CRT's `strtoul(s, NULL, 16)` (32-bit unsigned long): white space, a sign (a minus negates the result), an
/// optional 0x / 0X, hex digits; out of range gives 0xFFFFFFFF.
#[no_mangle]
pub unsafe extern "C" fn rs_registry_strtoul16(s: *const u8) -> u32 {
    let mut p = s;
    while is_space(*p) {
        p = p.add(1);
    }
    let neg = *p == b'-';
    if *p == b'-' || *p == b'+' {
        p = p.add(1);
    }
    if *p == b'0' && (*p.add(1) == b'x' || *p.add(1) == b'X') {
        p = p.add(2);
    }
    let mut v: u64 = 0;
    let mut over = false;
    while let Some(d) = hex_digit(*p) {
        v = v * 16 + d as u64;
        if v > 0xffff_ffff {
            over = true;
            v = 0xffff_ffff;
        }
        p = p.add(1);
    }
    if over {
        0xffff_ffff
    } else if neg {
        (v as u32).wrapping_neg()
    } else {
        v as u32
    }
}

/// The CRT's `sscanf(p, "%2x", &b)`: white space (not counted), then at most two characters of an optional sign,
/// an optional 0x prefix and hex digits. Returns 1 and the value, or 0 (nothing matched; `*out` unchanged).
#[no_mangle]
pub unsafe extern "C" fn rs_registry_scan_hex2(s: *const u8, out: *mut u32) -> c_int {
    let mut p = s;
    while is_space(*p) {
        p = p.add(1);
    }
    let mut width = 2;
    let mut neg = false;
    if *p == b'-' || *p == b'+' {
        neg = *p == b'-';
        p = p.add(1);
        width -= 1;
    }
    let mut v: u32 = 0;
    let mut digits = 0;
    if width > 0 && *p == b'0' {
        // "0" is a digit, unless "x" / "X" follows within the width: then the two are a prefix and digits must follow
        // (UCRT: "0x" alone in the width matches nothing; the difftest found it, 2026-12-15).
        p = p.add(1);
        width -= 1;
        digits += 1;
        if width > 0 && (*p == b'x' || *p == b'X') {
            p = p.add(1);
            width -= 1;
            digits -= 1;
        }
    }
    while width > 0 {
        match hex_digit(*p) {
            Some(d) => {
                v = v.wrapping_mul(16).wrapping_add(d);
                digits += 1;
                p = p.add(1);
                width -= 1;
            }
            None => break,
        }
    }
    if digits == 0 {
        return 0;
    }
    *out = if neg { v.wrapping_neg() } else { v };
    1
}

/// summonerfix/screensize.h's DisplayClampScale: 0 or less and above 100 give 100, below 50 gives 50.
fn clamp_scale(p: c_int) -> c_int {
    if p <= 0 || p > 100 {
        return 100;
    }
    if p < 50 { 50 } else { p }
}

// ---- The unit ---------------------------------------------------------------------------------------------------------

unsafe fn log(text: *const u8) {
    if rs_registry_dry != 0 {
        registry_rec(0, REC_LOG, core::ptr::null(), text, core::ptr::null(), 0, 0, core::ptr::null(), 0);
    } else {
        registry_log(text);
    }
}

/// read_size: [Display] GameWidth / GameHeight (Auto: the screen's shape; FIXED_BUILD: InterfaceScale), read once.
unsafe fn read_size() {
    count(C_READ_SIZE);
    if registry_reg_width != 0 {
        return;
    }
    let mut gw = [0u8; 16];
    registry_ini_str(b"Display\0".as_ptr(), b"GameWidth\0".as_ptr(), b"Auto\0".as_ptr(), gw.as_mut_ptr(), 16);
    if stricmp_eq(gw.as_ptr(), b"Auto") {
        registry_display_size(0, &raw mut registry_reg_width, &raw mut registry_reg_height);
        // FIXED_BUILD (every build this module is in): [Display] InterfaceScale, unless CenterHud=0.
        let scale = clamp_scale(registry_ini_int(b"Display\0".as_ptr(), b"InterfaceScale\0".as_ptr(), 100));
        if scale < 100 && registry_ini_int(b"Display\0".as_ptr(), b"CenterHud\0".as_ptr(), 1) != 0 {
            registry_display_size(scale, &raw mut registry_reg_width, &raw mut registry_reg_height);
            let mut m = Buf::<64>::new();
            m.s(b"registry: InterfaceScale ").int(scale).s(b"%");
            log(m.z());
        }
    } else {
        let w = rs_registry_atoi(gw.as_ptr());
        registry_reg_width = if w > 0 { w } else { 1024 };
        registry_reg_height = registry_ini_int(b"Display\0".as_ptr(), b"GameHeight\0".as_ptr(), 768);
    }
    let mut m = Buf::<128>::new();
    m.s(b"registry: game ").int(registry_reg_width).s(b"x").int(registry_reg_height);
    m.s(b" (summonerfix.ini [Display] GameWidth=").s(cs(gw.as_ptr())).s(b")");
    log(m.z());
}

unsafe fn fake_index(h: HKEY) -> i32 {
    count(C_FAKE_INDEX);
    let v = h as usize;
    if v >= FAKE_BASE && v < FAKE_BASE + MAX_FAKE && (*(&raw const registry_fake))[v - FAKE_BASE].used {
        return (v - FAKE_BASE) as i32;
    }
    -1
}

/// If parent + sub names Software\Volition\Summoner (or below), the part below it.
unsafe fn resolve_game_key(parent: HKEY, sub_key: *const u8, out: *mut u8, out_len: usize) -> bool {
    count(C_RESOLVE);
    let s: *const u8 = if sub_key.is_null() { b"\0".as_ptr() } else { sub_key };
    let pi = fake_index(parent);
    if pi >= 0 {
        let sub = &(*(&raw const registry_fake))[pi as usize].sub;
        let subs = cs(sub.as_ptr());
        let sep: &[u8] = if !subs.is_empty() && *s != 0 { b"\\" } else { b"" };
        cat_into(out, out_len, &[subs, sep, cs(s)]);
        return true;
    }
    const MARKER: &[u8] = b"volition\\summoner";
    let mut lower = [0u8; 512];
    lstrcpynA(lower.as_mut_ptr(), s, 512);
    CharLowerA(lower.as_mut_ptr());
    let l = cs(lower.as_ptr());
    let hit = match l.windows(MARKER.len()).position(|w| w == MARKER) {
        Some(i) => i,
        None => return false,
    };
    let mut rest = s.add(hit + MARKER.len());
    if *rest == b'\\' {
        rest = rest.add(1);
    }
    lstrcpynA(out, rest, out_len as c_int);
    true
}

unsafe fn make_fake(sub: *const u8) -> HKEY {
    count(C_MAKE_FAKE);
    let fake = &mut *(&raw mut registry_fake);
    for (i, f) in fake.iter_mut().enumerate() {
        if !f.used {
            f.used = true;
            lstrcpynA(f.sub.as_mut_ptr(), sub, SUB_LEN as c_int);
            return (FAKE_BASE + i) as HKEY;
        }
    }
    core::ptr::null_mut()
}

unsafe fn store_name(fi: i32, name: *const u8, out: *mut u8, out_len: usize) {
    count(C_STORE_NAME);
    let sub = cs((*(&raw const registry_fake))[fi as usize].sub.as_ptr());
    let sep: &[u8] = if !sub.is_empty() { b"\\" } else { b"" };
    let n: &[u8] = if name.is_null() { b"" } else { cs(name) };
    cat_into(out, out_len, &[sub, sep, n]);
}

unsafe fn return_value(ty: u32, data: *const u8, len: u32, lp_type: *mut u32, lp_data: *mut u8, lp_cb: *mut u32) -> i32 {
    count(C_RETURN_VALUE);
    if !lp_type.is_null() {
        *lp_type = ty;
    }
    if lp_cb.is_null() {
        return if !lp_data.is_null() { ERROR_INVALID_PARAMETER as i32 } else { ERROR_SUCCESS as i32 };
    }
    let cap = *lp_cb;
    *lp_cb = len;
    if lp_data.is_null() {
        return ERROR_SUCCESS as i32;
    }
    if cap < len {
        return ERROR_MORE_DATA as i32;
    }
    core::ptr::copy_nonoverlapping(data, lp_data, len as usize);
    ERROR_SUCCESS as i32
}

unsafe fn return_dword(v: u32, lp_type: *mut u32, lp_data: *mut u8, lp_cb: *mut u32) -> i32 {
    count(C_RETURN_DWORD);
    let b = v.to_le_bytes();
    return_value(REG_DWORD, b.as_ptr(), 4, lp_type, lp_data, lp_cb)
}

unsafe fn return_string(s: *const u8, lp_type: *mut u32, lp_data: *mut u8, lp_cb: *mut u32) -> i32 {
    count(C_RETURN_STRING);
    return_value(REG_SZ, s, strlen(s) as u32 + 1, lp_type, lp_data, lp_cb)
}

/// The values summonerfix.ini [Display] / [Sound] control; -1 when name is not one of them.
unsafe fn query_config_value(sub: *const u8, name: *const u8, lp_type: *mut u32, lp_data: *mut u8, lp_cb: *mut u32) -> i32 {
    count(C_QUERY_CONFIG);
    if *sub != 0 || name.is_null() {
        return -1;
    }
    read_size();
    if stricmp_eq(name, b"Resolution Width") {
        return return_dword(registry_reg_width as u32, lp_type, lp_data, lp_cb);
    }
    if stricmp_eq(name, b"Resolution Height") {
        return return_dword(registry_reg_height as u32, lp_type, lp_data, lp_cb);
    }
    if stricmp_eq(name, b"Selected Video Card") {
        return return_dword(0, lp_type, lp_data, lp_cb);
    }
    if stricmp_eq(name, b"Video Card 0") {
        let mut r = [0u8; 32];
        registry_ini_str(b"Display\0".as_ptr(), b"Renderer\0".as_ptr(), b"OpenGL\0".as_ptr(), r.as_mut_ptr(), 32);
        // Round 15 (owner, 2026-12-23): the 64-bit game has no Direct3D and no Glide (a 64-bit process gets neither from Windows):
        // both answer OpenGL, with one line in the log (the C++ under _WIN64: modern/registry.cpp).
        if stricmp_eq(r.as_ptr(), b"Direct3D") || stricmp_eq(r.as_ptr(), b"Glide") {
            static mut TOLD: bool = false;
            if !TOLD {
                TOLD = true;
                let mut line = [0u8; 128];
                let mut n = 0;
                for part in [b"display: [Display] Renderer=".as_slice(), &r[..r.iter().position(|&c| c == 0).unwrap_or(0)],
                             b": the 64-bit game has no Direct3D or Glide; OpenGL is used"] {
                    line[n..n + part.len()].copy_from_slice(part);
                    n += part.len();
                }
                log(line.as_ptr());
            }
        }
        return return_string(b"OpenGL (SummonerFix)\0".as_ptr(), lp_type, lp_data, lp_cb);
    }
    if stricmp_eq(name, b"Soundcard") {
        let mut snd = [0u8; 64];
        registry_ini_str(b"Sound\0".as_ptr(), b"Soundcard\0".as_ptr(), b"DirectSound\0".as_ptr(), snd.as_mut_ptr(), 64);
        return return_string(snd.as_ptr(), lp_type, lp_data, lp_cb);
    }
    if stricmp_eq(name, b"InstallPath") {
        return return_string(registry_dir(), lp_type, lp_data, lp_cb);
    }
    -1
}

unsafe fn query_stored_value(key: *const u8, lp_type: *mut u32, lp_data: *mut u8, lp_cb: *mut u32) -> i32 {
    count(C_QUERY_STORED);
    let mut raw = [0u8; 2100];
    registry_ini_str(b"Registry\0".as_ptr(), key, b"\0".as_ptr(), raw.as_mut_ptr(), 2100);
    let r = raw.as_ptr();
    if raw[0] == 0 {
        return ERROR_FILE_NOT_FOUND as i32;
    }
    if starts_with(r, b"dword:") {
        return return_dword(rs_registry_strtoul16(r.add(6)), lp_type, lp_data, lp_cb);
    }
    if starts_with(r, b"sz:") {
        return return_string(r.add(3), lp_type, lp_data, lp_cb);
    }
    if starts_with(r, b"hex:") {
        let mut buf = [0u8; 1024];
        let mut n = 0usize;
        let mut p = r.add(4);
        while *p != 0 && *p.add(1) != 0 && n < buf.len() {
            let mut b = 0u32;
            if rs_registry_scan_hex2(p, &mut b) != 1 {
                break;
            }
            buf[n] = b as u8;
            n += 1;
            p = p.add(2);
        }
        return return_value(REG_BINARY, buf.as_ptr(), n as u32, lp_type, lp_data, lp_cb);
    }
    ERROR_FILE_NOT_FOUND as i32
}

// ---- The world calls (check mode: recorded, not made) -----------------------------------------------------------------

unsafe fn write_ini(key: *const u8, val: *const u8) {
    let path = registry_ini_path();
    if rs_registry_dry != 0 {
        registry_rec(0, REC_WRITE_INI, core::ptr::null(), key, val, 0, 0, path, 0);
        return;
    }
    WritePrivateProfileStringA(b"Registry\0".as_ptr(), key, val, path);
}

fn h_ptr(h: HKEY) -> *const c_void {
    h as *const c_void
}

// ---- The public functions (vsdk/registry.cpp's seven calls; the glue's modern_Reg* forward here) -------------------

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegOpenKeyExA(h: HKEY, sub: *const u8, opt: u32, sam: u32, out: *mut HKEY) -> i32 {
    count(C_OPEN);
    let mut rel = [0u8; 256];
    if !registry_host() || !resolve_game_key(h, sub, rel.as_mut_ptr(), 256) {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_OPEN, h_ptr(h), sub, core::ptr::null(), opt, sam, core::ptr::null(), 0);
            return DRY_RESULT;
        }
        return RegOpenKeyExA(h, sub, opt, sam, out) as i32;
    }
    let f = make_fake(rel.as_ptr());
    if f.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as i32;
    }
    *out = f;
    ERROR_SUCCESS as i32
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegCreateKeyExA(h: HKEY, sub: *const u8, res: u32, cls: *mut u8, opt: u32, sam: u32,
                                                     sa: *const c_void, out: *mut HKEY, disp: *mut u32) -> i32 {
    count(C_CREATE);
    let mut rel = [0u8; 256];
    if !registry_host() || !resolve_game_key(h, sub, rel.as_mut_ptr(), 256) {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_CREATE, h_ptr(h), sub, cls, opt, sam, core::ptr::null(), res);
            return DRY_RESULT;
        }
        return RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp) as i32;
    }
    let f = make_fake(rel.as_ptr());
    if f.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as i32;
    }
    *out = f;
    if !disp.is_null() {
        *disp = REG_OPENED_EXISTING_KEY;
    }
    ERROR_SUCCESS as i32
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegQueryValueExA(h: HKEY, name: *const u8, reserved: *mut u32, ty: *mut u32, data: *mut u8,
                                                      cb: *mut u32) -> i32 {
    count(C_QUERY);
    let fi = fake_index(h);
    if fi < 0 {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_QUERY, h_ptr(h), name, core::ptr::null(), 0, 0, core::ptr::null(), 0);
            return DRY_RESULT;
        }
        return RegQueryValueExA(h, name, reserved, ty, data, cb) as i32;
    }
    let mut key = [0u8; 256];
    store_name(fi, name, key.as_mut_ptr(), 256);
    let sub = (*(&raw const registry_fake))[fi as usize].sub.as_ptr();
    let mut r = query_config_value(sub, name, ty, data, cb);
    let mut src: &[u8] = b"ini [Display]/[Sound]";
    if r == -1 {
        r = query_stored_value(key.as_ptr(), ty, data, cb);
        src = b"ini [Registry]";
    }
    let what: &[u8] = if r == ERROR_SUCCESS as i32 {
        b"ok"
    } else if r == ERROR_FILE_NOT_FOUND as i32 {
        b"not set"
    } else {
        b"error"
    };
    let mut m = Buf::<400>::new();
    m.s(b"reg query '").s(cs(key.as_ptr())).s(b"' -> ").s(what).s(b" (").s(src).s(b")");
    log(m.z());
    r
}

/// `_snprintf(val, 2100, "sz:%.*s", prec, data)`: MSVC prints "(null)" for a NULL string; a negative precision is
/// none.
unsafe fn format_sz(val: &mut Buf<2100>, data: *const u8, cb: u32) {
    val.s(b"sz:");
    let prec = (if cb != 0 { cb - 1 } else { 0 }) as i32;
    const NULL_TEXT: &[u8] = b"(null)";
    let mut i = 0usize;
    // Stops at the precision, the string's NUL or a full buffer (what is cut is never written).
    while (prec < 0 || i < prec as usize) && val.n < 2100 - 1 {
        let c = if data.is_null() {
            if i < NULL_TEXT.len() { NULL_TEXT[i] } else { 0 }
        } else {
            *data.add(i)
        };
        if c == 0 {
            break;
        }
        val.push(c);
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegSetValueExA(h: HKEY, name: *const u8, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32 {
    count(C_SET);
    let fi = fake_index(h);
    if fi < 0 {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_SET, h_ptr(h), name, core::ptr::null(), ty, reserved, data, cb);
            return DRY_RESULT;
        }
        return RegSetValueExA(h, name, reserved, ty, data, cb) as i32;
    }
    let mut key = [0u8; 256];
    store_name(fi, name, key.as_mut_ptr(), 256);
    // val[2100], filled as _snprintf does (cut to 2099, the last byte then set to 0).
    let mut val = Buf::<2100>::new();
    if ty == REG_DWORD && cb >= 4 {
        let v = u32::from_le_bytes([*data, *data.add(1), *data.add(2), *data.add(3)]);
        val.s(b"dword:").hex(v, 8, true);
    } else if ty == REG_SZ || ty == REG_EXPAND_SZ {
        format_sz(&mut val, data, cb);
    } else {
        val.s(b"hex:");
        let mut i = 0u32;
        while i < cb && val.n < 2100 - 3 {
            val.hex(*data.add(i as usize) as u32, 2, false);
            i += 1;
        }
    }
    let v = val.z();
    write_ini(key.as_ptr(), v);
    let mut m = Buf::<2400>::new();
    m.s(b"reg set '").s(cs(key.as_ptr())).s(b"' = ").s(cs(v));
    log(m.z());
    ERROR_SUCCESS as i32
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegDeleteValueA(h: HKEY, name: *const u8) -> i32 {
    count(C_DELETE_VALUE);
    let fi = fake_index(h);
    if fi < 0 {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_DELETE_VALUE, h_ptr(h), name, core::ptr::null(), 0, 0, core::ptr::null(), 0);
            return DRY_RESULT;
        }
        return RegDeleteValueA(h, name) as i32;
    }
    let mut key = [0u8; 256];
    store_name(fi, name, key.as_mut_ptr(), 256);
    write_ini(key.as_ptr(), core::ptr::null());
    ERROR_SUCCESS as i32
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegDeleteKeyA(h: HKEY, sub: *const u8) -> i32 {
    count(C_DELETE_KEY);
    let mut rel = [0u8; 256];
    if !registry_host() || !resolve_game_key(h, sub, rel.as_mut_ptr(), 256) {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_DELETE_KEY, h_ptr(h), sub, core::ptr::null(), 0, 0, core::ptr::null(), 0);
            return DRY_RESULT;
        }
        return RegDeleteKeyA(h, sub) as i32;
    }
    ERROR_SUCCESS as i32 // nothing to delete: the values live in the ini
}

#[no_mangle]
pub unsafe extern "C" fn rs_registry_RegCloseKey(h: HKEY) -> i32 {
    count(C_CLOSE);
    let fi = fake_index(h);
    if fi < 0 {
        if rs_registry_dry != 0 {
            registry_rec(0, REC_CLOSE, h_ptr(h), core::ptr::null(), core::ptr::null(), 0, 0, core::ptr::null(), 0);
            return DRY_RESULT;
        }
        return RegCloseKey(h) as i32;
    }
    (*(&raw mut registry_fake))[fi as usize].used = false;
    ERROR_SUCCESS as i32
}

// ---- For the difftest: the pure pieces alone ---------------------------------------------------------------------------

/// summonerfix/screensize.h's DisplayClampScale (the difftest compares it with the C).
#[no_mangle]
pub extern "C" fn rs_registry_clamp_scale(p: c_int) -> c_int {
    clamp_scale(p)
}

/// The `_snprintf("%s%s%s")` + `out[cap - 1] = 0` device on three strings (the difftest compares it with the CRT).
#[no_mangle]
pub unsafe extern "C" fn rs_registry_cat3(out: *mut c_char, cap: usize, a: *const u8, b: *const u8, c: *const u8) -> usize {
    cat_into(out as *mut u8, cap, &[cs(a), cs(b), cs(c)])
}

// ---- cargo test: stand-ins for the C++ data and the glue's shims (the game's build links the real ones) ---------------

#[cfg(test)]
mod test_env {
    use super::FakeKey;
    use core::ffi::{c_int, c_void};
    pub static mut registry_fake: [FakeKey; super::MAX_FAKE] = [const { FakeKey { used: false, sub: [0; 128] } }; super::MAX_FAKE];
    pub static mut registry_reg_width: c_int = 0;
    pub static mut registry_reg_height: c_int = 0;
    pub unsafe fn registry_host() -> bool {
        true
    }
    pub unsafe fn registry_ini_str(_s: *const u8, _k: *const u8, def: *const u8, out: *mut u8, size: c_int) {
        let mut i = 0;
        while i + 1 < size as usize && *def.add(i) != 0 {
            *out.add(i) = *def.add(i);
            i += 1;
        }
        *out.add(i) = 0;
    }
    pub unsafe fn registry_ini_int(_s: *const u8, _k: *const u8, def: c_int) -> c_int {
        def
    }
    pub unsafe fn registry_dir() -> *const u8 {
        b"C:\\Test\0".as_ptr()
    }
    pub unsafe fn registry_ini_path() -> *const u8 {
        b"test.ini\0".as_ptr()
    }
    pub unsafe fn registry_log(_t: *const u8) {}
    pub unsafe fn registry_display_size(_scale: c_int, w: *mut c_int, h: *mut c_int) {
        *w = 1366;
        *h = 768;
    }
    pub unsafe fn registry_rec(_side: c_int, _kind: c_int, _h: *const c_void, _a: *const u8, _b: *const u8, _x: u32, _y: u32,
                               _data: *const u8, _cb: u32) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crt_pieces() {
        unsafe {
            assert_eq!(rs_registry_atoi(b" -12x\0".as_ptr()), -12);
            assert_eq!(rs_registry_atoi(b"99999999999\0".as_ptr()), i32::MAX);
            assert_eq!(rs_registry_strtoul16(b" 0x1A\0".as_ptr()), 0x1a);
            assert_eq!(rs_registry_strtoul16(b"-1\0".as_ptr()), 0xffff_ffff);
            assert_eq!(rs_registry_strtoul16(b"100000000\0".as_ptr()), 0xffff_ffff);
            let mut v = 7u32;
            assert_eq!(rs_registry_scan_hex2(b"0x\0".as_ptr(), &mut v), 0); // UCRT: "0x" in the width matches nothing
            assert_eq!(v, 7);
            assert_eq!(rs_registry_scan_hex2(b"  1f2\0".as_ptr(), &mut v), 1);
            assert_eq!(v, 0x1f);
            assert_eq!(rs_registry_scan_hex2(b"-f\0".as_ptr(), &mut v), 1);
            assert_eq!(v, 0xffff_fff1);
            let mut out = [0x5au8; 8];
            assert_eq!(rs_registry_cat3(out.as_mut_ptr() as *mut c_char, 6, b"abc\0".as_ptr(), b"\\\0".as_ptr(), b"defg\0".as_ptr()), 5);
            assert_eq!(&out, b"abc\\d\0\x5a\x5a");
        }
    }

    #[test]
    fn game_key() {
        unsafe {
            let mut h: HKEY = core::ptr::null_mut();
            let hkcu = -2147483647i32 as isize as HKEY;
            assert_eq!(rs_registry_RegOpenKeyExA(hkcu, b"Software\\Volition\\Summoner\0".as_ptr(), 0, 1, &mut h), 0);
            assert_eq!(h as usize, FAKE_BASE);
            let (mut ty, mut buf, mut cb) = (0u32, [0u8; 8], 8u32);
            assert_eq!(rs_registry_RegQueryValueExA(h, b"resolution WIDTH\0".as_ptr(), core::ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut cb), 0);
            assert_eq!((ty, cb, u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]])), (REG_DWORD, 4, 1366));
            cb = 2;
            assert_eq!(rs_registry_RegQueryValueExA(h, b"Video Card 0\0".as_ptr(), core::ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut cb),
                       ERROR_MORE_DATA as i32);
            assert_eq!((ty, cb), (REG_SZ, 21)); // "OpenGL (SummonerFix)" and its NUL
            assert_eq!(rs_registry_RegCloseKey(h), 0);
            assert!(!(*(&raw const registry_fake))[0].used);
        }
    }
}
