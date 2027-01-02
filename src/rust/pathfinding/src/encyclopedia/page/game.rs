//! The page in the game: the entries, the key and the button on the journal screen that open it, the input, the pause.
use super::*;
use crate::features::{config, sys, widescreen};
use crate::settings::game_page_draw::book_page::{self as pic, Page};
use crate::settings::page_host::{self as host, Who};
use crate::settings::page_parts::{SOUND_CLICK, SOUND_NO};
use core::ffi::{c_char, CStr};

extern "C" {
    fn vk_now_ms() -> f64;
    static game_flags: i32;
    static interface_cur_screen: i32;
    static ui_input_locked: bool;
    static resolution_index: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static ui_color_text: [u8; 4];
    static ui_color_highlight: [u8; 4];
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    #[link_name = "rs_level_load_game_pause"] fn game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn game_unpause();
    #[link_name = "rs_level_load_game_is_paused"] fn game_is_paused() -> bool;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
    #[link_name = "rs_side_screens_tutorial_is_active"] fn tutorial_is_active() -> bool;
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
}
const STATE_PLAY: i32 = 4;
const SCREEN_JOURNAL: i32 = 10;
const SCREEN_DIALOGUE: i32 = 13;
/// game_flags: a cutscene, the script editor, no input, the party is dead.
const GF_NEVER: i32 = 0x20 | 0x80 | 0x10000 | 0x40000;

/// The one place the entries come from: what the party knows now, or invented ones for tests ([Debug] EncyclopediaSample=1, 2, 3). Once each time the page opens.
unsafe fn source() -> Vec<Entry> {
    match config::ini_int(c"Debug".as_ptr(), c"EncyclopediaSample".as_ptr(), 0) {
        2 => invented::many(),
        3 => Vec::new(),
        1 => invented::few(),
        _ => crate::encyclopedia::guide::entries(&crate::encyclopedia::record::book()),
    }
}

static mut MEMORY: Memory = Memory::new();
unsafe fn memory() -> &'static mut Memory {
    &mut *(&raw mut MEMORY)
}
/// The main menu, or a save is about to be read: another game begins.
pub unsafe fn forget() {
    *memory() = Memory::new();
}

/// [Game] Encyclopedia and EncyclopediaKey (0 for none), read again once a second, so a change in the settings acts at once.
unsafe fn setting() -> (bool, i32) {
    static mut NOW: (bool, i32) = (false, 0);
    static mut AT: Option<u32> = None;
    let now = sys::GetTickCount();
    if AT.is_some_and(|at| now.wrapping_sub(at) < 1000) {
        return NOW;
    }
    let on = config::ini_int(c"Game".as_ptr(), c"Encyclopedia".as_ptr(), 1) != 0;
    let mut code = 0;
    if on {
        let mut b = [0 as c_char; 32];
        config::ini_string(c"Game".as_ptr(), c"EncyclopediaKey".as_ptr(), c"".as_ptr(), b.as_mut_ptr(), b.len() as i32);
        let s = CStr::from_ptr(b.as_ptr()).to_bytes();
        code = if crate::settings::keys::is_none(s) { 0 } else { crate::settings::keys::key_code(s) };
    }
    (NOW, AT) = ((on, if (1..0x100).contains(&code) { code } else { 0 }), Some(now));
    NOW
}

// ---- Opening and closing ----------------------------------------------------------------------------------------------------------------------------

struct Open {
    s: State,
    /// The page paused the game.
    paused: bool,
    /// When it was asked for, until its first picture is made.
    begin: Option<f64>,
}
static mut OPEN: Option<Open> = None;
/// When the key or the button asked for the page.
static mut WANTED: Option<u32> = None;

/// host_keys.rs, on the game's thread: a key goes down (not its repeats). While a page is open it sees its keys itself.
pub unsafe fn key_down(scan: i32) {
    if scan != 0 && !host::is_open() && scan == setting().1 {
        WANTED = Some(sys::GetTickCount());
    }
}

/// In play, in a conversation and on the journal screen, over no other screen of the game.
unsafe fn may_open() -> bool {
    gameseq_get_state() == STATE_PLAY && game_flags & GF_NEVER == 0 && game_flags & 1 != 0 && !ui_input_locked
        && [0, SCREEN_JOURNAL, SCREEN_DIALOGUE].contains(&interface_cur_screen) && !tutorial_is_active() && !crate::ui_core::rs_ui_core_ui_message_box_is_active()
        && !crate::skirmish::battle::running()
}

/// A frame with no page open. A wish that another page came before is not kept for later.
pub unsafe fn closed_frame() {
    let Some(at) = (*(&raw mut WANTED)).take() else { return };
    if sys::GetTickCount().wrapping_sub(at) > 500 || !setting().0 || !may_open() {
        return;
    }
    let begin = Some(vk_now_ms());
    let paused = !game_is_paused();
    if paused {
        game_pause(0, 0);
    }
    let hints = config::ini_int(c"Game".as_ptr(), c"QuestHints".as_ptr(), 1) != 0;
    OPEN = Some(Open { s: State::new(source(), hints, memory()), paused, begin });
    host::show(Who::Book);
    host::sound(SOUND_CLICK);
}

