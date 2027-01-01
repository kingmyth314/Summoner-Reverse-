//! The save editor on the screen: opens a save from the Load screen, with the game's own tables, and writes the new one. It covers the picture like
//! the settings pages and is built from the same parts. What it does is in edit.rs.
use super::edit::{full, same_items, Do, Edit, Editor, Names, MAX_SAVES, TABS, TAB_SHARES};
use crate::features::quicksave;
use crate::file_objects::{rs_file_objects_File_ctor, rs_file_objects_File_dtor};
use crate::save_edit::{files, Document, Tables, Text, LEVEL_COUNT, LEVEL_NAMES, SKILL_COUNT};
use crate::settings::game_page_draw::{self as pic, Control, Help, Line, Screen, Sheet};
use crate::settings::game_page_layout::Layout;
use crate::settings::page_host::{self as host, Who};
use crate::settings::page_parts::{Ev, SOUND_NO, SOUND_YES};
use alloc::ffi::CString;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_void, CStr};
use core::ptr::addr_of;

#[repr(C)]
struct Entry {
    filename: [u8; 0x20],
    _rest: [u8; 0x138 - 0x20],
}

extern "C" {
    static interface_cur_screen: i32;
    static path_savegame: i32;
    static saveload_entries: [Entry; 32];
    static saveload_scroll_pos: i32;
    static saveload_selected_row: i32;
    static skill_names: [*const c_char; 84];
    /// level_script_info, of which only automap_layers (+88) is read here.
    static level_script_table: [[u8; 120]; LEVEL_COUNT];
    /// ItemType, of which only charge_effect (+0x90) is read here.
    static item_types: [[u8; 0x148]; 521];
}
const SCREEN_SAVELOAD: i32 = 8;
const PATH_ANY: i32 = 0x98967f;

/// The save that is open, and its folder with the backslash.
struct Open {
    editor: Editor,
    folder: Text,
}
static mut OPEN: Option<Open> = None;

unsafe fn text_at(p: *const u8) -> Text {
    if p.is_null() { Text::new() } else { CStr::from_ptr(p.cast()).to_bytes().to_vec() }
}

/// A table through the game's files, so that a mod's comes first.
pub unsafe fn table(name: &CStr) -> Option<Vec<u8>> {
    use crate::vfile::{rs_vfile_File_close, rs_vfile_File_open, rs_vfile_File_read, rs_vfile_File_size};
    let mut store = core::mem::MaybeUninit::<crate::file_objects::File>::zeroed();
    let f: *mut crate::vfile::File = store.as_mut_ptr().cast();
    rs_file_objects_File_ctor(f.cast());
    let mut out = None;
    if rs_vfile_File_open(f, name.as_ptr().cast(), 1, PATH_ANY) >= 0 {
        let size = rs_vfile_File_size(f, core::ptr::null(), PATH_ANY);
        if (1..0x100_0000).contains(&size) {
            let mut v = alloc::vec![0u8; size as usize];
            rs_vfile_File_read(f, v.as_mut_ptr() as *mut c_void, size, 0, 0);
            out = Some(v);
        }
        rs_vfile_File_close(f);
    }
    rs_file_objects_File_dtor(f.cast());
    out
}

unsafe fn item_name(i: i32) -> Text {
    text_at(crate::rewire::ls_core::rs_ls_core_cb_item_type_name(i).cast())
}

/// What the editor has to know, from the game's memory; only the story flags' names are not there.
unsafe fn tables(items: &[Text]) -> Tables {
    let mut t = Tables::empty();
    t.set_items(items.iter().enumerate().map(|(i, n)| {
        let charge = addr_of!(item_types[i][0x90]).cast::<*const i32>().read_unaligned();
        (n.as_slice(), if charge.is_null() { 0 } else { charge.add(1).read_unaligned() }) // max_charges
    }));
    t.skill_names = (*addr_of!(skill_names)).iter().take(SKILL_COUNT).map(|p| text_at(p.cast())).collect();
    if let Some(events) = table(c"events.tbl") {
        let language = text_at(crate::localize::rs_localize_get_language_name()).to_ascii_lowercase();
        t.events_from_text(&events, &language);
        for i in 0..LEVEL_COUNT {
            t.set_layers(i, addr_of!(level_script_table[i][88]).cast::<i32>().read_unaligned().max(0) as u32);
        }
    }
    t
}

