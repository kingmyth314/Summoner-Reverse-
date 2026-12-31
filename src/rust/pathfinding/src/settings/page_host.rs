//! What the game knows of the screens built from page_parts.rs: the settings pages, the battle setup and the battle's own menu. One of them is
//! open at a time; it takes every key and click, and the two that cover the picture are drawn instead of the game's screens.
//!
//! Input: the window's own messages (`message`), not the game's key queue, because the pages must see the key itself, before [KeyBindings] turn it into
//! another, and typed characters. While nothing is open the game asks `is_open` a few times a frame and nothing else.
use super::game_page;
use super::page_parts::{key, Ev};
use crate::encyclopedia::page as book;
use crate::history;
use crate::save_screen::screen as save_editor;
use crate::skirmish::{pause_menu, setup_screen};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicU8, Ordering::Relaxed};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

extern "C" {
    static exp_mouse_raw_x: i32;
    static exp_mouse_raw_y: i32;
    static mut ui_tooltip_visible: bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_get_delta"] fn mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[link_name = "rs_input_os_mouse_flush"] fn mouse_flush();
    #[link_name = "rs_input_os_key_flush"] fn key_flush();
    #[link_name = "rs_game_sound_game_play_sound"] fn game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
}

pub unsafe fn sound(handle: i32) {
    game_play_sound(handle, 1.0, 0.0, 0, 0);
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Who {
    Nobody,
    Settings,
    /// skirmish/setup_screen.rs
    Setup,
    /// skirmish/pause_menu.rs
    Pause,
    /// save_screen/screen.rs
    SaveEdit,
    /// history.rs
    History,
    /// encyclopedia/page.rs
    Book,
}

/// Read by the hotkey thread too.
static OPEN: AtomicU8 = AtomicU8::new(Who::Nobody as u8);
/// When a screen was opened or closed (GetTickCount64): one press of F10 reaches the game twice, from the hotkey thread and as a message.
static SWITCHED: AtomicU64 = AtomicU64::new(0);
static mut QUEUE: Vec<Ev> = Vec::new();
static mut SHIFT: bool = false;

#[inline(always)]
pub fn is_open() -> bool {
    OPEN.load(Relaxed) != Who::Nobody as u8
}
#[inline(always)]
pub fn shows(who: Who) -> bool {
    OPEN.load(Relaxed) == who as u8
}

/// The open screen fills the picture (a question over the main menu and the battle's menu do not).
#[inline(always)]
pub fn covers() -> bool {
    is_open() && (shows(Who::Settings) && game_page::covers() || shows(Who::Setup) || shows(Who::SaveEdit) || shows(Who::History) || shows(Who::Book))
}

pub unsafe fn just_switched() -> bool {
    GetTickCount64().wrapping_sub(SWITCHED.load(Relaxed)) < 300
}
pub fn shift() -> bool {
    unsafe { SHIFT }
}

/// `who` is open from now on.
pub unsafe fn show(who: Who) {
    QUEUE.clear();
    if who == Who::Nobody {
        key_flush(); // what was pressed here is not for the screen below
        mouse_flush();
    }
    SHIFT = false;
    SWITCHED.store(GetTickCount64(), Relaxed);
    OPEN.store(who as u8, Relaxed);
}

/// host_keys.rs keys_msg_handler, on the game's thread. True: the message was for the open screen.
pub unsafe fn message(msg: u32, wp: usize, lp: isize) -> bool {
    if !is_open() {
        return false;
    }
    let scan = (lp >> 16) as i32 & 0xff | if lp & 0x0100_0000 != 0 { 0x80 } else { 0 };
    let e = match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            SHIFT |= key::SHIFT.contains(&scan);
            Ev::Key(scan, lp & 0x4000_0000 != 0)
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if key::SHIFT.contains(&scan) {
                SHIFT = false;
            }
            return false; // a mouse button that a key held down is let go
        }
        WM_CHAR if (0x20..0x7f).contains(&wp) => Ev::Char(wp as u8),
        WM_LBUTTONDOWN => Ev::Button(0),
        WM_RBUTTONDOWN => Ev::Button(1),
        WM_MBUTTONDOWN => Ev::Button(2),
        WM_XBUTTONDOWN => Ev::Button(if wp >> 16 & 0xffff == 1 { 3 } else { 4 }),
        _ => return false,
    };
    let q = &mut *(&raw mut QUEUE);
    if q.len() < 64 {
        q.push(e);
    }
    !matches!(e, Ev::Button(0..=2)) // the game counts those three itself
}

/// One frame's input: the events, the mouse, whether its left button was pressed.
pub unsafe fn input() -> (Vec<Ev>, (i32, i32), bool) {
    ui_tooltip_visible = false; // one of the HUD would be drawn over the page
    (core::mem::take(&mut *(&raw mut QUEUE)), (exp_mouse_raw_x, exp_mouse_raw_y), mouse_was_pressed(0))
}

/// The wheel scrolls three rows.
pub unsafe fn wheel() -> i32 {
    let (mut dx, mut dy, mut dz) = (0, 0, 0);
    mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 { -3 } else if dz < 0 { 3 } else { 0 }
}

/// Every frame, before the interface's own input. True: an open screen took the frame.
pub unsafe fn frame() -> bool {
    if !is_open() {
        game_page::closed_frame();
        if !is_open() {
            setup_screen::closed_frame();
        }
        if !is_open() {
            history::closed_frame();
        }
        if !is_open() {
            book::closed_frame();
        }
        if !is_open() {
            crate::mods::game::tell_player();
        }
        return is_open();
    }
    if shows(Who::Settings) {
        game_page::frame()
    } else if shows(Who::Setup) {
        setup_screen::frame()
    } else if shows(Who::SaveEdit) {
        save_editor::frame()
    } else if shows(Who::History) {
        history::frame()
    } else if shows(Who::Book) {
        book::frame()
    } else {
        pause_menu::frame()
    }
}

pub unsafe fn draw() {
    let mouse = (exp_mouse_raw_x, exp_mouse_raw_y);
    if shows(Who::Settings) {
        game_page::draw(mouse);
    } else if shows(Who::Setup) {
        setup_screen::draw(mouse);
    } else if shows(Who::SaveEdit) {
        save_editor::draw(mouse);
    } else if shows(Who::History) {
        history::draw(mouse);
    } else if shows(Who::Book) {
        book::draw(mouse);
    } else {
        pause_menu::draw(mouse);
    }
}
