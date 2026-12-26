//! The main window: the key list, the game options, console commands on keys, and the buttons of the other windows (config.c WndProc).
//! The next key or mouse button for a binding is taken in the message loop (`take_input`), where config.c uses two thread hooks.
use super::ini::{save_changed, value, z, Value};
use super::keys::*;
use super::table::{self as t, Setting};
use super::win::*;
use super::{open_page, pages, UI};
use crate::host_keys::keynames::{bindings_reset, bindings_set, KEY_MOUSE_BASE};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ptr::null_mut;
use windows_sys::Win32::Foundation::LPARAM;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const WIDTH: i32 = 1010;
pub const HEIGHT: i32 = 540;

/// Static text shows "&" as it is.
const SS_NOPREFIX: i32 = 0x80;
const LIST: i32 = 100;
const CHANGE: i32 = 101;
const CLEAR: i32 = 102;
const RESET: i32 = 103;
const CLOSE: i32 = 104;
const STATUS: i32 = 105;
const SKIP_MOVIES: i32 = 106;
const APPLY: i32 = 110;
const SPEED_TOGGLES: i32 = 111;
const COMMAND: i32 = 112;
const BIND: i32 = 113;
const FIXES: i32 = 115;
const TENTACLE: i32 = 118;
const TENTACLE_CHANCE: i32 = 119;
const CONTROLLER: i32 = 120;
const FEATURES: i32 = 125;
const DISPLAY: i32 = 135;
const CHEATS: i32 = 148;
const FRIENDLY_FIRE: i32 = 155;

/// The game's own hotkeys: key names in [Game], not remappings. Rows after the actions.
static HOTKEYS: [&Setting; 2] = [&t::SPEED_KEY, &t::CONFIG_KEY];
/// Rows before those of the console keys.
const FIXED_ROWS: usize = ACTIONS.len() + HOTKEYS.len();

/// Empty = the game's own value: the control, the setting, its hint.
static NUMBERS: [(i32, &Setting, &str); 3] =
    [(107, &t::CAMERA_ZOOM, "(standard game is 1)"), (108, &t::INTERACT_RANGE, "(standard game is 5)"), (109, &t::CONTAINER_RANGE, "(standard game is 5)")];

/// What the next key press is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Capture {
    Off,
    /// The binding of a row of the list.
    Row(usize),
    /// A new console key, for the command in UI.command.
    NewCommand,
}

pub fn status(text: &str) {
    set_text(UI.main.get(), STATUS, text.as_bytes());
}

fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Says so when the file could not be written.
fn written(r: Result<(), u32>) -> bool {
    if let Err(e) = r {
        status(&super::cannot_write(e));
    }
    r.is_ok()
}

fn save_bindings() -> bool {
    let t = bindings_text(&UI.bindings.borrow());
    written(UI.ini.set_section(c"KeyBindings", &t))
}

fn save_console() -> bool {
    let t = console_text(&UI.console.borrow());
    written(UI.ini.set_section(c"ConsoleKeys", &t))
}

fn row_label(row: usize) -> String {
    if row < ACTIONS.len() {
        ACTIONS[row].1.into()
    } else if row < FIXED_ROWS {
        HOTKEYS[row - ACTIONS.len()].label.into()
    } else {
        format!("Console: {}", lossy(&UI.console.borrow()[row - FIXED_ROWS].command))
    }
}

// ---- the list ----

fn list_text(row: usize, column: i32, text: &[u8]) {
    let mut t = z(text);
    let mut it: LVITEMA = unsafe { core::mem::zeroed() };
    it.iSubItem = column;
    it.pszText = t.as_mut_ptr();
    send(item(UI.main.get(), LIST), LVM_SETITEMTEXTA, row, &it as *const _ as LPARAM);
}

fn list_add(row: usize, text: &str) {
    let mut t = z(text.as_bytes());
    let mut it: LVITEMA = unsafe { core::mem::zeroed() };
    it.mask = LVIF_TEXT;
    it.iItem = row as i32;
    it.pszText = t.as_mut_ptr();
    send(item(UI.main.get(), LIST), LVM_INSERTITEMA, 0, &it as *const _ as LPARAM);
}

