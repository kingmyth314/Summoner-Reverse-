//! Round 9 of the parallel Rust port, module saveload (2026-12-17; src/rust/notes/saveload.md): the save and load
//! screen (screen 8: game/new_saveload.cpp, Sum.exe 0x425410-0x42723b) in Rust. Not original code.
//!
//! 36 of the unit's 38 functions: the 37 addressed ones without saveload_save_to_slot and saveload_delete_save (a File
//! local with a destructor: they stay C++, called through the glue), plus the folded saveload_mouse_in_panel. The
//! three dynamic initialisers (the month table and the two timers) stay C++ (static initialisers).
//!
//! The data stays C++'s: every table and .bss variable of the unit is read and written here by its plain name (the
//! twelve .rdata tables get extern declarations under RUST_SAVELOAD). The unit's own records (the button definition
//! and state, the list entry), the file list node, `struct tm` and the level display name are mirrored, each with size
//! and offset asserts here and in saveload_rust.h / the unit; everything else is reached through the glue's extern "C"
//! shims saveload_cb_* (modern/rust_saveload.cpp). Exports: rs_saveload_<name>.
//!
//! The 64-bit player build's branches are ported (FIXED_BUILD and EXPERIMENTAL_BUILD are compile-time there): K5
//! SaveListThumbnail (load_thumbnail, draw_thumbnail), G4 SaveOverwriteQuestion (try_save), the widescreen clip of the
//! thumbnail capture (the unshifted clip and exp_ws_clip_shifted), the repeatable runs' epoch at a load
//! (exp_repro_epoch), and the autosave rows ([Experimental] Autosave: scan_saves, draw_list).
//!
//! Float semantics (-ffp-eval-method=double): float expressions evaluate in f64 and round to f32 at stores,
//! arguments, casts and returns; an explicit `(float)` cast of an int rounds to f32 first, an implicit int operand
//! converts to double directly. Every float to int conversion is cvttsd2si (glue::cvtt).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! layout table [resolution_index], the name tables [ui_hires], saveload_entries[scroll + row],
//! saveload_buttons[pressed + 1], the month table [tm_mon], level_display_names / level_script_table [level].

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_LOAD_BITMAPS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_UPDATE_SAVE_BUTTON: usize = 2;
pub const C_REFRESH: usize = 3;
pub const C_UPDATE_MODE_BUTTONS: usize = 4;
pub const C_SCAN_SAVES: usize = 5;
pub const C_UPDATE_SCROLLBAR: usize = 6;
pub const C_LOAD_THUMBNAIL: usize = 7;
pub const C_LEAVE: usize = 8;
pub const C_MOUSE_IN_PANEL: usize = 9;
pub const C_FRAME: usize = 10;
pub const C_UPDATE_SELECT_BUTTON: usize = 11;
pub const C_UPDATE_DELETE_BUTTON: usize = 12;
pub const C_HANDLE_INPUT: usize = 13;
pub const C_PAGE_UP: usize = 14;
pub const C_PAGE_DOWN: usize = 15;
pub const C_CLOSE: usize = 16;
pub const C_SAVE_OR_LOAD: usize = 17;
pub const C_TRY_SAVE: usize = 18;
pub const C_LOAD_SELECTED: usize = 19;
pub const C_CONFIRM_OVERWRITE: usize = 20;
pub const C_CONFIRM_OVERWRITE_CB: usize = 21;
pub const C_BUTTON_ACTION: usize = 22;
pub const C_SCROLL_UP: usize = 23;
pub const C_SCROLL_DOWN: usize = 24;
pub const C_CONFIRM_DELETE: usize = 25;
pub const C_UPDATE_BUTTONS: usize = 26;
pub const C_HOVER_THUMBNAIL: usize = 27;
pub const C_DRAG_SCROLLBAR: usize = 28;
pub const C_DRAW: usize = 29;
pub const C_DRAW_LIST: usize = 30;
pub const C_FORMAT_LEVEL_NAME: usize = 31;
pub const C_DRAW_INFO: usize = 32;
pub const C_DRAW_THUMBNAIL: usize = 33;
pub const C_DRAW_SCROLLBAR: usize = 34;
pub const C_CAPTURE_THUMBNAIL: usize = 35;
pub const C_COUNT: usize = 36;
/// Event slots after the functions (never expected in the game): saveload_draw_info with localtime giving NULL (the
/// C++ reads through it and crashes; the Rust draws nothing more and counts it), the blink cut of an empty last line
/// (the C++ writes the byte before its line buffer; the Rust skips the write), saveload_draw_scrollbar with a zero
/// tile height (the C++ divides by zero; the Rust draws no tiles).
pub const C_EV_LOCALTIME_NULL: usize = 36;
pub const C_EV_EMPTY_LINE: usize = 37;
pub const C_EV_SCROLL_DIV0: usize = 38;
rs_counters!(rs_saveload_counters, SaveloadCounters, C_COUNT + 3);

pub const SAVELOAD_NUM_BUTTONS: usize = 23;
pub const SAVELOAD_MAX_SAVES: i32 = 32;
pub const SAVELOAD_THUMB_W: i32 = 201;
pub const SAVELOAD_THUMB_H: i32 = 151;
pub const THUMB_PIXELS: usize = (SAVELOAD_THUMB_W * SAVELOAD_THUMB_H) as usize;

// The keys (vsdk/os/key.h).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const BACKSPACE: i32 = 0x0e;
    pub const ENTER: i32 = 0x1c;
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

/// saveload_entry (game/new_saveload.cpp): one row of the list, 0x138 bytes in the 64-bit build (time_t is 64-bit).
#[repr(C)]
pub struct Entry {
    pub filename: [c_char; 0x20],
    pub level: i32,
    pub script: i32,
    pub level_time: f32,
    pub time: i64,
    pub name: [c_char; 0x100],
}
const _: () = assert!(core::mem::size_of::<Entry>() == 0x138);
const _: () = assert!(core::mem::offset_of!(Entry, level) == 0x20 && core::mem::offset_of!(Entry, level_time) == 0x28);
const _: () = assert!(core::mem::offset_of!(Entry, time) == 0x30 && core::mem::offset_of!(Entry, name) == 0x38);

/// file_find_node (vsdk/vfile/file.h) in the 64-bit build: 0x48 bytes. The list head is a whole node on the stack.
#[repr(C)]
pub struct FindNode {
    pub next: *mut FindNode,
    pub prev: *mut FindNode,
    pub name: [c_char; 0x28],
    pub attributes: i32,
    pub time: i64,
}
const _: () = assert!(core::mem::size_of::<FindNode>() == 0x48);
const _: () = assert!(core::mem::offset_of!(FindNode, name) == 0x10 && core::mem::offset_of!(FindNode, time) == 0x40);

/// struct tm: nine ints.
#[repr(C)]
pub struct Tm {
    pub tm_sec: i32,
    pub tm_min: i32,
    pub tm_hour: i32,
    pub tm_mday: i32,
    pub tm_mon: i32,
    pub tm_year: i32,
    pub tm_wday: i32,
    pub tm_yday: i32,
    pub tm_isdst: i32,
}
const _: () = assert!(core::mem::size_of::<Tm>() == 36);

