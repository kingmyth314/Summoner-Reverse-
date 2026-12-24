//! Round 6 of the parallel Rust port, module ui_screens (2026-12-16; src/rust/notes/ui_screens.md): two interface
//! screens in Rust. Not original code.
//!   - the play menu, screen 9 (game/new_playmenu.cpp, Sum.exe 0x421590-0x421dd3): all 16 functions;
//!   - the help pages, screen 22 (game/new_help.cpp, 0x40bf30-0x40cb55): the four page drawers, the seven screen
//!     functions and the folded help_mouse_in_panel (12). The five init_strptrs_* dynamic initialisers that build the
//!     key tables stay C++ (static initialisers).
//!
//! The data stays C++'s: the play menu's button table and records, mouse mode, pressed button and flags; the help
//! page, the pause flags, the background bitmap, the five key tables (pairs of localize_strings slot addresses), the
//! panel rectangles and the page drawer table, read and written here by their plain names. Every call into other C++
//! goes through the glue's extern "C" shims (ui_screens_cb_*, modern/rust_ui_screens.cpp). Exports:
//! rs_ui_screens_<name>.
//!
//! Float semantics (-ffp-eval-method=double): the scaled bitmap size `(int)(b->w * scale + 0.5f)` is int and float to
//! double, a double multiply and add, cvttsd2si (as mainmenu.rs). No other float arithmetic: the 1.0f sound volumes
//! are passed as they are.
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic):
//! ui_bitmap_suffix_tga[ui_hires], pos[resolution_index], help_origin / help_size[resolution_index],
//! help_bkgrnd_names[ui_hires]; playmenu_update_buttons reads record pressed + 1 when the pressed entry's table flags
//! have bit 4 (only entry 7, so record 8: in range for the shipped table).

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_PLAYMENU_LOAD_BITMAPS: usize = 0;
pub const C_PLAYMENU_INIT: usize = 1;
pub const C_PLAYMENU_LEAVE: usize = 2;
pub const C_PLAYMENU_FRAME: usize = 3;
pub const C_PLAYMENU_HANDLE_CLICK: usize = 4;
pub const C_PLAYMENU_UPDATE_BUTTONS: usize = 5;
pub const C_PLAYMENU_BUTTON_ACTION: usize = 6;
pub const C_PLAYMENU_CONFIRM_NEW_GAME: usize = 7;
pub const C_MAINMENU_CONFIRM_NEW_GAME_CB: usize = 8;
pub const C_PLAYMENU_OPEN_SAVE: usize = 9;
pub const C_OPEN_SAVELOAD_SCREEN: usize = 10;
pub const C_PLAYMENU_CONFIRM_QUIT: usize = 11;
pub const C_MAINMENU_CONFIRM_QUIT_CB: usize = 12;
pub const C_PLAYMENU_DRAW: usize = 13;
pub const C_PLAYMENU_MOUSE_IN_PANEL: usize = 14;
pub const C_GAME_ABANDON_TO_MENU: usize = 15;
pub const C_HELP_DRAW_PAGE_MOUSE: usize = 16;
pub const C_HELP_DRAW_PAGE_KEYBOARD1: usize = 17;
pub const C_HELP_DRAW_PAGE_KEYBOARD2: usize = 18;
pub const C_HELP_DRAW_PAGE_AUTOMAP: usize = 19;
pub const C_HELP_RESET_PAGE: usize = 20;
pub const C_HELP_INIT: usize = 21;
pub const C_HELP_LEAVE: usize = 22;
pub const C_HELP_MOUSE_IN_PANEL: usize = 23;
pub const C_HELP_FRAME: usize = 24;
pub const C_HELP_PREV_PAGE: usize = 25;
pub const C_HELP_NEXT_PAGE: usize = 26;
pub const C_HELP_DRAW: usize = 27;
pub const C_COUNT: usize = 28;
rs_counters!(rs_ui_screens_counters, UiScreensCounters, C_COUNT);

