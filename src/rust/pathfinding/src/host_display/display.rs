//! modern/display.cpp in Rust: the window modes and exclusive mode, the antialiased pixel format, the viewport and mouse
//! mapping, the bars, the captures. Raw statics only: SetWindowPos, ShowWindow and the display changes send messages straight
//! back into os_wndproc and from it into modern_window_activate (this file) before they return.
use super::cfmt::Buf;
use super::host::{self, log};
use super::pure::{self, Map, Rect};
use super::sys::*;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};
use core::sync::atomic::{AtomicI32, Ordering};

static mut WND: HWND = null_mut();
static mut BORDERLESS: bool = true;
static mut WINDOW_W: i32 = 1600;
static mut WINDOW_H: i32 = 1200;

// ---- [Display] Mode=Exclusive ----
static mut EXCLUSIVE: bool = false;
static mut MODE_WANTED: bool = false;
static mut MODE_SET: bool = false;
static mut DM: DEVMODEA = unsafe { core::mem::zeroed() };
static mut AT_EXIT: bool = false;

static mut CENTER_MENUS: i32 = -1;

/// A host trace line, when the trace is on.
fn trace(b: &mut Buf<1024>) {
    unsafe { dh_host_trace(b.cstr()) };
}
fn trace_on() -> bool {
    unsafe { dh_host_trace_on() != 0 }
}
fn trace_lit(s: &[u8]) {
    let mut b: Buf<1024> = Buf::new();
    b.s(s);
    trace(&mut b);
}

#[no_mangle]
pub extern "C" fn rs_host_display_exclusive() -> c_int {
    unsafe { EXCLUSIVE as c_int }
}

extern "C" fn exclusive_leave() {
    unsafe {
        if !MODE_SET {
            return;
        }
        let r = ChangeDisplaySettingsA(null_mut(), 0);
        if trace_on() {
            let mut b: Buf<1024> = Buf::new();
            b.s(b"ChangeDisplaySettingsA desktop 0 -> ").d(r as i64);
            trace(&mut b);
        }
        MODE_SET = false;
    }
}

unsafe fn dm_line(b: &mut Buf<1024>, with_hz: bool, flag: &[u8], r: i32) {
    let dm = &*addr_of!(DM);
    b.s(b"ChangeDisplaySettingsA ").u(dm.dmPelsWidth as u64).s(b"x").u(dm.dmPelsHeight as u64);
    if with_hz {
        b.s(b" ").u(dm.dmDisplayFrequency as u64).s(b"Hz");
    }
    b.s(b" fields ").hx(dm.dmFields as u64).s(b" ").s(flag).s(b" -> ").d(r as i64);
}

unsafe fn exclusive_enter() {
    if !MODE_WANTED || MODE_SET {
        return;
    }
    let r = ChangeDisplaySettingsA(addr_of_mut!(DM), CDS_FULLSCREEN);
    if trace_on() {
        let mut b: Buf<1024> = Buf::new();
        dm_line(&mut b, true, b"CDS_FULLSCREEN", r);
        trace(&mut b);
    }
    if r != DISP_CHANGE_SUCCESSFUL {
        let dm = &*addr_of!(DM);
        let mut b: Buf<2048> = Buf::new();
        b.s(b"modern display: exclusive mode ").u(dm.dmPelsWidth as u64).s(b"x").u(dm.dmPelsHeight as u64).s(b" at ")
            .u(dm.dmDisplayFrequency as u64).s(b" Hz failed (").d(r as i64).s(b"); the desktop's mode stays");
        log(&b);
        MODE_WANTED = false;
        return;
    }
    MODE_SET = true;
    if !AT_EXIT {
        AT_EXIT = true;
        atexit(exclusive_leave);
    }
}