/// level_display_name (levelscripts/level_scripts.h): {level file name, localized display name slot}.
#[repr(C)]
pub struct DisplayName {
    pub name: *const c_char,
    pub text: *mut *mut c_char,
}
const _: () = assert!(core::mem::size_of::<DisplayName>() == 16);

/// The scaled size of a bitmap: `(int)(w * scale + 0.5f)` in double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// saveload_update_scrollbar's thumb offset / height: `(int)((float)a / n * track + 0.5f)`.
#[inline(always)]
pub fn thumb_part(a: i32, n: i32, track: i32) -> i32 {
    cvtt((a as f32) as f64 / n as f64 * track as f64 + 0.5)
}

/// saveload_draw_list's hours and minutes of a level time: `(int)(t / 3600.0f)` and `(int)(t - hours * 3600) / 60`.
#[inline(always)]
pub fn hours_minutes(t: f32) -> (i32, i32) {
    let hours = cvtt(t as f64 / 3600.0);
    let rest = cvtt(t as f64 - hours.wrapping_mul(3600) as f64);
    (hours, rest.wrapping_div(60))
}

/// The 32-bit pixel's RGB565 form (saveload_capture_thumbnail).
#[inline(always)]
pub fn rgb565(b0: u8, b1: u8, b2: u8) -> u16 {
    let r = (b0 >> 3) as u32;
    let g = (b1 >> 2) as u32;
    let b = (b2 >> 3) as u32;
    ((((r << 6) | g) << 5) | b) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hours_and_minutes() {
        assert_eq!(hours_minutes(0.0), (0, 0));
        assert_eq!(hours_minutes(3599.9), (0, 59));
        assert_eq!(hours_minutes(7325.0), (2, 2));
        assert_eq!(hours_minutes(-61.0), (0, -1));
        // NaN: cvttsd2si gives 0x80000000; MIN * 3600 wraps to 0, so the minutes are cvtt(NaN) / 60 too.
        assert_eq!(hours_minutes(f32::NAN), (i32::MIN, i32::MIN / 60));
    }
    #[test]
    fn thumb() {
        assert_eq!(thumb_part(9, 12, 62), 47);
        assert_eq!(thumb_part(0, 12, 62), 0);
        assert_eq!(scaled_size(100, 1.6), 160);
    }
    #[test]
    fn pixel() {
        assert_eq!(rgb565(0xff, 0xff, 0xff), 0xffff);
        assert_eq!(rgb565(0xf8, 0, 0), 0xf800);
        assert_eq!(rgb565(0, 0, 0xf8), 0x1f);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};

extern "C" {
    // The unit's data (game/new_saveload.cpp).
    static saveload_list_pos: [[i32; 2]; 3];
    static saveload_list_w: [i32; 3];
    static saveload_list_page: [i32; 3];
    static saveload_level_name_w: [i32; 3];
    static saveload_track_pos: [[i32; 2]; 3];
    static saveload_track_h: [i32; 3];
    static saveload_time_pos: [[i32; 2]; 3];
    static saveload_date_pos: [[i32; 2]; 3];
    static saveload_name_pos: [[i32; 2]; 3];
    static saveload_name_size: [[i32; 2]; 3];
    static saveload_picture_pos: [[i32; 2]; 3];
    static saveload_picture_size: [[i32; 2]; 3];
    static saveload_button_defs: [ButtonDef; SAVELOAD_NUM_BUTTONS];
    static saveload_scrollbar_names: [*const c_char; 2];
    static mut saveload_thumbnail_bm: i32;
    static saveload_month_names: [*mut *mut c_char; 12]; // saveload_month_name: a reference (one pointer) each
    static mut saveload_cursor_visible: bool;
    static mut saveload_num_saves: i32;
    static mut saveload_buttons: [ButtonState; SAVELOAD_NUM_BUTTONS];
    static mut saveload_drag_start_thumb_y: i32;
    static mut saveload_scroll_pos: i32;
    static mut saveload_thumbnail_buf: [u8; THUMB_PIXELS * 4];
    static mut saveload_pressed_button: i32;
    static mut saveload_thumb_bm_w: i32;
    static mut saveload_thumb_bm_h: i32;
    static mut saveload_scrollbar_bm: i32;
    static mut saveload_mouse_mode: i32;
    static mut saveload_hover_row: i32;
    static mut saveload_scrollbar_visible: bool;
    static mut saveload_drag_start_mouse_y: i32;
    static mut saveload_flags: u32;
    static mut saveload_thumb_x: i32;
    static mut saveload_thumb_y: i32;
    static mut saveload_selected_row: i32;
    static mut saveload_editing_name: bool;
    static mut saveload_list_pressed: bool;
    static mut saveload_entries: [Entry; SAVELOAD_MAX_SAVES as usize];
    static mut saveload_name_input: [c_char; 256];
    static mut saveload_thumb_w: i32;
    static mut saveload_thumb_h: i32;
    static mut saveload_thumbnail_pixels: [u16; THUMB_PIXELS];
    static mut saveload_save_mode: bool;
    // Other units' data read by the unit.
    static mut game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static path_savegame: i32;
    static localize_strings: [*mut c_char; 1000];
    static level_display_names: [DisplayName; 51];
    static savegame_thumbnail_bm: i32;
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static mut ui_color_text: [u8; 4];
    static mut ui_color_highlight: [u8; 4];
    static mut exp_ws_clip_shifted: i32;

    // The glue's shims (modern/rust_saveload.cpp).
    static saveload_cb_ptr_confirm_overwrite_cb: extern "C" fn(i32);
    static saveload_cb_ptr_delete_save: extern "C" fn(i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_ui_get_scale")] fn saveload_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_bitmaps_load")] fn saveload_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_bitmaps_get_dimensions")] fn saveload_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_bitmaps_create")] fn saveload_cb_bm_create(format: i32, w: i32, h: i32, data: *mut c_void, palette: *mut c_void, a6: i32) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_level_load_game_is_paused")] fn saveload_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_level_load_game_pause")] fn saveload_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_level_load_game_unpause")] fn saveload_cb_game_unpause();
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ls_core_savegame_location_allowed")] fn saveload_cb_savegame_location_allowed() -> i32;
    fn saveload_cb_file_find_files(list: *mut FindNode, path_id: i32, pattern: *const c_char, flags: i32);
    fn saveload_cb_delete_node(node: *mut FindNode);
    #[cfg_attr(feature = "retired_saveload", link_name = "_Z20exp_autosave_enabledv")] fn saveload_cb_exp_autosave_enabled() -> bool;
    fn saveload_cb_strnicmp(a: *const c_char, b: *const c_char, n: i32) -> i32;
    fn saveload_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn saveload_cb_read_info(filename: *const c_char, level_name: *mut c_char, script_name: *mut c_char,
                             unk_a8: *mut i32, level_time: *mut f32, description: *mut c_char, version: *mut i32) -> i32;
    fn saveload_cb_read_thumbnail_file(filename: *const c_char, unk: i32) -> i32;
    fn saveload_cb_set_pending_load(filename: *const c_char, slot: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ls_core_level_script_find")] fn saveload_cb_level_script_find(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ls_core_level_script_find_index")] fn saveload_cb_level_script_find_index(level: i32, script: *const c_char) -> i32;
    fn saveload_cb_level_script_name(level: i32) -> *const c_char;
    fn saveload_cb_conversation_save_entry(index: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_visibility_states_game_change_level")] fn saveload_cb_game_change_level(filename: *const c_char, arg: *mut c_void);
    fn saveload_cb_exp_repro_epoch();
    fn saveload_cb_time(t: *mut i64) -> i64;
    fn saveload_cb_localtime(t: *const i64) -> *mut Tm;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_ui_message_box_is_active")] fn saveload_cb_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_ui_message_box_show")] fn saveload_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                       buttons: *mut *mut c_char, callback: Option<extern "C" fn(i32)>, flags: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_interface_set_screen")] fn saveload_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_hud_show_message")] fn saveload_cb_hud_show_message(text: *const c_char);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_console_saves_saveload_save_to_slot")] fn saveload_cb_save_to_slot() -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_point_in_rect")] fn saveload_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_input_os_mouse_was_pressed")] fn saveload_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_input_os_mouse_was_double_clicked")] fn saveload_cb_mouse_was_double_clicked(button: i32) -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_input_os_mouse_is_down")] fn saveload_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_input_os_mouse_get_delta")] fn saveload_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_input_os_key_to_ascii")] fn saveload_cb_key_to_ascii(key: i32) -> i32;
    // The two timers: 0 saveload_button_timer, 1 saveload_cursor_timer.
    fn saveload_cb_timer_invalidate(t: i32);
    fn saveload_cb_timer_set_timeout(t: i32, ms: i32);
    fn saveload_cb_timer_valid(t: i32) -> bool;
    fn saveload_cb_timer_elapsed(t: i32) -> bool;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_game_sound_game_play_sound")] fn saveload_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_localize_string_or_invalid")] fn saveload_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
    fn saveload_cb_sprintf_ii(out: *mut c_char, fmt: *const c_char, a: i32, b: i32) -> i32;
    fn saveload_cb_sprintf_iis(out: *mut c_char, fmt: *const c_char, a: i32, b: i32, s: *const c_char) -> i32;
    fn saveload_cb_sprintf_sii(out: *mut c_char, fmt: *const c_char, s: *const c_char, a: i32, b: i32) -> i32;
    fn saveload_cb_sprintf_s(out: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_parse_strings_gr_string_truncate_ellipsis")] fn saveload_cb_gr_string_truncate_ellipsis(dest: *mut c_char, s: *const c_char, max_w: i32, font: i32) -> *mut c_char;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_set_color")] fn saveload_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_set_color_ptr")] fn saveload_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_get_font_height")] fn saveload_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_get_string_size")] fn saveload_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn saveload_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_ui_core_ui_bitmap_scaled")] fn saveload_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_saveload", link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE")] fn saveload_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32,
                                       mode: u32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_split_str")] fn saveload_cb_gr_split_str(lengths: *mut i32, starts: *mut i32, s: *const c_char, max_w: i32, max_lines: i32,
                                ignore: c_char, font: i32) -> i32;
    // The thumbnail capture: the unshifted clip (the unit's FIXED_BUILD block), the camera, the scene.
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_get_clip")] fn saveload_cb_gr_get_clip_plain(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_set_clip")] fn saveload_cb_gr_set_clip_plain(x: i32, y: i32, w: i32, h: i32);
    fn saveload_cb_camera_fov() -> f32;
    fn saveload_cb_camera_view_orient() -> *mut c_void;
    fn saveload_cb_camera_view_pos() -> *mut c_void;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr3d_setup_3d")] fn saveload_cb_gr_setup_3d(orient: *mut c_void, pos: *mut c_void, fov: f32, zbuffer: bool, a5: i32);
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_clear")] fn saveload_cb_gr_clear();
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_render_scene_levelrender_render_scene")] fn saveload_cb_levelrender_render_scene();
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_read_backbuffer")] fn saveload_cb_gr_read_backbuffer(x: i32, y: i32, w: i32, h: i32, buf: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_saveload", link_name = "rs_gr2d_mark_texture_dirty")] fn saveload_cb_gr_mark_texture_dirty(bm: i32);
}