#[allow(dead_code)]
const PLAYMENU_NUM_BUTTONS: usize = 9;

// The keys (vsdk/os/key.h).
#[allow(dead_code)]
mod key {
    pub const ESC: i32 = 0x01;
    pub const ENTER: i32 = 0x1c;
    pub const SPACE: i32 = 0x39;
    pub const PAD8: i32 = 0x48;
    pub const PAD4: i32 = 0x4b;
    pub const PAD6: i32 = 0x4d;
    pub const PAD2: i32 = 0x50;
    pub const UP: i32 = 0xc8;
    pub const PAGEUP: i32 = 0xc9;
    pub const LEFT: i32 = 0xcb;
    pub const RIGHT: i32 = 0xcd;
    pub const DOWN: i32 = 0xd0;
    pub const PAGEDOWN: i32 = 0xd1;
}

/// ui_button_def (summoner/interface/interface.h): 0x40 bytes.
#[repr(C)]
pub struct ButtonDef {
    pub name: [c_char; 0x24],
    pub pos: [[i32; 2]; 3],
    pub flags: i32,
}
const _: () = assert!(core::mem::size_of::<ButtonDef>() == 0x40);
const _: () = assert!(core::mem::offset_of!(ButtonDef, pos) == 0x24 && core::mem::offset_of!(ButtonDef, flags) == 0x3c);

