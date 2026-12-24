//! Round 5 of the Rust port, pilot mainmenu (2026-12-15; src/rust/notes/mainmenu.md): game/new_mainmenu.cpp, the main
//! menu (screen 14), in Rust. Not original code.
//!
//! All 15 functions of the unit: the 13 compiled ones (0x41d740-0x41ddde) and the two the original's linker folded
//! into shared copies (mainmenu_leave, mainmenu_mouse_in_panel). The data stays C++'s: the button table
//! (mainmenu_button_table), the button records (mainmenu_buttons), mainmenu_mouse_mode and mainmenu_pressed_button,
//! read and written here by their plain names. Every call into other C++ goes through the glue's extern "C" shims
//! (rs_mainmenu_cb_*, modern/rust_mainmenu.cpp). Exports: rs_mainmenu_<name>.
//!
//! Float semantics (the 64-bit build compiles with -ffp-eval-method=double): `(int)(b->w * scale + 0.5f)` is int to
//! double, float to double, a double multiply and add, then cvttsd2si (clang's code, read on 2026-12-15).
//!
//! Index: mainmenu_update_buttons tests pressed + 1 for pressed < 13, so pressed 12 would read record 13, one past the
//! array (in Sum.exe the bytes of mainmenu_mouse_mode). mainmenu_handle_click only ever stores -1 or an index whose
//! table entry has flag 1 (the odd ones 1..11), so it is not reached; the Rust keeps the C++'s raw pointer arithmetic
//! there instead of a checked index (no panic, the same out-of-range read if it ever happened).

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_LOAD_BITMAPS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_LEAVE: usize = 2;
pub const C_MOUSE_IN_PANEL: usize = 3;
pub const C_FRAME: usize = 4;
pub const C_HANDLE_CLICK: usize = 5;
pub const C_START_NEW_GAME: usize = 6;
pub const C_CHECK_NETWORK: usize = 7;
pub const C_CHECK_NETWORK_CB: usize = 8;
pub const C_CHECK_NETWORK_CB2: usize = 9;
pub const C_UI_OPEN_OPTIONS: usize = 10;
pub const C_QUIT: usize = 11;
pub const C_UPDATE_BUTTONS: usize = 12;
pub const C_BUTTON_ACTION: usize = 13;
pub const C_DRAW: usize = 14;
pub const C_COUNT: usize = 15;
rs_counters!(rs_mainmenu_counters, MainmenuCounters, C_COUNT);

#[allow(dead_code)]
const NUM_BUTTONS: usize = 13;

// The keys (vsdk/os/key.h).
#[allow(dead_code)]
const KEY_ESC: i32 = 0x01;
#[allow(dead_code)]
const KEY_Q: i32 = 0x10;
#[allow(dead_code)]
const KEY_S: i32 = 0x1f;
#[allow(dead_code)]
const KEY_L: i32 = 0x26;
#[allow(dead_code)]
const KEY_N: i32 = 0x31;
#[allow(dead_code)]
const KEY_M: i32 = 0x32;
#[allow(dead_code)]
const KEY_F1: i32 = 0x3b;
#[allow(dead_code)]
const KEY_F2: i32 = 0x3c;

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


/// The scaled size of a bitmap (mainmenu_load_bitmaps): int and float to double, one multiply and add in double, then
/// cvttsd2si, as clang compiles `(int)(b->w * scale + 0.5f)` under -ffp-eval-method=double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_size_is_f64() {
        // Sizes where an f32 evaluation ((float)w * scale rounded, + 0.5f rounded) truncates differently: the test
        // would catch an f32 port.
        let mut found = 0;
        for &s in &[1.3333334f32, 0.7, 1.6, 2.0833333, 3.1] {
            for w in 0..2048 {
                let f32way = ((w as f32) * s + 0.5f32) as i32;
                if f32way != scaled_size(w, s) {
                    found += 1;
                }
            }
        }
        assert!(found > 0);
        assert_eq!(scaled_size(100, 2.5), 250);
        assert_eq!(scaled_size(3, 0.5), 2);
        assert_eq!(scaled_size(0, f32::NAN), i32::MIN);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::c_char;
use core::ffi::c_void;

