//! The lines as the game says them, and the page that shows them.
use super::*;
use crate::features::{config, sys};
use crate::settings::page_host::{self as host, Who};
use crate::settings::page_parts::{key, Ev, SOUND_CLICK, SOUND_NO};
use crate::settings::game_page_draw::text_page::{self as pic, Page};
use core::ffi::{c_char, c_void, CStr};
use core::ptr::null_mut;

extern "C" {
    static game_flags: i32;
    static interface_cur_screen: i32;
    static ui_input_locked: bool;
    static cur_character: *mut c_void;
    static cur_level_index: i32;
    #[link_name = "rs_level_load_game_pause"] fn game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn game_unpause();
    #[link_name = "rs_level_load_game_is_paused"] fn game_is_paused() -> bool;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
    #[link_name = "rs_side_screens_tutorial_is_active"] fn tutorial_is_active() -> bool;
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
}
const STATE_PLAY: i32 = 4;
const SCREEN_DIALOGUE: i32 = 13;
/// game_flags: a cutscene, the script editor, no input, the party is dead.
const GF_NEVER: i32 = 0x20 | 0x80 | 0x10000 | 0x40000;

static mut STORE: Store = Store::new();
/// Who says the next line (conversation.rs), one of the game's characters.
static mut SPEAKER: *mut c_void = null_mut();
static mut SPEAKER_NAME: Option<&CStr> = None;

unsafe fn store() -> &'static mut Store {
    &mut *(&raw mut STORE)
}

/// The key's code, 0 for none; read again once a second, so a change in the settings acts at once.
unsafe fn history_key() -> i32 {
    static mut KEY: (i32, u32, bool) = (0, 0, false);
    let now = sys::GetTickCount();
    let (code, at, known) = KEY;
    if known && now.wrapping_sub(at) < 1000 {
        return code;
    }
    let mut b = [0 as c_char; 32];
    config::ini_string(c"Game".as_ptr(), c"HistoryKey".as_ptr(), c"".as_ptr(), b.as_mut_ptr(), b.len() as i32);
    let s = CStr::from_ptr(b.as_ptr()).to_bytes();
    let code = if crate::settings::keys::is_none(s) { 0 } else { crate::settings::keys::key_code(s) };
    let code = if (1..0x100).contains(&code) { code } else { 0 };
    KEY = (code, now, true);
    code
}

// ---- Taking the lines ----------------------------------------------------------------------------------------------------------------------------

unsafe fn text<'a>(p: *const u8) -> &'a [u8] {
    if p.is_null() { b"" } else { CStr::from_ptr(p.cast()).to_bytes() }
}
unsafe fn name_of(c: *mut c_void, buf: &mut [c_char; 256]) -> &[u8] {
    if !c.is_null() {
        crate::char_records::game::rs_char_records_display_name(c.cast(), buf.as_mut_ptr());
    }
    text(buf.as_ptr().cast())
}

/// The main menu, or a save is about to be read: another game begins.
pub unsafe fn forget() {
    if store().len() > 0 {
        store().clear();
    }
}

/// The conversation's screen opens (dialogue_init).
pub unsafe fn meet(name: *const u8) {
    if history_key() == 0 {
        return;
    }
    let mut place = [0 as c_char; 256];
    sys::level_format_display_name(place.as_mut_ptr(), cur_level_index);
    let place = text(place.as_ptr().cast());
    store().push(What::Meet, text(name), if place.eq_ignore_ascii_case(b"unknown") { b"" } else { place });
}

/// A line of conversations.tbl is about to be shown: who says it (its $Speaker: 0 the leader, 1 the other, 2 to 5 one of the party).
pub unsafe fn speaker(kind: i32, other: *mut u8) {
    (SPEAKER, SPEAKER_NAME) = match kind {
        0 => (cur_character, None),
        1 => (other.cast(), None),
        2 => (null_mut(), Some(c"Joseph")),
        3 => (null_mut(), Some(c"Rosalind")),
        4 => (null_mut(), Some(c"Flece")),
        5 => (null_mut(), Some(c"Jekhar")),
        _ => (null_mut(), None),
    };
}

/// A line comes into the conversation's box (dialogue_show_line): 0 said or told, 1 what it brings, 2 the chosen answer.
pub unsafe fn line(s: *const u8, kind: i32) {
    let (who, named) = (core::mem::replace(&mut *(&raw mut SPEAKER), null_mut()), (*(&raw mut SPEAKER_NAME)).take());
    if history_key() == 0 || s.is_null() {
        return;
    }
    let mut buf = [0 as c_char; 256];
    match kind {
        // what is only told (no quotation marks) has no speaker, as for the game's own talking heads
        0 => {
            let t = text(s);
            let who = if !t.contains(&b'"') { b"" } else if let Some(n) = named { n.to_bytes() } else { name_of(who, &mut buf) };
            store().push(What::Line, who, t);
        }
        2 => {
            let t = text(crate::dialogue::topic_text(s));
            store().push(What::Answer, name_of(cur_character, &mut buf), t);
        }
        _ => store().push(What::Gain, b"", text(s)),
    }
}