/// The planted faults of the acceptance (set by the glue at the first frame from `[Debug] RustSaveloadFault`, as
/// status's fault key; 0 or absent in every normal run): 1 = a state fault (saveload_scan_saves stores each save's
/// level time one minute longer: the screen trace's state part and the drawn time see it), 2 = a draw fault
/// (saveload_draw_info draws the file time one pixel to the right; no state changes).
#[no_mangle]
pub static mut rs_saveload_fault: i32 = 0;

// ---- Small helpers ------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn ri() -> isize {
    resolution_index as isize
}
/// table[resolution_index][k] of a [[i32; 2]; 3] table (unbounded, as the C++).
#[inline(always)]
unsafe fn t2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    (*(t as *const [i32; 2]).offset(ri()))[k]
}
/// table[resolution_index] of a [i32; 3] table.
#[inline(always)]
unsafe fn t1(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(ri())
}
#[inline(always)]
unsafe fn btn(i: isize) -> *mut ButtonState {
    (addr_of_mut!(saveload_buttons) as *mut ButtonState).offset(i)
}
#[inline(always)]
unsafe fn def(i: isize) -> *const ButtonDef {
    (addr_of!(saveload_button_defs) as *const ButtonDef).offset(i)
}
#[inline(always)]
unsafe fn entry(i: i32) -> *mut Entry {
    (addr_of_mut!(saveload_entries) as *mut Entry).offset(i as isize)
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    saveload_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn color(c: *mut [u8; 4]) {
    saveload_cb_gr_set_color_ptr(c as *mut c_void);
}
#[inline(always)]
unsafe fn page() -> i32 {
    t1(addr_of!(saveload_list_page))
}
#[inline(always)]
unsafe fn mx() -> i32 {
    game_mouse_x
}
#[inline(always)]
unsafe fn my() -> i32 {
    game_mouse_y
}
#[inline(always)]
unsafe fn name_input() -> *mut c_char {
    addr_of_mut!(saveload_name_input) as *mut c_char
}
const BUTTON_TIMER: i32 = 0;
const CURSOR_TIMER: i32 = 1;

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
/// strcat(dst, src).
unsafe fn c_cat(dst: *mut c_char, src: *const c_char) {
    c_cpy(dst.add(c_len(dst)), src);
}
/// strncpy(dst, src, n): at most n bytes copied, the rest of the n filled with zeros (no terminator at n).
unsafe fn c_ncpy(dst: *mut c_char, src: *const c_char, n: usize) {
    let mut k = 0;
    while k < n {
        let c = *src.add(k);
        if c == 0 {
            break;
        }
        *dst.add(k) = c;
        k += 1;
    }
    while k < n {
        *dst.add(k) = 0;
        k += 1;
    }
}
/// strcspn(s, set).
unsafe fn c_cspn(s: *const c_char, set: &[u8]) -> usize {
    let mut n = 0;
    loop {
        let c = *s.add(n) as u8;
        if c == 0 || set.contains(&c) {
            return n;
        }
        n += 1;
    }
}

// ---- Loading, opening, leaving --------------------------------------------------------------------------------------

/// 0x4254e0 saveload_load_bitmaps: the 23 records (scaled with + 0.5), the scrollbar tile (scaled without), and the
/// 201x151 RGB565 bitmap of the captured thumbnail.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = saveload_cb_ui_get_scale();
    for i in 0..SAVELOAD_NUM_BUTTONS as isize {
        let b = btn(i);
        let d = def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            let mut filename = [0 as c_char; 128];
            let f = filename.as_mut_ptr();
            c_cpy(f, name);
            c_cat(f, *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize));
            (*b).bitmap = saveload_cb_bm_load(f, path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(ri());
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            saveload_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    saveload_scrollbar_bm = saveload_cb_bm_load(
        *(addr_of!(saveload_scrollbar_names) as *const *const c_char).offset(ui_hires as isize), path_interface, -1);
    saveload_cb_bm_get_dimensions(saveload_scrollbar_bm, addr_of_mut!(saveload_thumb_bm_w), addr_of_mut!(saveload_thumb_bm_h));
    saveload_thumb_bm_w = cvtt(saveload_thumb_bm_w as f64 * scale as f64);
    saveload_thumb_bm_h = cvtt(saveload_thumb_bm_h as f64 * scale as f64);
    saveload_thumbnail_bm = saveload_cb_bm_create(3, SAVELOAD_THUMB_W, SAVELOAD_THUMB_H,
                                                  addr_of_mut!(saveload_thumbnail_pixels) as *mut c_void, null_mut(), -1);
}

/// 0x4256a0 saveload_init: in the game the thumbnail is captured and the game paused; from the main menu flags 2.
/// Opened for saving from the main menu, nothing is reset or rescanned.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_init(save_mode: bool, in_game: bool) {
    count(C_INIT);
    if in_game {
        rs_saveload_capture_thumbnail();
    }
    saveload_flags = 0;
    if in_game {
        if !saveload_cb_game_is_paused() {
            saveload_flags |= 1;
            saveload_cb_game_pause(0, 0);
        }
    } else {
        saveload_flags = 2;
    }
    if !save_mode || in_game {
        saveload_editing_name = false;
        saveload_scroll_pos = 0;
        saveload_mouse_mode = 0;
        saveload_pressed_button = -1;
        saveload_hover_row = -1;
        rs_saveload_refresh(save_mode);
        rs_saveload_update_save_button();
    }
}