/// ui_button_state: 0x18 bytes.
#[repr(C)]
pub struct ButtonState {
    pub flags: i32,
    pub bitmap: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
const _: () = assert!(core::mem::size_of::<ButtonState>() == 0x18);
const _: () = assert!(core::mem::offset_of!(ButtonState, bitmap) == 4 && core::mem::offset_of!(ButtonState, w) == 0x10);

/// help_point / help_rect_size (game/new_help.cpp): two ints.
#[repr(C)]
pub struct IntPair {
    pub a: i32,
    pub b: i32,
}
const _: () = assert!(core::mem::size_of::<IntPair>() == 8);

/// The scaled size of a bitmap: int and float to double, one multiply and add in double, then cvttsd2si, as clang
/// compiles `(int)(b->w * scale + 0.5f)` under -ffp-eval-method=double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// help_frame's page keys: -1 previous, 1 next, 0 neither (the jump table at 0x40c928).
#[inline(always)]
pub fn help_page_key(k: i32) -> i32 {
    match k {
        key::PAD8 | key::PAD4 | key::UP | key::PAGEUP | key::LEFT => -1,
        key::ENTER | key::SPACE | key::PAD6 | key::PAD2 | key::RIGHT | key::DOWN | key::PAGEDOWN => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_size_is_f64() {
        let mut found = 0;
        for &s in &[1.3333334f32, 0.7, 1.6, 2.0833333, 3.1] {
            for w in 0..2048 {
                if ((w as f32) * s + 0.5f32) as i32 != scaled_size(w, s) {
                    found += 1;
                }
            }
        }
        assert!(found > 0);
        assert_eq!(scaled_size(100, 2.5), 250);
    }
    #[test]
    fn page_keys() {
        assert_eq!(help_page_key(key::LEFT), -1);
        assert_eq!(help_page_key(key::PAGEDOWN), 1);
        assert_eq!(help_page_key(key::ESC), 0);
        assert_eq!(help_page_key(0), 0);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::c_void;

extern "C" {
    // The play menu's data (game/new_playmenu.cpp).
    static mut playmenu_button_table: [ButtonDef; PLAYMENU_NUM_BUTTONS];
    static mut playmenu_buttons: [ButtonState; PLAYMENU_NUM_BUTTONS];
    static mut playmenu_mouse_mode: i32;
    static mut playmenu_pressed_button: i32;
    static mut playmenu_flags: u32;
    // The help screen's data (game/new_help.cpp).
    static mut help_paused_game: i32;
    static mut help_page: i32;
    static mut help_bkgrnd_bm: i32;
    static help_origin: [IntPair; 3];
    static help_size: [IntPair; 3];
    static help_bkgrnd_names: [*const c_char; 2];
    static help_page_draw_table: [Option<unsafe extern "C" fn()>; 4];
    static help_mouse_lines: [[*mut *mut c_char; 2]; 8];
    static help_camera_lines: [[*mut *mut c_char; 2]; 3];
    static help_keyboard1_lines: [[*mut *mut c_char; 2]; 13];
    static help_keyboard2_lines: [[*mut *mut c_char; 2]; 10];
    static help_automap_lines: [[*mut *mut c_char; 2]; 4];
    // Other units' data read by the units.
    static mut game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static player_input: [u32; 3];
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static cur_level_index: i32;
    static mp_local_player: *mut c_void;
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;      // gr::Mode, one dword
    static mut ui_color_green: u8;   // Color: only its address is passed
    static mut ui_color_white: u8;
    static mut ui_color_text: u8;

    // The glue's shims (modern/rust_ui_screens.cpp).
    static ui_screens_cb_ptr_confirm_new_game_cb: extern "C" fn(i32);
    static ui_screens_cb_ptr_confirm_quit_cb: extern "C" fn(i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_ui_get_scale")] fn ui_screens_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_gadget_progress_update")] fn ui_screens_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_bitmaps_load")] fn ui_screens_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_bitmaps_get_dimensions")] fn ui_screens_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_level_load_game_is_paused")] fn ui_screens_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_level_load_game_pause")] fn ui_screens_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_level_load_game_unpause")] fn ui_screens_cb_game_unpause();
    fn ui_screens_cb_ui_screen_stop_player();
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_ui_message_box_is_active")] fn ui_screens_cb_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_point_in_rect")] fn ui_screens_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_input_os_mouse_was_pressed")] fn ui_screens_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_input_os_mouse_is_down")] fn ui_screens_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_input_os_mouse_get_delta")] fn ui_screens_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_inventory_interface_close_screen")] fn ui_screens_cb_interface_close_screen();
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_interface_set_screen")] fn ui_screens_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_game_sound_game_play_sound")] fn ui_screens_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_mainmenu_ui_open_options")] fn ui_screens_cb_ui_open_options();
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_mainmenu_start_new_game")] fn ui_screens_cb_mainmenu_start_new_game();
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_ui_message_box_show")] fn ui_screens_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                         buttons: *mut *mut c_char, callback: Option<extern "C" fn(i32)>, flags: i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ls_core_savegame_location_allowed")] fn ui_screens_cb_savegame_location_allowed() -> i32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ls_core_level_format_display_name")] fn ui_screens_cb_level_format_display_name(out: *mut c_char, level: i32);
    fn ui_screens_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn ui_screens_cb_sprintf_str(out: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32;
    fn ui_screens_cb_sprintf_2i(out: *mut c_char, fmt: *const c_char, a: i32, b: i32) -> i32;
    fn ui_screens_cb_cur_character_flags() -> u32;
    fn ui_screens_cb_local_player_handle() -> i32;
    fn ui_screens_cb_mp_player_flags(p: *mut c_void) -> u32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_living_from_handle")] fn ui_screens_cb_living_from_handle(handle: i32) -> *mut c_void;
    fn ui_screens_cb_character_xp_death_penalty(c: *mut c_void);
    fn ui_screens_cb_mp_player_disconnected(reason: i32, quit: bool);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_game_misc_gameseq_set_state")] fn ui_screens_cb_gameseq_set_state(state: i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_gr2d_set_color")] fn ui_screens_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_gr2d_set_color_ptr")] fn ui_screens_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_ui_core_ui_bitmap_scaled")] fn ui_screens_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_gr2d_get_font_height")] fn ui_screens_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_gr2d_get_string_size")] fn ui_screens_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn ui_screens_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_ui_screens", link_name = "rs_localize_string_or_invalid")] fn ui_screens_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
}

