//! Round 20 (2026-12-26, notes/r20-editor.md): where the script editor's Save puts its files, and the player's choice of it. Not in the original,
//! which writes into the game's folder. `[Editor] Extras=0`: no choice, always the game's folder.
//!
//! The Save window says the place in a line of its own, with a button that opens the list of places: the game's folder, each mod, a new mod.
//! Without a choice it is the game's folder, or the running mod that the open files come from. All files of one Save go to one place
//! (`editor_backup::output_path`).

use crate::editor_backup::Place;
use alloc::{format, string::String};

/// Names of mods can have 40 letters, the windows less room.
pub fn short(name: &str, n: usize) -> String {
    if name.chars().count() > n { name.chars().take(n - 2).chain("..".chars()).collect() } else { name.into() }
}

/// The place without a choice: the running mod that has the first of the Save's files that any has, and that file. (file, its running mod)
pub fn suggest(files: &[(String, Option<String>)]) -> (Place, Option<String>) {
    match files.iter().find_map(|(f, m)| m.as_ref().map(|m| (f, m))) {
        Some((f, m)) => (Place::Mod(m.clone()), Some(f.clone())),
        None => (Place::Game, None),
    }
}

/// How the running game stands to a mod.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Standing {
    Running,
    /// Turned on, but this game started without it.
    NextStart,
    Off,
}
pub fn standing(folder: &str, running: &[&str], enabled: bool, active: &[String]) -> Standing {
    if running.iter().any(|r| r.eq_ignore_ascii_case(folder)) {
        Standing::Running
    } else if enabled && active.iter().any(|a| a.eq_ignore_ascii_case(folder)) {
        Standing::NextStart
    } else {
        Standing::Off
    }
}

/// The Save window's line; 27 letters have room beside the button.
pub fn line(place: &Place) -> String {
    match place {
        Place::Game => "the game's folder".into(),
        Place::Mod(m) => format!("the mod {}", short(m, 19)),
        Place::New(m) => format!("a new mod, {}", short(m, 16)),
    }
}
/// The small line below it. `file`: the open file that made the suggestion; `hidden_by`: the running mod whose file the game would go on using.
pub fn remark(place: &Place, file: Option<&str>, standing: Standing, hidden_by: Option<&str>) -> String {
    match (place, file, hidden_by, standing) {
        (_, Some(f), ..) => format!("Suggested: {} comes from this mod.", short(f, 24)),
        (_, None, Some(m), _) => format!("The mod {} wins: you will not see the change.", short(m, 24)),
        (Place::New(_), ..) => "Made by this Save. It must be turned on after it.".into(),
        (Place::Mod(_), _, _, Standing::Off) => "This mod is off: it must be turned on after the Save.".into(),
        (Place::Mod(_), _, _, Standing::NextStart) => "This mod works from the next start of the game.".into(),
        _ => String::new(),
    }
}

/// What to say after a Save.
#[derive(Clone, PartialEq, Debug)]
pub enum After {
    Nothing,
    Say(String),
    /// Yes turns the mod on.
    TurnOn(String),
}
/// `hidden`: one of the files with the running mod that has it too and wins; `others`: mods that the main switch would turn on along with this one.
pub fn after(place: &Place, standing: Standing, hidden: Option<(&str, &str)>, others: usize) -> After {
    match (place, standing, hidden) {
        (Place::Game, _, None) | (Place::Mod(_), Standing::Running, None) => After::Nothing,
        (Place::Game, _, Some((f, m))) => After::Say(format!("Saved, but you will not see it: the mod \"{}\" has a {f} of its own, which comes before the game's folder.", short(m, 24))),
        (Place::Mod(_), Standing::Running, Some((f, m))) => {
            After::Say(format!("Saved, but you will not see it: the mod \"{}\" has a {f} too and comes later in the list. The page Mods in the settings changes the order.", short(m, 24)))
        }
        (Place::Mod(p) | Place::New(p), Standing::NextStart, _) => After::Say(format!("Saved. The mod \"{}\" is turned on, but this game runs without it: you will see the change after the next start.", short(p, 24))),
        (Place::Mod(p) | Place::New(p), ..) => {
            let more = match others {
                0 => String::new(),
                1 => " One more mod in your list goes on with it.".into(),
                n => format!(" {n} more mods in your list go on with it."),
            };
            After::TurnOn(format!("Saved. The mod \"{}\" is off, so the game does not use it. Turn it on? It works from the next start of the game.{more}", short(p, 24)))
        }
    }
}