/// 0x425730 saveload_update_save_button: the save / load arrows (5, 7) disabled from the main menu and wherever
/// saving is not allowed.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_save_button() {
    count(C_UPDATE_SAVE_BUTTON);
    if (saveload_flags & 2) == 0 && saveload_cb_savegame_location_allowed() == 0 {
        (*btn(5)).flags &= !4;
        (*btn(7)).flags &= !4;
    } else {
        (*btn(5)).flags |= 4;
        (*btn(7)).flags |= 4;
    }
}

/// 0x425790 saveload_refresh: the save list is refused from the main menu.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_refresh(save_mode: bool) {
    count(C_REFRESH);
    if (saveload_flags & 2) == 0 || !save_mode {
        saveload_save_mode = save_mode;
        saveload_scroll_pos = 0;
        saveload_hover_row = -1;
        rs_saveload_update_mode_buttons();
        rs_saveload_scan_saves();
        rs_saveload_update_scrollbar();
        if !saveload_save_mode && saveload_num_saves > 0 {
            rs_saveload_load_thumbnail(0);
        } else {
            rs_saveload_load_thumbnail(-1);
        }
    }
}

/// 0x4257f0 saveload_update_mode_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_mode_buttons() {
    count(C_UPDATE_MODE_BUTTONS);
    if saveload_save_mode {
        (*btn(1)).flags |= 1;
        (*btn(3)).flags |= 1;
        (*btn(13)).flags |= 1;
        (*btn(2)).flags &= !1;
        (*btn(4)).flags &= !1;
        (*btn(14)).flags &= !1;
    } else {
        (*btn(2)).flags |= 1;
        (*btn(4)).flags |= 1;
        (*btn(14)).flags |= 1;
        (*btn(1)).flags &= !1;
        (*btn(3)).flags &= !1;
        (*btn(13)).flags &= !1;
    }
}

/// 0x4258c0 saveload_scan_saves: the save folder's *.sav files, newest first (at most 32); saves whose level or
/// conversation slot no longer exists are skipped; in save mode the "<New Savegame>" row goes first.
/// EXPERIMENTAL_BUILD: the Save screen leaves the autosave files out. The locals start zeroed (the settle site: the
/// C++ zeroes the two names under RUST_SAVELOAD / SETTLE_UNINIT).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_scan_saves() {
    count(C_SCAN_SAVES);
    let mut list: FindNode = core::mem::zeroed();
    let head = addr_of_mut!(list);
    saveload_cb_file_find_files(head, path_savegame, c"*.sav".as_ptr(), 6);
    saveload_num_saves = 0;
    let mut node = (*head).next;
    while node != head {
        if saveload_num_saves >= SAVELOAD_MAX_SAVES {
            break;
        }
        let nname = addr_of!((*node).name) as *const c_char;
        if saveload_save_mode && saveload_cb_exp_autosave_enabled()
            && saveload_cb_strnicmp(nname, c"autosave".as_ptr(), 8) == 0
        {
            node = (*node).next;
            continue;
        }
        let mut level_name = [0 as c_char; 0x80];
        let mut script_name = [0 as c_char; 0x20];
        let mut description = [0 as c_char; 0x100];
        let mut unk_a8 = 0i32;
        let mut level_time = 0f32;
        if saveload_cb_read_info(nname, level_name.as_mut_ptr(), script_name.as_mut_ptr(), &mut unk_a8,
                                 &mut level_time, description.as_mut_ptr(), null_mut()) != 0
        {
            let level = saveload_cb_level_script_find(level_name.as_ptr());
            if level != -1 {
                let script = saveload_cb_level_script_find_index(level, script_name.as_ptr());
                if script >= 0 {
                    let e = entry(saveload_num_saves);
                    c_cpy(addr_of_mut!((*e).filename) as *mut c_char, nname);
                    (*e).level = level;
                    (*e).script = script;
                    (*e).level_time = if rs_saveload_fault == 1 { (level_time as f64 + 60.0) as f32 } else { level_time };
                    c_cpy(addr_of_mut!((*e).name) as *mut c_char, description.as_ptr());
                    (*e).time = (*node).time;
                    saveload_num_saves += 1;
                }
            }
        }
        node = (*node).next;
    }

    while (*head).next != head {
        (*head).prev = (*head).next;
        (*head).next = (*(*head).next).next;
        saveload_cb_delete_node((*head).prev);
    }
    (*head).prev = head;
    (*head).next = head;

    if saveload_save_mode && saveload_num_saves < SAVELOAD_MAX_SAVES {
        let mut now = 0i64;
        saveload_cb_time(&mut now);
        core::ptr::copy(entry(0), entry(1), saveload_num_saves as usize);
        let e = entry(0);
        (*e).level = -1;
        (*e).script = -1;
        (*e).level_time = 0.0;
        (*e).time = now;
        c_cpy(addr_of_mut!((*e).name) as *mut c_char, xstr(237));
        saveload_num_saves += 1;
    }
}