const KEY_ESC: i32 = key::ESC;

#[inline(always)]
unsafe fn pm_button(i: usize) -> *mut ButtonState {
    (core::ptr::addr_of_mut!(playmenu_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn pm_def(i: usize) -> *mut ButtonDef {
    (core::ptr::addr_of_mut!(playmenu_button_table) as *mut ButtonDef).add(i)
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    ui_screens_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(core::ptr::addr_of!(localize_strings) as *const *mut c_char).add(id)
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
/// strcpy(dst, src) on raw bytes (no bound beyond the C's own).
unsafe fn c_cpy(dst: *mut c_char, src: *const c_char) {
    let mut k = 0;
    loop {
        let c = *src.add(k);
        *dst.add(k) = c;
        if c == 0 {
            break;
        }
        k += 1;
    }
}

// ---- The play menu (screen 9) -----------------------------------------------------------------------------------------

/// 0x421590 playmenu_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_load_bitmaps() {
    count(C_PLAYMENU_LOAD_BITMAPS);
    let scale = ui_screens_cb_ui_get_scale();
    for i in 0..PLAYMENU_NUM_BUTTONS {
        let b = pm_button(i);
        let d = pm_def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        ui_screens_cb_progress_update(0);
        let name = core::ptr::addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            let mut filename = [0 as c_char; 128];
            let f = filename.as_mut_ptr();
            c_cpy(f, name);
            let suffix = *(core::ptr::addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize);
            c_cpy(f.add(c_len(f)), suffix);
            (*b).bitmap = ui_screens_cb_bm_load(f, path_interface, -1);
        } else {
            (*b).bitmap = -1;
        }
        let pos = (core::ptr::addr_of!((*d).pos) as *const [i32; 2]).offset(resolution_index as isize);
        (*b).x = (*pos)[0];
        (*b).y = (*pos)[1];
        if (*b).bitmap >= 0 {
            ui_screens_cb_bm_get_dimensions((*b).bitmap, core::ptr::addr_of_mut!((*b).w), core::ptr::addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
        } else {
            (*b).w = 0;
            (*b).h = 0;
        }
        if i == 0 {
            (*b).flags |= 1;
        }
    }
}

/// 0x4216f0 playmenu_init: pauses the game (single player) or stops the player; New, Save and Load are disabled in
/// multiplayer.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_init() {
    count(C_PLAYMENU_INIT);
    playmenu_flags = 0;
    if (game_flags & 1) != 0 {
        if !ui_screens_cb_game_is_paused() {
            playmenu_flags |= 1;
            ui_screens_cb_game_pause(0, 0);
        }
    } else {
        ui_screens_cb_ui_screen_stop_player();
    }
    if (game_flags & 2) != 0 {
        (*pm_button(3)).flags |= 4;
        (*pm_button(4)).flags |= 4;
        (*pm_button(2)).flags |= 4;
    } else {
        (*pm_button(3)).flags &= !4;
        (*pm_button(4)).flags &= !4;
        (*pm_button(2)).flags &= !4;
    }
    playmenu_mouse_mode = 0;
}

/// 0x4217b0 playmenu_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_leave() {
    count(C_PLAYMENU_LEAVE);
    if (playmenu_flags & 1) != 0 {
        ui_screens_cb_game_unpause();
    }
}

/// 0x4217c0 playmenu_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_frame(key: i32) -> i32 {
    count(C_PLAYMENU_FRAME);
    for i in 0..PLAYMENU_NUM_BUTTONS {
        (*pm_button(i)).flags &= !2;
    }
    if (player_input[0] & 0x10) != 0 {
        return key;
    }
    if ui_screens_cb_ui_message_box_is_active() {
        return key;
    }
    match playmenu_mouse_mode {
        1 => {
            rs_ui_screens_playmenu_update_buttons();
            key
        }
        0 => rs_ui_screens_playmenu_handle_click(key),
        _ => key,
    }
}

