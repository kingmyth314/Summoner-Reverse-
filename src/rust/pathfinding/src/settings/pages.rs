//! The smaller windows behind the main window's buttons, except Display: optional fixes, controller, features, cheats.
//! Each is a `Page`: what it shows, what Save checks and what it writes. The controls' numbers are config.c's where it has the same control
//! (tools/settings-window-test.ps1 drives both programs by them).
use super::ini::{atof, atoi, key, value, Key, Value};
use super::keys::{is_none, key_code};
use super::win::*;
use super::{display, UI};
use alloc::vec::Vec;
use alloc::{format, string::ToString};

pub struct Page {
    pub title: &'static str,
    pub width: i32,
    pub height: i32,
    /// Where it opens, right and down from the main window's corner.
    pub offset: i32,
    pub save: i32,
    /// The Defaults button (0: the window has none).
    pub defaults: i32,
    pub close: i32,
    pub create: fn(HWND),
    /// Fills the controls from the ini, or with the defaults.
    pub fill: fn(HWND, bool),
    /// What the controls say, as Save would write it.
    pub values: fn(HWND) -> Vec<Value>,
    /// False (after a message box): a value is not allowed, nothing is saved.
    pub valid: fn(HWND) -> bool,
    /// The page's own buttons (their number), and 0 when the window comes to the front.
    pub extra: fn(HWND, i32),
    pub saved: &'static str,
}

pub const FIXES: usize = 0;
pub const CONTROLLER: usize = 1;
pub const FEATURES: usize = 2;
pub const CHEATS: usize = 3;
pub const DISPLAY: usize = 4;
pub static PAGES: [Page; 5] = [fixes::PAGE, controller::PAGE, features::PAGE, cheats::PAGE, display::PAGE];

const SAVE: i32 = 132;
const DEFAULTS: i32 = 133;
const CLOSE: i32 = 134;

fn buttons(w: HWND, y: i32, save: i32, defaults: i32, close: i32) {
    button(w, save, "&Save", 10, y, 100);
    button(w, defaults, "&Defaults", 120, y, 100);
    button(w, close, "Close", 230, y, 100);
}

fn flag(on: bool) -> &'static [u8] {
    if on { b"1" } else { b"0" }
}

/// A row with a number between two limits.
struct Number {
    key: Key,
    label: &'static str,
    def: i32,
    lo: i32,
    hi: i32,
}

fn fill_numbers(w: HWND, id0: i32, list: &[Number], defaults: bool) {
    for (i, n) in list.iter().enumerate() {
        let v = if defaults { n.def } else { UI.ini.int(&n.key, n.def) };
        set_text(w, id0 + i as i32, v.to_string().as_bytes());
    }
}

fn number_values(w: HWND, id0: i32, list: &'static [Number], out: &mut Vec<Value>) {
    for (i, n) in list.iter().enumerate() {
        out.push(value(&n.key, atoi(&text(w, id0 + i as i32, 16)).to_string().as_bytes()));
    }
}

fn numbers_valid(w: HWND, id0: i32, list: &[Number], also: fn(&Number, i32) -> bool) -> bool {
    for (i, n) in list.iter().enumerate() {
        let t = text(w, id0 + i as i32, 16);
        let v = atoi(&t);
        if t.is_empty() || v < n.lo || v > n.hi || !also(n, v) {
            warn(w, "A number is out of range; nothing was saved.", n.label);
            return false;
        }
    }
    true
}

/// The fixes that are off until ticked. All others are always on in this game (docs/rust-game-fixes.md).
mod fixes {
    use super::*;

    const W: i32 = 520;
    const ID0: i32 = 300;
    static ENABLED: Key = key!("Fixes", "Enabled");
    /// `true`: the game also wants [Fixes] Enabled to be on (exp_fix_opt_in).
    static LIST: [(Key, &str, bool); 4] = [
        (key!("Fixes", "BossHeight"), "Tall bosses: bar and clicks at full height", false),
        (key!("Fixes", "ClickRadius"), "Click radius not squared (closer clicks)", false),
        (key!("Fixes", "DamageDice"), "Damage dice 1 to die (off: as shipped)", true),
        (key!("Fixes", "ShadowSizes"), "Shadow sizes from shadows.tbl (trial)", true),
    ];