/// 0x425b00 saveload_update_scrollbar (the count > 0 guard can never fail, as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_scrollbar() {
    count(C_UPDATE_SCROLLBAR);
    let page = page();
    if saveload_num_saves <= page {
        saveload_scrollbar_visible = false;
        (*btn(9)).flags |= 4;
        (*btn(11)).flags |= 4;
        return;
    }
    (*btn(9)).flags &= !4;
    saveload_scrollbar_visible = true;
    (*btn(11)).flags &= !4;
    let track = t1(addr_of!(saveload_track_h));
    if saveload_num_saves <= 0 {
        saveload_thumb_x = t2(addr_of!(saveload_track_pos), 0);
        saveload_thumb_y = t2(addr_of!(saveload_track_pos), 1);
        saveload_thumb_w = saveload_thumb_bm_w;
        saveload_thumb_h = track;
    } else {
        saveload_thumb_x = t2(addr_of!(saveload_track_pos), 0);
        saveload_thumb_y = thumb_part(saveload_scroll_pos, saveload_num_saves, track)
            .wrapping_add(t2(addr_of!(saveload_track_pos), 1));
        saveload_thumb_w = saveload_thumb_bm_w;
        saveload_thumb_h = thumb_part(page, saveload_num_saves, track);
    }
}

/// 0x425c10 saveload_load_thumbnail: the row's description into the input box and its picture from the file.
/// FIXED_BUILD K5 SaveListThumbnail: only entry 0 ("<New Savegame>") keeps the captured picture in save mode.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_load_thumbnail(row: i32) {
    count(C_LOAD_THUMBNAIL);
    saveload_selected_row = row;
    if row >= 0 {
        let e = entry(saveload_scroll_pos.wrapping_add(row));
        c_cpy(name_input(), addr_of!((*e).name) as *const c_char);
        if !saveload_save_mode || e != entry(0) {
            saveload_cb_read_thumbnail_file(addr_of!((*e).filename) as *const c_char, 0);
        }
    }
}

/// 0x425c80 saveload_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_leave() {
    count(C_LEAVE);
    if (saveload_flags & 1) != 0 {
        saveload_cb_game_unpause();
    }
}

/// folded (0x4063a0, ui_return_true): the screen has no panel of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    true
}

// ---- The frame and the input ----------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn over_name_box() -> bool {
    saveload_cb_point_in_rect(mx(), my(), t2(addr_of!(saveload_name_pos), 0), t2(addr_of!(saveload_name_pos), 1),
                              t2(addr_of!(saveload_name_size), 0), t2(addr_of!(saveload_name_size), 1))
}

/// 0x425c90 saveload_frame (jump table 0x425d50): a click outside the description box ends the editing.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_frame(key: i32) -> i32 {
    count(C_FRAME);
    let mut key = key;
    for i in 0..SAVELOAD_NUM_BUTTONS as isize {
        (*btn(i)).flags &= !2;
    }
    rs_saveload_update_select_button();
    rs_saveload_update_delete_button();
    if saveload_cb_ui_message_box_is_active() {
        return key;
    }
    match saveload_mouse_mode {
        0 => key = rs_saveload_handle_input(key),
        1 => rs_saveload_update_buttons(),
        2 => rs_saveload_hover_thumbnail(),
        3 => rs_saveload_drag_scrollbar(),
        _ => {}
    }
    if saveload_cb_mouse_was_pressed(0) && saveload_editing_name {
        saveload_editing_name = over_name_box();
    }
    key
}

/// 0x425d60 saveload_update_select_button: Save / Load (15) needs a selected row.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_select_button() {
    count(C_UPDATE_SELECT_BUTTON);
    if saveload_selected_row >= 0 {
        (*btn(15)).flags &= !4;
    } else {
        (*btn(15)).flags |= 4;
    }
}

/// 0x425d80 saveload_update_delete_button: Delete (19) needs a row, and not the "<New Savegame>" row.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_delete_button() {
    count(C_UPDATE_DELETE_BUTTON);
    let index = saveload_selected_row.wrapping_add(saveload_scroll_pos);
    if saveload_save_mode {
        if index < 0 || (index == 0 && (*entry(0)).level == -1) {
            (*btn(19)).flags |= 4;
            return;
        }
    } else if index < 0 {
        (*btn(19)).flags |= 4;
        return;
    }
    (*btn(19)).flags &= !4;
}

/// 0x425de0 saveload_handle_input: the buttons (hot spots act on release, the scroll arrows on press), the thumb,
/// the rows (a double click saves or loads at once), the description box, Esc and the wheel.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_handle_input(key: i32) -> i32 {
    count(C_HANDLE_INPUT);
    saveload_pressed_button = -1;
    saveload_hover_row = -1;

    for i in 0..SAVELOAD_NUM_BUTTONS as isize {
        let b = btn(i);
        let d = def(i);
        if ((*b).flags & 4) == 0 && ((*d).flags & 7) != 0
            && saveload_cb_point_in_rect(mx(), my(), (*b).x, (*b).y, (*b).w, (*b).h)
        {
            (*b).flags |= 2;
            saveload_pressed_button = i as i32;
            if ((*d).flags & 2) != 0 {
                if saveload_cb_mouse_was_pressed(0) {
                    saveload_mouse_mode = 1;
                    saveload_cb_timer_invalidate(BUTTON_TIMER);
                    return key;
                }
            } else if ((*d).flags & 4) != 0 {
                if saveload_cb_mouse_was_pressed(0) {
                    saveload_mouse_mode = 1;
                    rs_saveload_button_action(saveload_pressed_button.wrapping_add(1));
                    saveload_cb_timer_set_timeout(BUTTON_TIMER, 500);
                    return key;
                }
            }
            break;
        }
    }

    // The scrollbar thumb (no visibility test).
    if saveload_cb_point_in_rect(mx(), my(), saveload_thumb_x, saveload_thumb_y, saveload_thumb_w, saveload_thumb_h)
        && saveload_cb_mouse_was_pressed(0)
    {
        saveload_mouse_mode = 3;
        saveload_drag_start_thumb_y = saveload_thumb_y;
        saveload_drag_start_mouse_y = my();
        return key;
    }

    // The rows.
    let mut rows = saveload_num_saves;
    if rows >= page() {
        rows = page();
    }
    let font_h = saveload_cb_gr_get_font_height(-1);
    let x = t2(addr_of!(saveload_list_pos), 0);
    let y = t2(addr_of!(saveload_list_pos), 1);
    let w = t1(addr_of!(saveload_list_w));
    let h = font_h.wrapping_mul(rows);
    if saveload_cb_point_in_rect(mx(), my(), x, y, w, h) {
        let mut i = 0;
        while i < rows {
            let rx = t2(addr_of!(saveload_list_pos), 0);
            let ry = t2(addr_of!(saveload_list_pos), 1).wrapping_add(i.wrapping_mul(font_h));
            let rw = t1(addr_of!(saveload_list_w));
            if saveload_cb_point_in_rect(mx(), my(), rx, ry, rw, font_h) {
                saveload_hover_row = i;
                saveload_list_pressed = true;
                if saveload_cb_mouse_was_double_clicked(0) {
                    saveload_mouse_mode = 2;
                    rs_saveload_save_or_load();
                    sound(0x23);
                    return key;
                }
                if saveload_cb_mouse_was_pressed(0) {
                    saveload_mouse_mode = 2;
                    return key;
                }
                break;
            }
            i += 1;
        }
    }

    // The description box.
    if saveload_editing_name {
        let mut changed = false;
        if saveload_selected_row < 0 {
            return 0;
        }
        if key != 0 {
            let c = saveload_cb_key_to_ascii(key);
            if c != 0xff {
                let len = c_len(name_input());
                if len < 255 {
                    *name_input().add(len) = c as c_char;
                    *name_input().add(len + 1) = 0;
                    changed = true;
                }
            } else {
                match key {
                    key::ESC => {
                        *name_input() = 0;
                        saveload_editing_name = false;
                    }
                    key::ENTER => {
                        saveload_editing_name = false;
                    }
                    key::BACKSPACE => {
                        let len = c_len(name_input());
                        if len > 0 {
                            *name_input().add(len - 1) = 0;
                            changed = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        if changed || saveload_cb_timer_elapsed(CURSOR_TIMER) {
            saveload_cb_timer_set_timeout(CURSOR_TIMER, 500);
            saveload_cursor_visible = changed || !saveload_cursor_visible;
        }
        if !saveload_editing_name {
            return 0;
        }
        if changed {
            return 0;
        }
    } else if saveload_save_mode && saveload_selected_row >= 0 && saveload_cb_mouse_was_pressed(0) && over_name_box() {
        saveload_editing_name = true;
        saveload_cb_timer_set_timeout(CURSOR_TIMER, 500);
        saveload_cursor_visible = true;
        return key;
    }

    if key == key::ESC {
        rs_saveload_close();
        sound(0x24);
        return 0;
    }

    let (mut dx, mut dy, mut dz) = (0, 0, 0);
    saveload_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_saveload_page_up();
    } else if dz < 0 {
        rs_saveload_page_down();
    }
    key
}

/// 0x426260 saveload_page_up (the clamp `x &= (x <= 0) - 1` on the global).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_page_up() {
    count(C_PAGE_UP);
    if saveload_scroll_pos >= 0 {
        saveload_scroll_pos = saveload_scroll_pos.wrapping_sub(page());
        saveload_scroll_pos &= ((saveload_scroll_pos <= 0) as i32).wrapping_sub(1);
        rs_saveload_update_scrollbar();
    }
}

/// 0x426290 saveload_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_page_down() {
    count(C_PAGE_DOWN);
    let mut pos = saveload_scroll_pos;
    let page = page();
    let mut max = saveload_num_saves.wrapping_sub(page);
    if pos < max {
        pos = pos.wrapping_add(page);
        if pos < max {
            max = pos;
        }
        saveload_scroll_pos = max;
        rs_saveload_update_scrollbar();
    }
}

/// 0x4262c0 saveload_close: back to the main menu (14) when opened from there, else to the game (0).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_close() {
    count(C_CLOSE);
    if (saveload_flags & 2) != 0 {
        saveload_cb_interface_set_screen(14, null_mut());
    } else {
        saveload_cb_interface_set_screen(0, null_mut());
    }
}

