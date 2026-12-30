//! modern/host.cpp in Rust: the paths, SummonerFix's detection, the address table, the log, the ini, the round 14 switches.
//! All state is raw statics (the window procedure can re-enter the host from any Win32 call: no reference is kept across one).
use super::cfmt::Buf;
use super::pure::{self, AddrRow};
use super::sys::*;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

static mut HOST_ON: bool = false;
static mut HOST_DIR: [u8; MAX_PATH] = [0; MAX_PATH];
static mut HOST_INI: [u8; MAX_PATH] = [0; MAX_PATH];
static mut HOST_LOG: [u8; MAX_PATH] = [0; MAX_PATH];
static mut TEST_SAVES: bool = false;
static mut RUST_TRACES: i32 = 0;
/// [Debug] RustHost as read (0 when the host is off), what modern_rust_host answers.
static mut RUST_HOST: i32 = 0;
/// This lane's side: the Rust when RustHost=1, or always in the rehearsal exe (feature retired_host_display).
static mut MINE: bool = false;

static mut ROWS: *mut AddrRow = null_mut();
static mut NUM_ROWS: i32 = 0;
static mut SLIDE: i64 = 0;

#[inline]
pub fn mine() -> bool {
    unsafe { MINE }
}
#[inline]
pub fn host_on() -> bool {
    unsafe { HOST_ON }
}
pub fn ini_ptr() -> *const c_char {
    addr_of!(HOST_INI) as *const c_char
}

/// `_snprintf(out, MAX_PATH, "%s\\%s", a, b)` with its cut (no NUL when it does not fit).
unsafe fn snprintf_path(out: *mut u8, a: *const u8, tail: &[u8]) {
    let mut b: Buf<{ MAX_PATH + 1 }> = Buf::new();
    b.c(a as *const c_char).s(tail);
    let n = b.n.min(MAX_PATH);
    core::ptr::copy_nonoverlapping(b.b.as_ptr(), out, n);
    if b.total < MAX_PATH {
        *out.add(n) = 0;
    }
}

/// strrchr(s, c) as an index.
fn rfind(b: &[u8], c: u8) -> Option<usize> {
    let n = clen(b);
    b[..n].iter().rposition(|&x| x == c)
}

pub fn ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    unsafe { GetPrivateProfileIntA(section, key, def, ini_ptr()) as c_int }
}

pub fn ini_str(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int) {
    unsafe {
        GetPrivateProfileStringA(section, key, def, out, size as u32, ini_ptr());
    }
}

/// `-report-try`: every line of the log is an answer for the report.
pub static mut ANSWERS: bool = false;

/// The names of the folder, the settings file and the log, from the exe's path.
unsafe fn set_paths(exe: &[u8; MAX_PATH]) {
    lstrcpynA(addr_of_mut!(HOST_DIR) as *mut u8, exe.as_ptr(), MAX_PATH as i32);
    let dir = &mut *addr_of_mut!(HOST_DIR);
    if let Some(s) = rfind(dir, b'\\') {
        dir[s] = 0;
    }
    for (out, name) in [(addr_of_mut!(HOST_INI) as *mut u8, crate::report::ini_name().to_bytes()), (addr_of_mut!(HOST_LOG) as *mut u8, crate::report::log_name())] {
        let mut tail: Buf<64> = Buf::new();
        tail.s(b"\\").s(name);
        snprintf_path(out, addr_of!(HOST_DIR) as *const u8, tail.bytes());
    }
}
/// The same without the game (report/probe.rs).
pub unsafe fn paths() {
    let mut exe = [0u8; MAX_PATH];
    GetModuleFileNameA(null_mut(), exe.as_mut_ptr() as *mut c_char, MAX_PATH as u32);
    set_paths(&exe);
}