// ---- The page ------------------------------------------------------------------------------------------------------------------------------------

struct Open {
    rows: Vec<Row>,
    /// The size the rows were made for.
    size: (i32, i32),
    unread: usize,
    first: usize,
    drag: bool,
    /// The page paused the game.
    paused: bool,
}
static mut OPEN: Option<Open> = None;
static mut WANTED: bool = false;

/// host_keys.rs, on the game's thread: a key goes down (not its repeats). While the page is open it sees its keys itself.
pub unsafe fn key_down(scan: i32) {
    if scan != 0 && scan == history_key() && !host::is_open() {
        WANTED = true;
    }
}

/// In play and in a conversation, over no other screen of the game.
unsafe fn may_open() -> bool {
    gameseq_get_state() == STATE_PLAY && game_flags & GF_NEVER == 0 && game_flags & 1 != 0 && !ui_input_locked && [0, SCREEN_DIALOGUE].contains(&interface_cur_screen)
        && !tutorial_is_active() && !crate::ui_core::rs_ui_core_ui_message_box_is_active() && !crate::skirmish::battle::running()
}

/// A frame with no page open.
pub unsafe fn closed_frame() {
    if !core::mem::take(&mut *(&raw mut WANTED)) || !may_open() {
        return;
    }
    let paused = !game_is_paused();
    if paused {
        game_pause(0, 0);
    }
    let unread = if interface_cur_screen == SCREEN_DIALOGUE { crate::dialogue::unread() } else { 0 };
    OPEN = Some(Open { rows: Vec::new(), size: (0, 0), unread, first: usize::MAX, drag: false, paused });
    host::show(Who::History);
    host::sound(SOUND_CLICK);
}

/// The rows for this size of the picture; the last ones are shown first.
unsafe fn fill(o: &mut Open) {
    let p = Page::new();
    if o.size != p.size() {
        o.rows = rows(store().read(o.unread), p.width(), p.indent(), &|s| unsafe { p.measure(s) });
        o.size = p.size();
    }
    o.first = scroll_to(o.first.min(i32::MAX as usize) as i32, o.rows.len(), p.fits());
}

unsafe fn close() {
    let paused = (*(&raw mut OPEN)).take().is_some_and(|o| o.paused);
    if paused && gameseq_get_state() == STATE_PLAY {
        game_unpause();
    }
    host::show(Who::Nobody);
}

pub unsafe fn frame() -> bool {
    let Some(o) = (*(&raw mut OPEN)).as_mut().filter(|_| gameseq_get_state() == STATE_PLAY && game_flags & 0xa0 == 0) else {
        close(); // the game went somewhere else
        return false;
    };
    fill(o);
    let p = Page::new();
    let (fits, n) = (p.fits() as i32, o.rows.len());
    let mut to = o.first as i32 + host::wheel();
    let (events, mouse, pressed) = host::input();
    let own = history_key();
    let mut leave = false;
    for e in events {
        match e {
            Ev::Key(k, false) if k == own || [key::ESC, key::ENTER, key::ENTER_PAD, key::SPACE].contains(&k) => leave = true,
            Ev::Key(key::UP, _) => to -= 1,
            Ev::Key(key::DOWN, _) => to += 1,
            Ev::Key(key::PAGE_UP, _) => to -= fits - 1,
            Ev::Key(key::PAGE_DOWN, _) => to += fits - 1,
            Ev::Key(key::HOME, _) => to = 0,
            Ev::Key(key::END, _) => to = n as i32,
            _ => {}
        }
        to = scroll_to(to, n, fits as usize) as i32;
    }
    let bar = p.bar();
    if pressed {
        leave |= p.button().has(mouse.0, mouse.1);
        o.drag = bar.grown(bar.w / 2).has(mouse.0, mouse.1);
    }
    o.drag &= mouse_is_down(0);
    if o.drag {
        to = scroll_at(mouse.1 - bar.y, bar.h, n, fits as usize) as i32;
    }
    o.first = scroll_to(to, n, fits as usize);
    if leave {
        host::sound(SOUND_NO);
        close();
    }
    true
}

pub unsafe fn draw(mouse: (i32, i32)) {
    if let Some(o) = (*(&raw mut OPEN)).as_mut() {
        fill(o); // the first time here: only now the picture has the size the page is drawn in (features/play_space.rs)
        pic::draw(&Page::new(), &o.rows, o.first, mouse);
    }
}
