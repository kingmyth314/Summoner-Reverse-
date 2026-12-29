//! The Display window: [Display] and the fast-mode badge. The lists' rows are config.c's; a value of the ini that no row has gets a row of
//! its own. The game size list: "Match my screen" (GameWidth=Auto) and the 768-high size for each common screen shape, computed as Auto
//! computes it, named by the screens of that shape in the Steam hardware survey (2026).
use super::ini::{atoi, value, Value};
use super::pages::Page;
use super::table::{self as t, Setting};
use super::win::*;
use crate::features::play_space::most_percent;
use super::UI;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::RefCell;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK};

const W: i32 = 560;
const RENDERER: i32 = 136;
const MODE: i32 = 137;
const SIZE: i32 = 138;
const WINDOW: i32 = 139;
const FOV: i32 = 149;
const BADGE: i32 = 150;
const EXCLUSIVE: i32 = 151;

pub const SHAPES: [(i32, i32, &str); 6] = [
    (4, 3, "4:3, the original layout"),
    (16, 10, "16:10: 1920 x 1200, 2560 x 1600, 1280 x 800"),
    (16, 9, "16:9: 1920 x 1080, 2560 x 1440, 3840 x 2160"),
    (2560, 1080, "ultrawide 2560 x 1080"),
    (3440, 1440, "ultrawide 3440 x 1440"),
    (5120, 1440, "32:9: 5120 x 1440, 3840 x 1080"),
];
/// The window sizes offered when the display reports no modes.
const COMMON_SIZES: [(i32, i32); 13] = [
    (3840, 2160), (3440, 1440), (2560, 1600), (2560, 1440), (2560, 1080), (1920, 1200), (1920, 1080), (1680, 1050), (1600, 900), (1440, 900),
    (1366, 768), (1280, 800), (1280, 720),
];

/// The lists of fixed numbers.
static CHOICES: [(i32, &Setting); 4] = [(152, &t::ANTIALIASING), (153, &t::INTERFACE_SCALE), (143, &t::RENDER_SCALE), (144, &t::FSR_SHARPNESS)];
static CHECKS: [(i32, &Setting); 4] = [(140, &t::CENTER_MENUS), (141, &t::CENTER_HUD), (142, &t::SIDE_PANELS), (BADGE, &t::SPEED_BADGE)];

/// What the rows of the lists filled at run time stand for.
struct Rows {
    /// Game sizes; 0 x 0 = Auto.
    size: Vec<(i32, i32)>,
    window: Vec<(i32, i32)>,
    /// Exclusive modes (width, height, refresh rate); row 0 the desktop's, 0 x 0 at 0.
    exclusive: Vec<(i32, i32, i32)>,
    /// Per choice: the rows of the table left out at the front (rows_too_large).
    skipped: [usize; 4],
    /// Per choice: the ini's own value when no row has it.
    own: [Vec<u8>; 4],
}
static ROWS: OneThread<RefCell<Rows>> =
    OneThread(RefCell::new(Rows { size: Vec::new(), window: Vec::new(), exclusive: Vec::new(), skipped: [0; 4], own: [const { Vec::new() }; 4] }));

pub const PAGE: Page = Page {
    title: "Summoner settings - Display",
    width: W,
    height: 574,
    offset: 50,
    save: 145,
    defaults: 146,
    close: 147,
    create,
    fill,
    values,
    valid,
    extra: |_, _| {},
    saved: "Display settings saved. They apply the next time the game starts.",
};

/// The 768-high game size for a screen of sw x sh, never narrower than 1024 (screensize.h DisplaySizeForAspect).
pub fn size_for_shape(sw: i32, sh: i32) -> (i32, i32) {
    if sw <= 0 || sh <= 0 {
        return (1024, 768);
    }
    (((768.0 * sw as f64 / sh as f64 / 2.0 + 0.5) as i32 * 2).max(1024), 768)
}

/// The window sizes: the display's modes, each once, no larger than the desktop, largest first; the common sizes when it reports none.
pub fn window_sizes(modes: impl Iterator<Item = (i32, i32)>, desktop: (i32, i32)) -> Vec<(i32, i32)> {
    let pick = |it: &mut dyn Iterator<Item = (i32, i32)>| {
        let mut v: Vec<(i32, i32)> = Vec::new();
        for (w, h) in it {
            let fits = desktop.0 <= 0 || desktop.1 <= 0 || (w <= desktop.0 && h <= desktop.1);
            if w >= 640 && h >= 480 && fits && !v.contains(&(w, h)) && v.len() < 64 {
                v.push((w, h));
            }
        }
        v.sort_unstable_by(|a, b| b.cmp(a));
        v
    };
    let v = pick(&mut { modes });
    if v.is_empty() { pick(&mut COMMON_SIZES.iter().copied()) } else { v }
}