extern "C" {
    // The unit's data (game/new_mainmenu.cpp).
    static mut mainmenu_button_table: [ButtonDef; NUM_BUTTONS];
    static mut mainmenu_buttons: [ButtonState; NUM_BUTTONS];
    static mut mainmenu_mouse_mode: i32;
    static mut mainmenu_pressed_button: i32;
    // Other units' data read by the unit.
    static mut play_intro_movies: u8; // bool
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static nw_network_status: i32;
    static nw_networking_ok: i32;
    static nw_winsock_started: i32;
    static conversation_save_table: [*mut c_void; 357 * 4];
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword

    // The glue's shims (modern/rust_mainmenu.cpp).
    static rs_mainmenu_cb_network_cb: extern "C" fn(i32);
    static rs_mainmenu_cb_network_cb2: extern "C" fn(i32);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_core_ui_get_scale")] fn rs_mainmenu_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_bitmaps_load")] fn rs_mainmenu_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_bitmaps_get_dimensions")] fn rs_mainmenu_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    fn rs_mainmenu_cb_movie_play(name: *const c_char);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "_Z18snd_is_eax_enabledv")] fn rs_mainmenu_cb_snd_is_eax_enabled() -> bool;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_game_sound_music_find_by_name")] fn rs_mainmenu_cb_music_find_by_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_game_sound_music_play")] fn rs_mainmenu_cb_music_play(index: i32, looping: bool);
    fn rs_mainmenu_cb_empty_frame_hook();
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_core_point_in_rect")] fn rs_mainmenu_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_input_os_mouse_was_pressed")] fn rs_mainmenu_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_input_os_mouse_is_down")] fn rs_mainmenu_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_game_sound_game_play_sound")] fn rs_mainmenu_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_screens_open_saveload_screen")] fn rs_mainmenu_cb_open_saveload_screen();
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_hud_key_help")] fn rs_mainmenu_cb_hud_key_help();
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ls_temples_goto_credits")] fn rs_mainmenu_cb_goto_credits();
    fn rs_mainmenu_cb_level_name(index: i32) -> *const c_char;
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_visibility_states_game_change_level")] fn rs_mainmenu_cb_game_change_level(name: *const c_char, arg: *mut c_void);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_core_ui_message_box_show")] fn rs_mainmenu_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                          buttons: *mut *mut c_char, callback: extern "C" fn(i32), flags: i32);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_game_misc_gameseq_set_state")] fn rs_mainmenu_cb_gameseq_set_state(state: i32);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_core_interface_set_screen")] fn rs_mainmenu_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_gr2d_set_color")] fn rs_mainmenu_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_mainmenu", link_name = "rs_ui_core_ui_bitmap_scaled")] fn rs_mainmenu_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
}

#[inline(always)]
unsafe fn button(i: usize) -> *mut ButtonState {
    (core::ptr::addr_of_mut!(mainmenu_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn def(i: usize) -> *mut ButtonDef {
    (core::ptr::addr_of_mut!(mainmenu_button_table) as *mut ButtonDef).add(i)
}
#[inline(always)]
unsafe fn click_sound(handle: i32) {
    rs_mainmenu_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}

// strlen / strcpy / strchr / strcat on raw bytes, as the C++ (no bounds beyond the C's own).
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}

/// 0x41d740 mainmenu_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = rs_mainmenu_cb_ui_get_scale();
    let mut filename = [0 as c_char; 128];
    let f = filename.as_mut_ptr();
    for i in 0..NUM_BUTTONS {
        let b = button(i);
        let d = def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        let name = core::ptr::addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            // strcpy
            let mut k = 0;
            loop {
                let c = *name.add(k);
                *f.add(k) = c;
                if c == 0 {
                    break;
                }
                k += 1;
            }
            // strchr(filename, '.')
            let mut has_dot = false;
            let mut j = 0;
            while *f.add(j) != 0 {
                if *f.add(j) == b'.' as c_char {
                    has_dot = true;
                    break;
                }
                j += 1;
            }
            let scaled;
            if !has_dot {
                scaled = true;
                // strcat(filename, ui_bitmap_suffix_tga[ui_hires])
                let suffix = *(core::ptr::addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize);
                let mut end = c_len(f);
                let mut s = 0;
                loop {
                    let c = *suffix.add(s);
                    *f.add(end) = c;
                    if c == 0 {
                        break;
                    }
                    end += 1;
                    s += 1;
                }
            } else {
                scaled = false;
            }
            (*b).bitmap = rs_mainmenu_cb_bm_load(f, path_interface, -1);
            let pos = (core::ptr::addr_of!((*d).pos) as *const [i32; 2]).offset(resolution_index as isize);
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            rs_mainmenu_cb_bm_get_dimensions((*b).bitmap, core::ptr::addr_of_mut!((*b).w), core::ptr::addr_of_mut!((*b).h));
            if scaled {
                (*b).w = scaled_size((*b).w, scale);
                (*b).h = scaled_size((*b).h, scale);
            }
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
}

/// 0x41d8b0 mainmenu_init.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_init() {
    count(C_INIT);
    mainmenu_mouse_mode = 0;
    mainmenu_pressed_button = -1;
    if play_intro_movies != 0 {
        rs_mainmenu_cb_movie_play(c"vlogo.bik".as_ptr());
        if rs_mainmenu_cb_snd_is_eax_enabled() {
            rs_mainmenu_cb_movie_play(c"eaxlogo.bik".as_ptr());
        }
        play_intro_movies = 0;
    }
    let music = rs_mainmenu_cb_music_find_by_name(c"Title".as_ptr());
    rs_mainmenu_cb_music_play(music, true);
}

/// folded (0x4f13e0, empty_function) mainmenu_leave: empty.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_leave() {
    count(C_LEAVE);
}