    pub const PAGE: Page = Page {
        title: "Summoner settings - Optional fixes",
        width: W,
        height: 200,
        offset: 40,
        save: 116,
        defaults: 0,
        close: 117,
        create,
        fill,
        values,
        valid: |_| true,
        extra: |_, _| {},
        saved: "Optional fixes saved. They apply the next time the game starts.",
    };

    fn create(w: HWND) {
        label(w, "All other fixes for bugs of the original game are always on in this version; the list is", 10, 10, W - 20);
        label(w, "in the documentation, \"Bug fixes in the 64-bit game\".", 10, 26, W - 20);
        label(w, "These four are off until you tick them. Read when the game starts.", 10, 50, W - 20);
        for (i, f) in LIST.iter().enumerate() {
            check_box(w, ID0 + i as i32, f.1, 10, 72 + i as i32 * 20, W - 20);
        }
        button(w, 116, "&Save", 10, 162, 100);
        button(w, 117, "Close", 120, 162, 100);
    }

    /// Ticked = the game does it: with [Fixes] Enabled=0, an old switch for all fixes, two of the four stay off.
    fn fill(w: HWND, _: bool) {
        let enabled = UI.ini.int(&ENABLED, 1) != 0;
        for (i, f) in LIST.iter().enumerate() {
            set_checked(w, ID0 + i as i32, UI.ini.int(&f.0, 0) != 0 && (enabled || !f.2));
        }
    }

    fn values(w: HWND) -> Vec<Value> {
        let on = |i: usize| checked(w, ID0 + i as i32);
        // Ticking one of those two under Enabled=0 must turn it on, and then the other's line must say what the window shows. Else the old
        // switch stays as it is.
        let enabled = UI.ini.int(&ENABLED, 1) != 0;
        let turn_on = !enabled && LIST.iter().enumerate().any(|(i, f)| f.2 && on(i));
        let group = |gated: bool| (gated && turn_on) as u8;
        let mut v: Vec<Value> = LIST.iter().enumerate().map(|(i, f)| Value { group: group(f.2), ..value(&f.0, flag(on(i))) }).collect();
        v.push(Value { group: group(true), ..value(&ENABLED, flag(enabled || turn_on)) });
        v
    }
}

mod controller {
    use super::*;

    const COL: i32 = 380;
    const W: i32 = 2 * COL + 20;
    const MAP_Y: i32 = 132;
    const ROWS: i32 = 10;
    const ENABLED_ID: i32 = 121;
    const NUM0: i32 = 400;
    const MAP0: i32 = 420;

    static ENABLED: Key = key!("Controller", "Enabled");
    static NUMBERS: [Number; 4] = [
        Number { key: key!("Controller", "DeadZone"), label: "Left stick dead zone (of 32767):", def: 7849, lo: 0, hi: 30000 },
        Number { key: key!("Controller", "CursorSpeed"), label: "Cursor speed (game px/s):", def: 800, lo: 50, hi: 5000 },
        Number { key: key!("Controller", "CameraThreshold"), label: "Right stick camera push (of 32767):", def: 16000, lo: 1000, hi: 32000 },
        Number { key: key!("Controller", "TriggerThreshold"), label: "Trigger press (of 255):", def: 30, lo: 1, hi: 254 },
    ];
    /// The inputs, the default key of each (host_keys/controller.rs) and what it does.
    static INPUTS: [(Key, &str, &str); 20] = [
        (key!("Controller", "A"), "MouseLeft", "move / attack / talk"),
        (key!("Controller", "B"), "MouseRight", "chain attack"),
        (key!("Controller", "X"), "X", "interact with the nearest object"),
        (key!("Controller", "Y"), "I", "inventory"),
        (key!("Controller", "LB"), "Tab", "next party member (with LT: previous)"),
        (key!("Controller", "RB"), "H", "solo mode on/off"),
        (key!("Controller", "LT"), "LShift", "Shift (with B: chain slot 1)"),
        (key!("Controller", "RT"), "Space", "pause"),
        (key!("Controller", "Start"), "Esc", "play menu"),
        (key!("Controller", "Back"), "M", "automap"),
        (key!("Controller", "DPadUp"), "1", "quick slot 1"),
        (key!("Controller", "DPadRight"), "2", "quick slot 2"),
        (key!("Controller", "DPadDown"), "3", "quick slot 3"),
        (key!("Controller", "DPadLeft"), "4", "quick slot 4"),
        (key!("Controller", "LS"), "C", "spells panel"),
        (key!("Controller", "RS"), "F12", "camera mode"),
        (key!("Controller", "CameraLeft"), "Left", "turn the camera (right stick)"),
        (key!("Controller", "CameraRight"), "Right", "turn the camera (right stick)"),
        (key!("Controller", "CameraUp"), "Up", "zoom in (right stick)"),
        (key!("Controller", "CameraDown"), "Down", "zoom out (right stick)"),
    ];