fn refresh() {
    {
        let b = UI.bindings.borrow();
        for (i, a) in ACTIONS.iter().enumerate() {
            let moved: &[u8] = if target(&b, a.0) != a.0 { b" (moved)" } else { b"" };
            list_text(i, 1, &[&key_name(a.0), moved].concat());
            let extra: Vec<_> = extra_keys(&b, a.0).into_iter().map(key_name).collect();
            list_text(i, 2, &extra.join(&b", "[..]));
        }
    }
    for (h, k) in HOTKEYS.iter().enumerate() {
        list_text(ACTIONS.len() + h, 1, &UI.ini.str(k.key(), k.def, 32));
    }
    // The console keys' rows are made again each time (their number changes).
    let l = item(UI.main.get(), LIST);
    while send(l, LVM_GETITEMCOUNT, 0, 0) as usize > FIXED_ROWS {
        send(l, LVM_DELETEITEM, FIXED_ROWS, 0);
    }
    for (i, c) in UI.console.borrow().iter().enumerate() {
        list_add(FIXED_ROWS + i, &format!("Console: {}", lossy(&c.command)));
        list_text(FIXED_ROWS + i, 1, &c.key);
        list_text(FIXED_ROWS + i, 2, b"[ConsoleKeys]");
    }
}

fn selected_row() -> Option<usize> {
    let r = send(item(UI.main.get(), LIST), LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize);
    if r < 0 {
        status("Select an action first.");
    }
    usize::try_from(r).ok()
}

// ---- binding a key ----

fn capture(what: Capture) {
    UI.capture.set(what);
    set_text(UI.main.get(), CHANGE, if what == Capture::Off { b"&Change key..." } else { b"&Cancel" });
}

/// Pressing a button again while the window waits for a key ends the wait. True if it did.
fn cancelled() -> bool {
    let on = UI.capture.get() != Capture::Off;
    if on {
        capture(Capture::Off);
        status("Cancelled.");
    }
    on
}

fn start_row() {
    let Some(row) = selected_row() else { return };
    if !cancelled() {
        capture(Capture::Row(row));
        status(&format!("Press the key or mouse button you want for \"{}\"...", row_label(row)));
    }
}

fn start_command() {
    if cancelled() {
        return;
    }
    let command = text(UI.main.get(), COMMAND, COMMAND_ROOM);
    if command.is_empty() {
        status("Type a console command first (for example: add_gold 1000).");
        return;
    }
    status(&format!("Press the key that should run console command \"{}\"...", lossy(&command)));
    *UI.command.borrow_mut() = command;
    capture(Capture::NewCommand);
}

/// A key or mouse button pressed while the window waits for one; true: the message is used up. A left click on the Cancel button passes.
pub fn take_input(m: &MSG) -> bool {
    let what = UI.capture.get();
    if what == Capture::Off {
        return false;
    }
    let mouse = |button: i32| if what == Capture::NewCommand { None } else { Some(KEY_MOUSE_BASE + button) };
    let code = match m.message {
        WM_KEYDOWN | WM_SYSKEYDOWN => Some((m.lParam >> 16) as i32 & 0xff | if m.lParam & 0x0100_0000 != 0 { 0x80 } else { 0 }),
        WM_LBUTTONDOWN if m.hwnd != item(UI.main.get(), CHANGE) => mouse(0),
        WM_RBUTTONDOWN => mouse(1),
        WM_MBUTTONDOWN => mouse(2),
        WM_XBUTTONDOWN => mouse(if m.wParam >> 16 & 0xffff == XBUTTON1 as usize { 3 } else { 4 }),
        _ => None,
    };
    let Some(code) = code else { return false };
    capture(Capture::Off);
    if code != 0 {
        match what {
            Capture::Row(r) if r < ACTIONS.len() => assign_action(r, code),
            Capture::Row(r) if r < FIXED_ROWS => assign_hotkey(r - ACTIONS.len(), code),
            Capture::Row(r) => assign_console(Some(r - FIXED_ROWS), code),
            _ => assign_console(None, code),
        }
    }
    true
}