/// folded (0x4063a0, ui_return_true) mainmenu_mouse_in_panel: the screen has no panel of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    true
}

/// 0x41d910 mainmenu_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_frame(key: i32) -> i32 {
    count(C_FRAME);
    for i in 0..NUM_BUTTONS {
        (*button(i)).flags &= !2;
    }
    match mainmenu_mouse_mode {
        0 => return rs_mainmenu_handle_click(key),
        1 => {
            rs_mainmenu_update_buttons();
            return key;
        }
        2 => rs_mainmenu_cb_empty_frame_hook(),
        _ => {}
    }
    key
}

/// 0x41d960 mainmenu_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    mainmenu_pressed_button = -1;
    for i in 0..NUM_BUTTONS {
        let b = button(i);
        let d = def(i);
        if ((*b).flags & 4) == 0
            && ((*d).flags & 1) != 0
            && rs_mainmenu_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h)
        {
            (*b).flags |= 2;
            mainmenu_pressed_button = i as i32;
            if rs_mainmenu_cb_mouse_was_pressed(0) {
                mainmenu_mouse_mode = 1;
                return key;
            }
            break;
        }
    }
    match key {
        KEY_ESC | KEY_Q => {
            rs_mainmenu_quit();
            return 0;
        }
        KEY_S | KEY_N => {
            rs_mainmenu_start_new_game();
            click_sound(0x23);
        }
        KEY_L => {
            rs_mainmenu_cb_open_saveload_screen();
            click_sound(0x23);
        }
        KEY_M => {
            rs_mainmenu_check_network();
            return 0;
        }
        KEY_F1 => {
            rs_mainmenu_cb_hud_key_help();
            return 0;
        }
        KEY_F2 => {
            rs_mainmenu_ui_open_options();
            return 0;
        }
        _ => {}
    }
    key
}

/// 0x41dac0 mainmenu_start_new_game: level_script_table[3] with the dword conversation_save_table[84].
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_start_new_game() {
    count(C_START_NEW_GAME);
    let arg = *(core::ptr::addr_of!(conversation_save_table) as *const *mut c_void).add(84);
    rs_mainmenu_cb_game_change_level(rs_mainmenu_cb_level_name(3), arg);
}

#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(core::ptr::addr_of!(localize_strings) as *const *mut c_char).add(id)
}

