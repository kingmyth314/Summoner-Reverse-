//! The settings window (round 17, 2026-12-25, notes/r17-setwin.md): SummonerFixConfig (src/summonerfix-config/config.c) in Rust, inside the
//! game's exe. `Summoner-x64.exe -settings` shows it without starting the game; the game's F10 starts the same exe that way, as a process of its
//! own, or brings its open window forward. It edits summonerfix.ini beside the exe; a running game takes key changes at once (host_keys.rs
//! watch_ini). It shows only settings this game reads, and writes only what the player changed.
#[path = "settings/ini.rs"]
pub mod ini;
#[path = "settings/keys.rs"]
pub mod keys;
#[path = "settings/table.rs"]
pub mod table;
#[path = "settings/live.rs"]
pub mod live;
#[path = "settings/win.rs"]
pub mod win;
#[path = "settings/pages.rs"]
pub mod pages;
#[path = "settings/display.rs"]
pub mod display;
#[cfg(not(test))]
#[path = "settings/game_page.rs"]
pub mod game_page;
/// The unit tests have no game: the pages are never open.
#[cfg(test)]
pub mod game_page {
    pub fn request() {}
    pub fn request_by_agent() {}
    pub fn log(_: &str) {}
    pub unsafe fn instead_of_options() -> bool {
        false
    }
    pub unsafe fn old_options() {}
    pub unsafe fn show(_: &[u8]) {}
    pub unsafe fn fit() -> alloc::string::String {
        alloc::string::String::new()
    }
}
/// The screens built from page_parts.rs, as the game sees them.
#[cfg(not(test))]
#[path = "settings/page_host.rs"]
pub mod page_host;
#[cfg(test)]
pub mod page_host {
    pub fn covers() -> bool {
        false
    }
    pub fn is_open() -> bool {
        false
    }
    pub unsafe fn message(_: u32, _: usize, _: isize) -> bool {
        false
    }
    pub unsafe fn frame() -> bool {
        false
    }
    pub unsafe fn draw() {}
}
#[path = "settings/page_parts.rs"]
pub mod page_parts;
#[path = "settings/game_page_model.rs"]
pub mod game_page_model;
#[path = "settings/game_page_layout.rs"]
pub mod game_page_layout;
pub mod mods_page;
#[cfg(not(test))]
#[path = "settings/game_page_draw.rs"]
pub mod game_page_draw;
#[path = "settings/pending.rs"]
pub mod pending;
#[path = "settings/main_window.rs"]
pub mod main_window;

use crate::host_keys::keynames::Bindings;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::{Cell, RefCell};
use core::ffi::{c_char, CStr};
use core::ptr::{null, null_mut};
use main_window::Capture;
use pages::PAGES;
use win::*;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, RECT};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoA, MonitorFromWindow, COLOR_BTNFACE, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameA, GetModuleHandleA, GetProcAddress};
use windows_sys::Win32::System::Threading::{
    CreateProcessA, GetCurrentProcessId, OpenMutexW, OpenProcess, WaitForSingleObject, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE, STARTUPINFOA,
};
use windows_sys::Win32::UI::Controls::{InitCommonControlsEx, ICC_LISTVIEW_CLASSES, INITCOMMONCONTROLSEX};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = "Summoner settings";
/// The main window's class, and the property that names its folder: F10 brings forward only the window that edits this game's ini.
const CLASS: &CStr = c"SummonerSettings";
const PAGE_CLASS: &CStr = c"SummonerSettingsPage";
pub const FOLDER_PROP: &CStr = c"SummonerSettingsFolder";

pub struct Ui {
    pub ini: ini::Ini,
    pub main: Cell<HWND>,
    pages: [Cell<HWND>; PAGES.len()],
    /// What each page showed when it was opened (pages, then the main window's options).
    shown: [RefCell<Vec<ini::Value>>; PAGES.len()],
    pub options: RefCell<Vec<ini::Value>>,
    pub bindings: RefCell<Bindings>,
    pub console: RefCell<Vec<keys::ConsoleKey>>,
    pub capture: Cell<Capture>,
    /// The console command that waits for its key.
    pub command: RefCell<Vec<u8>>,
}