fn assign_action(row: usize, code: i32) {
    let (game_key, action) = ACTIONS[row];
    let name = lossy(&key_name(code));
    if code == game_key {
        status(&format!("{name} is already the default key for {action}."));
        return;
    }
    if !bindings_set(&mut UI.bindings.borrow_mut(), code, game_key) {
        status(&format!("Mouse4/Mouse5 can't be used as \"{action}\" (the game has no side buttons)."));
        return;
    }
    let ok = save_bindings();
    refresh();
    if ok {
        match action_of(code) {
            Some(o) => status(&format!("{name} now does \"{action}\" (it no longer does \"{o}\"). Saved.")),
            None => status(&format!("{name} now does \"{action}\". Saved.")),
        }
    }
}

fn assign_hotkey(h: usize, code: i32) {
    if code >= KEY_MOUSE_BASE {
        status("These hotkeys must be keyboard keys.");
        return;
    }
    let (k, action) = (HOTKEYS[h].key(), HOTKEYS[h].label);
    let name = key_name(code);
    let ok = written(UI.ini.set(k, &name));
    refresh();
    if ok {
        let name = lossy(&name);
        match action_of(target(&UI.bindings.borrow(), code)) {
            Some(o) => status(&format!("{name} now does \"{action}\" (it still also does \"{o}\" in the game). Saved.")),
            None => status(&format!("{name} now does \"{action}\". Saved.")),
        }
    }
}

/// A console command gets its key: a new one (`row` None) or a changed one.
fn assign_console(row: Option<usize>, code: i32) {
    if code >= KEY_MOUSE_BASE {
        status("Console-command keys must be keyboard keys.");
        return;
    }
    let name = key_name(code);
    match row {
        Some(i) => console_rekey(&mut UI.console.borrow_mut(), i, &name),
        None => {
            if !console_add(&mut UI.console.borrow_mut(), &name, &UI.command.borrow()) {
                status(&format!("Too many console keys (at most {MAX_CONSOLE_KEYS})."));
                return;
            }
        }
    }
    let ok = save_console();
    refresh();
    if ok {
        let name = lossy(&name);
        match action_of(target(&UI.bindings.borrow(), code)) {
            Some(o) => status(&format!("{name} now runs the console command (it still also does \"{o}\" in the game). Saved.")),
            None => status(&format!("{name} now runs the console command. Saved.")),
        }
    }
}

fn clear_row() {
    let Some(row) = selected_row() else { return };
    let label = row_label(row);
    let (ok, done) = if row >= FIXED_ROWS {
        UI.console.borrow_mut().remove(row - FIXED_ROWS);
        (save_console(), format!("Removed the console key for \"{}\". Saved.", label.trim_start_matches("Console: ")))
    } else if row >= ACTIONS.len() {
        (written(UI.ini.set(HOTKEYS[row - ACTIONS.len()].key(), b"none")), format!("\"{label}\" is now off. Saved."))
    } else {
        let extra = extra_keys(&UI.bindings.borrow(), ACTIONS[row].0);
        if extra.is_empty() {
            status(&format!("\"{label}\" has no extra keys."));
            return;
        }
        for k in extra {
            unbind(&mut UI.bindings.borrow_mut(), k);
        }
        (save_bindings(), format!("Removed the extra keys for \"{label}\". Saved."))
    };
    refresh();
    if ok {
        status(&done);
    }
}

fn reset_all() {
    let w = UI.main.get();
    if message(w, "Remove all custom key bindings and restore the F10/F11 hotkeys?", super::TITLE, MB_YESNO | MB_ICONQUESTION) != IDYES {
        return;
    }
    bindings_reset(&mut UI.bindings.borrow_mut());
    let ok = save_bindings() && HOTKEYS.iter().all(|k| written(UI.ini.set(k.key(), k.def.as_bytes())));
    refresh();
    if ok {
        status("All keys are back to the defaults. Saved.");
    }
}

// ---- the options at the right ----