/// 0x421820 playmenu_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_handle_click(key: i32) -> i32 {
    count(C_PLAYMENU_HANDLE_CLICK);
    playmenu_pressed_button = -1;
    (*pm_button(0)).flags |= 2;
    for i in 0..PLAYMENU_NUM_BUTTONS {
        let d = pm_def(i);
        let b = pm_button(i);
        if ((*b).flags & 4) == 0
            && ((*d).flags & 7) != 0
            && ui_screens_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h)
        {
            playmenu_pressed_button = i as i32;
            (*b).flags |= 2;
            if (2..=4).contains(&i) {
                (*pm_button(1)).flags |= 2;
            }
            if ((*d).flags & 6) != 0 && ui_screens_cb_mouse_was_pressed(0) {
                playmenu_mouse_mode = 1;
                return key;
            }
            break;
        }
    }
    if key == KEY_ESC {
        ui_screens_cb_interface_close_screen();
        sound(0x24);
        return 0;
    }
    key
}

/// 0x421900 playmenu_update_buttons: an entry with table flag 4 (the close hot spot) tests and lights the next record.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_update_buttons() {
    count(C_PLAYMENU_UPDATE_BUTTONS);
    let p = playmenu_pressed_button;
    if p >= 0 && p < PLAYMENU_NUM_BUTTONS as i32 {
        let b = if ((*pm_def(p as usize)).flags & 4) != 0 { pm_button(p as usize + 1) } else { pm_button(p as usize) };
        if ui_screens_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
            if (2..=4).contains(&p) {
                (*pm_button(1)).flags |= 2;
            }
        }
        if ui_screens_cb_mouse_is_down(0) {
            return;
        }
        if ((*b).flags & 2) != 0 {
            rs_ui_screens_playmenu_button_action(playmenu_pressed_button);
        }
    }
    playmenu_mouse_mode = 0;
}

/// 0x4219c0 playmenu_button_action (jump table 0x421a7c for buttons 2..7).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_button_action(button: i32) {
    count(C_PLAYMENU_BUTTON_ACTION);
    match button {
        2 => {
            rs_ui_screens_playmenu_confirm_new_game();
            sound(0x23);
        }
        3 => {
            rs_ui_screens_playmenu_open_save();
            sound(0x23);
        }
        4 => {
            rs_ui_screens_open_saveload_screen();
            sound(0x23);
        }
        5 => {
            ui_screens_cb_ui_open_options();
            sound(0x23);
        }
        6 => {
            rs_ui_screens_playmenu_confirm_quit();
            sound(0x23);
        }
        7 => {
            ui_screens_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x421aa0 playmenu_confirm_new_game.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_confirm_new_game() {
    count(C_PLAYMENU_CONFIRM_NEW_GAME);
    let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)]; // "Yes", "No"
    ui_screens_cb_ui_message_box_show(xstr(756), xstr(682), -1, -1, 2, buttons.as_mut_ptr(),
                                      Some(ui_screens_cb_ptr_confirm_new_game_cb), 0);
}

/// 0x421ae0 mainmenu_confirm_new_game_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_mainmenu_confirm_new_game_cb(button: i32) {
    count(C_MAINMENU_CONFIRM_NEW_GAME_CB);
    if button == 0 {
        ui_screens_cb_mainmenu_start_new_game();
        game_flags |= 0x8000;
    }
}

/// One "OK" message box with the title "Warning" (playmenu_open_save's cases 1..).
unsafe fn warning_box(text: *const c_char) {
    let mut buttons: [*mut c_char; 1] = [xstr(231)]; // "OK"
    ui_screens_cb_ui_message_box_show(xstr(645), text, -1, -1, 1, buttons.as_mut_ptr(), None, 0);
}