/// The names a player knows, in the game's language.
unsafe fn names(items: &[Text]) -> Names {
    let mut levels = alloc::vec![Text::new(); LEVEL_COUNT];
    for i in 0..LEVEL_COUNT as i32 {
        let mut shown = core::ptr::null();
        let file = text_at(crate::rewire::ls_core::rs_ls_core_cb_display_name(i, &mut shown).cast());
        let shown = text_at(shown);
        // some have a number for the game behind the name, as "Lenele#2"; the Load screen cuts it off too
        let end = shown.iter().position(|c| c.is_ascii_digit() || *c == b'#').filter(|n| *n > 0).unwrap_or(shown.len());
        if let Some(l) = LEVEL_NAMES.iter().position(|l| l.as_bytes().eq_ignore_ascii_case(&file)) {
            levels[l] = shown[..end].trim_ascii_end().to_vec();
        }
    }
    let shown = |n: &Text| {
        let z = CString::new(n.clone()).ok()?;
        let t = text_at(crate::localize::rs_localize_item_name(z.as_ptr().cast()));
        (!t.is_empty()).then(|| (crate::save_edit::name_hash(n), t))
    };
    Names { levels, items: items.iter().filter_map(shown).collect() }
}

/// The chosen save, or a sentence why it cannot be edited.
unsafe fn read(name: &CStr) -> Result<Open, String> {
    let (_, saves) = quicksave::scan();
    if saves >= MAX_SAVES {
        return Err(full(saves));
    }
    let mut out = [0u8; 1024];
    if crate::vfile::rs_vfile_file_make_path(path_savegame, name.as_ptr().cast(), out.as_mut_ptr()).is_null() {
        return Err("This save's path is too long.".into());
    }
    let path = CStr::from_bytes_until_nul(&out).unwrap_or(c"").to_bytes();
    let folder = path[..path.len().saturating_sub(name.count_bytes())].to_vec();
    let damaged = |why: Text| format!("This save is damaged and cannot be edited ({}).", super::edit::latin(&why));
    let bytes = files::read(path).map_err(damaged)?;
    let items: Vec<Text> = (0..crate::rewire::ls_core::rs_ls_core_cb_num_item_types()).map(|i| item_name(i)).collect();
    let document = Document::open(bytes, Rc::new(tables(&items))).map_err(damaged)?;
    let saved = document.save().item_types().map_err(damaged)?;
    let now: Vec<u32> = items.iter().map(|n| crate::save_edit::name_hash(n)).collect();
    if !same_items(&saved, &now, |h| crate::ls_core::remap_item_hash(h)) {
        return Err("This save was made with other items than the game has now (a mod). It may load, but it cannot be edited here.".into());
    }
    Ok(Open { editor: Editor::new(document, names(&items), name.to_bytes()), folder })
}

/// "Edit a copy" of the save chosen on the Load screen.
pub unsafe fn open() {
    let at = saveload_scroll_pos + saveload_selected_row;
    let Some(e) = usize::try_from(at).ok().and_then(|i| (*addr_of!(saveload_entries)).get(i)) else { return };
    let Ok(name) = CStr::from_bytes_until_nul(&e.filename) else { return };
    match read(name) {
        Ok(o) => {
            OPEN = Some(o);
            host::show(Who::SaveEdit);
            host::sound(SOUND_YES);
        }
        Err(why) => {
            // the game's own message box takes 255 characters
            let why: Vec<u8> = why.chars().take(255).map(|c| u8::try_from(c).unwrap_or(b'?')).collect();
            let why = CString::new(why).unwrap_or_default();
            let mut ok = [c"OK".as_ptr() as *mut c_char];
            crate::ui_core::rs_ui_core_ui_message_box_show(c"Edit a copy".as_ptr(), why.as_ptr(), -1, -1, 1, ok.as_mut_ptr(), None, 0);
            host::sound(SOUND_NO);
        }
    }
}