fn load_options(w: HWND) {
    set_checked(w, SKIP_MOVIES, UI.ini.int(t::SKIP_MOVIES.key(), 0) != 0);
    set_checked(w, SPEED_TOGGLES, !UI.ini.str(t::SPEED_MODE.key(), t::SPEED_MODE.def, 16).eq_ignore_ascii_case(b"Hold"));
    for n in &NUMBERS {
        set_text(w, n.0, &UI.ini.str(n.1.key(), n.1.def, 32));
    }
    set_checked(w, TENTACLE, UI.ini.int(t::TENTACLE_GRAB.key(), 0) != 0);
    set_text(w, TENTACLE_CHANCE, &UI.ini.str(t::TENTACLE_CHANCE.key(), t::TENTACLE_CHANCE.def, 16));
    select(w, FRIENDLY_FIRE, t::FRIENDLY_FIRE.row_of(&UI.ini.str(t::FRIENDLY_FIRE.key(), t::FRIENDLY_FIRE.def, 32)).unwrap_or(0));
    *UI.options.borrow_mut() = options(w);
}

fn options(w: HWND) -> Vec<Value> {
    let mut v = vec![
        value(t::SKIP_MOVIES.key(), if checked(w, SKIP_MOVIES) { b"1" } else { b"0" }),
        value(t::SPEED_MODE.key(), if checked(w, SPEED_TOGGLES) { b"Toggle" } else { b"Hold" }),
    ];
    v.extend(NUMBERS.iter().map(|n| value(n.1.key(), &text(w, n.0, 32))));
    v.push(value(t::TENTACLE_GRAB.key(), if checked(w, TENTACLE) { b"1" } else { b"0" }));
    v.push(value(t::TENTACLE_CHANCE.key(), &text(w, TENTACLE_CHANCE, 16)));
    let rows = t::FRIENDLY_FIRE.rows();
    v.push(value(t::FRIENDLY_FIRE.key(), rows[selected(w, FRIENDLY_FIRE).min(rows.len() - 1)].0.as_bytes()));
    v
}

/// config.c writes the options before the first bad one; here nothing is written until all are good.
fn apply_options(w: HWND) {
    for n in &NUMBERS {
        if !n.1.valid(&text(w, n.0, 32)) {
            status(&format!("\"{}\" must be a positive number, or empty for the game's own value.", n.1.label.trim_end_matches(':')));
            return;
        }
    }
    if !t::TENTACLE_CHANCE.valid(&text(w, TENTACLE_CHANCE, 16)) {
        status("\"Grab chance\" must be a number from 0 to 100.");
        return;
    }
    let now = options(w);
    let r = save_changed(&UI.ini, &UI.options.borrow(), &now);
    if written(r.map(|_| ())) {
        status("Options saved. The speed key mode and friendly fire apply at once; the others the next time the game starts.");
        *UI.options.borrow_mut() = now;
    }
}

// ---- the window ----