/// 0x4262f0 saveload_save_or_load.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_save_or_load() {
    count(C_SAVE_OR_LOAD);
    if saveload_save_mode {
        if rs_saveload_try_save() == 0 {
            saveload_cb_hud_show_message(xstr(714));
            rs_saveload_close();
        }
    } else {
        rs_saveload_load_selected();
    }
}

/// 0x426320 saveload_try_save: 0 when saved now. FIXED_BUILD G4 SaveOverwriteQuestion: the overwrite test reads the
/// entry the save goes to (selected row + scroll position).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_try_save() -> i32 {
    count(C_TRY_SAVE);
    if !saveload_save_mode || saveload_selected_row < 0 {
        return 1;
    }
    let reason = saveload_cb_savegame_location_allowed();
    if reason > 0 && reason <= 3 {
        return 1;
    }
    let e = saveload_selected_row.wrapping_add(saveload_scroll_pos);
    if e >= 0 && (*entry(e)).level != -1 {
        rs_saveload_confirm_overwrite();
        return 1;
    }
    saveload_cb_save_to_slot()
}

/// 0x426480 saveload_load_selected: the level starts; savegame_load_pending reads the file once it is loaded.
/// FIXED_BUILD: the repeatable runs' epoch.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_load_selected() -> i32 {
    count(C_LOAD_SELECTED);
    if saveload_save_mode {
        return 1;
    }
    if saveload_selected_row < 0 {
        return 1;
    }
    let e = entry(saveload_scroll_pos.wrapping_add(saveload_selected_row));
    saveload_cb_exp_repro_epoch();
    saveload_cb_set_pending_load(addr_of!((*e).filename) as *const c_char, 0);
    let level = (*e).level;
    let arg = saveload_cb_conversation_save_entry(level.wrapping_mul(7).wrapping_add((*e).script).wrapping_mul(4));
    saveload_cb_game_change_level(saveload_cb_level_script_name(level), arg);
    0
}

/// 0x426500 saveload_confirm_overwrite.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_confirm_overwrite() {
    count(C_CONFIRM_OVERWRITE);
    let mut buttons = [xstr(654), xstr(655)];
    saveload_cb_ui_message_box_show(xstr(645), xstr(718), -1, -1, 2, buttons.as_mut_ptr(),
                                    Some(saveload_cb_ptr_confirm_overwrite_cb), 0);
}

/// 0x426540 saveload_confirm_overwrite_cb: button 0 = Yes.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_confirm_overwrite_cb(button: i32) {
    count(C_CONFIRM_OVERWRITE_CB);
    if button == 0 && saveload_cb_save_to_slot() == 0 {
        saveload_cb_hud_show_message(xstr(714));
        rs_saveload_close();
    }
}

/// 0x426570 saveload_button_action (byte table 0x42665c over button - 6).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_button_action(button: i32) {
    count(C_BUTTON_ACTION);
    match button {
        6 | 8 => {
            rs_saveload_refresh(!saveload_save_mode);
            sound(0x28);
        }
        10 => {
            rs_saveload_scroll_up();
            sound(0x25);
        }
        12 => {
            rs_saveload_scroll_down();
            sound(0x25);
        }
        16 => {
            rs_saveload_save_or_load();
            sound(0x23);
        }
        20 => {
            rs_saveload_confirm_delete();
            sound(0x23);
        }
        18 | 22 => {
            rs_saveload_close();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x426670 saveload_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_scroll_up() {
    count(C_SCROLL_UP);
    if saveload_scroll_pos > 0 {
        saveload_scroll_pos -= 1;
        rs_saveload_update_scrollbar();
    }
}

/// 0x426690 saveload_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_scroll_down() {
    count(C_SCROLL_DOWN);
    if saveload_scroll_pos < saveload_num_saves.wrapping_sub(page()) {
        saveload_scroll_pos += 1;
        rs_saveload_update_scrollbar();
    }
}

/// 0x4266c0 saveload_confirm_delete (the callback is saveload_delete_save, left in C++).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_confirm_delete() {
    count(C_CONFIRM_DELETE);
    let mut buttons = [xstr(654), xstr(655)];
    saveload_cb_ui_message_box_show(xstr(717), xstr(682), -1, -1, 2, buttons.as_mut_ptr(),
                                    Some(saveload_cb_ptr_delete_save), 0);
}