pub static UI: OneThread<Ui> = OneThread(Ui {
    ini: ini::Ini::new(),
    main: Cell::new(null_mut()),
    pages: [const { Cell::new(null_mut()) }; PAGES.len()],
    shown: [const { RefCell::new(Vec::new()) }; PAGES.len()],
    options: RefCell::new(Vec::new()),
    bindings: RefCell::new(Bindings::ZERO),
    console: RefCell::new(Vec::new()),
    capture: Cell::new(Capture::Off),
    command: RefCell::new(Vec::new()),
});

pub fn cannot_write(error: u32) -> String {
    format!("Could not write {} (Windows error {error}).", String::from_utf8_lossy(UI.ini.path()))
}

/// The value after `name` on the command line ("" when it is the last word); None when it is not there.
fn option<'a>(line: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let mut words = line.split(|c| c.is_ascii_whitespace()).filter(|w| !w.is_empty());
    words.find(|w| w.eq_ignore_ascii_case(name)).map(|_| words.next().unwrap_or(b""))
}

/// Does the command line (after the program's name) ask for the settings window?
pub unsafe fn wanted(line: *const u8) -> bool {
    option(CStr::from_ptr(line as *const c_char).to_bytes(), b"-settings").is_some()
}

/// This exe's path, with its closing NUL.
pub fn exe_path() -> Vec<u8> {
    let mut b = vec![0u8; 512];
    let n = unsafe { GetModuleFileNameA(null_mut(), b.as_mut_ptr(), 511) };
    b.truncate(n as usize + 1);
    b
}

/// The exe's folder, with the closing backslash.
pub fn folder() -> Vec<u8> {
    let mut b = exe_path();
    b.truncate(b.iter().rposition(|&c| c == b'\\').map_or(0, |i| i + 1));
    b
}

/// A number other than 0 for the folder (FNV-1a of its name in lower case).
fn folder_mark() -> usize {
    let h = folder().iter().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ c.to_ascii_lowercase() as u64).wrapping_mul(0x100_0000_01b3));
    h as usize | 1
}

/// The open settings window of this game folder, null when there is none.
pub fn open_window() -> HWND {
    let mark = folder_mark();
    let mut w = null_mut();
    unsafe {
        loop {
            w = FindWindowExA(null_mut(), w, CLASS.as_ptr() as _, null());
            if w.is_null() || GetPropA(w, FOLDER_PROP.as_ptr() as _) as usize == mark {
                return w;
            }
        }
    }
}

/// The game again, with the same command line: the new one waits until this one has ended (`-after`). Err: the Windows error number.
pub fn restart() -> Result<(), u32> {
    unsafe {
        let line = CStr::from_ptr(windows_sys::Win32::System::Environment::GetCommandLineA() as *const c_char).to_bytes();
        start_exe(&again(line, GetCurrentProcessId()))
    }
}

/// The words after the program's name, without an older `-after N`, and a new one.
fn again(line: &[u8], id: u32) -> Vec<u8> {
    let mut quoted = false;
    let end = line.iter().position(|&c| {
        quoted ^= c == b'"';
        c <= b' ' && !quoted
    });
    let words: Vec<&[u8]> = line[end.unwrap_or(line.len())..].split(|c| c.is_ascii_whitespace()).filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        if words[i].eq_ignore_ascii_case(b"-after") {
            i += 2;
            continue;
        }
        out.extend_from_slice(words[i]);
        out.push(b' ');
        i += 1;
    }
    out.extend_from_slice(format!("-after {id}").as_bytes());
    out
}

/// `-after N`: waits until the game that started this one has ended (at most half a minute), for the game runs only once.
pub unsafe fn wait_for_the_old_one(line: *const u8) {
    let Some(id) = option(CStr::from_ptr(line as *const c_char).to_bytes(), b"-after") else { return };
    let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, ini::atoi(id) as u32);
    if !p.is_null() {
        WaitForSingleObject(p, 30_000);
        CloseHandle(p);
    }
}

/// Is another copy of the game running that will not let this one start (input_os.rs os_init)?
pub unsafe fn game_runs(ini: &ini::Ini) -> bool {
    static MULTI: ini::Key = ini::Key { section: c"Debug", name: c"MultiInstance" };
    let name: Vec<u16> = "Volition\0".encode_utf16().collect();
    let m = OpenMutexW(PROCESS_SYNCHRONIZE, 0, name.as_ptr());
    if !m.is_null() {
        CloseHandle(m);
    }
    !m.is_null() && ini.int(&MULTI, 0) == 0
}