unsafe fn close() {
    OPEN = None;
    host::show(Who::Nobody);
}

unsafe fn layout(e: &Editor) -> (Screen, Layout) {
    let s = pic::screen(false);
    let l = pic::layout_of(&s, &TAB_SHARES, e.buttons().len());
    (s, l)
}

pub unsafe fn frame() -> bool {
    let Some(o) = (*(&raw mut OPEN)).as_mut().filter(|_| interface_cur_screen == SCREEN_SAVELOAD) else {
        close(); // the game went somewhere else
        return false;
    };
    let e = &mut o.editor;
    let (events, mouse, pressed) = host::input();
    let (wheel, mut what) = (host::wheel(), None);
    for ev in events.into_iter().filter(|e| !matches!(e, Ev::Button(_))) {
        what = what.or(e.event(ev, layout(e).1.rows, host::shift()));
    }
    let (s, l) = layout(e); // the chooser has other buttons
    if let Some(d) = e.asking() {
        if let Some(b) = pic::ask_click(&s, &l, d, mouse).filter(|_| pressed) {
            what = what.or(e.clicked(b));
        }
    } else if what.is_none() {
        what = e.mouse(&l, mouse, pressed, wheel);
    }
    if what == Some(Do::Save) {
        let (_, saves) = quicksave::scan();
        e.save(saves, &mut |bytes| files::write_next_slot(&o.folder, bytes).map_err(|why| why.text()));
    }
    if let Some(s) = e.sound.take() {
        host::sound(s);
    }
    match what {
        Some(Do::Close) => close(),
        Some(Do::Saved) => {
            close();
            crate::saveload::rs_saveload_refresh(false);
        }
        _ => {}
    }
    true
}

pub unsafe fn draw(mouse: (i32, i32)) {
    let Some(o) = &mut *(&raw mut OPEN) else { return };
    let e = &mut o.editor;
    let (s, l) = layout(e);
    e.scroll(l.rows); // the size of the picture can change
    let rows = e.rows();
    let line = |i: usize| {
        let r = rows[i];
        let control = match e.edit(r) {
            Edit::Head => None,
            Edit::Text => Some(Control::Text),
            Edit::Button => Some(Control::Button),
            Edit::Choice => Some(Control::Choice),
            Edit::Switch(on) => Some(Control::Check(on)),
            Edit::Field => Some(Control::Field),
        };
        Line { name: e.name(r), control, shown: e.shown(r), changed: e.marked(r), warn: e.faulty(r), entry: e.entry(i), wide: e.wide(r) }
    };
    let sheet = Sheet {
        title: e.title(),
        tabs: &TABS,
        tab: e.tab,
        rows: rows.len(),
        line: &line,
        list: e.list(),
        help: Help { text: e.help(), under: e.under() },
        buttons: e.buttons(),
        asking: e.asking().is_some(),
    };
    pic::draw_sheet(&s, &l, Some(&sheet), e.asking(), mouse);
}

/// The agent's `saveedit`: `rows` says what is on the open page, `fit` whether every text of the open save has its place.
pub unsafe fn command(line: &str, out: &mut dyn FnMut(String)) {
    let Some(o) = &mut *(&raw mut OPEN) else { return out("saveedit: not open".into()) };
    let e = &mut o.editor;
    match line.trim() {
        "fit" => {
            let (names, values, helps) = e.all_texts();
            let (s, l) = layout(e);
            out(pic::fit_texts(&s, &l, &TABS, &names, &values, &helps));
        }
        _ => {
            out(format!("saveedit: {}: {}, line {} of {}; {} / {}", e.title(), TABS[e.tab], e.list().at, e.rows().len(), e.help().0, e.under().0));
            for (i, r) in e.rows().into_iter().enumerate() {
                out(format!("  {i} {} | {}{}", e.name(r), e.shown(r), if e.marked(r) { " *" } else { "" }));
            }
            if let Some(d) = e.asking() {
                out(format!("  asks: {} {:?}", d.text(), d.buttons));
            }
        }
    }
}