/// 0x4267e0 saveload_update_buttons: the scroll arrows repeat every 100 ms while held; the other buttons act on
/// release if the press timer was invalidated. pressed + 1 is not bounded by the array (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let pressed = saveload_pressed_button;
    let button = pressed.wrapping_add(1);
    if pressed >= 0 && pressed < SAVELOAD_NUM_BUTTONS as i32 {
        let b = btn(button as isize);
        if saveload_cb_point_in_rect(mx(), my(), (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !saveload_cb_mouse_is_down(0) {
            if ((*b).flags & 2) != 0 && !saveload_cb_timer_valid(BUTTON_TIMER) {
                rs_saveload_button_action(button);
            }
        } else {
            if saveload_cb_timer_valid(BUTTON_TIMER) && saveload_cb_timer_elapsed(BUTTON_TIMER) && ((*b).flags & 2) != 0 {
                rs_saveload_button_action(button);
                saveload_cb_timer_set_timeout(BUTTON_TIMER, 100);
            }
            return;
        }
    }
    saveload_mouse_mode = 0;
}

/// 0x4268b0 saveload_hover_thumbnail: releasing the mouse on the pressed row selects it.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_hover_thumbnail() {
    count(C_HOVER_THUMBNAIL);
    let font_h = saveload_cb_gr_get_font_height(-1);
    let dy = saveload_hover_row.wrapping_mul(font_h);
    let x = t2(addr_of!(saveload_list_pos), 0);
    let y = t2(addr_of!(saveload_list_pos), 1).wrapping_add(dy);
    let w = t1(addr_of!(saveload_list_w));
    saveload_list_pressed = saveload_cb_point_in_rect(mx(), my(), x, y, w, font_h);
    if !saveload_cb_mouse_is_down(0) {
        if saveload_list_pressed {
            rs_saveload_load_thumbnail(saveload_hover_row);
        }
        saveload_mouse_mode = 0;
    }
}

/// 0x426930 saveload_drag_scrollbar (the y difference through an int; `(float)y / track * count + 0.5f`).
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_drag_scrollbar() {
    count(C_DRAG_SCROLLBAR);
    let y = saveload_drag_start_thumb_y
        .wrapping_sub(t2(addr_of!(saveload_track_pos), 1))
        .wrapping_sub(saveload_drag_start_mouse_y)
        .wrapping_add(my());
    let mut pos = cvtt((y as f32) as f64 / t1(addr_of!(saveload_track_h)) as f64 * saveload_num_saves as f64 + 0.5);
    pos = if pos > 0 { pos } else { 0 };
    let mut max = saveload_num_saves.wrapping_sub(page());
    if pos < max {
        max = pos;
    }
    saveload_scroll_pos = max;
    rs_saveload_update_scrollbar();
    if !saveload_cb_mouse_is_down(0) {
        saveload_mouse_mode = 0;
    }
}

// ---- The draws ------------------------------------------------------------------------------------------------------

/// 0x4269c0 saveload_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_draw() {
    count(C_DRAW);
    saveload_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..SAVELOAD_NUM_BUTTONS as isize {
        let b = btn(i);
        if ((*b).flags & 3) != 0 {
            saveload_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_saveload_draw_list();
    rs_saveload_draw_scrollbar();
    rs_saveload_draw_info();
}

/// 0x426a20 saveload_draw_list: the visible rows (level name, level time right-aligned); "<New Savegame>" for the
/// new row. EXPERIMENTAL_BUILD: the autosave rows read "(Auto) <level>", cut to the same width.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_draw_list() {
    count(C_DRAW_LIST);
    let mut buf = [0 as c_char; 256];
    let b = buf.as_mut_ptr();
    let (mut w, mut h) = (0i32, 0i32);
    let mut rows = saveload_num_saves;
    if saveload_num_saves >= page() {
        rows = page();
    }
    let mut y = t2(addr_of!(saveload_list_pos), 1);
    let x = t2(addr_of!(saveload_list_pos), 0);
    let font_h = saveload_cb_gr_get_font_height(-1);
    let mut i = 0;
    while i < rows {
        let index = saveload_scroll_pos.wrapping_add(i);
        let e = entry(index);
        if (i == saveload_hover_row && saveload_list_pressed) || i == saveload_selected_row {
            color(addr_of_mut!(ui_color_highlight));
        } else {
            color(addr_of_mut!(ui_color_text));
        }
        if saveload_save_mode && index == 0 && (*entry(0)).level == -1 {
            saveload_cb_gr_string(x, y, xstr(719), -1, gr_string_mode);
        } else {
            rs_saveload_format_level_name(b, (*e).level);
            if saveload_cb_strnicmp(addr_of!((*e).filename) as *const c_char, c"autosave".as_ptr(), 8) == 0 {
                let mut full = [0 as c_char; 256];
                saveload_cb_sprintf_s(full.as_mut_ptr(), c"(Auto) %s".as_ptr(), b);
                saveload_cb_gr_string_truncate_ellipsis(b, full.as_ptr(), t1(addr_of!(saveload_level_name_w)), -1);
            }
            saveload_cb_gr_string(x, y, b, -1, gr_string_mode);
            let (hours, minutes) = hours_minutes((*e).level_time);
            saveload_cb_sprintf_ii(b, c"%02d:%02d".as_ptr(), hours, minutes);
            saveload_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
            saveload_cb_gr_string(t1(addr_of!(saveload_list_w)).wrapping_sub(w).wrapping_add(x), y, b, -1, gr_string_mode);
        }
        y = y.wrapping_add(font_h);
        i += 1;
    }
}

/// 0x426be0 saveload_format_level_name: the localized name cut at its first digit or '#', shortened with "...".
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_format_level_name(out: *mut c_char, level: i32) {
    count(C_FORMAT_LEVEL_NAME);
    let mut buf = [0 as c_char; 256];
    let b = buf.as_mut_ptr();
    if level < 0 {
        c_cpy(out, xstr(352));
        return;
    }
    let names = addr_of!(level_display_names) as *const DisplayName;
    let mut i = 0isize;
    while i < 51 {
        if saveload_cb_stricmp((*names.offset(i)).name, saveload_cb_level_script_name(level)) == 0 {
            break;
        }
        i += 1;
    }
    if i < 51 {
        let text = (*names.offset(i)).text;
        let n = c_cspn(saveload_cb_localize_string_or_invalid(text), b"#01234567890");
        if n != 0 {
            c_ncpy(b, saveload_cb_localize_string_or_invalid(text), n);
            *b.add(n) = 0;
        } else {
            c_cpy(b, saveload_cb_localize_string_or_invalid(text));
        }
    } else {
        c_cpy(b, xstr(352));
    }
    saveload_cb_gr_string_truncate_ellipsis(out, b, t1(addr_of!(saveload_level_name_w)), -1);
}

