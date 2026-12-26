//! Round 20 (2026-12-26, notes/r20-editor.md): the script editor's list of all levels, which opens one of them without playing there.
//! Not in the original. `[Editor] Extras=0`: no button, no list.
//!
//! A jump is what the agent's `level` command does, a new game that starts in the level: the running game ends in memory, and the files of the
//! player are left alone. Until a save is loaded or a new game starts, `visiting` refuses every save (the save screen, the quick save and the
//! autosave ask `savegame_location_allowed`; `savegame_write` itself writes nothing).

use alloc::{format, string::String};

/// Why a level of the list cannot be opened by itself.
pub fn obstacle(level: &str, script: &str, has_model: bool, has_script: bool) -> Option<&'static str> {
    let _ = level;
    if script.eq_ignore_ascii_case("Liangshan_m1") {
        // ls_liangshan_init hands "Serpent Rider#1" and "Phoenix Rider#1" on without a look (Observed 2026-12-26: a read through NULL)
        Some("the level's start needs two creatures that this script does not have, and the game would stop")
    } else if !has_model {
        Some("the level's model is not among the game's files")
    } else if script.is_empty() {
        Some("the game has no script for it, so there is nothing to edit")
    } else if !has_script {
        Some("its script is not among the game's files")
    } else {
        None
    }
}
/// The letters that a dialog of the editor shows for certain: ten lines, 390 points wide, or 550 for a longer text (`dialog_width`).
pub const DIALOG_MAX: usize = 235;
pub fn dialog_width(text: &str) -> i32 {
    if text.len() > 165 { 560 } else { 400 }
}
/// The line of the list.
pub fn row(title: &str, level: &str, script: &str, open_now: bool, obstacle: Option<&str>) -> String {
    let name = if script.is_empty() { level } else { script };
    let mut s = if title.is_empty() { String::from(name) } else { format!("{name}   {}", title.replace('#', ", ")) };
    if script.rsplit_once('_').is_some_and(|(_, v)| v.strip_prefix(['m', 'M']).is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))) {
        s += " (multiplayer)";
    }
    if open_now {
        s += " (open now)";
    }
    if let Some(o) = obstacle {
        s += &format!(" - cannot be opened: {o}");
    }
    s
}
/// The question before a jump; None: nothing would be lost.
pub fn question(unsaved: bool, visiting: bool) -> Option<&'static str> {
    match (unsaved, visiting) {
        (false, true) => None,
        (true, true) => Some("The changes in this level that are not saved will be lost. Open the other level?"),
        (false, false) => Some("This ends the running game: what you did since the last save is lost. No saving until you load a game or start a new one. Open the level?"),
        (true, false) => Some("The unsaved script changes will be lost. This also ends the running game: what you did since the last save is lost. No saving until you load a game or start a new one. Open the level?"),
    }
}