/// The question before a Save that would replace a script which the open one was not made from.
pub fn replaces(place: &Place, has_it: bool, source: &Place, mods: bool, file: &str) -> Option<String> {
    let copy = "A copy of the old one is kept.";
    match place {
        _ if !has_it || place == source => None,
        Place::Mod(m) => Some(format!("The mod \"{}\" has a {file} already, and the open script is not from it. Replace it? {copy}", short(m, 24))),
        Place::Game if mods => Some(format!("The game's folder has a {file} already, and the open script is not from it. Replace it? {copy}")),
        _ => None,
    }
}

/// Whether a table must be written too although nothing in it changed since the last Save, so that the script never comes without it: its last Save
/// went to another place, or it comes with the script from a mod that is not the place.
pub fn table_due(place: &Place, saved_to: Option<&Place>, table_from: Option<&str>, script_from: Option<&str>) -> bool {
    match (saved_to, table_from, script_from) {
        (Some(s), ..) => s != place,
        (None, Some(t), Some(s)) if t == s => !matches!(place, Place::Mod(m) if m.eq_ignore_ascii_case(t)),
        _ => false,
    }
}

/// The list's line for a mod.
pub fn row(folder: &str, name: &str, on: bool, fault: Option<&str>) -> String {
    let mut s: String = folder.into();
    if !name.eq_ignore_ascii_case(folder) {
        s += &format!("  \"{name}\"");
    }
    match (fault, on) {
        (Some(f), _) => format!("{s} - cannot be used: {f}"),
        (None, true) => s + "  (on)",
        (None, false) => s + "  (off)",
    }
}
/// Why a new mod cannot have this name; the folders that are there.
pub fn new_name_fault(name: &str, folders: &[String]) -> Option<String> {
    if name.is_empty() {
        Some("Type a name for the new mod.".into())
    } else if !crate::mods::names::folder_ok(name.as_bytes()) {
        Some("This name does not work for a folder. It may have letters, digits, spaces and _ - . ( ) ' , !, at most 40.".into())
    } else if folders.iter().any(|f| f.eq_ignore_ascii_case(name)) {
        Some("There is a mod of this name already. Choose it in the list, or type another name.".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor_levels as eu;

    fn m(s: &str) -> Place {
        Place::Mod(s.into())
    }
    #[test]
    fn the_suggestion() {
        let f = |n: &str, o: Option<&str>| (String::from(n), o.map(String::from));
        assert_eq!(suggest(&[f("a", None), f("b", None)]), (Place::Game, None));
        assert_eq!(suggest(&[f("a", Some("A")), f("b", Some("B"))]), (m("A"), Some("a".into())));
        assert_eq!(suggest(&[f("a", None), f("b", Some("B"))]), (m("B"), Some("b".into())));
    }
    #[test]
    fn how_a_mod_stands() {
        let a = [String::from("One"), "Two".into()];
        assert_eq!(standing("one", &["One"], true, &a), Standing::Running);
        assert_eq!(standing("one", &["One"], false, &[]), Standing::Running, "turned off since: it runs until the next start");
        assert_eq!(standing("TWO", &["One"], true, &a), Standing::NextStart);
        assert_eq!(standing("Two", &[], false, &a), Standing::Off, "the main switch is off");
        assert_eq!(standing("Three", &["One"], true, &a), Standing::Off);
    }
    #[test]
    fn what_is_said() {
        use Standing::*;
        assert_eq!(after(&Place::Game, Off, None, 0), After::Nothing);
        assert_eq!(after(&m("A"), Running, None, 0), After::Nothing);
        assert!(matches!(after(&Place::Game, Off, Some(("x.tbl", "B")), 0), After::Say(t) if t.contains("\"B\" has a x.tbl")));
        assert!(matches!(after(&m("A"), Running, Some(("x.tbl", "B")), 0), After::Say(t) if t.contains("later")));
        assert!(matches!(after(&m("A"), NextStart, Some(("x.tbl", "B")), 0), After::Say(t) if t.contains("next start")));
        assert!(matches!(after(&m("A"), Off, None, 0), After::TurnOn(t) if t.ends_with("start of the game.")));
        assert!(matches!(after(&m("A"), Off, None, 3), After::TurnOn(t) if t.contains("3 more mods")));
        // ten lines of the dialog; the longest names
        let (long, file) = ("M".repeat(40), "f".repeat(32));
        for place in [Place::Game, m(&long)] {
            for s in [Running, NextStart, Off] {
                for h in [None, Some((&file[..], &long[..]))] {
                    if let After::Say(t) | After::TurnOn(t) = after(&place, s, h, 99) {
                        assert!(t.len() <= eu::DIALOG_MAX, "{} {t}", t.len());
                    }
                }
            }
            assert!(replaces(&place, true, &m("other"), true, &file).unwrap().len() <= eu::DIALOG_MAX);
            assert!(line(&place).len() <= 39);
        }
        assert!(remark(&Place::Game, None, Off, Some(&long)).len() <= 70 && remark(&m("A"), Some(&file), Running, None).len() <= 75);
        assert_eq!(remark(&Place::Game, None, Off, None), "");
    }
    #[test]
    fn a_strange_file_is_not_replaced_silently() {
        assert!(replaces(&m("A"), true, &Place::Game, true, "x").is_some());
        assert!(replaces(&m("A"), true, &m("A"), true, "x").is_none() && replaces(&m("A"), false, &Place::Game, true, "x").is_none());
        assert!(replaces(&Place::Game, true, &m("A"), true, "x").is_some());
        assert!(replaces(&Place::Game, true, &m("A"), false, "x").is_none(), "without mods all is as it was");
    }
    #[test]
    fn the_tables_go_with_the_script() {
        assert!(!table_due(&Place::Game, None, None, None) && !table_due(&Place::Game, Some(&Place::Game), None, None));
        assert!(table_due(&m("A"), Some(&Place::Game), None, None) && !table_due(&m("A"), Some(&m("A")), None, None));
        assert!(table_due(&m("B"), None, Some("A"), Some("A")) && table_due(&Place::Game, None, Some("A"), Some("A")));
        assert!(!table_due(&m("A"), None, Some("A"), Some("A")) && !table_due(&m("B"), None, Some("A"), None), "another mod's table is not the script's");
    }
    #[test]
    fn rows_and_names() {
        assert_eq!(row("A", "a", true, None), "A  (on)");
        assert_eq!(row("A", "Big Swords", false, None), "A  \"Big Swords\"  (off)");
        assert_eq!(row("A", "A", true, Some("It is empty.")), "A - cannot be used: It is empty.");
        let have = [String::from("Mine")];
        assert!(new_name_fault("New one", &have).is_none());
        for n in ["", "mine", "a/b", "nul", "x ", &"x".repeat(41)] {
            assert!(new_name_fault(n, &have).is_some(), "{n}");
        }
    }
}

#[cfg(not(test))]
pub use game::*;
#[cfg(not(test))]
#[allow(static_mut_refs, clashing_extern_declarations)] // (the declarations are checked by tools/extern-check.mjs)
mod game {
    use super::*;
    use alloc::vec::Vec;
    use crate::editor_backup::{self as eb, game::game_root};
    use crate::editor_shared as es;
    use crate::editor_undo as eu;
    use crate::editor_world as ew;
    use crate::mods::{game as mods, Shelf};
    use alloc::ffi::CString;
    use core::ffi::{c_char, c_void, CStr};
    use core::ptr::addr_of_mut;

    type P = *mut u8;
    type Cb = unsafe extern "C" fn(i32, i32) -> bool;
    extern "C" {
        static mut font_small: i32;
        static mut ui_key: i32;
        static mut level_info: u8;
        static mut script_editor_save_window: u8;
        static mut script_editor_save_level_radio: u8;
        static mut script_editor_save_filename_inputbox: u8;
        static mut script_ambients_dirty: bool;
        static mut script_level_items_dirty: bool;
        #[link_name = "rs_ctor_ui_window"] fn ui_window_ctor(w: P);
        #[link_name = "rs_ctor_ui_button"] fn ui_button_ctor(b: P);
        #[link_name = "rs_ctor_ui_listbox"] fn ui_listbox_ctor(b: P);
        #[link_name = "rs_ctor_ui_static"] fn ui_static_ctor(s: P);
        #[link_name = "rs_ctor_ui_inputbox"] fn ui_inputbox_ctor(s: P);
        #[link_name = "rs_ui_window_init"] fn ui_window_init(this: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32);
        #[link_name = "rs_ui_gadget_static_create"] fn ui_static_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool);
        #[link_name = "rs_ui_gadget_static_set_text"] fn ui_static_set_text(this: P, text: *const c_char);
        #[link_name = "rs_ui_widgets_ib_create"] fn ui_inputbox_create(this: *mut c_void, w: *mut c_void, x: i32, y: i32, wd: i32, h: i32, id: i32, flags: i32, owned: bool);
        #[link_name = "rs_ui_widgets_ib_set_valid_chars"] fn ib_set_valid_chars(b: *mut c_void, chars: *const c_char) -> i32;
        #[link_name = "rs_ui_widgets_ib_get_text"] fn ib_get_text(b: *mut c_void) -> *const c_char;
        #[link_name = "rs_ui_widgets_ib_set_text"] fn ib_set_text(b: *mut c_void, s: *const c_char) -> i32;
        #[link_name = "rs_ui_widgets_cb_is_checked"] fn cb_is_checked(b: *mut c_void) -> bool;
        #[link_name = "rs_ui_widgets_el_set_disabled"] fn el_set_disabled(this: P, disabled: bool);
        #[link_name = "rs_ui_widgets_el_set_enabled"] fn el_set_enabled(this: P, enabled: bool);
        #[link_name = "rs_ui_widgets_el_set_size"] fn el_set_size(this: *mut c_void, w: i32, h: i32);
        #[link_name = "rs_ui_widgets_el_is_disabled"] fn el_is_disabled(this: *mut c_void) -> bool;
    }
    const UI_CALLBACK: usize = 0x260;
    const UI_ID: usize = 0x124;
    const KEY_ENTER: i32 = 0x1c;
    const KEY_ESC: i32 = 1;
    /// The list's rows: the game's folder, a new mod, then the mods.
    const ROW_GAME: usize = 0;
    const ROW_NEW: usize = 1;
    const IB_FONT: usize = 1460;
    const IB_MAXLEN: usize = 1472;
    const UIS_FONT: usize = 0x3c0;

    macro_rules! g {
        ($s:ident) => { addr_of_mut!($s) as P };
    }
    unsafe fn rd<T: Copy>(p: P, off: usize) -> T {
        (p.wrapping_add(off) as *const T).read_unaligned()
    }
    unsafe fn wr<T>(p: P, off: usize, v: T) {
        (p.wrapping_add(off) as *mut T).write_unaligned(v)
    }
    fn cs(s: &str) -> CString {
        CString::new(s.chars().map(|c| c as u8).collect::<Vec<u8>>()).unwrap_or_default()
    }
    unsafe fn text(p: *const c_char) -> String {
        CStr::from_ptr(p).to_bytes().iter().map(|&c| c as char).collect()
    }

    #[repr(C, align(16))]
    struct Store<const N: usize>([u8; N]);
    static mut WINDOW: Store<0x568> = Store([0; 0x568]);
    static mut LIST: Store<0x390> = Store([0; 0x390]);
    static mut NAME: Store<0x800> = Store([0; 0x800]);
    static mut NAME_LABEL: Store<0x900> = Store([0; 0x900]);
    static mut CHOOSE: Store<0x498> = Store([0; 0x498]);
    static mut CANCEL: Store<0x498> = Store([0; 0x498]);
    /// In the Save window.
    static mut LABEL: Store<0x900> = Store([0; 0x900]);
    static mut INTO: Store<0x900> = Store([0; 0x900]);
    static mut REMARK: Store<0x900> = Store([0; 0x900]);
    static mut CHANGE: Store<0x498> = Store([0; 0x498]);
    static mut CREATED: bool = false;
    static mut SHOWN: Option<(String, String)> = None;

    /// What the player chose; it holds until they choose again or the game ends.
    static mut CHOICE: Option<Place> = None;
    /// Where this level's last Saves put the script and the cutscene script (with its name), the level's table and level_items.tbl.
    static mut SCRIPT_TO: [Option<(String, Place)>; 2] = [None, None];
    static mut TABLE_TO: [Option<Place>; 2] = [None, None];
    /// The level's script those belong to.
    static mut LEVEL: String = String::new();
    /// The mod with the last Save of the level's or the cutscene script that the running game does not read.
    static mut UNSEEN: [Option<String>; 2] = [None, None];
    static mut CONFIRMED: bool = false;
    static mut FOLDERS: Vec<(String, Option<String>)> = Vec::new();

    fn shelf() -> Shelf {
        Shelf::of_game()
    }
    fn owner(file: &str) -> Option<String> {
        mods::owner_of(&cs(file)).map(String::from)
    }
    unsafe fn is_level() -> bool {
        cb_is_checked(g!(script_editor_save_level_radio).cast())
    }
    unsafe fn filename() -> String {
        text(ib_get_text(g!(script_editor_save_filename_inputbox).cast()))
    }
    unsafe fn table_name() -> String {
        format!("{}.tbl", text(g!(level_info).cast()))
    }

    /// A level's script is read: into the memory comes what the game reads.
    pub unsafe fn level_read() {
        let name = text(g!(level_info).wrapping_add(crate::editor_files::LV_SCRIPT_NAME).cast());
        SCRIPT_TO[0] = None;
        UNSEEN[0] = None;
        if name != LEVEL {
            // the editor's Load does not read the ambient sounds again
            TABLE_TO = [None, None];
            LEVEL = name;
        }
    }
    pub unsafe fn cutscene_read() {
        SCRIPT_TO[1] = None;
        UNSEEN[1] = None;
    }
    /// The files of the next Save, the script first. Tables only when they changed.
    unsafe fn files(level: bool) -> Vec<String> {
        let mut v = Vec::from([filename()]);
        if level && script_ambients_dirty {
            v.push(table_name());
        }
        if level && script_level_items_dirty {
            v.push("level_items.tbl".into());
        }
        v
    }
    /// The place of the next Save, and the open file that suggested it.
    unsafe fn place_now(level: bool) -> (Place, Option<String>) {
        if !eu::on() {
            return (Place::Game, None);
        }
        if let Some(c) = &CHOICE {
            return (c.clone(), None);
        }
        // after a Save of this script the next one goes there too
        let name = filename();
        if let Some((n, p)) = &SCRIPT_TO[!level as usize] {
            if *n == name {
                return (p.clone(), None);
            }
        }
        suggest(&files(level).into_iter().map(|f| { let o = owner(&f); (f, o) }).collect::<Vec<_>>())
    }
    pub unsafe fn place() -> Place {
        place_now(is_level()).0
    }
    /// Where the open script comes from: the last Save's place, or what the game read.
    unsafe fn source(level: bool, name: &str) -> Place {
        match &SCRIPT_TO[!level as usize] {
            Some((n, p)) if n == name => p.clone(),
            _ => owner(name).map_or(Place::Game, Place::Mod),
        }
    }
    /// The level's table (0) or level_items.tbl (1) goes into this Save although it has no change (`table_due`).
    pub unsafe fn takes_table(items: bool) -> bool {
        if !eu::on() {
            return false;
        }
        let t = if items { String::from("level_items.tbl") } else { table_name() };
        table_due(&place(), TABLE_TO[items as usize].as_ref(), owner(&t).as_deref(), owner(&filename()).as_deref())
    }

    unsafe fn standing_of(folder: &str) -> Standing {
        let run: Vec<&str> = mods::running().iter().map(|m| m.folder.as_str()).collect();
        let s = shelf();
        standing(folder, &run, s.enabled(), &s.active())
    }

    /// The first of these files that a running mod has too which comes after the place, and that mod.
    unsafe fn hidden_by(place: &Place, files: &[String]) -> Option<(String, String)> {
        let at = |m: &str| mods::running().iter().position(|r| r.folder.eq_ignore_ascii_case(m));
        let own = match place {
            Place::Game => None,
            Place::Mod(m) | Place::New(m) => Some(at(m)?), // a mod that does not run is another matter
        };
        files.iter().find_map(|f| owner(f).filter(|o| at(o) > own).map(|o| (f.clone(), o)))
    }

    /// Before a Save: true when a question stands on the screen. Its Yes saves.
    pub unsafe fn holds_save() -> bool {
        unsafe extern "C" fn yes(event: i32, _: i32) -> bool {
            if event == ew::UI_EVENT_PRESSED {
                CONFIRMED = true;
                crate::editor_files::save_pressed();
                CONFIRMED = false;
            }
            false
        }
        if !eu::on() || CONFIRMED {
            return false;
        }
        let (level, name) = (is_level(), filename());
        let place = place();
        let source = source(level, &name);
        if place == source {
            return false;
        }
        let has = eb::has_file(&game_root(), &place, b"data\\scripts", name.as_bytes());
        let Some(q) = replaces(&place, has, &source, mods::on(), &name) else { return false };
        eu::dialog("Save", &q, 3, Some(yes));
        true
    }
    static mut LAST: Option<(Place, bool, [bool; 2])> = None;
    /// The Save went well: `place` is where, `tables` which of the two it wrote. A running mod is read again.
    pub unsafe fn saved(place: &Place, level: bool, tables: [bool; 2]) {
        LAST = Some((place.clone(), level, tables));
        let name = filename();
        SCRIPT_TO[!level as usize] = Some((name, place.clone()));
        for i in [0, 1] {
            if tables[i] {
                TABLE_TO[i] = Some(place.clone());
            }
        }
        if let Place::Mod(m) = place {
            if matches!(CHOICE, Some(Place::New(_))) {
                CHOICE = Some(place.clone());
            }
            if standing_of(m) == Standing::Running {
                mods::reread();
            }
        }
    }
    /// After the status line of a good Save: the line for a mod, and what the player has to know.
    pub unsafe fn tell_last() {
        let Some((place, level, tables)) = LAST.take().filter(|_| eu::on()) else { return };
        let place = &place;
        let name = filename();
        let mut files = Vec::from([name.clone()]);
        if tables[0] {
            files.push(table_name());
        }
        if tables[1] {
            files.push("level_items.tbl".into());
        }
        let (folder, st) = match place {
            Place::Mod(m) | Place::New(m) => {
                es::script_editor_set_status(cs(&format!("Script \"{name}\" saved into the mod \"{}\".", short(m, 24))).as_ptr() as *mut c_char);
                (Some(m.as_str()), standing_of(m))
            }
            Place::Game => (None, Standing::Off),
        };
        let hidden = hidden_by(place, &files);
        let hidden = hidden.as_ref().map(|(f, o)| (f.as_str(), o.as_str()));
        UNSEEN[!level as usize] = match (place, st, hidden) {
            (Place::Game, _, None) | (Place::Mod(_), Standing::Running, None) => None,
            _ => Some(line(place)),
        };
        ASKED_FOR = folder.map(String::from);
        let s = shelf();
        let others = if s.enabled() { 0 } else { s.active().iter().filter(|a| folder.is_none_or(|m| !a.eq_ignore_ascii_case(m))).count() };
        match after(place, st, hidden, others) {
            After::Nothing => {}
            After::Say(t) => eu::dialog("Save", &t, 0, None),
            After::TurnOn(t) => eu::dialog("Save", &t, 3, Some(turn_on)),
        }
    }
    unsafe extern "C" fn turn_on(event: i32, _: i32) -> bool {
        if event == ew::UI_EVENT_PRESSED {
            if let Some(m) = &ASKED_FOR {
                let s = shelf();
                if let Err(why) = s.set_on(m, true).and_then(|_| s.enable(true)) {
                    eu::dialog("Save", &format!("The mod could not be turned on: {why}."), 0, None);
                }
            }
        }
        false
    }
    /// The mod of the question whether to turn it on.
    static mut ASKED_FOR: Option<String> = None;
    /// The question before the editor's Load takes away what the last Save put where the game does not read it.
    pub unsafe fn unseen(level: bool) -> Option<String> {
        UNSEEN[!level as usize].as_ref().map(|p| format!("The last Save went to {p}, and the running game does not read that: Load brings the older script back. Load it?"))
    }

    // ---- The Save window's lines and the list ----

    /// Each editor frame.
    pub unsafe fn frame() {
        if !CREATED || el_is_disabled(g!(script_editor_save_window).cast()) {
            return;
        }
        let level = is_level();
        let (place, file) = place_now(level);
        let st = match &place {
            Place::Mod(m) => cached_standing(m),
            _ => Standing::Off,
        };
        let by = hidden_by(&place, &files(level)).map(|h| h.1);
        let now = (line(&place), remark(&place, file.as_deref(), st, by.as_deref()));
        if SHOWN.as_ref() != Some(&now) {
            ui_static_set_text(g!(INTO), cs(&now.0).as_ptr());
            ui_static_set_text(g!(REMARK), cs(&now.1).as_ptr());
            SHOWN = Some(now);
        }
    }
    unsafe fn cached_standing(folder: &str) -> Standing {
        static mut LAST: Option<(String, Standing)> = None;
        if SHOWN.is_none() || LAST.as_ref().is_none_or(|l| l.0 != folder) {
            LAST = Some((folder.into(), standing_of(folder)));
        }
        LAST.as_ref().map_or(Standing::Off, |l| l.1)
    }
    /// The Save window opens: what it says is looked up anew.
    pub unsafe fn window_opens() {
        SHOWN = None;
    }
    unsafe extern "C" fn change_cb(event: i32, value: i32) -> bool {
        if value != rd::<i32>(g!(CHANGE), UI_ID) || event != ew::UI_EVENT_PRESSED {
            return false;
        }
        let now = place();
        let l = g!(LIST).cast();
        es::ui_listbox_clear(l);
        FOLDERS = Vec::new();
        let mut rows = Vec::from([String::from("The game's folder"), "A new mod, with the name below".into()]);
        for e in shelf().list() {
            rows.push(row(&e.folder, &e.info.name, e.on && shelf_enabled(), e.fault.as_deref()));
            FOLDERS.push((e.folder, e.fault));
        }
        for (i, r) in rows.iter().enumerate() {
            let e = es::ui_listbox_add_entry(l, cs(r).as_ptr() as *mut c_char, -1, 0, 0, 0);
            wr::<i32>(e.cast(), ew::ULE_DATA, i as i32);
            es::ui_listbox_entry_set_font(e, font_small);
        }
        let at = match &now {
            Place::Game => ROW_GAME,
            Place::New(_) => ROW_NEW,
            Place::Mod(m) => FOLDERS.iter().position(|f| f.0.eq_ignore_ascii_case(m)).map_or(ROW_GAME, |i| i + 2),
        };
        ib_set_text(g!(NAME).cast(), cs(if let Place::New(n) = &now { n } else { "" }).as_ptr());
        crate::listbox::rs_listbox_relayout_dirty(l);
        es::ui_listbox_select_by_data(l, at as i32, true);
        el_set_enabled(g!(WINDOW), true);
        crate::ui_gadget::rs_ui_gadget_set_focus(l.cast());
        true
    }
    fn shelf_enabled() -> bool {
        shelf().enabled()
    }
    unsafe fn choose() {
        let e = es::ui_listbox_get_selected(g!(LIST).cast());
        if e.is_null() {
            return;
        }
        let chosen = match rd::<i32>(e.cast(), ew::ULE_DATA) as usize {
            ROW_GAME => Ok(Place::Game),
            ROW_NEW => {
                let name = text(ib_get_text(g!(NAME).cast()));
                new_name_fault(&name, &FOLDERS.iter().map(|f| f.0.clone()).collect::<Vec<_>>()).map_or(Ok(Place::New(name)), Err)
            }
            i => match FOLDERS.get(i - 2) {
                Some((f, None)) => Ok(Place::Mod(f.clone())),
                // a mod of this editor's making that lost its files has a fault too, but can take new ones
                Some((f, Some(why))) => match shelf().place(f, "level_items.tbl") {
                    Ok(_) => Ok(Place::Mod(f.clone())),
                    Err(_) => Err(format!("This mod cannot be used: {}", short(why, 150))),
                },
                None => return,
            },
        };
        match chosen {
            Ok(p) => {
                CHOICE = Some(p);
                SHOWN = None;
                el_set_disabled(g!(WINDOW), true);
                crate::ui_gadget::rs_ui_gadget_set_focus(g!(CHANGE).cast());
            }
            Err(t) => eu::dialog("Save into", &t, 0, None),
        }
    }
    unsafe extern "C" fn list_cb(event: i32, _: i32) -> bool {
        if event != 0x19 {
            return false;
        }
        choose();
        true
    }
    unsafe extern "C" fn name_cb(event: i32, _: i32) -> bool {
        match event {
            0x14 if ui_key == KEY_ENTER => choose(),
            0x15 => {
                es::ui_listbox_select_by_data(g!(LIST).cast(), ROW_NEW as i32, true);
            }
            _ => return event == 0x14,
        }
        true
    }
    unsafe extern "C" fn choose_cb(event: i32, value: i32) -> bool {
        if value != rd::<i32>(g!(CHOOSE), UI_ID) || event != ew::UI_EVENT_PRESSED {
            return false;
        }
        choose();
        true
    }
    unsafe extern "C" fn cancel_cb(event: i32, value: i32) -> bool {
        if value != rd::<i32>(g!(CANCEL), UI_ID) || event != ew::UI_EVENT_PRESSED {
            return false;
        }
        el_set_disabled(g!(WINDOW), true);
        true
    }
    unsafe fn label(s: P, w: P, x: i32, y: i32, width: i32, id: i32, t: &str) {
        ui_static_ctor(s);
        ui_static_create(s, w, x, y, width, 0x10, id, false);
        wr(s, UIS_FONT, font_small);
        ui_static_set_text(s, cs(t).as_ptr());
    }
    /// With the editor's windows: three lines more in the Save window, and the list.
    pub unsafe fn create_ui() {
        CREATED = true;
        SHOWN = None;
        let s = g!(script_editor_save_window);
        el_set_size(s.cast(), 0x17c, 0x8a);
        label(g!(LABEL), s, 0xa, 0x61, 0x4b, 20, "Save into:");
        label(g!(INTO), s, 0x5f, 0x61, 0xd6, 21, "");
        label(g!(REMARK), s, 0xa, 0x75, 0x168, 22, "");
        ui_button_ctor(g!(CHANGE));
        eu::small_button(g!(CHANGE), s, 0x13b, 0x61, 0x37, 23, c"Change", 0, change_cb);

        let w = g!(WINDOW);
        ui_window_ctor(w);
        ui_window_init(w, 0x5a, 0x50, 0x1cc, 0xf0, -99999, 0x22);
        el_set_disabled(w, true);
        let l = g!(LIST);
        ui_listbox_ctor(l);
        es::ui_listbox_create(l.cast(), w.cast(), 0xa, 0xa, 0x1a8, 0xb0, 0, 0, 1, 0x02, false); // not sorted: the game's folder first
        wr::<usize>(l, UI_CALLBACK, list_cb as Cb as usize);
        label(g!(NAME_LABEL), w, 0xa, 0xc2, 0x4b, 4, "New mod:");
        let i = g!(NAME);
        ui_inputbox_ctor(i);
        ui_inputbox_create(i.cast(), w.cast(), 0x5f, 0xc2, 0x153, 0x10, 5, 0, false);
        wr::<i32>(i, IB_MAXLEN, crate::mods::names::FOLDER_MAX as i32);
        wr(i, IB_FONT, font_small);
        ib_set_valid_chars(i.cast(), c"A-Za-z0-9 _.()',!-".as_ptr().cast());
        wr::<usize>(i, UI_CALLBACK, name_cb as Cb as usize);
        for (b, x, id, t, key, cb) in [(g!(CHOOSE), 0x14e, 2, c"Choose", KEY_ENTER, choose_cb as Cb), (g!(CANCEL), 0x18b, 3, c"Cancel", KEY_ESC, cancel_cb)] {
            ui_button_ctor(b);
            eu::small_button(b, w, x, 0xd8, 0x37, id, t, key, cb);
        }
    }
    pub unsafe fn close_ui() {
        if CREATED {
            CREATED = false;
            crate::ui_window::rs_ui_window_dtor(g!(WINDOW).cast());
        }
    }

    // ---- For the tests (the agent's `editor` command) ----

    /// `game`, `auto`, `mod NAME`, `new NAME`.
    pub unsafe fn command(w: &[&str]) -> String {
        match w.first().copied() {
            Some("game") => CHOICE = Some(Place::Game),
            Some("auto") => CHOICE = None,
            Some("mod") => CHOICE = Some(Place::Mod(w[1..].join(" "))),
            Some("new") => CHOICE = Some(Place::New(w[1..].join(" "))),
            _ => {}
        }
        SHOWN = None;
        let s = shelf();
        format!("editor place: {:?} choice {:?} scripts {:?} tables {:?} mods {} {:?} running {:?}", place_now(is_level()), CHOICE, SCRIPT_TO, TABLE_TO, s.enabled(), s.active(),
                mods::running().iter().map(|m| m.folder.as_str()).collect::<Vec<_>>())
    }
}
