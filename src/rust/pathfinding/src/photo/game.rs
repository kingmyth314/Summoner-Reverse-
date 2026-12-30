//! The mode in the running game.
use super::fly::{self, Camera, Wish, V3};
use super::{keep, keys, png};
use crate::ds_layer;
use crate::host_display::display;
use crate::host_vk_device::device;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int, c_void, CStr};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_FILE_EXISTS, GENERIC_WRITE, INVALID_HANDLE_VALUE, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::Storage::FileSystem::{CreateDirectoryA, CreateFileA, DeleteFileA, WriteFile, CREATE_NEW, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::Sleep;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos, GetForegroundWindow, SetCursorPos};

type P = *mut u8;
const O_POS: usize = 0x1c;
/// game_camera (data/party/hand_game_gameplay.rs)
const CAM_FOV: usize = 0x19c;
const CAM_VIEW_POS: usize = 0x288;
const CAM_VIEW_ORIENT: usize = 0x294;
const STATE_PLAY: i32 = 4;
const WORLD_MAP: i32 = 4;
const GF_PAUSED: i32 = 0x4;
/// No speech, names, health bars and numbers over the heads (as for a saved game's picture).
const GF_PICTURE: i32 = 0x20000;
/// Multiplayer, a cutscene, the script editor, a conversation, nothing drawn, not cleared, no input, the party dead.
const GF_NOT_NOW: i32 = 0x2 | 0x20 | 0x80 | 0x100 | 0x400 | 0x4000 | 0x10000 | 0x40000;
const PLAIN: i32 = 1;
const DOUBLE: i32 = 2;

extern "C" {
    static mut game_camera: u8;
    static mut game_flags: i32;
    static mut reported_frametime: f32;
    static mut gr_fade_level: f32;
    static cur_character: P;
    static cur_level_index: i32;
    static gameseq_state_cur: i32;
    static gameseq_state_pending: u8;
    static game_frozen: u8;
    static ui_input_locked: bool;
    static interface_cur_screen: i32;
    static is_main_wnd_active: u8;
    static exp_repro_virtual: c_int;
    static exp_repro_dt: f32;
    static mem_time_ft_d: crate::mem_time::FtData;
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_gr2d_rect"] fn gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "rs_gr2d_string_scaled"] fn gr_string_scaled(x: f32, y: f32, s: *const c_char, scale: f32, mode: u32);
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_gr2d_screen_width"] fn gr_screen_width() -> i32;
    #[link_name = "rs_gr2d_screen_height"] fn gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_reset_clip"] fn gr_reset_clip();
    #[link_name = "rs_gr2d_clear"] fn gr_clear();
    #[link_name = "rs_gr2d_flip"] fn gr_flip();
    #[link_name = "rs_side_screens_tutorial_is_active"] fn tutorial_is_active() -> bool;
    #[link_name = "rs_input_os_os_get_main_wnd"] fn main_wnd() -> *mut c_void;
    #[link_name = "rs_host_display_dir"] fn exe_dir() -> *const c_char;
    #[link_name = "rs_host_display_ini_int"] fn ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int;
    #[link_name = "rs_host_display_log"] fn host_log(msg: *const c_char);
    #[link_name = "rs_host_display_brightness_pass_gamma"] fn pass_gamma(wnd: *mut c_void) -> f32;
}

/// [Game] PhotoKey's scan code, 0: none. Set by host_keys.rs when the ini is read, on its thread.
static KEY: AtomicI32 = AtomicI32::new(0);
/// Read by the hotkeys' thread too.
static ON: AtomicBool = AtomicBool::new(false);
static mut ASKED: bool = false;
static mut LEAVE: bool = false;
static mut KEYS: keys::Keys = keys::Keys::new();
static mut WHEEL: i32 = 0;
/// The keys that act once: which were pressed since the last frame.
static mut PRESSED: Vec<i32> = Vec::new();
static mut MODE: Option<Mode> = None;
/// PLAIN or DOUBLE: the frame being drawn is to be read back.
static mut WANTED: i32 = 0;
static mut TAKEN: Option<(i32, i32, Vec<u8>)> = None;
static mut LAST_FILE: String = String::new();

struct Mode {
    kept: keep::Kept,
    /// The sound channels that this mode has stopped.
    sound: Vec<i32>,
    start: Camera,
    cam: Camera,
    centre: V3,
    reach: f32,
    help_since: u32,
    help_on: bool,
    say: Option<(String, u32)>,
    clock: i64,
    /// The mouse: where it was, and what the next movement is measured from.
    cursor: POINT,
    cursor_moved: bool,
    agent_cursor: Option<(i32, i32)>,
    last: Option<(i32, i32)>,
}