/// One message of summonerfix.log, `msg` as `_vsnprintf` would format it (the whole text; cut here).
pub fn log_msg(msg: &[u8]) {
    if unsafe { ANSWERS } {
        unsafe { ANSWERS = false };
        log_msg(&[crate::report::child::ANSWER.as_bytes(), msg].concat());
        unsafe { ANSWERS = true };
        return;
    }
    let r = if msg.len() <= 1008 { msg.len() as i32 } else { -1 };
    let mut t: SYSTEMTIME = unsafe { core::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let mut line = [0u8; 1024];
    let n = pure::log_line(&mut line, (t.wHour, t.wMinute, t.wSecond, t.wMilliseconds), msg, r);
    unsafe {
        let f = CreateFileA(addr_of!(HOST_LOG) as *const c_char, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, null_mut(), OPEN_ALWAYS, 0,
                            null_mut());
        if f != INVALID_HANDLE_VALUE {
            let mut wr = 0u32;
            WriteFile(f, line.as_ptr() as *const c_void, n as u32, &mut wr, null_mut());
            CloseHandle(f);
        }
    }
}

/// A log line built in a buffer (the formatted part must hold more than 1,008 bytes so a cut is seen).
pub fn log(b: &Buf<2048>) {
    if b.total > b.n {
        // longer than the buffer: certainly over 1,008 bytes, the time stamp alone
        let long = [b' '; 1009];
        log_msg(&long);
    } else {
        log_msg(b.bytes());
    }
}

unsafe fn load_address_table() {
    let mut path = [0u8; MAX_PATH + 8];
    GetModuleFileNameA(null_mut(), path.as_mut_ptr() as *mut c_char, MAX_PATH as u32);
    let Some(dot) = rfind(&path[..MAX_PATH], b'.') else { return };
    path[dot..dot + 6].copy_from_slice(b".addr\0");
    let f = fopen(path.as_ptr() as *const c_char, cs!("rb"));
    if f.is_null() {
        let mut b: Buf<2048> = Buf::new();
        b.s(b"modern host: no address table (").cb(&path).s(b"); agent commands with Sum.exe addresses will fail");
        log(&b);
        return;
    }
    // The whole file (fscanf's text mode turns CR LF into LF: white space either way).
    let mut cap_t = 1usize << 20;
    let mut text = malloc(cap_t) as *mut u8;
    let mut len = 0usize;
    while !text.is_null() {
        if len == cap_t {
            cap_t *= 2;
            text = realloc(text as *mut c_void, cap_t) as *mut u8;
            if text.is_null() {
                break;
            }
        }
        let got = fread(text.add(len) as *mut c_void, 1, cap_t - len, f);
        if got == 0 {
            break;
        }
        len += got;
    }
    fclose(f);
    let mut cap = 16384usize;
    ROWS = malloc(cap * core::mem::size_of::<AddrRow>()) as *mut AddrRow;
    if !text.is_null() {
        let t = core::slice::from_raw_parts(text, len);
        let mut i = 0usize;
        while !ROWS.is_null() {
            let Some(r) = pure::scan_row(t, &mut i) else { break };
            if NUM_ROWS as usize == cap {
                cap *= 2;
                ROWS = realloc(ROWS as *mut c_void, cap * core::mem::size_of::<AddrRow>()) as *mut AddrRow;
            }
            if !ROWS.is_null() {
                *ROWS.add(NUM_ROWS as usize) = r;
                NUM_ROWS += 1;
            }
        }
        free(text as *mut c_void);
    }
    if !ROWS.is_null() {
        let rows = core::slice::from_raw_parts_mut(ROWS, NUM_ROWS as usize);
        rows.sort_unstable_by_key(|r| r.orig);
    }
    SLIDE = GetModuleHandleA(core::ptr::null()) as i64 - 0x400000;
    let mut b: Buf<2048> = Buf::new();
    b.s(b"modern host: ").d(NUM_ROWS as i64).s(b" addresses from ").cb(&path);
    log(&b);
}

/// modern_host_init: the paths and RustHost always; the rest only on the Rust side (the glue runs the C++'s otherwise).
#[no_mangle]
pub unsafe extern "C" fn rs_host_display_init() {
    let mut exe = [0u8; MAX_PATH];
    GetModuleFileNameA(null_mut(), exe.as_mut_ptr() as *mut c_char, MAX_PATH as u32);
    set_paths(&exe);

    // SummonerFix is the dinput.dll beside the exe (never for a 64-bit exe; host.cpp's check kept).
    let mut dll = [0u8; MAX_PATH];
    let di = GetModuleHandleA(cs!("dinput.dll"));
    if !di.is_null() {
        GetModuleFileNameA(di, dll.as_mut_ptr() as *mut c_char, MAX_PATH as u32);
    }
    let dirlen = clen(&*addr_of!(HOST_DIR));
    let beside = match rfind(&dll, b'\\') {
        Some(s) => s == dirlen && _strnicmp(dll.as_ptr() as *const c_char, addr_of!(HOST_DIR) as *const c_char, s) == 0,
        None => false,
    };
    HOST_ON = !beside;
    MINE = true;
    if !HOST_ON {
        return;
    }

    DeleteFileA(addr_of!(HOST_LOG) as *const c_char);
    let mut b: Buf<2048> = Buf::new();
    b.s(b"modern host (no SummonerFix): ").cb(&exe).s(b", ").d(64).s(b"-bit");
    log(&b);
    load_address_table();
    dh_host_trace_init();
    if ini_int(cs!("Debug"), cs!("TestSaves"), 0) != 0 {
        let mut d = [0u8; MAX_PATH + 1];
        snprintf_path(d.as_mut_ptr(), addr_of!(HOST_DIR) as *const u8, b"\\savetest");
        CreateDirectoryA(d.as_ptr() as *const c_char, null_mut());
        TEST_SAVES = true;
        let mut b: Buf<2048> = Buf::new();
        b.s(b"modern host: save folder -> savetest (TestSaves)");
        log(&b);
    }
    dh_globals_image_winmain();
    dh_startup_lists_winmain();
}

extern "C" {
    fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
}

#[no_mangle]
pub extern "C" fn rs_host_display_on() -> c_int {
    mine() as c_int
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_log(msg: *const c_char) {
    log_msg(core::slice::from_raw_parts(msg as *const u8, cstrlen(msg)));
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_sum_va(a: u32) -> *mut c_void {
    if ROWS.is_null() {
        return null_mut();
    }
    pure::sum_va(core::slice::from_raw_parts(ROWS, NUM_ROWS as usize), SLIDE, a) as *mut c_void
}

#[no_mangle]
pub extern "C" fn rs_host_display_host() -> c_int {
    host_on() as c_int
}
#[no_mangle]
pub extern "C" fn rs_host_display_dir() -> *const c_char {
    addr_of!(HOST_DIR) as *const c_char
}
#[no_mangle]
pub extern "C" fn rs_host_display_ini_path() -> *const c_char {
    ini_ptr()
}
#[no_mangle]
pub extern "C" fn rs_host_display_save_folder() -> *const c_char {
    if unsafe { TEST_SAVES } {
        cs!("savetest")
    } else {
        core::ptr::null()
    }
}
#[no_mangle]
pub extern "C" fn rs_host_display_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    ini_int(section, key, def)
}
#[no_mangle]
pub extern "C" fn rs_host_display_ini_str(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, size: c_int) {
    ini_str(section, key, def, out, size)
}

// ---- host.cpp's extern "C" switches: the public C names are the Rust's (host-cnames.md rule 1) ----