/// The first rows of a setting's list that a game of size `game` has no room for: the interface sizes above what its shape allows (features/play_space.rs).
pub fn rows_too_large(s: &Setting, game: (i32, i32), center_hud: bool) -> usize {
    if s.name != t::INTERFACE_SCALE.name {
        return 0;
    }
    let most = if center_hud { most_percent(game.0, game.1) } else { 100 };
    s.rows().iter().take_while(|r| atoi(r.0.as_bytes()) > most).count()
}

pub fn exclusive_modes(modes: impl Iterator<Item = (i32, i32, i32)>) -> Vec<(i32, i32, i32)> {
    let mut v: Vec<(i32, i32, i32)> = Vec::new();
    for m in modes {
        if m.0 >= 640 && m.1 >= 480 && m.2 > 1 && !v.contains(&m) && v.len() < 126 {
            v.push(m);
        }
    }
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.insert(0, (0, 0, 0));
    v
}

pub fn exclusive_text(m: (i32, i32, i32)) -> String {
    match m {
        (0, 0, 0) => "The desktop's (no mode change)".to_string(),
        (0, _, hz) => format!("The desktop's size at {hz} Hz"),
        (w, h, 0) => format!("{w} x {h}, the display's refresh"),
        (w, h, hz) => format!("{w} x {h} at {hz} Hz"),
    }
}

fn create(w: HWND) {
    let (sw, sh) = desktop_size();
    label(w, &format!("Your screen: {sw} x {sh}. Changes apply the next time the game starts."), 10, 10, W - 20);
    label(w, t::RENDERER.label, 10, 40, 130);
    list(w, RENDERER, 150, 37, 390, &row_texts(&t::RENDERER));
    label(w, t::MODE.label, 10, 72, 130);
    list(w, MODE, 150, 69, 280, &row_texts(&t::MODE));
    label(w, t::GAME_WIDTH.label, 10, 104, 130);
    list(w, SIZE, 150, 101, 390, &[]);
    label(w, "The 3D world is always drawn at full resolution. This sets the", 150, 128, 400);
    label(w, "interface's layout, made for 768 lines; a smaller interface size below uses more.", 150, 144, 400);
    label(w, t::INTERFACE_SCALE.label, 10, 172, 130);
    list(w, 153, 150, 169, 220, &[]);
    label(w, "(above 100%: wide screens)", 380, 172, 170);
    label(w, t::WINDOW_WIDTH.label, 10, 204, 130);
    list(w, WINDOW, 150, 201, 160, &[]);
    label(w, "(when shown in a window)", 320, 204, 200);
    label(w, t::EXCLUSIVE_WIDTH.label, 10, 236, 130);
    list(w, EXCLUSIVE, 150, 233, 220, &[]);
    label(w, "(when fullscreen, exclusive)", 380, 236, 170);
    check_box(w, 140, t::CENTER_MENUS.label, 10, 266, W - 20);
    check_box(w, 141, t::CENTER_HUD.label, 10, 288, W - 20);
    check_box(w, 142, t::SIDE_PANELS.label, 10, 310, W - 20);
    label(w, t::FIELD_OF_VIEW.label, 10, 340, 130);
    edit(w, FOV, 150, 337, 60);
    label(w, "degrees, 40-110 (empty = the game's 73.74; wide screens see more)", 220, 340, 335);
    check_box(w, BADGE, t::SPEED_BADGE.label, 10, 366, W - 20);
    label(w, "OpenGL and Vulkan:", 10, 398, W - 20);
    label(w, t::ANTIALIASING.label, 10, 422, 130);
    list(w, 152, 150, 419, 220, &[]);
    label(w, "Vulkan only:", 10, 454, W - 20);
    label(w, t::RENDER_SCALE.label, 10, 478, 130);
    list(w, 143, 150, 475, 220, &[]);
    label(w, t::FSR_SHARPNESS.label, 10, 510, 130);
    list(w, 144, 150, 507, 220, &[]);
    label(w, "(below scale 1 only)", 380, 510, 170);
    button(w, 145, "&Save", 10, 540, 100);
    button(w, 146, "&Defaults", 120, 540, 100);
    button(w, 147, "Close", 230, 540, 100);
}