pub fn set_key(scan: i32) {
    if KEY.swap(scan, Relaxed) != scan {
        unsafe { log(&if scan == 0 { "photo mode: no key".into() } else { format!("photo mode: key 0x{scan:02X}") }) };
    }
}
#[inline(always)]
pub fn is_on() -> bool {
    ON.load(Relaxed)
}

unsafe fn log(s: &str) {
    host_log(crate::settings::ini::z(s.as_bytes()).as_ptr().cast());
}

/// Why the mode cannot begin now; empty: it can.
unsafe fn why_not() -> &'static str {
    const NO: [&str; 9] = ["not in play", "a level change", "not now", "a fade", "a screen", "a question", "the world map", "the settings", "a hint"];
    let no = [
        gameseq_state_cur != STATE_PLAY || cur_character.is_null(),
        gameseq_state_pending != 0 || game_frozen != 0,
        game_flags & GF_NOT_NOW != 0,
        gr_fade_level >= 0.0,
        ui_input_locked || interface_cur_screen != 0,
        crate::ui_core::rs_ui_core_ui_message_box_is_active(),
        cur_level_index == WORLD_MAP,
        crate::settings::page_host::is_open(),
        tutorial_is_active(),
    ];
    no.iter().position(|&n| n).map_or("", |i| NO[i])
}
unsafe fn available() -> bool {
    why_not().is_empty()
}

/// Every message of the game's window, before the game sees it. True: it does not see this one.
#[inline(always)]
pub unsafe fn message(msg: u32, wp: usize, lp: isize) -> bool {
    if KEY.load(Relaxed) == 0 && !(*addr_of!(KEYS)).any() && !is_on() {
        return false;
    }
    message_on(msg, wp, lp)
}

unsafe fn message_on(msg: u32, wp: usize, lp: isize) -> bool {
    let on = is_on() || ASKED;
    let down = msg == 0x100 || msg == 0x104;
    let scan = keys::scan(lp);
    let fresh = down && !keys::repeats(lp);
    let ours = &mut *addr_of_mut!(KEYS);
    if !on {
        // Alt with the key is another key
        if msg == 0x100 && fresh && scan == KEY.load(Relaxed) && scan != 0 && available() {
            ours.take(scan as usize);
            ASKED = true;
            return true;
        }
        return ours.any() && ours.message(false, msg, wp, lp);
    }
    if msg == 0x20a {
        WHEEL += ((wp >> 16) & 0xffff) as u16 as i16 as i32;
    }
    if msg == 0x100 && fresh {
        if scan == KEY.load(Relaxed) || scan == ESC {
            LEAVE = true;
        } else {
            (*addr_of_mut!(PRESSED)).push(scan);
        }
    }
    ours.message(true, msg, wp, lp)
}

const ESC: i32 = 0x01;
const ENTER: [i32; 2] = [0x1c, 0x9c];
const HOME: i32 = 0xc7;
const HELP: i32 = 0x23;
const SHIFT: [usize; 2] = [0x2a, 0x36];
const CTRL: [usize; 2] = [0x1d, 0x9d];
// W, up; S, down; D, right; A, left; E, page up; Q, page down
const AHEAD: ([usize; 2], [usize; 2]) = ([0x11, 0xc8], [0x1f, 0xd0]);
const RIGHT: ([usize; 2], [usize; 2]) = ([0x20, 0xcd], [0x1e, 0xcb]);
const UP: ([usize; 2], [usize; 2]) = ([0x12, 0xc9], [0x10, 0xd1]);

/// At the top of GameTick. True: this frame is the photo mode's, the game's does not run.
#[inline(always)]
pub unsafe fn tick() -> bool {
    if !ASKED && !is_on() {
        return false;
    }
    tick_on()
}