/// 0x421b00 playmenu_open_save (jump table 0x421c68 for 0..3). Case 0 passes a pointer to a "save" byte (true); the
/// C++ writes only save[0], the Rust zero-fills the rest (the callee reads only save[0]).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_open_save() {
    count(C_PLAYMENU_OPEN_SAVE);
    match ui_screens_cb_savegame_location_allowed() {
        0 => {
            let mut save = [0u8; 4];
            save[0] = 1;
            ui_screens_cb_interface_set_screen(8, save.as_mut_ptr() as *mut c_void);
        }
        1 => warning_box(xstr(657)),
        2 => {
            let mut level_name = [0 as c_char; 128];
            let mut text = [0 as c_char; 128];
            let mut buttons: [*mut c_char; 1] = [xstr(231)];
            ui_screens_cb_level_format_display_name(level_name.as_mut_ptr(), cur_level_index);
            if ui_screens_cb_stricmp(level_name.as_ptr(), c"unknown".as_ptr()) == 0 {
                // MODERN_BUILD: the translated text is not used as a format.
                ui_screens_cb_sprintf_str(text.as_mut_ptr(), c"%s".as_ptr(), xstr(658));
            } else {
                ui_screens_cb_sprintf_str(text.as_mut_ptr(), xstr(659), level_name.as_ptr());
            }
            ui_screens_cb_ui_message_box_show(xstr(645), text.as_ptr(), -1, -1, 1, buttons.as_mut_ptr(), None, 0);
        }
        3 => warning_box(xstr(660)),
        _ => warning_box(xstr(661)),
    }
}

/// 0x421c80 open_saveload_screen: the "save" byte false (load).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_open_saveload_screen() {
    count(C_OPEN_SAVELOAD_SCREEN);
    let mut save = [0u8; 4];
    ui_screens_cb_interface_set_screen(8, save.as_mut_ptr() as *mut c_void);
}

/// 0x421ca0 playmenu_confirm_quit.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_confirm_quit() {
    count(C_PLAYMENU_CONFIRM_QUIT);
    let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)];
    ui_screens_cb_ui_message_box_show(xstr(681), xstr(682), -1, -1, 2, buttons.as_mut_ptr(),
                                      Some(ui_screens_cb_ptr_confirm_quit_cb), 0);
}

/// 0x421ce0 mainmenu_confirm_quit_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_mainmenu_confirm_quit_cb(button: i32) {
    count(C_MAINMENU_CONFIRM_QUIT_CB);
    if button == 0 {
        rs_ui_screens_game_abandon_to_menu();
    }
}

/// 0x421cf0 playmenu_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_draw() {
    count(C_PLAYMENU_DRAW);
    ui_screens_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..PLAYMENU_NUM_BUTTONS {
        let b = pm_button(i);
        if ((*b).flags & 3) != 0 {
            ui_screens_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
}

/// 0x421d40 playmenu_mouse_in_panel: the background record.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_playmenu_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_PLAYMENU_MOUSE_IN_PANEL);
    let b = pm_button(0);
    ui_screens_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

/// 0x421d70 game_abandon_to_menu: a dead party leader pays the XP penalty; in multiplayer the local player leaves
/// (reason 2 when hosting), else back to state 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_game_abandon_to_menu() {
    count(C_GAME_ABANDON_TO_MENU);
    if (ui_screens_cb_cur_character_flags() & 0x80) != 0 {
        let c = ui_screens_cb_living_from_handle(ui_screens_cb_local_player_handle());
        ui_screens_cb_character_xp_death_penalty(c);
    }
    if (game_flags & 2) != 0 {
        if !mp_local_player.is_null() && (ui_screens_cb_mp_player_flags(mp_local_player) & 1) != 0 {
            ui_screens_cb_mp_player_disconnected(2, false);
        } else {
            ui_screens_cb_mp_player_disconnected(0, false);
        }
    } else {
        ui_screens_cb_gameseq_set_state(1);
    }
}