unsafe fn exclusive_choose() {
    let mut cur: DEVMODEA = core::mem::zeroed();
    cur.dmSize = core::mem::size_of::<DEVMODEA>() as u16;
    MODE_WANTED = false;
    if EnumDisplaySettingsA(null(), ENUM_CURRENT_SETTINGS, &mut cur) == 0 {
        return;
    }
    let w = host::ini_int(cs!("Display"), cs!("ExclusiveWidth"), 0);
    let h = host::ini_int(cs!("Display"), cs!("ExclusiveHeight"), 0);
    let hz = host::ini_int(cs!("Display"), cs!("ExclusiveRefresh"), 0);
    let dm = &mut *addr_of_mut!(DM);
    *dm = core::mem::zeroed();
    dm.dmSize = core::mem::size_of::<DEVMODEA>() as u16;
    dm.dmPelsWidth = if w > 0 && h > 0 { w as u32 } else { cur.dmPelsWidth };
    dm.dmPelsHeight = if w > 0 && h > 0 { h as u32 } else { cur.dmPelsHeight };
    dm.dmDisplayFrequency = if hz > 0 { hz as u32 } else { cur.dmDisplayFrequency };
    dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
    if dm.dmPelsWidth == cur.dmPelsWidth && dm.dmPelsHeight == cur.dmPelsHeight && dm.dmDisplayFrequency == cur.dmDisplayFrequency {
        let mut b: Buf<2048> = Buf::new();
        b.s(b"modern display: exclusive at the desktop's mode ").u(cur.dmPelsWidth as u64).s(b"x").u(cur.dmPelsHeight as u64)
            .s(b" at ").u(cur.dmDisplayFrequency as u64).s(b" Hz (no mode change)");
        log(&b);
        return;
    }
    let tried = dm.dmDisplayFrequency;
    let mut t = ChangeDisplaySettingsA(addr_of_mut!(DM), CDS_TEST);
    if trace_on() {
        let mut b: Buf<1024> = Buf::new();
        dm_line(&mut b, true, b"CDS_TEST", t);
        trace(&mut b);
    }
    let dm = &mut *addr_of_mut!(DM);
    if t != DISP_CHANGE_SUCCESSFUL {
        dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
        t = ChangeDisplaySettingsA(addr_of_mut!(DM), CDS_TEST);
        if trace_on() {
            let mut b: Buf<1024> = Buf::new();
            dm_line(&mut b, false, b"CDS_TEST", t);
            trace(&mut b);
        }
        let dm = &mut *addr_of_mut!(DM);
        if t != DISP_CHANGE_SUCCESSFUL {
            let mut b: Buf<2048> = Buf::new();
            b.s(b"modern display: exclusive mode ").u(dm.dmPelsWidth as u64).s(b"x").u(dm.dmPelsHeight as u64)
                .s(b" is not offered by the display; the desktop's mode stays");
            log(&b);
            return;
        }
        let mut b: Buf<2048> = Buf::new();
        b.s(b"modern display: ").u(tried as u64).s(b" Hz is not offered at ").u(dm.dmPelsWidth as u64).s(b"x").u(dm.dmPelsHeight as u64)
            .s(b"; the display's default refresh");
        log(&b);
        dm.dmDisplayFrequency = 0;
    }
    let dm = &*addr_of!(DM);
    let mut b: Buf<2048> = Buf::new();
    b.s(b"modern display: exclusive mode ").u(dm.dmPelsWidth as u64).s(b"x").u(dm.dmPelsHeight as u64).s(b" at ")
        .u(dm.dmDisplayFrequency as u64).s(b" Hz");
    log(&b);
    MODE_WANTED = true;
}