unsafe fn tick_on() -> bool {
    if ASKED {
        ASKED = false;
        if available() {
            enter();
        }
    }
    if !is_on() {
        return false;
    }
    crate::harness::agent::steps(); // a repeatable run's commands
    if LEAVE || gameseq_state_pending != 0 || gameseq_state_cur != STATE_PLAY {
        leave();
        return false;
    }
    let m = (*addr_of_mut!(MODE)).as_mut().unwrap();
    if is_main_wnd_active == 0 {
        // Another window is in front: the last picture stays.
        *addr_of_mut!(KEYS) = keys::Keys::new();
        m.last = None;
        WHEEL = 0;
        (*addr_of_mut!(PRESSED)).clear();
        Sleep(50);
        m.clock = ticks();
        return true;
    }
    let dt = pace(m);
    let mut picture = 0;
    for k in core::mem::take(&mut *addr_of_mut!(PRESSED)) {
        match k {
            HOME => m.cam = m.start,
            HELP => {
                m.help_on = !m.help_on || fly::help_alpha(GetTickCount().wrapping_sub(m.help_since)) == 0;
                m.help_since = GetTickCount();
            }
            k if ENTER.contains(&k) => picture = if held(&SHIFT) && display::live_vulkan() { DOUBLE } else { PLAIN },
            _ => {}
        }
    }
    let axis = |(plus, minus): ([usize; 2], [usize; 2])| held(&plus) as i32 as f32 - held(&minus) as i32 as f32;
    let wish = Wish {
        ahead: axis(AHEAD),
        right: axis(RIGHT),
        up: axis(UP),
        mouse: mouse(m),
        wheel: core::mem::take(&mut *addr_of_mut!(WHEEL)) as f32 / 120.0,
        fast: held(&SHIFT),
        slow: held(&CTRL),
    };
    m.cam = m.cam.step(&wish, dt, m.centre, m.reach);
    if picture != 0 {
        take_picture(m, picture);
    } else {
        draw(m, true);
    }
    true
}

unsafe fn held(two: &[usize; 2]) -> bool {
    two.iter().any(|&k| (*addr_of!(KEYS)).held(k))
}

unsafe fn enter() {
    let c = addr_of_mut!(game_camera);
    let pos = (c.add(CAM_VIEW_POS) as *const V3).read();
    let orient = (c.add(CAM_VIEW_ORIENT) as *const [V3; 3]).read();
    let start = Camera::new(pos, orient[2], (c.add(CAM_FOV) as *const f32).read());
    let mut centre = (cur_character.add(O_POS) as *const V3).read_unaligned();
    centre[1] += 1.0;
    let kept = keep::Kept::take();
    keep::solid_walls();
    let mut cursor = POINT { x: 0, y: 0 };
    GetCursorPos(&mut cursor);
    MODE = Some(Mode {
        kept,
        sound: ds_layer::stop_sounds(),
        start,
        cam: start,
        centre,
        reach: fly::REACH.max(fly::distance(pos, centre)),
        help_since: GetTickCount(),
        help_on: true,
        say: None,
        clock: ticks(),
        cursor,
        cursor_moved: false,
        agent_cursor: display::agent_cursor(),
        last: None,
    });
    (LEAVE, WHEEL) = (false, 0);
    (*addr_of_mut!(PRESSED)).clear();
    ON.store(true, Relaxed);
    log("photo mode on");
}

unsafe fn leave() {
    let Some(m) = (*addr_of_mut!(MODE)).take() else { return };
    m.kept.put_back();
    ds_layer::go_on(&m.sound);
    display::put_agent_cursor(m.agent_cursor);
    if m.cursor_moved && GetForegroundWindow() == main_wnd() {
        SetCursorPos(m.cursor.x, m.cursor.y);
    }
    if exp_repro_virtual == 0 {
        // the time in here is no frame of the game
        *mem_time_ft_d.previous_done_time = crate::mem_time::rs_mem_time_timer_get(1000000);
    }
    LEAVE = false;
    ON.store(false, Relaxed);
    log("photo mode off");
}

unsafe fn ticks() -> i64 {
    let mut t = 0;
    QueryPerformanceCounter(&mut t);
    t
}

/// Waits for the end of the shortest frame the game allows (the frame rate cap) and says how long the frame was.
unsafe fn pace(m: &mut Mode) -> f32 {
    if exp_repro_virtual != 0 {
        return exp_repro_dt;
    }
    let mut hz = 0;
    QueryPerformanceFrequency(&mut hz);
    let min = *mem_time_ft_d.min;
    loop {
        let t = ticks();
        let s = (t - m.clock) as f64 / hz as f64;
        let rest = min as f64 - s;
        if rest <= 0.0 || rest > 1.0 {
            m.clock = t;
            return (s as f32).clamp(0.0, 0.1);
        }
        Sleep((rest > 0.002) as u32);
    }
}