// ---- The help pages (screen 22) ---------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn origin() -> *const IntPair {
    (core::ptr::addr_of!(help_origin) as *const IntPair).offset(resolution_index as isize)
}
#[inline(always)]
unsafe fn size() -> *const IntPair {
    (core::ptr::addr_of!(help_size) as *const IntPair).offset(resolution_index as isize)
}
#[inline(always)]
unsafe fn green() -> *mut c_void {
    core::ptr::addr_of_mut!(ui_color_green) as *mut c_void
}
#[inline(always)]
unsafe fn white() -> *mut c_void {
    core::ptr::addr_of_mut!(ui_color_white) as *mut c_void
}

/// The key / description rows of one table: the key at the left edge, the description right-aligned to the panel.
unsafe fn help_rows(rows: *const [*mut *mut c_char; 2], n: usize, mut y: i32, fh: i32) -> i32 {
    let mut w = 0i32;
    let mut h = 0i32;
    for i in 0..n {
        let row = &*rows.add(i);
        ui_screens_cb_gr_get_string_size(&mut w, &mut h, ui_screens_cb_localize_string_or_invalid(row[1]), -1, -1);
        ui_screens_cb_gr_string((*origin()).a, y, ui_screens_cb_localize_string_or_invalid(row[0]), -1, gr_string_mode);
        ui_screens_cb_gr_string((*origin()).a + (*size()).a - w, y, ui_screens_cb_localize_string_or_invalid(row[1]), -1,
                                gr_string_mode);
        y += fh + 2;
    }
    y
}

/// A page with one heading and one table (pages 1-3).
unsafe fn help_page_one_table(title: usize, rows: *const [*mut *mut c_char; 2], n: usize) {
    let mut y = (*origin()).b;
    let fh = ui_screens_cb_gr_get_font_height(-1);
    ui_screens_cb_gr_set_color_ptr(green());
    ui_screens_cb_gr_string(0x8000, y, xstr(title), -1, gr_string_mode);
    y += fh * 3 / 2;
    ui_screens_cb_gr_set_color_ptr(white());
    help_rows(rows, n, y, fh);
}

/// 0x40c2b0 help page 0: the mouse and the camera.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_draw_page_mouse() {
    count(C_HELP_DRAW_PAGE_MOUSE);
    let mut y = (*origin()).b;
    let fh = ui_screens_cb_gr_get_font_height(-1);
    ui_screens_cb_gr_set_color_ptr(green());
    ui_screens_cb_gr_string(0x8000, y, xstr(907), -1, gr_string_mode); // "Mouse Controls"
    y += fh * 3 / 2;
    ui_screens_cb_gr_set_color_ptr(white());
    y = help_rows(core::ptr::addr_of!(help_mouse_lines) as *const _, 8, y, fh);
    y += fh * 2;
    ui_screens_cb_gr_set_color_ptr(green());
    ui_screens_cb_gr_string(0x8000, y, xstr(908), -1, gr_string_mode); // "Camera Controls"
    y += fh * 2;
    ui_screens_cb_gr_set_color_ptr(white());
    help_rows(core::ptr::addr_of!(help_camera_lines) as *const _, 3, y, fh);
}

/// 0x40c4a0 help page 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_draw_page_keyboard1() {
    count(C_HELP_DRAW_PAGE_KEYBOARD1);
    help_page_one_table(909, core::ptr::addr_of!(help_keyboard1_lines) as *const _, 13); // "Keyboard Controls"
}

/// 0x40c5b0 help page 2 (the same title as page 1).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_draw_page_keyboard2() {
    count(C_HELP_DRAW_PAGE_KEYBOARD2);
    help_page_one_table(909, core::ptr::addr_of!(help_keyboard2_lines) as *const _, 10);
}

/// 0x40c6c0 help page 3.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_draw_page_automap() {
    count(C_HELP_DRAW_PAGE_AUTOMAP);
    help_page_one_table(910, core::ptr::addr_of!(help_automap_lines) as *const _, 4); // "Automap Controls"
}

/// 0x40c7d0 help_reset_page.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_reset_page() {
    count(C_HELP_RESET_PAGE);
    help_page = 0;
}