/// The row of the ini's word, 0 when no row has it.
fn word_row(s: &Setting, defaults: bool) -> usize {
    if defaults { 0 } else { s.row_of(&UI.ini.str(s.key(), s.def, 32)).unwrap_or(0) }
}

/// The texts of a list's rows.
fn row_texts(s: &Setting) -> Vec<&'static str> {
    s.rows().iter().map(|r| r.1).collect()
}

/// Replaces a list's rows and selects one.
fn refill<T>(w: HWND, id: i32, rows: &[T], sel: usize, text: impl Fn(usize, &T) -> String) {
    let c = item(w, id);
    clear_rows(c);
    for (i, r) in rows.iter().enumerate() {
        add_row(c, text(i, r).as_bytes());
    }
    select(w, id, sel);
}

/// The row of `v`, added at the end when the list does not have it.
pub fn row_of<T: PartialEq>(rows: &mut Vec<T>, v: T) -> usize {
    match rows.iter().position(|r| *r == v) {
        Some(i) => i,
        None => {
            rows.push(v);
            rows.len() - 1
        }
    }
}

fn fill(w: HWND, defaults: bool) {
    let int = |s: &Setting| if defaults { s.def_int() } else { UI.ini.int(s.key(), s.def_int()) };
    let mut rows = ROWS.borrow_mut();
    select(w, RENDERER, word_row(&t::RENDERER, defaults));
    select(w, MODE, word_row(&t::MODE, defaults));

    let (mut ew, mut eh, ez) = (int(&t::EXCLUSIVE_WIDTH), int(&t::EXCLUSIVE_HEIGHT), int(&t::EXCLUSIVE_REFRESH).max(0));
    if ew <= 0 || eh <= 0 {
        (ew, eh) = (0, 0);
    }
    let modes: Vec<_> = (0..).map_while(display_mode).collect();
    rows.exclusive = exclusive_modes(modes.iter().copied());
    let sel = row_of(&mut rows.exclusive, (ew, eh, ez));
    refill(w, EXCLUSIVE, &rows.exclusive, sel, |_, m| exclusive_text(*m));

    // Game size: row 0 is Auto, then the shapes, then the ini's own size if it is none of them.
    let desktop = desktop_size();
    rows.size = vec![(0, 0)];
    rows.size.extend(SHAPES.iter().map(|s| size_for_shape(s.0, s.1)));
    let gw = UI.ini.str(t::GAME_WIDTH.key(), t::GAME_WIDTH.def, 32);
    let mut sel = 0;
    if !defaults && !gw.eq_ignore_ascii_case(b"Auto") {
        let own = (atoi(&gw), UI.ini.int(t::GAME_HEIGHT.key(), t::GAME_HEIGHT.def_int()));
        if own.0 > 0 && own.1 > 0 {
            sel = row_of(&mut rows.size, own);
        }
    }
    refill(w, SIZE, &rows.size, sel, |i, s| match i {
        0 => {
            let auto = size_for_shape(desktop.0, desktop.1);
            format!("Match my screen: {} x {} (recommended)", auto.0, auto.1)
        }
        _ => format!("{} x {} ({})", s.0, s.1, SHAPES.get(i - 1).map_or("as set in summonerfix.ini", |s| s.2)),
    });

    rows.window = window_sizes(modes.iter().map(|m| (m.0, m.1)), desktop);
    let window_sel = row_of(&mut rows.window, (int(&t::WINDOW_WIDTH), int(&t::WINDOW_HEIGHT)));
    refill(w, WINDOW, &rows.window, window_sel, |_, s| format!("{} x {}", s.0, s.1));

    let game = rows.size.get(sel).copied().filter(|s| s.0 > 0).unwrap_or(size_for_shape(desktop.0, desktop.1));
    for (i, c) in CHOICES.iter().enumerate() {
        let s = c.1;
        rows.skipped[i] = rows_too_large(s, game, defaults || int(&t::CENTER_HUD) != 0);
        let rows_of = &s.rows()[rows.skipped[i]..];
        let v = if defaults { s.def.as_bytes().to_vec() } else { UI.ini.str(s.key(), s.def, 16) };
        let found = s.row_of(&v).and_then(|r| r.checked_sub(rows.skipped[i]));
        refill(w, c.0, rows_of, 0, |_, r| r.1.to_string());
        if found.is_none() {
            add_row(item(w, c.0), &[&v[..], b" (as set in summonerfix.ini)"].concat());
        }
        select(w, c.0, found.unwrap_or(rows_of.len()));
        rows.own[i] = if found.is_none() { v } else { Vec::new() };
    }
    for c in &CHECKS {
        set_checked(w, c.0, int(c.1) != 0);
    }
    set_text(w, FOV, &if defaults { Vec::new() } else { UI.ini.str(t::FIELD_OF_VIEW.key(), t::FIELD_OF_VIEW.def, 32) });
}