unsafe fn close() {
    if let Some(mut o) = (*(&raw mut OPEN)).take() {
        o.s.leave(memory());
        if o.paused && gameseq_get_state() == STATE_PLAY {
            game_unpause();
        }
    }
    host::show(Who::Nobody);
}

pub unsafe fn frame() -> bool {
    let Some(o) = (*(&raw mut OPEN)).as_mut().filter(|_| gameseq_get_state() == STATE_PLAY && game_flags & 0xa0 == 0) else {
        close(); // the game went somewhere else
        return false;
    };
    let page = Page::new();
    let (p, s, mem) = (page.places, &mut o.s, memory());
    let lay = |s: &mut State| s.lay(&p, memory(), &|t| unsafe { page.measure(t) });
    lay(s);
    let by = host::wheel();
    let (events, mouse, pressed) = host::input();
    let mut did = Did::Nothing;
    for e in events {
        match s.event(e, host::shift(), setting().1, mem) {
            Did::Nothing => {}
            d => did = d,
        }
        lay(s);
        if did == Did::Close {
            break;
        }
    }
    if by != 0 {
        s.wheel(&p, mouse, by);
    }
    if pressed && did != Did::Close {
        did = s.press(&p, mouse, mem);
        lay(s);
    }
    if !mouse_is_down(0) {
        s.drag = None;
    }
    s.dragged(&p, mouse.1);
    match did {
        Did::Nothing => {}
        Did::Something => host::sound(SOUND_CLICK),
        Did::Close => {
            host::sound(SOUND_NO);
            close();
        }
    }
    true
}

pub unsafe fn draw(mouse: (i32, i32)) {
    if let Some(o) = (*(&raw mut OPEN)).as_mut() {
        let page = Page::new();
        // the first time here: only now the picture has the size the page is drawn in (features/play_space.rs)
        o.s.lay(&page.places, memory(), &|t| unsafe { page.measure(t) });
        pic::draw(&page, &o.s, mouse);
        if let Some(t) = o.begin.take() {
            crate::host_display::host::log_msg(format!("encyclopedia: {} entries, {:.0} ms to the first picture", o.s.entries.len(), vk_now_ms() - t).as_bytes());
        }
    }
}

// ---- The button on the journal screen (side_screens.rs) ---------------------------------------------------------------------------------------------

/// Its place on the journal's screen (640, 800 and 1024 wide): x, y, width, height. On the bronze line between the right arrow and the close button,
/// where nothing else is at any size.
const BUTTON: [[i32; 4]; 3] = [[430, 19, 148, 20], [538, 24, 185, 25], [690, 31, 230, 32]];
static mut HELD: bool = false;

unsafe fn button() -> Option<[i32; 4]> {
    (setting().0 && !crate::skirmish::battle::running()).then(|| BUTTON[resolution_index.clamp(0, 2) as usize])
}
unsafe fn over([x, y, w, h]: [i32; 4]) -> bool {
    (x..x + w).contains(&game_mouse_x) && (y..y + h).contains(&game_mouse_y)
}

/// The journal's input while none of its own buttons is held. True: the mouse was for this button. It acts when it is let go on it, as the journal's own.
pub unsafe fn journal_frame() -> bool {
    let Some(b) = button() else {
        HELD = false;
        return false;
    };
    if HELD {
        if !mouse_is_down(0) {
            HELD = false;
            if over(b) {
                WANTED = Some(sys::GetTickCount());
            }
        }
        return true;
    }
    HELD = over(b) && mouse_was_pressed(0);
    HELD
}

pub unsafe fn journal_draw() {
    let Some(b @ [x, y, w, h]) = button() else { return };
    let lit = over(b);
    let fill = |[x, y, w, h]: [i32; 4], [r, g, b]: [i32; 3]| {
        gr_set_color(r, g, b, 255);
        widescreen::ui_gr_rect(x, y, w, h, gr_rect_mode, 1.0);
    };
    let edge = if lit { [205, 160, 110] } else { [130, 96, 68] };
    fill([x, y, w, h], [0, 0, 0]);
    fill([x + 1, y + 1, w - 2, h - 2], edge);
    let l = 1 + (h > 24) as i32;
    fill([x + 1 + l, y + 1 + l, w - 2 - 2 * l, h - 2 - 2 * l], if lit { [8, 44, 14] } else { [1, 14, 3] });
    let (mut tw, mut th) = (0, 0);
    let text = c"Encyclopedia".as_ptr();
    gr_get_string_size(&mut tw, &mut th, text, -1, -1);
    let c = if lit { ui_color_highlight } else { ui_color_text };
    gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, 255);
    widescreen::ui_gr_string(x + (w - tw) / 2, y + (h - th) / 2, text, -1, gr_string_mode);
}