fn create(w: HWND) {
    let style = (WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS) as i32;
    let l = control(w, b"SysListView32", "", LIST, style, WS_EX_CLIENTEDGE, [10, 10, 520, 490]);
    send(l, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as isize);
    for (i, (name, width)) in [("Action", 270), ("Game key", 110), ("Also on", 130)].iter().enumerate() {
        let mut t = z(name.as_bytes());
        let mut c: LVCOLUMNA = unsafe { core::mem::zeroed() };
        c.mask = LVCF_TEXT | LVCF_WIDTH;
        c.pszText = t.as_mut_ptr();
        c.cx = px(*width);
        send(l, LVM_INSERTCOLUMNA, i, &c as *const _ as LPARAM);
    }
    for row in 0..FIXED_ROWS {
        list_add(row, &row_label(row));
    }
    button(w, CHANGE, "&Change key...", 540, 10, 120);
    button(w, CLEAR, "C&lear", 540, 45, 120);
    button(w, RESET, "&Reset all", 540, 80, 120);
    label(w, "Game options:", 540, 125, 200);
    check_box(w, SKIP_MOVIES, t::SKIP_MOVIES.label, 540, 143, 200);
    check_box(w, SPEED_TOGGLES, t::SPEED_MODE.label, 540, 163, 200);
    for (i, n) in NUMBERS.iter().enumerate() {
        let y = 190 + i as i32 * 42;
        label(w, n.1.label, 540, y, 200);
        edit(w, n.0, 540, y + 16, 60);
        label(w, n.2, 606, y + 19, 140);
    }
    button(w, APPLY, "Save &options", 540, 320, 120);
    label(w, "Console command for a key:", 540, 372, 200);
    edit(w, COMMAND, 540, 390, 200);
    button(w, BIND, "&Bind key...", 540, 418, 120);
    button(w, CLOSE, "Close", 540, 472, 120);

    label(w, "Fixes for bugs of the original game:", 770, 125, 230);
    label(w, "always on in this version.", 770, 141, 230);
    button(w, FIXES, "Optional fi&xes...", 770, 162, 120);
    label(w, t::FRIENDLY_FIRE.label, 770, 206, 90);
    let rows: Vec<&str> = t::FRIENDLY_FIRE.rows().iter().map(|r| r.1).collect();
    list(w, FRIENDLY_FIRE, 860, 203, 130, &rows);
    label(w, "Experimental (next game start):", 770, 250, 230);
    check_box(w, TENTACLE, t::TENTACLE_GRAB.label, 770, 268, 230);
    label(w, t::TENTACLE_CHANCE.label, 770, 296, 100);
    control(w, b"EDIT", "", TENTACLE_CHANCE, WS_TABSTOP as i32 | ES_AUTOHSCROLL | ES_NUMBER, WS_EX_CLIENTEDGE, [870, 293, 40, 22]);
    label(w, "Off = as the original game (the", 770, 322, 230);
    label(w, "developers switched it off).", 770, 338, 230);
    label(w, "More settings:", 770, 372, 230);
    button(w, CONTROLLER, "Co&ntroller...", 770, 390, 120);
    button(w, CHEATS, "Chea&ts...", 900, 390, 100);
    button(w, FEATURES, "Fe&atures...", 770, 431, 120);
    button(w, DISPLAY, "&Display / resolution...", 770, 472, 170);
    control(w, b"STATIC", "", STATUS, SS_NOPREFIX, 0, [10, 510, 990, 20]);

    parse_bindings(&UI.ini.section(c"KeyBindings"), &mut UI.bindings.borrow_mut());
    *UI.console.borrow_mut() = parse_console(&UI.ini.section(c"ConsoleKeys"));
    refresh();
    load_options(w);
    let mut it: LVITEMA = unsafe { core::mem::zeroed() };
    it.state = LVIS_SELECTED | LVIS_FOCUSED;
    it.stateMask = it.state;
    send(l, LVM_SETITEMSTATE, 0, &it as *const _ as LPARAM);
    status(if UI.ini.exists() {
        "Select an action and click Change key. Key changes apply to a running game at once (F10 in the game opens this window)."
    } else {
        "There is no summonerfix.ini yet: these are the game's defaults. The first change makes the file."
    });
}

pub unsafe extern "system" fn proc(w: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_CREATE => {
            UI.main.set(w);
            create(w);
        }
        WM_NOTIFY => {
            let h = &*(lp as *const NMHDR);
            if h.idFrom == LIST as usize && h.code == NM_DBLCLK {
                start_row();
            }
        }
        WM_COMMAND => match (wp & 0xffff) as i32 {
            CHANGE => start_row(),
            CLEAR => clear_row(),
            RESET => reset_all(),
            APPLY => apply_options(w),
            BIND => start_command(),
            FIXES => open_page(pages::FIXES),
            CONTROLLER => open_page(pages::CONTROLLER),
            FEATURES => open_page(pages::FEATURES),
            CHEATS => open_page(pages::CHEATS),
            DISPLAY => open_page(pages::DISPLAY),
            CLOSE => {
                DestroyWindow(w);
            }
            _ => {}
        },
        WM_DESTROY => {
            RemovePropA(w, super::FOLDER_PROP.as_ptr() as _);
            UI.capture.set(Capture::Off);
            UI.main.set(null_mut());
            PostQuitMessage(0);
        }
        _ => return DefWindowProcA(w, msg, wp, lp),
    }
    0
}