    pub const PAGE: Page = Page {
        title: "Summoner settings - Controller",
        width: W,
        height: MAP_Y + ROWS * 26 + 50,
        offset: 40,
        save: 122,
        defaults: 123,
        close: 124,
        create,
        fill,
        values,
        valid,
        extra: |_, _| {},
        saved: "Controller settings saved. They apply the next time the game starts.",
    };

    fn name(i: usize) -> &'static str {
        INPUTS[i].0.name.to_str().unwrap_or("")
    }

    fn create(w: HWND) {
        label(w, "An XInput (Xbox-style) controller drives the mouse and keys. Read when the game starts.", 10, 10, W - 20);
        label(w, "Keys are the game's own (key bindings do not change them). Xbox-style pads work; a PS5 DualSense does not.", 10, 26, W - 20);
        check_box(w, ENABLED_ID, "Use a controller", 10, 48, 200);
        for (i, n) in NUMBERS.iter().enumerate() {
            let (x, y) = (10 + (i as i32 % 2) * COL, 76 + (i as i32 / 2) * 26);
            label(w, n.label, x, y + 3, 200);
            edit(w, NUM0 + i as i32, x + 205, y, 60);
        }
        for (i, n) in INPUTS.iter().enumerate() {
            let (x, y) = (10 + (i as i32 / ROWS) * COL, MAP_Y + (i as i32 % ROWS) * 26);
            label(w, &format!("{} (default {}: {})", name(i), n.1, n.2), x + 95, y + 3, COL - 100);
            edit(w, MAP0 + i as i32, x, y, 90);
        }
        buttons(w, MAP_Y + ROWS * 26 + 10, 122, 123, 124);
    }

    fn fill(w: HWND, defaults: bool) {
        set_checked(w, ENABLED_ID, !defaults && UI.ini.int(&ENABLED, 0) != 0);
        fill_numbers(w, NUM0, &NUMBERS, defaults);
        for (i, n) in INPUTS.iter().enumerate() {
            let v = if defaults { n.1.as_bytes().to_vec() } else { UI.ini.str(&n.0, n.1, 32) };
            set_text(w, MAP0 + i as i32, &v);
        }
    }

    fn valid(w: HWND) -> bool {
        if !numbers_valid(w, NUM0, &NUMBERS, |_, _| true) {
            return false;
        }
        for i in 0..INPUTS.len() {
            let v = text(w, MAP0 + i as i32, 32);
            // the game reads keys and its three mouse buttons (codes to 0x102)
            if !is_none(&v) && !(0..0x103).contains(&key_code(&v)) {
                let v = alloc::string::String::from_utf8_lossy(&v);
                let m = format!("\"{v}\" for {} is not a game key, MouseLeft, MouseRight, MouseMiddle or none; nothing was saved.", name(i));
                warn(w, &m, PAGE.title);
                return false;
            }
        }
        true
    }

    fn values(w: HWND) -> Vec<Value> {
        let mut v = alloc::vec![value(&ENABLED, flag(checked(w, ENABLED_ID)))];
        number_values(w, NUM0, &NUMBERS, &mut v);
        for (i, n) in INPUTS.iter().enumerate() {
            let t = text(w, MAP0 + i as i32, 32);
            v.push(value(&n.0, if t.is_empty() { b"none" } else { &t }));
        }
        v
    }
}

/// [Experimental], and the script editor's two settings.
mod features {
    use super::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const W: i32 = 520;
    const NUM0: i32 = 460;