/// The field of view is empty (the game's) or 40-110 degrees.
fn valid(w: HWND) -> bool {
    let ok = t::FIELD_OF_VIEW.valid(&text(w, FOV, 32));
    if !ok {
        message(w, "Field of view: a number from 40 to 110, or empty for the game's own (73.74).", PAGE.title, MB_OK | MB_ICONINFORMATION);
    }
    ok
}

fn values(w: HWND) -> Vec<Value> {
    let rows = ROWS.borrow();
    let number = |s: &'static Setting, n: i32, group: u8| Value { key: s.key(), text: n.to_string().into_bytes(), group };
    let word = |s: &'static Setting, id: i32| value(s.key(), s.rows()[selected(w, id).min(s.rows().len() - 1)].0.as_bytes());
    let mut v = vec![word(&t::RENDERER, RENDERER), word(&t::MODE, MODE)];
    if let Some(&(ew, eh, hz)) = rows.exclusive.get(selected(w, EXCLUSIVE)) {
        v.extend([number(&t::EXCLUSIVE_WIDTH, ew, 1), number(&t::EXCLUSIVE_HEIGHT, eh, 1), number(&t::EXCLUSIVE_REFRESH, hz, 1)]);
    }
    let choice = |i: usize| {
        let c = &CHOICES[i];
        value(c.1.key(), c.1.rows()[rows.skipped[i]..].get(selected(w, c.0)).map_or(&rows.own[i][..], |r| r.0.as_bytes()))
    };
    v.extend([choice(0), choice(1)]);
    match rows.size.get(selected(w, SIZE)) {
        Some(&(gw, gh)) if gw > 0 => v.extend([number(&t::GAME_WIDTH, gw, 2), number(&t::GAME_HEIGHT, gh, 2)]),
        _ => v.extend([Value { key: t::GAME_WIDTH.key(), text: b"Auto".to_vec(), group: 2 }, number(&t::GAME_HEIGHT, 768, 2)]),
    }
    if let Some(&(ww, wh)) = rows.window.get(selected(w, WINDOW)) {
        v.extend([number(&t::WINDOW_WIDTH, ww, 3), number(&t::WINDOW_HEIGHT, wh, 3)]);
    }
    let check = |i: usize| value(CHECKS[i].1.key(), if checked(w, CHECKS[i].0) { b"1" } else { b"0" });
    v.extend([check(0), check(1), check(2), value(t::FIELD_OF_VIEW.key(), &text(w, FOV, 32)), check(3), choice(2), choice(3)]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        let s: Vec<_> = SHAPES.iter().map(|s| size_for_shape(s.0, s.1).0).collect();
        assert_eq!(s, [1024, 1228, 1366, 1820, 1834, 2730]);
        assert_eq!((size_for_shape(1366, 768), size_for_shape(0, 0), size_for_shape(768, 1366)), ((1366, 768), (1024, 768), (1024, 768)));
    }

    #[test]
    fn mode_lists() {
        let modes = [(800, 600, 60), (320, 200, 60), (1920, 1080, 60), (1920, 1080, 144), (1920, 1080, 60), (2560, 1440, 1), (1280, 1024, 75)];
        assert_eq!(window_sizes(modes.iter().map(|m| (m.0, m.1)), (1920, 1080)), [(1920, 1080), (1280, 1024), (800, 600)]);
        assert_eq!(window_sizes(core::iter::empty(), (1366, 768)), [(1366, 768), (1280, 720)]);
        let mut e = exclusive_modes(modes.iter().copied());
        assert_eq!(e, [(0, 0, 0), (1920, 1080, 144), (1920, 1080, 60), (1280, 1024, 75), (800, 600, 60)]);
        assert_eq!((row_of(&mut e, (800, 600, 60)), row_of(&mut e, (0, 0, 75)), row_of(&mut e, (640, 480, 0))), (4, 5, 6));
        let t: Vec<_> = [0, 1, 5, 6].iter().map(|&i| exclusive_text(e[i])).collect();
        assert_eq!(t, ["The desktop's (no mode change)", "1920 x 1080 at 144 Hz", "The desktop's size at 75 Hz", "640 x 480, the display's refresh"]);
    }
}