/// Whether the game that `game_change_level` starts is still the editor's: `asked`, or a level script's jump inside such a game.
pub fn still_visiting(asked: bool, visiting: bool, in_game: bool, loads_a_save: bool, battle: bool) -> bool {
    asked || (visiting && in_game && !loads_a_save && !battle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows() {
        assert_eq!(row("Masad", "masad", "masad_v2", false, None), "masad_v2   Masad");
        assert_eq!(row("Wolong#Night", "wolong", "wolong", false, None), "wolong   Wolong, Night");
        assert_eq!(row("", "test", "test", true, None), "test (open now)");
        assert_eq!(row("Lenele", "lenele1d", "lenele1d_m1", false, None), "lenele1d_m1   Lenele (multiplayer)");
        assert_eq!(row("", "x", "x_mask", false, None), "x_mask");
        let o = obstacle("endgame", "", true, false);
        assert_eq!(row("", "endgame", "", false, o), "endgame - cannot be opened: the game has no script for it, so there is nothing to edit");
        assert!(obstacle("Liangshan", "liangshan_m1", true, true).is_some() && obstacle("Liangshan", "Liangshan", true, true).is_none());
        assert!(obstacle("a", "a", false, true).is_some() && obstacle("a", "a", true, false).is_some() && obstacle("a", "a", true, true).is_none());
    }
    #[test]
    fn the_visit_ends_with_a_real_game() {
        assert!(still_visiting(true, false, true, false, false));
        assert!(still_visiting(false, true, true, false, false), "a script's jump");
        assert!(!still_visiting(false, true, true, true, false), "a save");
        assert!(!still_visiting(false, true, false, false, false), "a new game from the menu");
        assert!(!still_visiting(false, true, true, false, true), "a battle");
        assert!(!still_visiting(false, false, true, false, false));
    }
    #[test]
    fn nothing_lost_nothing_asked() {
        assert!(question(false, true).is_none());
        assert!(question(true, true).unwrap().contains("not saved") && question(true, false).unwrap().contains("unsaved"));
        for q in [question(true, true), question(true, false), question(false, false)] {
            assert!(q.unwrap().len() <= 190, "the dialog shows ten lines");
        }
        assert!(question(true, false).unwrap().contains("running game") && question(false, false).unwrap().contains("running game"));
    }
}

#[cfg(test)]
pub fn visiting() -> bool { false }
#[cfg(test)]
pub fn editing() -> bool { false }
#[cfg(test)]
pub fn story_rests() -> bool { false }
#[cfg(not(test))]
pub use game::*;
#[cfg(not(test))]
#[allow(static_mut_refs, clashing_extern_declarations)] // (the declarations are checked by tools/extern-check.mjs)
mod game {
    use super::*;
    use crate::editor_shared as es;
    use crate::editor_undo as eu;
    use crate::editor_world as ew;
    use crate::ls_common::defs as ls;
    use alloc::{ffi::CString, vec::Vec};
    use core::ffi::{c_char, c_void, CStr};
    use core::ptr::addr_of_mut;

    type P = *mut u8;
    extern "C" {
        static mut game_flags: i32;
        static mut font_small: i32;
        static mut level_info: u8;
        static mut level_script_table: u8;
        static mut path_scripts: i32;
        #[link_name = "path_models_levels_copy"] static mut path_models_levels: i32;
        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
        fn rs_ls_core_cb_display_name(i: i32, text: *mut *const u8) -> *const u8;
        fn rs_game_misc_gameseq_get_state() -> i32;
        fn rs_visibility_states_game_change_level(filename: *const c_char, arg: *mut c_void);
        #[link_name = "rs_ctor_ui_window"] fn ui_window_ctor(w: P);
        #[link_name = "rs_ctor_ui_button"] fn ui_button_ctor(b: P);
        #[link_name = "rs_ctor_ui_listbox"] fn ui_listbox_ctor(b: P);
        #[link_name = "rs_ui_window_init"] fn ui_window_init(this: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32);
        #[link_name = "rs_ui_widgets_el_set_disabled"] fn el_set_disabled(this: P, disabled: bool);
        #[link_name = "rs_ui_widgets_el_set_enabled"] fn el_set_enabled(this: P, enabled: bool);
    }
    const NUM_LEVELS: i32 = 51;
    const LS_SIZE: usize = 120;
    const SLOTS: i32 = 7;
    const STATE_GAME: i32 = 4;
    const LV_SCRIPT_NAME: usize = crate::editor_files::LV_SCRIPT_NAME;
    const UI_CALLBACK: usize = 0x260;
    const UI_ID: usize = 0x124;
    const LE_DATA: usize = ew::ULE_DATA;
    const KEY_ENTER: i32 = 0x1c;
    const KEY_ESC: i32 = 1;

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
        CString::new(s).unwrap_or_default()
    }
    unsafe fn text(p: *const c_char) -> String {
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_bytes().iter().map(|&c| c as char).collect() }
    }

    #[repr(C, align(16))]
    struct Store<const N: usize>([u8; N]);
    static mut WINDOW: Store<0x568> = Store([0; 0x568]);
    static mut LIST: Store<0x390> = Store([0; 0x390]);
    static mut OPEN: Store<0x498> = Store([0; 0x498]);
    static mut CANCEL: Store<0x498> = Store([0; 0x498]);
    static mut CREATED: bool = false;
    #[derive(Clone)]
    pub struct Entry {
        pub level: String,
        pub script: String,
        pub obstacle: Option<&'static str>,
        pub row: String,
    }
    static mut ROWS: Vec<Entry> = Vec::new();
    /// The entry that was asked about.
    static mut WANTED: Option<(String, String)> = None;
    static mut GO: bool = false;
    static mut ASKED: bool = false;
    static mut VISITING: bool = false;
    /// The editor opens itself in the level that the jump reads.
    static mut ARRIVING: bool = false;
    static mut ARRIVED: bool = false;

    /// A game that a jump of the editor started: nothing is saved in it.
    pub fn visiting() -> bool {
        unsafe { VISITING }
    }
    /// The editor is open in such a game: the story's triggers and exits rest, and a dead party ends nothing.
    pub fn editing() -> bool {
        unsafe { VISITING && game_flags & 0x80 != 0 }
    }
    /// From the jump until the editor is closed: the level's start plays no cutscene either.
    pub fn story_rests() -> bool {
        unsafe { editing() || VISITING && (ARRIVING || ARRIVED) }
    }
    /// game_change_level begins.
    pub unsafe fn game_starts(loads_a_save: bool) {
        VISITING = still_visiting(core::mem::take(&mut ASKED), VISITING, rs_game_misc_gameseq_get_state() == STATE_GAME, loads_a_save, crate::skirmish::running());
    }
    /// A level's script was read.
    pub unsafe fn level_read() {
        ARRIVED = ARRIVING;
        ARRIVING = false;
    }

    pub unsafe fn entries() -> Vec<Entry> {
        let mut v = Vec::new();
        let names: Vec<(String, String)> = (0..NUM_LEVELS).map(|i| {
            let mut t = core::ptr::null();
            let n = rs_ls_core_cb_display_name(i, &mut t);
            (text(n.cast()), text(t.cast()))
        }).collect();
        for i in 0..NUM_LEVELS {
            let level = text(rd(g!(level_script_table), i as usize * LS_SIZE));
            let title = names.iter().find(|n| n.0.eq_ignore_ascii_case(&level)).map_or("", |n| &n.1);
            let has_model = crate::editor_files::file_exists(cs(&format!("{level}.s3d")).as_ptr(), path_models_levels);
            let mut scripts: Vec<String> = (0..SLOTS).map(|k| text(rd(ls::conv_save_info(i, k), ls::CSI_NAME))).filter(|s| !s.is_empty()).collect();
            if scripts.is_empty() {
                scripts.push(String::new());
            }
            for script in scripts {
                let has_script = !script.is_empty() && crate::editor_files::file_exists(cs(&format!("{script}_script.tbl")).as_ptr(), path_scripts);
                let obstacle = obstacle(&level, &script, has_model, has_script);
                let open_now = !script.is_empty() && _stricmp(cs(&script).as_ptr(), g!(level_info).wrapping_add(LV_SCRIPT_NAME).cast()) == 0;
                v.push(Entry { row: row(title, &level, &script, open_now, obstacle), level: level.clone(), script, obstacle });
            }
        }
        v
    }

    /// The jump, before the editor's frame. True: the editor closes and the level goes.
    pub unsafe fn jump() -> bool {
        if core::mem::take(&mut *addr_of_mut!(ARRIVED)) && eu::on() {
            game_flags |= 0x80;
        }
        if !core::mem::take(&mut *addr_of_mut!(GO)) {
            return false;
        }
        let Some((level, script)) = (*addr_of_mut!(WANTED)).take() else { return false };
        eu::forget();
        game_flags &= !0x80;
        es::script_editor_close();
        ASKED = true;
        ARRIVING = true;
        rs_visibility_states_game_change_level(cs(&level).as_ptr(), cs(&script).as_ptr() as *mut c_void);
        true
    }
    unsafe extern "C" fn yes(event: i32, _: i32) -> bool {
        if event == ew::UI_EVENT_PRESSED {
            GO = true;
        }
        false
    }
    /// Asks what has to be asked, then jumps with the editor's next frame.
    pub unsafe fn open(e: &Entry, ask: bool) {
        if let Some(o) = e.obstacle {
            return eu::dialog("Levels", &format!("This level cannot be opened: {o}."), 0, None);
        }
        if game_flags & 0x20 != 0 {
            return eu::dialog("Levels", "A cutscene is running: open the level when it is over.", 0, None);
        }
        WANTED = Some((e.level.clone(), e.script.clone()));
        match question(eu::any_unsaved(), visiting()).filter(|_| ask) {
            Some(q) => eu::dialog("Open another level", q, 3, Some(yes)),
            None => GO = true,
        }
    }

    pub unsafe extern "C" fn levels_cb(event: i32, value: i32) -> bool {
        if value != 2 || event != ew::UI_EVENT_PRESSED || !CREATED {
            return false;
        }
        ROWS = entries();
        let l = g!(LIST).cast();
        es::ui_listbox_clear(l);
        for (i, e) in (&*addr_of_mut!(ROWS)).iter().enumerate() {
            let t: Vec<u8> = e.row.chars().map(|c| c as u8).collect();
            let r = es::ui_listbox_add_entry(l, CString::new(t).unwrap_or_default().as_ptr() as *mut c_char, -1, 0, 0, 0);
            wr::<i32>(r.cast(), LE_DATA, i as i32);
            es::ui_listbox_entry_set_font(r, font_small);
        }
        let now = (&*addr_of_mut!(ROWS)).iter().position(|e| e.row.contains("(open now)")).unwrap_or(0);
        crate::listbox::rs_listbox_relayout_dirty(l); // the entries' places, which the scrolling needs
        es::ui_listbox_select_by_data(l, now as i32, true);
        el_set_enabled(g!(WINDOW), true);
        crate::ui_gadget::rs_ui_gadget_set_focus(l.cast());
        true
    }
    unsafe fn take_selected() {
        let e = es::ui_listbox_get_selected(g!(LIST).cast());
        if e.is_null() {
            return;
        }
        let Some(e) = (&*addr_of_mut!(ROWS)).get(rd::<i32>(e.cast(), LE_DATA) as usize).cloned() else { return };
        if e.obstacle.is_none() {
            el_set_disabled(g!(WINDOW), true);
        }
        open(&e, true);
    }
    unsafe extern "C" fn list_cb(event: i32, _: i32) -> bool {
        if event != 0x19 {
            return false;
        }
        take_selected();
        true
    }
    unsafe extern "C" fn open_cb(event: i32, value: i32) -> bool {
        if value != rd::<i32>(g!(OPEN), UI_ID) || event != ew::UI_EVENT_PRESSED {
            return false;
        }
        take_selected();
        true
    }
    unsafe extern "C" fn cancel_cb(event: i32, value: i32) -> bool {
        if value != rd::<i32>(g!(CANCEL), UI_ID) || event != ew::UI_EVENT_PRESSED {
            return false;
        }
        el_set_disabled(g!(WINDOW), true);
        true
    }
    /// With the editor's windows (editor_undo.rs has the button).
    pub unsafe fn create_ui() {
        CREATED = true;
        let w = g!(WINDOW);
        ui_window_ctor(w);
        ui_window_init(w, 0x5a, 0x28, 0x1cc, 0x140, -99999, 0x22);
        el_set_disabled(w, true);
        let l = g!(LIST);
        ui_listbox_ctor(l);
        es::ui_listbox_create(l.cast(), w.cast(), 0xa, 0xa, 0x1a8, 0x118, 0, 0, 1, 0x42, false);
        wr::<usize>(l, UI_CALLBACK, list_cb as unsafe extern "C" fn(i32, i32) -> bool as usize);
        for (b, x, id, t, key, cb) in [(g!(OPEN), 0x14e, 2, c"Open", KEY_ENTER, open_cb as unsafe extern "C" fn(i32, i32) -> bool), (g!(CANCEL), 0x18b, 3, c"Cancel", KEY_ESC, cancel_cb)] {
            ui_button_ctor(b);
            eu::small_button(b, w, x, 0x128, 0x37, id, t, key, cb);
        }
    }
    pub unsafe fn close_ui() {
        if CREATED {
            CREATED = false;
            crate::ui_window::rs_ui_window_dtor(g!(WINDOW).cast());
        }
    }
}