/// 0x426d10 saveload_draw_info: the file time as "h:mm am", the date as "Mon. d, yyyy", then the description in up
/// to 9 lines; while editing a "|" is appended and hidden on the off phase of the blink by cutting the last line one
/// character short.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_draw_info() {
    count(C_DRAW_INFO);
    if saveload_selected_row < 0 {
        return;
    }
    let e = entry(saveload_scroll_pos.wrapping_add(saveload_selected_row));
    let t = saveload_cb_localtime(addr_of!((*e).time));
    if t.is_null() {
        count(C_EV_LOCALTIME_NULL);
        return;
    }
    let mut buf = [0 as c_char; 260];
    let b = buf.as_mut_ptr();
    let mut lengths = [0i32; 9];
    let mut starts = [0i32; 9];
    let (mut w, mut h) = (0i32, 0i32);

    color(addr_of_mut!(ui_color_text));
    let mut hour = (*t).tm_hour;
    let ampm: *const c_char = if hour < 12 { c"am".as_ptr() } else { c"pm".as_ptr() };
    if hour == 0 {
        hour = 12;
    } else if hour > 12 {
        hour -= 12;
    }
    saveload_cb_sprintf_iis(b, c"%d:%02d %s".as_ptr(), hour, (*t).tm_min, ampm);
    saveload_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
    let shift = if rs_saveload_fault == 2 { 1 } else { 0 };
    saveload_cb_gr_string(t2(addr_of!(saveload_time_pos), 0).wrapping_sub(w / 2).wrapping_add(shift),
                          t2(addr_of!(saveload_time_pos), 1), b, -1, gr_string_mode);

    let month = *(addr_of!(saveload_month_names) as *const *mut *mut c_char).offset((*t).tm_mon as isize);
    saveload_cb_sprintf_sii(b, c"%s %d, %d".as_ptr(), saveload_cb_localize_string_or_invalid(month), (*t).tm_mday,
                            (*t).tm_year.wrapping_add(1900));
    saveload_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
    saveload_cb_gr_string(t2(addr_of!(saveload_date_pos), 0).wrapping_sub(w / 2), t2(addr_of!(saveload_date_pos), 1), b, -1,
                          gr_string_mode);

    let x = t2(addr_of!(saveload_name_pos), 0);
    let mut y = t2(addr_of!(saveload_name_pos), 1);
    let font_h = saveload_cb_gr_get_font_height(-1);
    c_cpy(b, name_input());
    if saveload_editing_name {
        c_cat(b, c"|".as_ptr());
    }
    let n = saveload_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), b, t2(addr_of!(saveload_name_size), 0), 9,
                                     0, -1);
    let mut i = 0;
    while i < n {
        let mut line = [0 as c_char; 256];
        let l = line.as_mut_ptr();
        let len = *lengths.as_ptr().offset(i as isize);
        c_ncpy(l, b.offset(*starts.as_ptr().offset(i as isize) as isize), len as usize);
        if saveload_editing_name && !saveload_cursor_visible && i == n - 1 {
            if len >= 1 {
                *l.offset(len as isize - 1) = 0;
            } else {
                count(C_EV_EMPTY_LINE);
            }
        } else {
            *l.offset(len as isize) = 0;
        }
        saveload_cb_gr_string(x, y, l, -1, gr_string_mode);
        y = y.wrapping_add(font_h);
        i += 1;
    }

    rs_saveload_draw_thumbnail();
}

/// 0x426fd0 saveload_draw_thumbnail: the captured picture for entry 0 in save mode (FIXED_BUILD K5: the entry, not
/// the visible row), else the one savegame_read_thumbnail_file loaded.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_draw_thumbnail() {
    count(C_DRAW_THUMBNAIL);
    let bm = if saveload_save_mode && saveload_selected_row.wrapping_add(saveload_scroll_pos) == 0 {
        saveload_thumbnail_bm
    } else {
        savegame_thumbnail_bm
    };
    saveload_cb_gr_set_color(255, 255, 255, 255);
    saveload_cb_gr_bitmap_stretched(bm, t2(addr_of!(saveload_picture_pos), 0), t2(addr_of!(saveload_picture_pos), 1),
                                    t2(addr_of!(saveload_picture_size), 0), t2(addr_of!(saveload_picture_size), 1), 0, 0,
                                    SAVELOAD_THUMB_W, SAVELOAD_THUMB_H, gr_bitmap_wrap_mode);
}

/// 0x427050 saveload_draw_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_draw_scrollbar() {
    count(C_DRAW_SCROLLBAR);
    if !saveload_scrollbar_visible {
        return;
    }
    saveload_cb_gr_set_color(255, 255, 255, 255);
    if saveload_thumb_bm_h == 0 {
        count(C_EV_SCROLL_DIV0);
        return;
    }
    let tiles = saveload_thumb_h.wrapping_div(saveload_thumb_bm_h);
    let mut i = 0;
    while i < tiles {
        saveload_cb_ui_bitmap_scaled(saveload_scrollbar_bm, saveload_thumb_x,
                                     saveload_thumb_bm_h.wrapping_mul(i).wrapping_add(saveload_thumb_y), gr_bitmap_wrap_mode);
        i += 1;
    }
    saveload_cb_ui_bitmap_scaled(saveload_scrollbar_bm, saveload_thumb_x,
                                 saveload_thumb_y.wrapping_sub(saveload_thumb_bm_h).wrapping_add(saveload_thumb_h),
                                 gr_bitmap_wrap_mode);
}

/// 0x427100 saveload_capture_thumbnail: the level rendered into a 201x151 clip with game_flags 0x20000 set and read
/// back; any format but 3 (565) and 7 (32-bit) gives a black picture. FIXED_BUILD widescreen: the clip is set and read
/// unshifted, and the shift flag of the clip it replaces restored with it.
#[no_mangle]
pub unsafe extern "C" fn rs_saveload_capture_thumbnail() {
    count(C_CAPTURE_THUMBNAIL);
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    let clip_shifted = exp_ws_clip_shifted;
    saveload_cb_gr_get_clip_plain(&mut cx, &mut cy, &mut cw, &mut ch);
    saveload_cb_gr_set_clip_plain(0, 0, SAVELOAD_THUMB_W, SAVELOAD_THUMB_H);
    let fov = saveload_cb_camera_fov();
    saveload_cb_gr_setup_3d(saveload_cb_camera_view_orient(), saveload_cb_camera_view_pos(), fov, true, 1);
    saveload_cb_gr_clear();
    game_flags |= 0x20000;
    saveload_cb_levelrender_render_scene();
    game_flags &= !0x20000;

    let src = addr_of_mut!(saveload_thumbnail_buf) as *mut u8;
    let dst = addr_of_mut!(saveload_thumbnail_pixels) as *mut u16;
    let format = saveload_cb_gr_read_backbuffer(0, 0, SAVELOAD_THUMB_W, SAVELOAD_THUMB_H, src as *mut c_void);
    if format == 3 {
        core::ptr::copy_nonoverlapping(src, dst as *mut u8, THUMB_PIXELS * 2);
    } else if format == 7 {
        for k in 0..THUMB_PIXELS {
            let p = src.add(k * 4);
            *dst.add(k) = rgb565(*p, *p.add(1), *p.add(2));
        }
    } else {
        core::ptr::write_bytes(dst as *mut u8, 0, THUMB_PIXELS * 2);
    }
    saveload_cb_gr_mark_texture_dirty(saveload_thumbnail_bm);
    saveload_cb_gr_set_clip_plain(cx, cy, cw, ch);
    exp_ws_clip_shifted = clip_shifted;
}

} // mod game
