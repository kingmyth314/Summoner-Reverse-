//! The battle setup on the screen: it opens from the main menu's Battle button and after "Change setup", covers the picture like the settings pages
//! and is built from the same parts. What it does is in edit.rs.
use super::battle;
use super::edit::{Do, Edit, Editor, Row, TABS, TAB_SHARES};
use super::files::Folder;
use crate::settings::game_page::log;
use crate::settings::game_page_draw::{self as pic, Control, Help, Line, Screen, Sheet};
use crate::settings::game_page_layout::Layout;
use crate::settings::page_host::{self as host, Who};
use crate::settings::page_parts::{Ev, SOUND_NO};
use alloc::format;
use alloc::string::String;

extern "C" {
    static interface_cur_screen: i32;
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
    #[link_name = "rs_ui_core_ui_message_box_is_active"] fn message_box_is_active() -> bool;
}
const STATE_MENU: i32 = 1;
const SCREEN_MAIN_MENU: i32 = 14;

/// Stays when the screen is closed: what was set is there when it opens again.
static mut EDITOR: Option<Editor> = None;

unsafe fn editor() -> &'static mut Editor {
    (*(&raw mut EDITOR)).get_or_insert_with(|| Editor::new(Folder::of_game()))
}

unsafe fn in_menu() -> bool {
    gameseq_get_state() == STATE_MENU && interface_cur_screen == SCREEN_MAIN_MENU
}

/// The Battle button.
pub unsafe fn open() {
    if !host::is_open() && in_menu() {
        editor().open();
        host::show(Who::Setup);
    }
}

/// A frame of the game with nothing open: "Change setup" was chosen after a battle.
pub unsafe fn closed_frame() {
    if battle::has_setup_request() && in_menu() && !message_box_is_active() {
        open();
        if let Some(s) = battle::take_setup_request() {
            editor().take(s);
        }
    }
}

unsafe fn layout(e: &Editor) -> (Screen, Layout) {
    let s = pic::screen(false);
    let l = pic::layout_of(&s, &TAB_SHARES, e.buttons().len());
    (s, l)
}

pub unsafe fn frame() -> bool {
    if !in_menu() {
        host::show(Who::Nobody); // the game went somewhere else
        return false;
    }
    let e = editor();
    let (events, mouse, pressed) = host::input();
    let (wheel, mut what) = (host::wheel(), None);
    for ev in events.into_iter().filter(|e| !matches!(e, Ev::Button(_))) {
        what = what.or(e.event(ev, layout(e).1.rows, host::shift()));
    }
    let (s, l) = layout(e); // the chooser has other buttons
    if let Some(d) = e.asking() {
        if let Some(b) = pic::ask_click(&s, &l, d, mouse).filter(|_| pressed) {
            e.clicked(b);
        }
    } else {
        what = what.or(e.mouse(&l, mouse, pressed, mouse_is_down(0), wheel));
    }
    let mut sound = e.sound.take();
    match what {
        Some(Do::Back) => host::show(Who::Nobody),
        Some(Do::Start) => match battle::start(&e.setup) {
            Ok(()) => host::show(Who::Nobody),
            Err(why) => {
                log(&format!("the battle does not begin: {why}"));
                e.refused(why);
                sound = Some(SOUND_NO);
            }
        },
        None => {}
    }
    if let Some(s) = sound {
        host::sound(s);
    }
    true
}

pub unsafe fn draw(mouse: (i32, i32)) {
    let e = editor();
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
            Edit::Number(v, lo, hi) => Some(Control::Slider(((v - lo) as f64 / (hi - lo) as f64).clamp(0.0, 1.0), true)),
        };
        // the long names of the chooser's rows and of battles may use the place of a value they do not have
        Line { name: e.name(r), control, shown: e.shown(r), changed: e.marked(r), warn: e.faulty(r), entry: e.entry(i), wide: matches!(r, Row::Choice(_) | Row::NoGroup) }
    };
    let sheet = Sheet {
        title: e.title(),
        tabs: &TABS,
        tab: e.tab,
        rows: rows.len(),
        line: &line,
        list: e.list(),
        help: Help { text: e.help(), under: e.totals() },
        buttons: e.buttons(),
        asking: e.asking().is_some(),
    };
    pic::draw_sheet(&s, &l, Some(&sheet), e.asking(), mouse);
}

/// Does every text fit at this game size? (the agent's `skirmish fit`)
pub unsafe fn fit() -> String {
    let (names, values, helps) = Editor::all_texts();
    let s = pic::screen(false);
    let l = pic::layout_of(&s, &TAB_SHARES, 4);
    pic::fit_texts(&s, &l, &TABS, &names, &values, &helps)
}