    static CHECKS: [(i32, Key, &str, bool); 5] = [
        (126, key!("Experimental", "Autosave"), "Autosave (autosave1.sav ..., never your own saves)", false),
        (127, key!("Experimental", "AutosaveOnLevelChange"), "Also autosave after entering a new level", true),
        (128, key!("Experimental", "VSync"), "VSync", false),
        (129, key!("Experimental", "HiResInterface"), "Upscaled interface images at their original size (OpenGL)", false),
        (130, key!("Experimental", "LevelReverb"), "Each level's own reverb (heard only with EAX sound)", false),
    ];
    static NUMBERS: [Number; 3] = [
        Number { key: key!("Experimental", "AutosaveMinutes"), label: "Minutes of play between autosaves (0 = level changes only):", def: 5, lo: 0, hi: 600 },
        Number { key: key!("Experimental", "AutosaveSlots"), label: "Rotating autosave files (1-10):", def: 3, lo: 1, hi: 10 },
        Number { key: key!("Experimental", "FrameRateCap"), label: "Frame-rate cap (30-240; 0 = the game's 120):", def: 0, lo: 0, hi: 240 },
    ];

    // ---- The script editor: [Editor] Enabled (0 or 1) and Key (a key name). The game's side: host_keys.rs. ----
    static EDITOR_ENABLED: Key = key!("Editor", "Enabled");
    static EDITOR_KEY: Key = key!("Editor", "Key");
    const EDITOR_ENABLED_ID: i32 = 500;
    const EDITOR_KEY_ID: i32 = 501;
    const EDITOR_UNDO_ID: i32 = 502;
    const EDITOR_KEY_DEFAULT: &str = "ScrollLock";
    const EDITOR_Y: i32 = 266;

    fn editor_create(w: HWND) {
        check_box(w, EDITOR_ENABLED_ID, "Script editor (Volition's level editor, opened with a key in play)", 10, EDITOR_Y, W - 20);
        label(w, "Key that opens and closes it (key name; applies at once):", 10, EDITOR_Y + 27, 400);
        edit(w, EDITOR_KEY_ID, 420, EDITOR_Y + 24, 80);
        label(w, "Its Save changes the game's level files. The game keeps copies of the old ones (data\\editor-backups).", 10, EDITOR_Y + 52, W - 20);
        button(w, EDITOR_UNDO_ID, "&Undo the script editor's changes...", 10, EDITOR_Y + 74, 230);
        editor_extra(w, 0);
    }
    fn editor_fill(w: HWND, defaults: bool) {
        set_checked(w, EDITOR_ENABLED_ID, !defaults && UI.ini.int(&EDITOR_ENABLED, 0) != 0);
        let k = if defaults { EDITOR_KEY_DEFAULT.as_bytes().to_vec() } else { UI.ini.str(&EDITOR_KEY, EDITOR_KEY_DEFAULT, 32) };
        set_text(w, EDITOR_KEY_ID, &k);
    }
    fn editor_valid(w: HWND) -> bool {
        let k = text(w, EDITOR_KEY_ID, 32);
        let bad = if is_none(&k) { checked(w, EDITOR_ENABLED_ID) } else { !(1..0x100).contains(&key_code(&k)) };
        if bad {
            warn(w, "The script editor needs a key: type a key name, for example ScrollLock. Nothing was saved.", PAGE.title);
        }
        !bad
    }
    fn editor_values(w: HWND, v: &mut Vec<Value>) {
        v.push(value(&EDITOR_ENABLED, flag(checked(w, EDITOR_ENABLED_ID))));
        v.push(value(&EDITOR_KEY, &text(w, EDITOR_KEY_ID, 32)));
    }
    /// The undo button: grey when there is nothing to undo. Works on the files at once, not with Save.
    fn editor_extra(w: HWND, id: i32) {
        let n = undo::count();
        if id == EDITOR_UNDO_ID && n > 0 {
            let ask = format!(
                "Undo the script editor's changes to {n} file{} of the game?\n\n\
                 Nothing is deleted: the editor's files are moved to a new folder in data\\editor-backups, and the files from before the editor are put back.\n\n\
                 If the game is running, close the editor first. A level that is open keeps the changes until it is loaded again.",
                if n == 1 { "" } else { "s" }
            );
            if message(w, &ask, PAGE.title, MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONQUESTION) == IDOK {
                let (ok, mut said) = undo::undo();
                let used = if ok { Vec::new() } else { undo::in_use() };
                if !used.is_empty() {
                    said += &format!("\n\nNot moved:\n{}", used.join("\n"));
                }
                message(w, &said, PAGE.title, MB_OK | if ok { MB_ICONINFORMATION } else { MB_ICONWARNING });
            }
        } else if id != 0 {
            return;
        }
        unsafe { EnableWindow(item(w, EDITOR_UNDO_ID), (undo::count() > 0) as i32) };
    }