/// 0x41dae0 mainmenu_check_network.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_check_network() {
    count(C_CHECK_NETWORK);
    // Multiplayer is not in the Rust game (owner, 2026-12-24: not ported, tell the player): one box with Ok, then the menu again.
    #[cfg(feature = "retired_mp_stub")]
    {
        let mut ok: [*mut c_char; 1] = [xstr(213)]; // "Ok"
        let (title, text) = crate::mp_stub::multiplayer_menu_message();
        rs_mainmenu_cb_ui_message_box_show(title, text, -1, -1, 1, ok.as_mut_ptr(), rs_mainmenu_cb_network_cb, 2);
        mainmenu_mouse_mode = 2;
        return;
    }
    #[cfg(not(feature = "retired_mp_stub"))]
    {
    let mut buttons: [*mut c_char; 2] = [core::ptr::null_mut(); 2];
    if (nw_network_status == 1 || nw_network_status == 2) && nw_networking_ok == 0 {
        buttons[0] = xstr(213); // "Ok"
        buttons[1] = xstr(696); // "Cancel"
        rs_mainmenu_cb_ui_message_box_show(xstr(773), xstr(948), -1, -1, 2, buttons.as_mut_ptr(), rs_mainmenu_cb_network_cb2, 0);
    } else if nw_network_status == 0 {
        buttons[0] = xstr(213);
        rs_mainmenu_cb_ui_message_box_show(xstr(773), xstr(774), -1, -1, 1, buttons.as_mut_ptr(), rs_mainmenu_cb_network_cb, 2);
    } else if nw_winsock_started != 0 {
        rs_mainmenu_cb_gameseq_set_state(10);
        return;
    } else {
        buttons[0] = xstr(213);
        rs_mainmenu_cb_ui_message_box_show(xstr(773), xstr(775), -1, -1, 1, buttons.as_mut_ptr(), rs_mainmenu_cb_network_cb, 2);
    }
    mainmenu_mouse_mode = 2;
    }
}

/// 0x41dbc0 mainmenu_check_network_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_check_network_cb(_button: i32) {
    count(C_CHECK_NETWORK_CB);
    mainmenu_mouse_mode = 0;
}

/// 0x41dbd0 mainmenu_check_network_cb2: Cancel (1) returns to the menu, Ok goes on to state 10.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_check_network_cb2(button: i32) {
    count(C_CHECK_NETWORK_CB2);
    if button == 1 {
        mainmenu_mouse_mode = 0;
    } else {
        rs_mainmenu_cb_gameseq_set_state(10);
    }
}

/// 0x41dbf0 ui_open_options.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_ui_open_options() {
    count(C_UI_OPEN_OPTIONS);
    rs_mainmenu_cb_interface_set_screen(12, core::ptr::null_mut());
}

/// 0x41dc00 mainmenu_quit.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_quit() {
    count(C_QUIT);
    rs_mainmenu_cb_gameseq_set_state(3);
}

/// 0x41dc10 mainmenu_update_buttons: tests and acts on the Press entry after the pressed HiLite entry.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let pressed = mainmenu_pressed_button;
    let btn = pressed.wrapping_add(1);
    if pressed >= 0 && pressed < NUM_BUTTONS as i32 {
        let b = button(btn as usize); // record 13 when pressed is 12: the C++'s read past the array (module note)
        if rs_mainmenu_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if rs_mainmenu_cb_mouse_is_down(0) {
            return;
        }
        if ((*b).flags & 2) != 0 {
            rs_mainmenu_button_action(btn);
        }
        if mainmenu_mouse_mode != 1 {
            return;
        }
    }
    mainmenu_mouse_mode = 0;
}

/// 0x41dca0 mainmenu_button_action.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_button_action(button: i32) {
    count(C_BUTTON_ACTION);
    match button {
        2 => {
            rs_mainmenu_start_new_game();
            click_sound(0x23);
        }
        4 => {
            rs_mainmenu_cb_open_saveload_screen();
            click_sound(0x23);
        }
        6 => {
            rs_mainmenu_check_network();
            click_sound(0x23);
        }
        8 => {
            rs_mainmenu_ui_open_options();
            click_sound(0x23);
        }
        10 => {
            rs_mainmenu_cb_goto_credits();
            click_sound(0x23);
        }
        12 => {
            rs_mainmenu_quit();
            click_sound(0x24);
        }
        _ => {}
    }
}

/// 0x41dd90 mainmenu_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_mainmenu_draw() {
    count(C_DRAW);
    rs_mainmenu_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..NUM_BUTTONS {
        let b = button(i);
        if ((*b).flags & 3) != 0 {
            rs_mainmenu_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
}
}
