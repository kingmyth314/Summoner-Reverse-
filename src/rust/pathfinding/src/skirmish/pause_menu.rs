//! The menu of a battle, in the place of the game's own with its New, Save and Load: a question over the field while the battle stands still.
use super::battle;
use crate::settings::game_page_draw as pic;
use crate::settings::page_host::{self as host, Who};
use crate::settings::page_parts::{Dialog, Ev, SOUND_CLICK, SOUND_NO, SOUND_YES};
use alloc::string::String;

extern "C" {
    #[link_name = "rs_level_load_game_pause"] fn game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn game_unpause();
    #[link_name = "rs_level_load_game_is_paused"] fn game_is_paused() -> bool;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
}
const STATE_PLAY: i32 = 4;
/// The last one is also what Esc means.
const BUTTONS: &[&str] = &["Give up", "Settings", "Go on"];

static mut DIALOG: Option<Dialog> = None;
/// The game stood still already.
static mut WAS_PAUSED: bool = false;

/// `text`: how the battle stands.
pub unsafe fn open(text: String) {
    if host::is_open() {
        return;
    }
    DIALOG = Some(Dialog::new(text, BUTTONS, BUTTONS.len() - 1));
    WAS_PAUSED = game_is_paused();
    if !WAS_PAUSED {
        game_pause(0, 0);
    }
    host::show(Who::Pause);
    host::sound(SOUND_CLICK);
}

unsafe fn close() {
    DIALOG = None;
    if !WAS_PAUSED && gameseq_get_state() == STATE_PLAY {
        game_unpause();
    }
    host::show(Who::Nobody);
}

/// The agent's `skirmish end` can come while the menu is open; the answer "Give up" has closed it.
pub unsafe fn dismiss() {
    if (*(&raw const DIALOG)).is_some() {
        close();
    }
}

pub unsafe fn frame() -> bool {
    let Some(d) = (*(&raw mut DIALOG)).as_mut().filter(|_| battle::running() && gameseq_get_state() == STATE_PLAY) else {
        close(); // the game went somewhere else
        return false;
    };
    let (events, mouse, pressed) = host::input();
    let mut answer = None;
    for e in events.into_iter().filter(|e| !matches!(e, Ev::Button(_))) {
        answer = answer.or(d.event(e));
    }
    if pressed {
        let s = pic::screen(false);
        answer = answer.or(pic::ask_click(&s, &pic::layout(&s), d, mouse));
    }
    if let Some(b) = answer {
        host::sound(if b == 0 { SOUND_NO } else { SOUND_YES });
        close();
        match b {
            0 => _ = battle::give_up(),
            1 => crate::settings::game_page::open(),
            _ => {}
        }
    }
    true
}

pub unsafe fn draw(mouse: (i32, i32)) {
    let s = pic::screen(false);
    pic::draw_sheet(&s, &pic::layout(&s), None, (*(&raw const DIALOG)).as_ref(), mouse);
}