    /// editor_backup.rs, for this exe's folder. It needs nothing of the game.
    mod undo {
        use super::super::super::{folder, ini::z};
        use alloc::{string::String, vec::Vec};
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, GENERIC_READ, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::Storage::FileSystem::{CreateFileA, GetFileSize, ReadFile, DELETE, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};

        #[cfg(not(test))]
        extern "C" {
            fn rs_editor_backup_count(game_dir: *const u8) -> i32;
            fn rs_editor_backup_undo(game_dir: *const u8, text: *mut u8, size: i32) -> i32;
        }
        // editor_backup.rs has the two functions in the exe only
        #[cfg(test)]
        unsafe fn rs_editor_backup_count(_: *const u8) -> i32 {
            0
        }
        #[cfg(test)]
        unsafe fn rs_editor_backup_undo(_: *const u8, _: *mut u8, _: i32) -> i32 {
            0
        }

        pub fn count() -> i32 {
            unsafe { rs_editor_backup_count(z(&folder()).as_ptr()) }
        }
        /// Whether all went well, and the sentence that says what was done.
        pub fn undo() -> (bool, String) {
            let mut t = alloc::vec![0u8; 512];
            let r = unsafe { rs_editor_backup_undo(z(&folder()).as_ptr(), t.as_mut_ptr(), 512) };
            t.truncate(t.iter().position(|&c| c == 0).unwrap_or(0));
            (r == 0, String::from_utf8_lossy(&t).into_owned())
        }
        /// The editor's files (the first word of each line of its list) that cannot be moved now.
        pub fn in_use() -> Vec<String> {
            let list = read(b"data\\editor-backups\\editor-files.txt");
            let names = list.split(|&c| c == b'\n').filter(|l| !l.starts_with(b";")).filter_map(|l| l.iter().position(|&c| c == b'\t').map(|i| &l[..i]));
            names.filter(|n| locked(n)).map(|n| String::from_utf8_lossy(n).into_owned()).collect()
        }
        fn read(name: &[u8]) -> Vec<u8> {
            unsafe {
                let h = CreateFileA(z(&[&folder(), name].concat()).as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, core::ptr::null(),
                                    OPEN_EXISTING, 0, core::ptr::null_mut());
                if h == INVALID_HANDLE_VALUE {
                    return Vec::new();
                }
                let mut b = alloc::vec![0u8; GetFileSize(h, core::ptr::null_mut()) as usize];
                let mut n = 0;
                ReadFile(h, b.as_mut_ptr(), b.len() as u32, &mut n, core::ptr::null_mut());
                CloseHandle(h);
                b.truncate(n as usize);
                b
            }
        }
        fn locked(name: &[u8]) -> bool {
            unsafe {
                let h = CreateFileA(z(&[&folder(), name].concat()).as_ptr(), DELETE, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, core::ptr::null(),
                                    OPEN_EXISTING, 0, core::ptr::null_mut());
                if h == INVALID_HANDLE_VALUE {
                    return matches!(GetLastError(), ERROR_SHARING_VIOLATION | ERROR_ACCESS_DENIED);
                }
                CloseHandle(h);
                false
            }
        }
    }
    // ---- end of the script editor's part ----

    pub const PAGE: Page = Page {
        title: "Summoner settings - Features",
        width: W,
        height: EDITOR_Y + 160,
        offset: 60,
        save: SAVE,
        defaults: DEFAULTS,
        close: CLOSE,
        create,
        fill,
        values,
        valid,
        extra: editor_extra,
        saved: "Features saved. They apply the next time the game starts, the script editor at once.",
    };