/// How far the mouse went since the last frame. It is put back to the window's middle each time, so it never meets an edge; a test's cursor is not
/// the real one and stays where the test put it, and in agent mode the real one is left alone.
unsafe fn mouse(m: &mut Mode) -> (i32, i32) {
    if let Some(at) = display::agent_cursor() {
        let from = m.last.replace(at).or(m.agent_cursor).unwrap_or(at);
        return (at.0 - from.0, at.1 - from.1);
    }
    let wnd = main_wnd();
    if GetForegroundWindow() != wnd || ini_int(c"Debug".as_ptr(), c"Agent".as_ptr(), 0) != 0 {
        m.last = None;
        return (0, 0);
    }
    let mut r: RECT = core::mem::zeroed();
    let mut p = POINT { x: 0, y: 0 };
    GetClientRect(wnd, &mut r);
    let mut mid = POINT { x: r.right / 2, y: r.bottom / 2 };
    if r.right <= 0 || ClientToScreen(wnd, &mut mid) == 0 || GetCursorPos(&mut p) == 0 {
        return (0, 0);
    }
    let known = m.last.replace((mid.x, mid.y));
    if p.x != mid.x || p.y != mid.y {
        SetCursorPos(mid.x, mid.y);
        m.cursor_moved = true;
    }
    // the first time, or after the window moved, the way to the middle is no movement of the player's
    if known == Some((mid.x, mid.y)) { (p.x - mid.x, p.y - mid.y) } else { (0, 0) }
}

unsafe fn draw(m: &Mode, words: bool) {
    let (flags, time) = (game_flags, reported_frametime);
    game_flags |= GF_PAUSED | GF_PICTURE;
    reported_frametime = 0.0;
    gr_reset_clip();
    gr_clear();
    crate::scene_effects::rs_scene_effects_shadow_list_clear();
    let (orient, pos) = (m.cam.orient(), m.cam.pos);
    crate::gr3d::rs_gr3d_setup_3d(addr_of!(orient).cast(), addr_of!(pos).cast(), m.cam.fov, true, 1);
    crate::render_scene::rs_render_scene_hover_tint_set_object(null_mut(), 0.0, 0.0, 0.0);
    crate::render_scene::rs_render_scene_hover_tint_set_character(null_mut(), 0.0, 0.0, 0.0);
    crate::render_scene::rs_render_scene_levelrender_render_scene();
    gr_reset_clip();
    if words {
        write(m);
    }
    gr_flip();
    game_flags = flags;
    reported_frametime = time;
}

const HELP_TEXT: [&CStr; 8] = [
    c"Move: W A S D or arrows",
    c"Up, down: E, Q",
    c"Look: mouse",
    c"Zoom: wheel",
    c"Fast, slow: Shift, Ctrl",
    c"First view: Home",
    c"Help: H",
    c"Leave: Esc",
];

/// The help at the bottom, or what has just been done.
unsafe fn write(m: &Mode) {
    let now = GetTickCount();
    let said;
    let (pieces, alpha): (Vec<&CStr>, i32) = match &m.say {
        Some((s, since)) if now.wrapping_sub(*since) < 3000 => {
            said = crate::settings::ini::z(s.as_bytes());
            (alloc::vec![CStr::from_ptr(said.as_ptr().cast())], 255)
        }
        _ => {
            let alpha = if m.help_on { fly::help_alpha(now.wrapping_sub(m.help_since)) } else { 0 };
            let picture = if display::live_vulkan() { c"Picture: Enter (Shift: double size)" } else { c"Picture: Enter" };
            (core::iter::once(picture).chain(HELP_TEXT).collect(), alpha)
        }
    };
    if alpha == 0 {
        return;
    }
    let (sw, sh) = (gr_screen_width(), gr_screen_height());
    let scale = (sh as f32 / 768.0).max(1.0) * crate::text_size::factor();
    let h = (gr_get_font_height(-1) as f32 * scale + 0.5) as i32;
    let widths: Vec<i32> = pieces
        .iter()
        .map(|s| {
            let (mut w, mut fh) = (0, 0);
            gr_get_string_size(&mut w, &mut fh, s.as_ptr(), -1, -1);
            (w as f32 * scale + 0.9) as i32
        })
        .collect();
    let lines = fly::lines(&widths, 2 * h, sw - 2 * h);
    let pad = h / 3;
    let top = sh - (lines.len() as i32 * h + 3 * pad);
    gr_set_color(0, 0, 0, alpha * 150 / 255);
    gr_rect(0, top - pad, sw, sh - top + pad, gr_rect_mode, 1.0);
    gr_set_color(230, 230, 230, alpha);
    for (i, &(first, w)) in lines.iter().enumerate() {
        let mut x = (sw - w) / 2;
        for k in first..lines.get(i + 1).map_or(widths.len(), |l| l.0) {
            gr_string_scaled(x as f32, (top + i as i32 * h) as f32, pieces[k].as_ptr(), scale, gr_string_mode);
            x += widths[k] + 2 * h;
        }
    }
}

// ---- The picture ---------------------------------------------------------------------------------------------------------------------------