/// get_map.
pub fn get_map() -> Option<Map> {
    unsafe {
        if !host::host_on() || WND.is_null() {
            return None;
        }
        let mut rc: RECT = core::mem::zeroed();
        if GetClientRect(WND, &mut rc) == 0 {
            return None;
        }
        let max_w = dh_game_w();
        let max_h = dh_game_h();
        if max_w <= 0 || max_h <= 0 {
            return None;
        }
        let mut cw = rc.right - rc.left;
        let ch = rc.bottom - rc.top;
        if EXCLUSIVE && MODE_WANTED && cw == (*addr_of!(DM)).dmPelsWidth as i32 + 1 {
            cw -= 1; // exclusive_place's extra column
        }
        if live_extra(cw) {
            cw -= 1;
        }
        if cw <= 0 || ch <= 0 {
            return None;
        }
        if CENTER_MENUS < 0 {
            CENTER_MENUS = host::ini_int(cs!("Display"), cs!("CenterMenus"), 1);
        }
        pure::compute_map(cw, ch, max_w, max_h, dh_state(), || dh_full_panel() != 0,
                          if crate::settings::page_host::covers() { 0 } else { CENTER_MENUS }) // the settings pages and the battle setup use the whole picture
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_map(cw: *mut c_int, ch: *mut c_int, scale: *mut f64, off_x: *mut c_int, off_y: *mut c_int,
                                             menu_shift: *mut c_int) -> c_int {
    let Some(m) = get_map() else { return 0 };
    *cw = m.cw;
    *ch = m.ch;
    *scale = m.scale;
    *off_x = m.off_x;
    *off_y = m.off_y;
    *menu_shift = m.menu_shift as c_int;
    1
}

fn rect_of(r: &RECT) -> Rect {
    Rect { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

unsafe fn window_rect() -> Rect {
    if BORDERLESS {
        return Rect { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN) + LIVE_EXTRA as i32, bottom: GetSystemMetrics(SM_CYSCREEN) };
    }
    let mut wa: RECT = core::mem::zeroed();
    SystemParametersInfoA(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
    let mut adjust = |r: &mut Rect| {
        let mut w = RECT { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
        AdjustWindowRect(&mut w, WS_OVERLAPPEDWINDOW, 0);
        *r = rect_of(&w);
    };
    pure::window_rect_windowed(WINDOW_W, WINDOW_H, rect_of(&wa), &mut adjust)
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_window_setup(hwnd: HWND) {
    let mut mode = [0u8; 32];
    host::ini_str(cs!("Display"), cs!("Mode"), cs!("Fullscreen"), mode.as_mut_ptr() as *mut c_char, 32);
    BORDERLESS = lstrcmpiA(mode.as_ptr() as *const c_char, cs!("Window")) != 0;
    WINDOW_W = host::ini_int(cs!("Display"), cs!("WindowWidth"), 1600);
    WINDOW_H = host::ini_int(cs!("Display"), cs!("WindowHeight"), 1200);
    WND = hwnd;
    if lstrcmpiA(mode.as_ptr() as *const c_char, cs!("Exclusive")) == 0 {
        if !EXCLUSIVE {
            exclusive_choose();
        }
        EXCLUSIVE = true;
        exclusive_enter();
    }
    let r = window_rect();
    ShowWindow(hwnd, SW_SHOWNORMAL);
    let style: u32 = if BORDERLESS { WS_POPUP | WS_VISIBLE } else { WS_OVERLAPPEDWINDOW | WS_VISIBLE };
    SetWindowLongA(hwnd, GWL_STYLE, style as i32);
    SetWindowLongA(hwnd, GWL_EXSTYLE, 0);
    let placed = SetWindowPos(hwnd, HWND_TOP, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_SHOWWINDOW | SWP_FRAMECHANGED);
    SetActiveWindow(hwnd);
    let front = SetForegroundWindow(hwnd);
    if trace_on() {
        trace_lit(b"ShowWindow game SW_SHOWNORMAL");
        let mut b: Buf<1024> = Buf::new();
        b.s(b"SetWindowLongA game GWL_STYLE ").hx(style as u64);
        trace(&mut b);
        trace_lit(b"SetWindowLongA game GWL_EXSTYLE 0");
        let mut b: Buf<1024> = Buf::new();
        b.s(b"SetWindowPos game HWND_TOP ").d(r.left as i64).s(b" ").d(r.top as i64).s(b" ").d((r.right - r.left) as i64).s(b" ")
            .d((r.bottom - r.top) as i64).s(b" SWP_SHOWWINDOW|SWP_FRAMECHANGED -> ").d((placed != 0) as i64);
        trace(&mut b);
        trace_lit(b"SetActiveWindow game");
        let mut b: Buf<1024> = Buf::new();
        b.s(b"SetForegroundWindow game -> ").d((front != 0) as i64);
        trace(&mut b);
    }
    if EXCLUSIVE {
        SetTimer(hwnd, SETTLE_TIMER, AWAY_MS, Some(exclusive_settle));
    }
    let mut b: Buf<2048> = Buf::new();
    b.s(b"modern display: ").s(if EXCLUSIVE { b"exclusive" as &[u8] } else if BORDERLESS { b"borderless" } else { b"window" }).s(b" ")
        .d((r.right - r.left) as i64).s(b"x").d((r.bottom - r.top) as i64).s(b" at ").d(r.left as i64).s(b",").d(r.top as i64).s(b", game ")
        .d(dh_game_w() as i64).s(b"x").d(dh_game_h() as i64);
    log(&b);
}

// ---- the window while the game runs (settings/live.rs, round 19) ----
/// After a change made while there was no picture (minimised): OpenGL's viewport, at the next frame that has one.
static mut VIEW_DUE: bool = false;
/// Borderless since a live change under OpenGL: the window is one column wider than the screen, and get_map leaves the column out of the picture.
/// The driver (Intel Arc) takes over a window that covers exactly the screen at its next SwapBuffers, and a running game lost the keyboard to the
/// program behind it (13 of 16 changes, 2026-12-25). A start in borderless does not lose it, and stays as it was.
static mut LIVE_EXTRA: bool = false;

unsafe fn live_extra(cw: i32) -> bool {
    LIVE_EXTRA && cw == GetSystemMetrics(SM_CXSCREEN) + 1
}

extern "C" {
    fn rs_gl_backend_set_viewport();
}

/// Borderless, and the window's size as set (also kept while borderless).
pub fn live_window() -> (bool, i32, i32) {
    unsafe { (BORDERLESS, WINDOW_W, WINDOW_H) }
}

/// Is the window ours to change: the host runs, the window is up, and not exclusive full screen.
pub fn live_window_ok() -> bool {
    unsafe { host::host_on() && !WND.is_null() && !EXCLUSIVE }
}

pub fn live_vulkan() -> bool {
    unsafe { dh_vk_active() != 0 }
}

/// The client area, 0 x 0 while minimised.
pub unsafe fn live_client() -> (i32, i32) {
    let mut rc: RECT = core::mem::zeroed();
    GetClientRect(WND, &mut rc);
    (rc.right - rc.left, rc.bottom - rc.top)
}

/// The style and the place, as window_setup sets them at the start, but without touching the focus or what is in front.
pub unsafe fn live_set_window(borderless: bool, w: i32, h: i32) -> bool {
    if borderless != BORDERLESS {
        LIVE_EXTRA = borderless && dh_vk_active() == 0;
    }
    BORDERLESS = borderless;
    WINDOW_W = w;
    WINDOW_H = h;
    let r = window_rect();
    let iconic = IsIconic(WND) != 0;
    let style = if borderless { WS_POPUP } else { WS_OVERLAPPEDWINDOW } | WS_VISIBLE | if iconic { WS_MINIMIZE } else { 0 };
    if GetWindowLongA(WND, GWL_STYLE) as u32 != style {
        SetWindowLongA(WND, GWL_STYLE, style as i32);
    }
    let ok = if iconic {
        // Where it comes back to. The placement counts from the work area's corner.
        let mut wa: RECT = core::mem::zeroed();
        SystemParametersInfoA(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
        let mut p: WINDOWPLACEMENT = core::mem::zeroed();
        p.length = core::mem::size_of::<WINDOWPLACEMENT>() as u32;
        p.showCmd = SW_SHOWMINNOACTIVE as _;
        p.rcNormalPosition = RECT { left: r.left - wa.left, top: r.top - wa.top, right: r.right - wa.left, bottom: r.bottom - wa.top };
        SetWindowPlacement(WND, &p)
    } else {
        SetWindowPos(WND, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED)
    };
    let (cw, ch) = live_client();
    let mut b: Buf<2048> = Buf::new();
    b.s(b"modern display: live: ").s(if borderless { b"borderless" as &[u8] } else { b"window" }).s(b" ").d((r.right - r.left) as i64).s(b"x")
        .d((r.bottom - r.top) as i64).s(b" at ").d(r.left as i64).s(b",").d(r.top as i64).s(b", picture ").d(cw as i64).s(b"x").d(ch as i64)
        .s(if iconic { b" (minimised)" as &[u8] } else { b"" }).s(if ok != 0 { b"" as &[u8] } else { b": failed" });
    log(&b);
    if dh_vk_active() == 0 {
        VIEW_DUE = true;
        live_view();
    }
    ok != 0
}

/// OpenGL's viewport is set with the clip rectangle, which a movie sets only once: set again for the new size, between two frames.
unsafe fn live_view() {
    let (cw, ch) = live_client();
    if VIEW_DUE && cw > 0 && ch > 0 && !wglGetCurrentContext().is_null() {
        VIEW_DUE = false;
        rs_gl_backend_set_viewport();
    }
}

// Exclusive mode, losing and getting back the focus (round 17, 2026-12-25). The activation message only notes the change; the work is done
// once, a moment later, from a timer: ShowWindow inside the message sent the next one, and the window flipped or stayed minimised.
const SETTLE_TIMER: usize = 0x5346;
const SETTLE_MS: u32 = 30;
// It also looks by itself all the time: a minimised window that Windows still calls the active one gets no message.
const AWAY_MS: u32 = 250;
static mut WAS_FRONT: bool = false; // started behind another program: left alone until it was in front, or is minimised
static mut IN_FRONT: bool = true; // what was last carried out
static mut NOTED: bool = true; // the last message, for the moment when no window is in front
static mut SETTLING: bool = false;
// Windows moves windows by itself for a moment after the desktop's size changed: it put the minimised window back up, and it took the
// game's mode away again after the return (seen 2026-12-25 at 1920x1080 on a 2560x1440 desktop). So each change is looked after for a while.
const LOOKS: i32 = 8; // AWAY_MS apart
const REPAIRS: i32 = 3; // per change, so it cannot fight another program for long
static mut LOOKS_LEFT: i32 = 0;
static mut REPAIRS_LEFT: i32 = 0;
static mut UP_SEEN: bool = false; // up while away at the last look too: once can be the player's click on the taskbar

unsafe fn exclusive_rect() -> Rect {
    let mut r = window_rect();
    if MODE_WANTED && dh_vk_active() == 0 {
        // Not exactly the screen. The OpenGL driver (Intel Arc, 2026-12-25) takes over a window that covers it, and after a return it
        // then took the game's mode away each time it was set. get_map leaves the extra column out of the picture.
        r.right += 1;
    }
    r
}

unsafe fn exclusive_place(hwnd: HWND) {
    let r = exclusive_rect();
    let ok = SetWindowPos(hwnd, HWND_TOP, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE);
    if trace_on() {
        let mut b: Buf<1024> = Buf::new();
        b.s(b"SetWindowPos game HWND_TOP ").d(r.left as i64).s(b" ").d(r.top as i64).s(b" ").d((r.right - r.left) as i64).s(b" ")
            .d((r.bottom - r.top) as i64).s(b" SWP_NOACTIVATE -> ").d((ok != 0) as i64);
        trace(&mut b);
    }
}

unsafe fn exclusive_minimise(hwnd: HWND) {
    ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
    if trace_on() {
        trace_lit(b"ShowWindow game SW_SHOWMINNOACTIVE");
    }
}

/// While minimised: the window comes back smaller than the screen. If it comes back filling the desktop before the game's mode is on, the
/// OpenGL driver takes it over at the desktop's size (with this and exclusive_place's extra column: 24 of 24 returns right, 2026-12-25).
unsafe fn exclusive_small(hwnd: HWND) {
    if !MODE_WANTED || dh_vk_active() != 0 || IsIconic(hwnd) == 0 {
        return;
    }
    let mut p: WINDOWPLACEMENT = core::mem::zeroed();
    p.length = core::mem::size_of::<WINDOWPLACEMENT>() as u32;
    if GetWindowPlacement(hwnd, &mut p) == 0 {
        return;
    }
    let dm = &*addr_of!(DM);
    let (w, h) = (dm.dmPelsWidth as i32 / 2, dm.dmPelsHeight as i32 / 2);
    if p.rcNormalPosition.right - p.rcNormalPosition.left == w && p.rcNormalPosition.bottom - p.rcNormalPosition.top == h {
        return; // as it should be: setting it again would minimise a window the player is just bringing back
    }
    p.flags = 0;
    p.showCmd = SW_SHOWMINNOACTIVE as _;
    p.rcNormalPosition = RECT { left: 0, top: 0, right: w, bottom: h };
    SetWindowPlacement(hwnd, &p);
}

/// Is the last change still as it was made? If not, it is made again.
unsafe fn exclusive_look(hwnd: HWND) {
    LOOKS_LEFT -= 1;
    if REPAIRS_LEFT <= 0 {
        return;
    }
    if !IN_FRONT {
        let up = IsIconic(hwnd) == 0;
        if up && UP_SEEN {
            REPAIRS_LEFT -= 1;
            exclusive_minimise(hwnd);
            log_lit(b"modern display: exclusive: minimised again");
        }
        UP_SEEN = up;
        exclusive_small(hwnd); // the desktop's change can have moved it
        return;
    }
    if MODE_WANTED && MODE_SET && !mode_is_on() {
        REPAIRS_LEFT -= 1;
        MODE_SET = false;
        exclusive_enter();
        exclusive_place(hwnd);
        log_lit(b"modern display: exclusive: mode set again");
        return;
    }
    // Windows' own restore can end after exclusive_place and leave the window at its small size.
    let want = exclusive_rect();
    let mut rc: RECT = core::mem::zeroed();
    if GetWindowRect(hwnd, &mut rc) != 0 && (rc.right - rc.left != want.right - want.left || rc.bottom - rc.top != want.bottom - want.top) {
        REPAIRS_LEFT -= 1;
        exclusive_place(hwnd);
        log_lit(b"modern display: exclusive: window placed again");
    }
}

unsafe fn mode_is_on() -> bool {
    let mut cur: DEVMODEA = core::mem::zeroed();
    cur.dmSize = core::mem::size_of::<DEVMODEA>() as u16;
    let dm = &*addr_of!(DM);
    EnumDisplaySettingsA(null(), ENUM_CURRENT_SETTINGS, &mut cur) == 0 || (cur.dmPelsWidth == dm.dmPelsWidth && cur.dmPelsHeight == dm.dmPelsHeight)
}

unsafe fn log_lit(s: &[u8]) {
    let mut b: Buf<2048> = Buf::new();
    b.s(s);
    log(&b);
}

unsafe extern "system" fn exclusive_settle(hwnd: HWND, _msg: u32, _id: usize, _ms: u32) {
    if SETTLING {
        return; // a message loop inside ShowWindow or the mode change: the timer comes again
    }
    KillTimer(hwnd, SETTLE_TIMER);
    let fg = GetForegroundWindow();
    // Windows makes a minimised window the active one when nothing else is there: that is not the player coming back.
    let front = (if fg.is_null() { NOTED } else { fg == hwnd }) && IsIconic(hwnd) == 0;
    WAS_FRONT |= front;
    if front == IN_FRONT || (!WAS_FRONT && IsIconic(hwnd) == 0) {
        if LOOKS_LEFT > 0 {
            SETTLING = true;
            exclusive_look(hwnd);
            SETTLING = false;
        }
        SetTimer(hwnd, SETTLE_TIMER, AWAY_MS, Some(exclusive_settle));
        return;
    }
    SETTLING = true;
    IN_FRONT = front;
    LOOKS_LEFT = LOOKS;
    REPAIRS_LEFT = REPAIRS;
    UP_SEEN = false;
    if front {
        exclusive_enter();
        exclusive_place(hwnd);
    } else {
        exclusive_minimise(hwnd); // before the mode change
        exclusive_leave();
        exclusive_small(hwnd);
    }
    let mut b: Buf<2048> = Buf::new();
    b.s(if front { b"modern display: exclusive: focus back" as &[u8] } else { b"modern display: exclusive: focus lost, minimised" });
    log(&b);
    SETTLING = false;
    SetTimer(hwnd, SETTLE_TIMER, SETTLE_MS, Some(exclusive_settle)); // look once more: the focus may have moved meanwhile
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_window_activate(hwnd: HWND, active: c_int) -> c_int {
    if !host::host_on() || hwnd != WND || WND.is_null() {
        return 0;
    }
    let active = active != 0;
    if EXCLUSIVE && dh_vk_active() != 0 {
        dh_vk_window_active(active as c_int);
    }
    if EXCLUSIVE {
        NOTED = active;
        SetTimer(hwnd, SETTLE_TIMER, SETTLE_MS, Some(exclusive_settle));
    } else if !active {
        let ok = SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        if trace_on() {
            let mut b: Buf<1024> = Buf::new();
            b.s(b"SetWindowPos game HWND_BOTTOM SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE -> ").d((ok != 0) as i64);
            trace(&mut b);
        }
    } else {
        let r = window_rect();
        let ok = SetWindowPos(hwnd, HWND_TOP, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE);
        if trace_on() {
            let mut b: Buf<1024> = Buf::new();
            b.s(b"SetWindowPos game HWND_TOP ").d(r.left as i64).s(b" ").d(r.top as i64).s(b" ").d((r.right - r.left) as i64).s(b" ")
                .d((r.bottom - r.top) as i64).s(b" SWP_NOACTIVATE -> ").d((ok != 0) as i64);
            trace(&mut b);
        }
    }
    1
}

// ---- [Display] Antialiasing under OpenGL ----
const WGL_DRAW_TO_WINDOW_ARB: i32 = 0x2001;
const WGL_ACCELERATION_ARB: i32 = 0x2003;
const WGL_SUPPORT_OPENGL_ARB: i32 = 0x2010;
const WGL_DOUBLE_BUFFER_ARB: i32 = 0x2011;
const WGL_PIXEL_TYPE_ARB: i32 = 0x2013;
const WGL_COLOR_BITS_ARB: i32 = 0x2014;
const WGL_DEPTH_BITS_ARB: i32 = 0x2022;
const WGL_FULL_ACCELERATION_ARB: i32 = 0x2027;
const WGL_TYPE_RGBA_ARB: i32 = 0x202B;
const WGL_SAMPLE_BUFFERS_ARB: i32 = 0x2041;
const WGL_SAMPLES_ARB: i32 = 0x2042;
type ChooseFn = unsafe extern "system" fn(HDC, *const i32, *const f32, u32, *mut i32, *mut u32) -> BOOL;

static mut AA_FORMAT: i32 = 0;
static mut AA_TRIED: bool = false;

unsafe fn find_multisample_format(dc: HDC, want: i32) -> i32 {
    let inst = GetModuleHandleA(null());
    let mut wc: WNDCLASSA = core::mem::zeroed();
    wc.lpfn_wnd_proc = Some(DefWindowProcA);
    wc.h_instance = inst;
    wc.lpsz_class_name = cs!("SummonerPixelFormatProbe");
    RegisterClassA(&wc);
    let probe = CreateWindowExA(0, wc.lpsz_class_name, cs!(""), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), inst, null_mut());
    if trace_on() {
        let mut b: Buf<1024> = Buf::new();
        b.s(b"CreateWindowA probe SummonerPixelFormatProbe WS_POPUP 0 0 1 1 -> ").d((!probe.is_null()) as i64);
        trace(&mut b);
    }
    let pdc = if !probe.is_null() { GetDC(probe) } else { null_mut() };
    let mut found = 0;
    let mut samples = 0;
    if !pdc.is_null() {
        let mut pfd: PIXELFORMATDESCRIPTOR = core::mem::zeroed();
        pfd.nSize = core::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16;
        pfd.nVersion = 1;
        pfd.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
        pfd.iPixelType = PFD_TYPE_RGBA;
        pfd.cColorBits = 24;
        pfd.cDepthBits = 16;
        let mut rc: HGLRC = null_mut();
        let pf = ChoosePixelFormat(pdc, &pfd);
        if pf != 0 && SetPixelFormat(pdc, pf, &pfd) != 0 {
            rc = wglCreateContext(pdc);
        }
        let old_dc = wglGetCurrentDC();
        let old_rc = wglGetCurrentContext();
        if !rc.is_null() && wglMakeCurrent(pdc, rc) != 0 {
            let p = wglGetProcAddress(cs!("wglChoosePixelFormatARB"));
            let choose: Option<ChooseFn> = if p.is_null() { None } else { Some(core::mem::transmute::<*mut c_void, ChooseFn>(p)) };
            if let Some(choose) = choose {
                let mut n = want;
                while n >= 2 && found == 0 {
                    let attrs: [i32; 19] = [
                        WGL_DRAW_TO_WINDOW_ARB, 1, WGL_SUPPORT_OPENGL_ARB, 1, WGL_DOUBLE_BUFFER_ARB, 1, WGL_PIXEL_TYPE_ARB, WGL_TYPE_RGBA_ARB,
                        WGL_ACCELERATION_ARB, WGL_FULL_ACCELERATION_ARB, WGL_COLOR_BITS_ARB, 16, WGL_DEPTH_BITS_ARB, 16,
                        WGL_SAMPLE_BUFFERS_ARB, 1, WGL_SAMPLES_ARB, n, 0,
                    ];
                    let mut fmt = 0i32;
                    let mut count = 0u32;
                    if choose(dc, attrs.as_ptr(), null(), 1, &mut fmt, &mut count) != 0 && count > 0 && fmt > 0 {
                        found = fmt;
                        samples = n;
                    }
                    n /= 2;
                }
            } else {
                let mut b: Buf<2048> = Buf::new();
                b.s(b"modern display: antialiasing: the driver has no wglChoosePixelFormatARB");
                log(&b);
            }
        }
        wglMakeCurrent(old_dc, old_rc);
        if !rc.is_null() {
            wglDeleteContext(rc);
        }
        ReleaseDC(probe, pdc);
    }
    if !probe.is_null() {
        DestroyWindow(probe);
        if trace_on() {
            trace_lit(b"DestroyWindow probe");
        }
    }
    UnregisterClassA(wc.lpsz_class_name, inst);
    let mut b: Buf<2048> = Buf::new();
    if found != 0 {
        let mut got: PIXELFORMATDESCRIPTOR = core::mem::zeroed();
        DescribePixelFormat(dc, found, core::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u32, &mut got);
        b.s(b"modern display: antialiasing: pixel format ").d(found as i64).s(b", ").d(samples as i64).s(b" samples (").d(want as i64)
            .s(b" asked for), colour ").d(got.cColorBits as i64).s(b", depth ").d(got.cDepthBits as i64).s(b" bits");
    } else {
        b.s(b"modern display: antialiasing: no multisampled pixel format; drawing without");
    }
    log(&b);
    found
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_choose_pixel_format(dc: HDC, pfd: *const PIXELFORMATDESCRIPTOR) -> c_int {
    let want = if host::host_on() { host::ini_int(cs!("Display"), cs!("Antialiasing"), 0) } else { 0 };
    if want > 1 {
        if !AA_TRIED {
            AA_TRIED = true;
            AA_FORMAT = find_multisample_format(dc, if want >= 8 { 8 } else if want >= 4 { 4 } else { 2 });
        }
        if AA_FORMAT != 0 {
            return AA_FORMAT;
        }
    }
    ChoosePixelFormat(dc, pfd)
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_gl_viewport(x: c_int, y: c_int, w: c_int, h: c_int) {
    let Some(m) = get_map() else {
        glViewport(x, y, w, h);
        return;
    };
    let (x0, y0, x1, y1) = pure::map_rect(&m, x, y, w, h);
    glViewport(x0, y0, x1 - x0, y1 - y0);
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_gl_read_pixels(x: c_int, y: c_int, w: c_int, h: c_int, format: u32, ty: u32, data: *mut c_void) {
    let m = get_map();
    if m.is_none() || format != GL_RGBA || ty != GL_UNSIGNED_BYTE || w <= 0 || h <= 0 {
        glReadPixels(x, y, w, h, format, ty, data);
        return;
    }
    let m = m.unwrap_or_default();
    let (x0, y0, x1, y1) = pure::map_rect(&m, x, y, w, h);
    let fw = x1 - x0;
    let fh = y1 - y0;
    let src = if fw > 0 && fh > 0 { malloc(fw as usize * fh as usize * 4) as *mut u8 } else { null_mut() };
    if src.is_null() {
        glReadPixels(x, y, w, h, format, ty, data);
        return;
    }
    glReadPixels(x0, y0, fw, fh, format, ty, src as *mut c_void);
    let s = core::slice::from_raw_parts(src, fw as usize * fh as usize * 4);
    let d = core::slice::from_raw_parts_mut(data as *mut u8, w as usize * h as usize * 4);
    pure::box_filter(s, fw, fh, d, w, h);
    free(src as *mut c_void);
}

// ---- agent mode: captures and the agent's cursor ----
static mut CAPTURE_PATH: [u8; MAX_PATH] = [0; MAX_PATH];
static CAPTURE_WANTED: AtomicI32 = AtomicI32::new(0);
static CAPTURE_STEP: AtomicI32 = AtomicI32::new(2);
static AGENT_CURSOR: AtomicI32 = AtomicI32::new(0);
static AGENT_X: AtomicI32 = AtomicI32::new(0);
static AGENT_Y: AtomicI32 = AtomicI32::new(0);

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_request_capture(path: *const c_char, full: c_int) {
    lstrcpynA(addr_of_mut!(CAPTURE_PATH) as *mut u8, path as *const u8, MAX_PATH as i32);
    CAPTURE_STEP.store(if full != 0 { 1 } else { 2 }, Ordering::SeqCst);
    CAPTURE_WANTED.store(1, Ordering::SeqCst);
}
#[no_mangle]
pub extern "C" fn rs_host_display_capture_pending() -> c_int {
    (CAPTURE_WANTED.load(Ordering::SeqCst) != 0) as c_int
}
#[no_mangle]
pub extern "C" fn rs_host_display_capture_wanted() -> c_int {
    (CAPTURE_WANTED.load(Ordering::SeqCst) != 0) as c_int
}
#[no_mangle]
pub extern "C" fn rs_host_display_set_agent_cursor(x: c_int, y: c_int) {
    AGENT_X.store(x, Ordering::SeqCst);
    AGENT_Y.store(y, Ordering::SeqCst);
    AGENT_CURSOR.store(1, Ordering::SeqCst);
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_display_get_agent_cursor(x: *mut c_int, y: *mut c_int) {
    *x = AGENT_X.load(Ordering::SeqCst);
    *y = AGENT_Y.load(Ordering::SeqCst);
}

/// The agent's cursor, if it has one (photo.rs).
pub fn agent_cursor() -> Option<(i32, i32)> {
    (AGENT_CURSOR.load(Ordering::SeqCst) != 0).then(|| (AGENT_X.load(Ordering::SeqCst), AGENT_Y.load(Ordering::SeqCst)))
}
pub fn put_agent_cursor(at: Option<(i32, i32)>) {
    if let Some((x, y)) = at {
        rs_host_display_set_agent_cursor(x, y);
    } else {
        AGENT_CURSOR.store(0, Ordering::SeqCst);
    }
}

unsafe fn write_bmp(path: *const c_char, ow: i32, oh: i32, ostride: i32, pixels: *const u8) {
    let head = pure::bmp_header(ow, oh, ostride);
    let f = CreateFileA(path, GENERIC_WRITE, 0, null_mut(), CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, null_mut());
    if f != INVALID_HANDLE_VALUE {
        let mut wr = 0u32;
        WriteFile(f, head.as_ptr() as *const c_void, 14, &mut wr, null_mut());
        WriteFile(f, head.as_ptr().add(14) as *const c_void, 40, &mut wr, null_mut());
        WriteFile(f, pixels as *const c_void, (ostride * oh) as u32, &mut wr, null_mut());
        CloseHandle(f);
    }
}

/// The finished picture, blue, green, red, from the bottom, lines of a multiple of 4 bytes (malloc's, or null).
unsafe fn read_frame(w: i32, h: i32) -> *mut u8 {
    let stride = (w * 3 + 3) & !3;
    let full = malloc(stride as usize * h as usize) as *mut u8;
    if full.is_null() {
        return full;
    }
    let mut old_align = 0i32;
    let mut old_read = 0i32;
    glGetIntegerv(GL_PACK_ALIGNMENT, &mut old_align);
    glGetIntegerv(GL_READ_BUFFER, &mut old_read);
    glPixelStorei(GL_PACK_ALIGNMENT, 4);
    glReadBuffer(GL_BACK);
    glReadPixels(0, 0, w, h, GL_BGR_EXT, GL_UNSIGNED_BYTE, full as *mut c_void);
    glReadBuffer(old_read as u32);
    glPixelStorei(GL_PACK_ALIGNMENT, old_align);
    full
}

unsafe fn save_frame(m: &Map, path: *const c_char) {
    let w = m.cw;
    let h = m.ch;
    let stride = (w * 3 + 3) & !3;
    let full = read_frame(w, h);
    if full.is_null() {
        return;
    }
    let s = CAPTURE_STEP.load(Ordering::SeqCst);
    let ow = w / s;
    let oh = h / s;
    let ostride = (ow * 3 + 3) & !3;
    let half = calloc(ostride as usize * oh as usize, 1) as *mut u8;
    if !half.is_null() {
        let fsl = core::slice::from_raw_parts(full, stride as usize * h as usize);
        let hsl = core::slice::from_raw_parts_mut(half, ostride as usize * oh as usize);
        pure::downsample_bgr(fsl, stride, s, ow, oh, ostride, hsl);
        write_bmp(path, ow, oh, ostride, half);
        free(half as *mut c_void);
    }
    free(full as *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_capture_bgra(bgra: *const u8, w: c_int, h: c_int) {
    let s = CAPTURE_STEP.load(Ordering::SeqCst);
    let ow = w / s;
    let oh = h / s;
    let ostride = (ow * 3 + 3) & !3;
    let half = calloc(ostride as usize * oh as usize, 1) as *mut u8;
    if !half.is_null() {
        let src = core::slice::from_raw_parts(bgra, w as usize * h as usize * 4);
        let hsl = core::slice::from_raw_parts_mut(half, ostride as usize * oh as usize);
        pure::downsample_bgra(src, w, h, s, ow, oh, ostride, hsl);
        write_bmp(addr_of!(CAPTURE_PATH) as *const c_char, ow, oh, ostride, half);
        free(half as *mut c_void);
    }
    CAPTURE_WANTED.store(0, Ordering::SeqCst);
}

unsafe fn clear_rect(x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    glScissor(x, y, w, h);
    glClear(GL_COLOR_BUFFER_BIT);
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_swap_buffers(dc: HDC) -> BOOL {
    if let Some(m) = get_map() {
        let max_w = dh_game_w();
        let max_h = dh_game_h();
        let lay_w = if m.menu_shift && max_w > 1024 { 1024 } else { max_w };
        let lay_h = if m.menu_shift && max_h > 768 { 768 } else { max_h };
        let used_w = pure::round_int(lay_w as f64 * m.scale);
        let used_h = pure::round_int(lay_h as f64 * m.scale);
        let used_y = m.off_y + pure::round_int((max_h - lay_h) as f64 * m.scale);
        if m.off_x > 0 || used_y > 0 || m.menu_shift || m.off_x + used_w < m.cw + LIVE_EXTRA as i32 {
            let mut old = [0f32; 4];
            let scissor = glIsEnabled(GL_SCISSOR_TEST);
            glGetFloatv(GL_COLOR_CLEAR_VALUE, old.as_mut_ptr());
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glEnable(GL_SCISSOR_TEST);
            clear_rect(0, 0, m.off_x, m.ch);
            clear_rect(m.off_x + used_w, 0, m.cw + LIVE_EXTRA as i32 - m.off_x - used_w, m.ch);
            clear_rect(0, 0, m.cw, used_y);
            clear_rect(0, used_y + used_h, m.cw, m.ch - used_y - used_h);
            if scissor == 0 {
                glDisable(GL_SCISSOR_TEST);
            }
            glClearColor(old[0], old[1], old[2], old[3]);
        }
        super::gamma::brightness(WND, m.cw, m.ch);
        if crate::photo::wants_picture(false) {
            let full = read_frame(m.cw, m.ch);
            if !full.is_null() {
                crate::photo::picture_bgr(full, m.cw, m.ch, (m.cw * 3 + 3) & !3);
                free(full as *mut c_void);
            }
        }
        super::gamma::speed_badge(dc, m.cw, m.ch, m.off_x, m.off_y_top, m.scale);
        if CAPTURE_WANTED.load(Ordering::SeqCst) != 0 {
            save_frame(&m, addr_of!(CAPTURE_PATH) as *const c_char);
            CAPTURE_WANTED.store(0, Ordering::SeqCst);
        }
        dh_pix_trace_gl(m.cw, m.ch);
    }
    let r = SwapBuffers(dc);
    if VIEW_DUE {
        live_view();
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_screen_to_client(hwnd: HWND, p: *mut POINT) -> BOOL {
    let ok = ScreenToClient(hwnd, p);
    if ok != 0 && hwnd == WND && AGENT_CURSOR.load(Ordering::SeqCst) != 0 {
        (*p).x = AGENT_X.load(Ordering::SeqCst);
        (*p).y = AGENT_Y.load(Ordering::SeqCst);
    }
    if ok != 0 && hwnd == WND {
        if let Some(m) = get_map() {
            let max_w = dh_game_w();
            let max_h = dh_game_h();
            let gx = (((*p).x - m.off_x) as f64 / m.scale) as i32;
            let gy = (((*p).y - m.off_y_top) as f64 / m.scale) as i32;
            (*p).x = if gx < 0 { 0 } else if gx >= max_w { max_w - 1 } else { gx };
            (*p).y = if gy < 0 { 0 } else if gy >= max_h { max_h - 1 } else { gy };
        }
    }
    ok
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_client_to_screen(hwnd: HWND, p: *mut POINT) -> BOOL {
    if hwnd == WND {
        if let Some(m) = get_map() {
            (*p).x = m.off_x + pure::round_int((*p).x as f64 * m.scale);
            (*p).y = m.off_y_top + pure::round_int((*p).y as f64 * m.scale);
            if AGENT_CURSOR.load(Ordering::SeqCst) != 0 {
                AGENT_X.store((*p).x, Ordering::SeqCst);
                AGENT_Y.store((*p).y, Ordering::SeqCst);
            }
        }
    }
    ClientToScreen(hwnd, p)
}