/// 0x40c7e0 help_init; in_game is (previous screen != 14, the main menu).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_init(in_game: bool) {
    count(C_HELP_INIT);
    help_paused_game = 0;
    if in_game {
        if (game_flags & 1) != 0 {
            if !ui_screens_cb_game_is_paused() {
                help_paused_game |= 1;
                ui_screens_cb_game_pause(0, 0);
            }
        } else {
            ui_screens_cb_ui_screen_stop_player();
        }
    } else {
        help_paused_game = 2;
    }
    let name = *(core::ptr::addr_of!(help_bkgrnd_names) as *const *const c_char).offset(ui_hires as isize);
    help_bkgrnd_bm = ui_screens_cb_bm_load(name, -1, -1);
}

/// 0x40c850 help_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_leave() {
    count(C_HELP_LEAVE);
    if (help_paused_game & 1) != 0 {
        ui_screens_cb_game_unpause();
    }
}

/// folded (0x4063a0, ui_return_true) help_mouse_in_panel: the screen has no panel of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_HELP_MOUSE_IN_PANEL);
    true
}

/// 0x40c860 help_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_frame(key: i32) -> i32 {
    count(C_HELP_FRAME);
    if key == KEY_ESC {
        if (help_paused_game & 2) != 0 {
            ui_screens_cb_interface_set_screen(14, core::ptr::null_mut());
        } else {
            ui_screens_cb_interface_set_screen(0, core::ptr::null_mut());
        }
        sound(0x24);
        return 0;
    }
    match help_page_key(key) {
        -1 => {
            rs_ui_screens_help_prev_page();
            sound(0x25);
            return 0;
        }
        1 => {
            rs_ui_screens_help_next_page();
            sound(0x25);
            return 0;
        }
        _ => {}
    }
    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    ui_screens_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz < 0 {
        rs_ui_screens_help_next_page();
        sound(0x25);
    } else if dz > 0 {
        rs_ui_screens_help_prev_page();
        sound(0x25);
    }
    key
}

/// 0x40ca10 help_prev_page.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_prev_page() {
    count(C_HELP_PREV_PAGE);
    help_page -= 1;
    if help_page < 0 {
        help_page = 3;
    }
}

/// 0x40ca30 help_next_page.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_next_page() {
    count(C_HELP_NEXT_PAGE);
    help_page += 1;
    if help_page == 4 {
        help_page = 0;
    }
}

/// 0x40ca50 help_draw: the background, the page (through the C++'s drawer table), the two footer lines.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_screens_help_draw() {
    count(C_HELP_DRAW);
    let mut page_text = [0 as c_char; 32];
    let mut text = [0 as c_char; 256];
    let fh = ui_screens_cb_gr_get_font_height(-1);
    ui_screens_cb_gr_set_color(255, 255, 255, 255);
    ui_screens_cb_ui_bitmap_scaled(help_bkgrnd_bm, 0, 0, gr_bitmap_wrap_mode);
    if help_page >= 0 && help_page < 4 {
        if let Some(f) = *(core::ptr::addr_of!(help_page_draw_table) as *const Option<unsafe extern "C" fn()>)
            .add(help_page as usize)
        {
            f();
        }
    }
    let y = (*origin()).b + (*size()).b - (fh * 2 + 2);
    ui_screens_cb_gr_set_color_ptr(core::ptr::addr_of_mut!(ui_color_text) as *mut c_void);
    c_cpy(text.as_mut_ptr(), xstr(911)); // "Press Left or Right arrow key to change pages"
    ui_screens_cb_gr_string(0x8000, y, text.as_ptr(), -1, gr_string_mode);
    ui_screens_cb_sprintf_2i(page_text.as_mut_ptr(), xstr(912), help_page + 1, 4); // "Page %d/%d"
    ui_screens_cb_gr_string(0x8000, y + fh + 2, page_text.as_ptr(), -1, gr_string_mode);
}
}