    fn create(w: HWND) {
        label(w, "Read when the game starts. Every feature is off by default.", 10, 10, W - 20);
        for (i, c) in CHECKS.iter().enumerate() {
            check_box(w, c.0, c.2, 10, 36 + i as i32 * 24, W - 20);
        }
        for (i, n) in NUMBERS.iter().enumerate() {
            let y = 166 + i as i32 * 28;
            label(w, n.label, 10, y + 3, 400);
            edit(w, NUM0 + i as i32, 420, y, 60);
        }
        editor_create(w);
        buttons(w, EDITOR_Y + 122, SAVE, DEFAULTS, CLOSE);
    }

    fn fill(w: HWND, defaults: bool) {
        for c in &CHECKS {
            set_checked(w, c.0, if defaults { c.3 } else { UI.ini.int(&c.1, c.3 as i32) != 0 });
        }
        fill_numbers(w, NUM0, &NUMBERS, defaults);
        editor_fill(w, defaults);
    }

    fn valid(w: HWND) -> bool {
        // the frame-rate cap is 0, or 30-240 (the only number whose range ends there)
        numbers_valid(w, NUM0, &NUMBERS, |n, v| n.hi != 240 || v == 0 || v >= 30) && editor_valid(w)
    }

    fn values(w: HWND) -> Vec<Value> {
        let mut v: Vec<Value> = CHECKS.iter().map(|c| value(&c.1, flag(checked(w, c.0)))).collect();
        number_values(w, NUM0, &NUMBERS, &mut v);
        editor_values(w, &mut v);
        v
    }
}

mod cheats {
    use super::*;

    const W: i32 = 560;
    const ID0: i32 = 480;
    static FIELDS: [(Key, &str, &str); 5] = [
        (key!("Cheats", "XpMultiplier"), "Experience multiplier (0.1-100; 1 = off; at game start):", "1"),
        (key!("Cheats", "GoldKey"), "Key that adds gold in play (key name, e.g. F7; empty = none):", ""),
        (key!("Cheats", "GoldAmount"), "Gold per press (1-1000000):", "1000"),
        (key!("Cheats", "SkillPointKey"), "Key that adds skill points to the selected hero (e.g. F8):", ""),
        (key!("Cheats", "SkillPointAmount"), "Skill points per press (1-100):", "1"),
    ];

    pub const PAGE: Page = Page {
        title: "Summoner settings - Cheats",
        width: W,
        height: 60 + 5 * 28 + 50,
        offset: 80,
        save: SAVE,
        defaults: DEFAULTS,
        close: CLOSE,
        create,
        fill,
        values,
        valid,
        extra: |_, _| {},
        saved: "Cheats saved. The keys apply at once; the experience multiplier at the next game start.",
    };

    fn create(w: HWND) {
        label(w, "Off by default; they change how the game plays. Keys work in play only and show a", 10, 10, W - 20);
        label(w, "message at the top of the screen.", 10, 26, W - 20);
        for (i, f) in FIELDS.iter().enumerate() {
            let y = 52 + i as i32 * 28;
            label(w, f.1, 10, y + 3, 420);
            edit(w, ID0 + i as i32, 440, y, 100);
        }
        buttons(w, 200, SAVE, DEFAULTS, CLOSE);
    }

    fn fill(w: HWND, defaults: bool) {
        for (i, f) in FIELDS.iter().enumerate() {
            let v = if defaults { f.2.as_bytes().to_vec() } else { UI.ini.str(&f.0, f.2, 32) };
            set_text(w, ID0 + i as i32, &v);
        }
    }

    fn valid(w: HWND) -> bool {
        let t = |i: i32| text(w, ID0 + i, 32);
        let key = |i: i32| is_none(&t(i)) || (1..0x100).contains(&key_code(&t(i)));
        let ok = [(0.1..=100.0).contains(&atof(&t(0))), key(1), (1..=1000000).contains(&atoi(&t(2))), key(3), (1..=100).contains(&atoi(&t(4)))];
        match ok.iter().position(|&o| !o) {
            Some(i) => {
                warn(w, "A value is out of range or not a key name; nothing was saved.", FIELDS[i].1);
                false
            }
            None => true,
        }
    }

    fn values(w: HWND) -> Vec<Value> {
        FIELDS.iter().enumerate().map(|(i, f)| value(&f.0, &text(w, ID0 + i as i32, 32))).collect()
    }
}
