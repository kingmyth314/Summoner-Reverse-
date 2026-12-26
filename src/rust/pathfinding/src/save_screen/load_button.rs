//! "Edit a copy" on the Load screen, under the description, in the 4:3 picture and with the mouse of that screen. saveload.rs calls these; with the
//! setting off they do nothing.
use super::screen;
use crate::settings::game_page_layout::Rect;
use core::ffi::{c_char, CStr};
use core::ptr::addr_of;

extern "C" {
    static saveload_name_pos: [[i32; 2]; 3];
    static saveload_name_size: [[i32; 2]; 3];
    static resolution_index: i32;
    static saveload_save_mode: bool;
    static saveload_selected_row: i32;
    static saveload_mouse_mode: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static ui_color_text: [u8; 4];
    static ui_color_highlight: [u8; 4];
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_gr2d_set_color"] fn gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_gr2d_get_string_size"] fn gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn ui_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn ui_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
}

const TEXT: &CStr = c"Edit a copy (E)";
const KEY_E: i32 = 0x12;
/// The setting, read when the list of saves is read.
static mut ON: bool = false;

/// The list of saves was read.
pub unsafe fn refreshed() {
    ON = crate::features::config::ini_int(c"Game".as_ptr(), c"SaveEditor".as_ptr(), 0) != 0;
}

/// Where it is, while it is there: a save is chosen, to load.
unsafe fn place() -> Option<(Rect, i32, i32)> {
    if !ON || saveload_save_mode || saveload_selected_row < 0 {
        return None;
    }
    let i = resolution_index as usize;
    let (pos, size) = ((*addr_of!(saveload_name_pos)).get(i)?, (*addr_of!(saveload_name_size)).get(i)?);
    let (mut w, mut h) = (0, 0);
    gr_get_string_size(&mut w, &mut h, TEXT.as_ptr(), -1, -1);
    let fh = gr_get_font_height(-1);
    // under the box: its frame is about 1/40 of its width further down than the text's room
    let y = pos[1] + size[1] + size[0] / 31;
    let w = w + fh * 2;
    Some((Rect { x: pos[0] + size[0] - w, y, w, h: fh + fh / 4 }, fh, w))
}

/// A frame of the Load screen. True: the editor (or its refusal) has opened.
pub unsafe fn frame(key: i32) -> bool {
    let Some((r, ..)) = place() else { return false };
    if saveload_mouse_mode != 0 || !(key == KEY_E || r.has(game_mouse_x, game_mouse_y) && mouse_was_pressed(0)) {
        return false;
    }
    screen::open();
    true
}

pub unsafe fn draw() {
    let Some((r, fh, w)) = place() else { return };
    let lit = r.has(game_mouse_x, game_mouse_y);
    let fill = |r: Rect, c: [i32; 4]| {
        gr_set_color(c[0], c[1], c[2], c[3]);
        ui_gr_rect(r.x, r.y, r.w, r.h, gr_rect_mode, 1.0);
    };
    let line = (fh / 10).max(1);
    fill(r.grown(2 * line), [0, 0, 0, 255]);
    fill(r.grown(line), if lit { [205, 160, 110, 255] } else { [130, 96, 68, 255] });
    fill(r, if lit { [8, 44, 14, 255] } else { [1, 14, 3, 255] });
    let c = if lit { ui_color_highlight } else { ui_color_text };
    gr_set_color(c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32);
    ui_gr_string(r.x + (r.w - (w - 2 * fh)) / 2, r.y + (r.h - fh) / 2, TEXT.as_ptr(), -1, gr_string_mode);
}