/// This exe as a new process.
fn start_exe(words: &[u8]) -> Result<(), u32> {
    let exe = exe_path();
    let mut line = [&b"\""[..], &exe[..exe.len() - 1], b"\" ", words, b"\0"].concat();
    unsafe {
        let mut si: STARTUPINFOA = core::mem::zeroed();
        si.cb = size_of::<STARTUPINFOA>() as u32;
        let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
        if CreateProcessA(exe.as_ptr(), line.as_mut_ptr(), null(), null(), 0, 0, null(), null(), &si, &mut pi) == 0 {
            return Err(GetLastError());
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    Ok(())
}

/// `Summoner-x64.exe -settings`: the whole program. `-dpi N` sets the scale (tests).
pub unsafe fn run(line: *const u8, show: i32) -> i32 {
    let open = open_window();
    if !open.is_null() {
        ShowWindow(open, SW_RESTORE);
        SetForegroundWindow(open);
        return 0;
    }
    UI.ini.set_path(&[&folder()[..], b"summonerfix.ini"].concat());
    let dpi = option(CStr::from_ptr(line as *const c_char).to_bytes(), b"-dpi").map_or(0, ini::atoi);
    set_scale(if dpi >= 96 { dpi } else { screen_dpi() });

    let icc = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_LISTVIEW_CLASSES };
    InitCommonControlsEx(&icc);
    let mut wc: WNDCLASSA = core::mem::zeroed();
    wc.hInstance = GetModuleHandleA(null());
    wc.hCursor = LoadCursorA(null_mut(), IDC_ARROW as _);
    wc.hIcon = LoadIconA(null_mut(), IDI_APPLICATION as _);
    wc.hbrBackground = (COLOR_BTNFACE + 1) as usize as _;
    wc.lpfnWndProc = Some(main_window::proc);
    wc.lpszClassName = CLASS.as_ptr() as _;
    RegisterClassA(&wc);
    wc.lpfnWndProc = Some(page_proc);
    wc.lpszClassName = PAGE_CLASS.as_ptr() as _;
    RegisterClassA(&wc);

    let w = window(CLASS, TITLE, WS_MINIMIZEBOX, (main_window::WIDTH, main_window::HEIGHT), (CW_USEDEFAULT, CW_USEDEFAULT), null_mut(), 0);
    if w.is_null() {
        return 1;
    }
    SetPropA(w, FOLDER_PROP.as_ptr() as _, folder_mark() as _);
    ShowWindow(w, show);
    let mut m: MSG = core::mem::zeroed();
    while GetMessageA(&mut m, null_mut(), 0, 0) > 0 {
        let dialog = |w: HWND| !w.is_null() && IsDialogMessageA(w, &m) != 0;
        if !main_window::take_input(&m) && !dialog(UI.main.get()) && !UI.pages.iter().any(|p| dialog(p.get())) {
            TranslateMessage(&m);
            DispatchMessageA(&m);
        }
    }
    0
}

/// Takes the screen's scaling over from Windows (sharp text), and returns its dots per inch; less when the windows would not fit the screen.
unsafe fn screen_dpi() -> i32 {
    // Windows 10 1607 and later; without the two functions Windows scales the picture, as for config.c.
    let user32 = GetModuleHandleA(c"user32.dll".as_ptr() as _);
    let get = |n: &CStr| GetProcAddress(user32, n.as_ptr() as _);
    let (Some(aware), Some(dpi)) = (get(c"SetProcessDpiAwarenessContext"), get(c"GetDpiForSystem")) else { return 96 };
    let aware: unsafe extern "system" fn(isize) -> i32 = core::mem::transmute(aware);
    let dpi: unsafe extern "system" fn() -> u32 = core::mem::transmute(dpi);
    aware(-2); // DPI_AWARENESS_CONTEXT_SYSTEM_AWARE
    let mut r: RECT = core::mem::zeroed();
    SystemParametersInfoA(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0);
    let fits = ((r.right - r.left) * 96 / (main_window::WIDTH + 20)).min((r.bottom - r.top) * 96 / (PAGES[pages::DISPLAY].height + 40));
    (dpi() as i32).min(fits).max(96)
}

/// A window with a caption and a client area of `size` (at 96 dpi), always on top so that it shows over the game's borderless window.
unsafe fn window(class: &CStr, title: &str, style: u32, size: (i32, i32), at: (i32, i32), owner: HWND, page: usize) -> HWND {
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | style;
    let mut r = RECT { left: 0, top: 0, right: px(size.0), bottom: px(size.1) };
    AdjustWindowRect(&mut r, style, 0);
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let mut at = at;
    if !owner.is_null() {
        // inside the owner's screen, so that the buttons at the bottom can be reached
        let mut mi: MONITORINFO = core::mem::zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoA(MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
            at.0 = at.0.min(mi.rcWork.right - w).max(mi.rcWork.left);
            at.1 = at.1.min(mi.rcWork.bottom - h).max(mi.rcWork.top);
        }
    }
    CreateWindowExA(WS_EX_TOPMOST, class.as_ptr() as _, ini::z(title.as_bytes()).as_ptr(), style, at.0, at.1, w, h, owner, null_mut(),
                    GetModuleHandleA(null()), page as *const _)
}

/// Opens a page, or brings its open window forward.
pub fn open_page(i: usize) {
    let w = UI.pages[i].get();
    unsafe {
        if !w.is_null() {
            SetForegroundWindow(w);
            return;
        }
        let p = &PAGES[i];
        let mut r: RECT = core::mem::zeroed();
        GetWindowRect(UI.main.get(), &mut r);
        let at = (r.left + px(p.offset), r.top + px(p.offset));
        ShowWindow(window(PAGE_CLASS, p.title, 0, (p.width, p.height), at, UI.main.get(), i), SW_SHOW);
    }
}

unsafe extern "system" fn page_proc(w: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let i = if msg == WM_CREATE { (*(lp as *const CREATESTRUCTA)).lpCreateParams as usize } else { GetWindowLongPtrA(w, GWLP_USERDATA) as usize };
    let p = &PAGES[i % PAGES.len()];
    match msg {
        WM_CREATE => {
            SetWindowLongPtrA(w, GWLP_USERDATA, i as isize);
            UI.pages[i].set(w);
            (p.create)(w);
            (p.fill)(w, false);
            *UI.shown[i].borrow_mut() = (p.values)(w);
        }
        WM_COMMAND => match (wp & 0xffff) as i32 {
            0 => {}
            c if c == p.save => {
                if (p.valid)(w) {
                    let r = ini::save_changed(&UI.ini, &UI.shown[i].borrow(), &(p.values)(w));
                    match r {
                        Ok(n) => {
                            main_window::status(if n == 0 { "Nothing was changed." } else { p.saved });
                            DestroyWindow(w);
                        }
                        Err(e) => warn(w, &cannot_write(e), p.title),
                    }
                }
            }
            c if c == p.defaults => (p.fill)(w, true), // shown only; Save writes them
            c if c == p.close => {
                DestroyWindow(w);
            }
            c => (p.extra)(w, c),
        },
        WM_ACTIVATE => {
            if wp & 0xffff != 0 {
                (p.extra)(w, 0); // what it shows of the disk may have changed meanwhile
            }
            return DefWindowProcA(w, msg, wp, lp);
        }
        WM_DESTROY => UI.pages[i % PAGES.len()].set(null_mut()),
        _ => return DefWindowProcA(w, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line() {
        let w = |s: &CStr| unsafe { wanted(s.as_ptr() as *const u8) };
        assert!(w(c"-settings") && w(c" -window -Settings ") && !w(c"") && !w(c"-settingsx") && !w(c"-dsinit settings"));
        let again = |s: &str| String::from_utf8(again(s.as_bytes(), 7)).unwrap();
        assert_eq!([again("\"C:\\my games\\s.exe\" -1024  -eax"), again("s.exe -after 5 -eax"), again("s.exe")], ["-1024 -eax -after 7", "-eax -after 7", "-after 7"]);
        assert_eq!((option(b"-settings -dpi 144", b"-dpi"), option(b"-dpi", b"-dpi"), option(b"-settings", b"-dpi")), (Some(&b"144"[..]), Some(&b""[..]), None));
    }
}