/// The back ends ask this at the end of a frame. `before`: Vulkan's scene before it is brightened and scaled to the window.
#[inline(always)]
pub unsafe fn wants_picture(before: bool) -> bool {
    WANTED == if before { DOUBLE } else { PLAIN }
}
/// Rows from the top, blue, green, red and one more byte.
pub unsafe fn picture_bgra(p: *const u8, w: i32, h: i32) {
    let mut v = Vec::with_capacity(w as usize * h as usize * 3);
    for px in core::slice::from_raw_parts(p, w as usize * h as usize * 4).chunks_exact(4) {
        v.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    TAKEN = Some((w, h, v));
}
/// OpenGL's: rows from the bottom, `stride` bytes each.
pub unsafe fn picture_bgr(p: *const u8, w: i32, h: i32, stride: i32) {
    let mut v = Vec::with_capacity(w as usize * h as usize * 3);
    for y in (0..h).rev() {
        for px in core::slice::from_raw_parts(p.offset(y as isize * stride as isize), w as usize * 3).chunks_exact(3) {
            v.extend_from_slice(&[px[2], px[1], px[0]]);
        }
    }
    TAKEN = Some((w, h, v));
}

unsafe fn take_picture(m: &mut Mode, how: i32) {
    TAKEN = None;
    let mut how = how;
    let (vsync, scale) = if how == DOUBLE { (device::live_vsync_now(), device::live_scale_now()) } else { (false, 2.0) };
    let remake = how == DOUBLE && scale < 2.0;
    if remake && !device::live_remake(vsync, 2.0, false) {
        device::live_remake(vsync, scale, false); // too large for this card
        how = PLAIN;
    }
    WANTED = how;
    draw(m, false);
    WANTED = 0;
    if remake && how == DOUBLE {
        device::live_remake(vsync, scale, false);
    }
    let text = match (*addr_of_mut!(TAKEN)).take() {
        Some((w, h, mut v)) if w > 0 && h > 0 => {
            if how == DOUBLE {
                let gamma = pass_gamma(main_wnd());
                if gamma > 0.0 {
                    let t = fly::brighten(gamma);
                    v.iter_mut().for_each(|c| *c = t[*c as usize]);
                }
            }
            let f = png::file(w as usize, h as usize, |x, y| {
                let at = (y * w as usize + x) * 3;
                [v[at], v[at + 1], v[at + 2]]
            });
            drop(v);
            match save(&f) {
                Some(name) => {
                    log(&format!("photo mode: {name}, {w}x{h}"));
                    format!("Saved {name}")
                }
                None => "The picture could not be saved.".into(),
            }
        }
        _ => "The picture could not be taken.".into(),
    };
    m.say = Some((text, GetTickCount()));
    m.clock = ticks(); // the time it took moves nothing
}

/// photos\photo-NNNN.png beside the exe, the first free number; no file is ever written over.
unsafe fn save(f: &[u8]) -> Option<String> {
    let dir = CStr::from_ptr(exe_dir()).to_bytes();
    let path = |rest: &str| [dir, b"\\photos", rest.as_bytes(), b"\0"].concat();
    CreateDirectoryA(path("").as_ptr(), null());
    for n in 1..100_000 {
        let name = png::name(n);
        let p = path(&format!("\\{name}"));
        let h = CreateFileA(p.as_ptr(), GENERIC_WRITE, 0, null(), CREATE_NEW, FILE_ATTRIBUTE_NORMAL, null_mut());
        if h == INVALID_HANDLE_VALUE {
            if GetLastError() == ERROR_FILE_EXISTS {
                continue;
            }
            return None;
        }
        let mut done = 0;
        let ok = WriteFile(h, f.as_ptr(), f.len() as u32, &mut done, null_mut()) != 0 && done as usize == f.len();
        CloseHandle(h);
        if !ok {
            DeleteFileA(p.as_ptr()); // the disk is full: no half picture
            return None;
        }
        let name = format!("photos\\{name}");
        (*addr_of_mut!(LAST_FILE)).clone_from(&name);
        return Some(name);
    }
    None
}

/// For the agent's `photo`.
pub unsafe fn state() -> String {
    match &*addr_of!(MODE) {
        Some(m) => {
            let c = &m.cam;
            format!(
                "photo on pos={:.3},{:.3},{:.3} yaw={:.2} pitch={:.2} fov={:.2} away={:.2} of {:.2} last={}",
                c.pos[0], c.pos[1], c.pos[2], c.yaw, c.pitch, c.fov, fly::distance(c.pos, m.centre), m.reach, *addr_of!(LAST_FILE)
            )
        }
        None => format!("photo off key={} why not=[{}] last={}", KEY.load(Relaxed), why_not(), *addr_of!(LAST_FILE)),
    }
}
