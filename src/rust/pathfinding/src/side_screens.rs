//! Round 9 of the parallel Rust port, module side_screens (2026-12-17, evening; src/rust/notes/side_screens.md): the
//! journal (screen 10, game/new_journal.cpp), the assess window (screen 20, game/new_assess.cpp), the tutorial hint boxes
//! (the HUD's overlay, game/new_tutorial.cpp) and the scrolling credits (screen 21, game/new_credits.cpp) in Rust. Not
//! original code.
//!
//! 70 of the units' 71 functions (28 journal, 18 assess, 15 tutorial, 9 credits). Left in C++: credits_parse_table
//! (a TextFile local with a destructor: the brief's rule). The dynamic initialisers (the three RealtimeTimer objects, the
//! tutorial page tables, the tutorial entry table, the console command) are static initialisers and stay C++.
//!
//! The data stays C++'s: every table and .bss variable of the units is read and written here by its plain name (the
//! .rdata tables get extern declarations under RUST_SIDE_SCREENS). quest_info, Character, lobj, door_info, Player and the
//! TextFile-free rest are read through the glue's accessor shims (their 64-bit layouts differ from the comments'
//! 32-bit offsets); only the units' own records (the button definition and state, the tutorial entry) are mirrored, with
//! size and offset asserts here and in side_screens_rust.h / the unit. Every call into other C++ goes through the glue's
//! extern "C" shims side_screens_cb_* (modern/rust_side_screens.cpp). Exports: rs_side_screens_<name>.
//!
//! Float semantics (-ffp-eval-method=double): float expressions evaluate in f64 and round to f32 at stores, arguments,
//! casts and returns; a float literal is the f32 value widened (1.6f, 1.25f). Every float to int conversion is
//! cvttsd2si (glue::cvtt: NaN and out of range give i32::MIN).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! layout table [resolution_index], the bitmap names [ui_hires], journal_buttons[pressed + 1] / assess_buttons
//! [pressed + 1], journal_list_*[list] (list is a scrollbar index: 0 or 1 in practice), the quest table, the tutorial
//! pages [tutorial_page], damage_type_loc_names[i] and resistance_level_names[r]. The one place the Rust cannot read as
//! the C++ does: journal_draw_description's lengths[i - 2] / starts[i - 2] past the 16 split lines (the C++ would read its
//! own stack); never expected (the line count bounds the first line: notes), counted as an event and drawn empty.

use crate::glue::cvtt;
use core::ffi::c_char;

// The function slots of the counters (side_screens_rust.h's RS_SS_* order).
pub const C_JOURNAL_LOAD_BITMAPS: usize = 0;
pub const C_JOURNAL_INIT: usize = 1;
pub const C_JOURNAL_UPDATE_LIST_SCROLLBAR: usize = 2;
pub const C_JOURNAL_SELECT_QUEST: usize = 3;
pub const C_JOURNAL_UPDATE_DESC_SCROLLBAR: usize = 4;
pub const C_JOURNAL_LEAVE: usize = 5;
pub const C_JOURNAL_MOUSE_IN_PANEL: usize = 6;
pub const C_JOURNAL_FRAME: usize = 7;
pub const C_JOURNAL_HANDLE_CLICK: usize = 8;
pub const C_JOURNAL_GET_QUEST: usize = 9;
pub const C_JOURNAL_LIST_PAGE_UP: usize = 10;
pub const C_JOURNAL_LIST_PAGE_DOWN: usize = 11;
pub const C_JOURNAL_DESC_PAGE_UP: usize = 12;
pub const C_JOURNAL_DESC_PAGE_DOWN: usize = 13;
pub const C_JOURNAL_BUTTON_ACTION: usize = 14;
pub const C_JOURNAL_GOTO_SHOP_OR_STATUS: usize = 15;
pub const C_JOURNAL_GOTO_INVENTORY: usize = 16;
pub const C_JOURNAL_LIST_SCROLL_UP: usize = 17;
pub const C_JOURNAL_LIST_SCROLL_DOWN: usize = 18;
pub const C_JOURNAL_DESC_SCROLL_UP: usize = 19;
pub const C_JOURNAL_DESC_SCROLL_DOWN: usize = 20;
pub const C_JOURNAL_UPDATE_BUTTONS: usize = 21;
pub const C_JOURNAL_DRAG_SCROLLBAR: usize = 22;
pub const C_JOURNAL_DRAW: usize = 23;
pub const C_JOURNAL_DRAW_QUEST_LIST: usize = 24;
pub const C_JOURNAL_DRAW_DESCRIPTION: usize = 25;
pub const C_JOURNAL_DRAW_LIST_SCROLLBAR: usize = 26;
pub const C_JOURNAL_DRAW_DESC_SCROLLBAR: usize = 27;
pub const C_ASSESS_LOAD_BITMAPS: usize = 28;
pub const C_ASSESS_INIT: usize = 29;
pub const C_ASSESS_FORMAT_INFO: usize = 30;
pub const C_ASSESS_UPDATE_SCROLLBAR: usize = 31;
pub const C_ASSESS_LEAVE: usize = 32;
pub const C_ASSESS_FRAME: usize = 33;
pub const C_ASSESS_HANDLE_CLICK: usize = 34;
pub const C_ASSESS_PAGE_UP: usize = 35;
pub const C_ASSESS_PAGE_DOWN: usize = 36;
pub const C_ASSESS_BUTTON_ACTION: usize = 37;
pub const C_ASSESS_SCROLL_UP: usize = 38;
pub const C_ASSESS_SCROLL_DOWN: usize = 39;
pub const C_ASSESS_UPDATE_BUTTONS: usize = 40;
pub const C_ASSESS_DRAG_SCROLLBAR: usize = 41;
pub const C_ASSESS_DRAW: usize = 42;
pub const C_ASSESS_DRAW_TEXT: usize = 43;
pub const C_ASSESS_DRAW_SCROLLBAR: usize = 44;
pub const C_ASSESS_MOUSE_IN_PANEL: usize = 45;
pub const C_CMD_IGNORE_TUTORIAL: usize = 46;
pub const C_TUTORIAL_COND_BASIC_CONTROLS: usize = 47;
pub const C_TUTORIAL_COND_COMBAT_PART1: usize = 48;
pub const C_TUTORIAL_COND_COMBAT_PART2: usize = 49;
pub const C_TUTORIAL_COND_SEWER_FLECE: usize = 50;
pub const C_TUTORIAL_COND_RING: usize = 51;
pub const C_TUTORIAL_RESET: usize = 52;
pub const C_TUTORIAL_SHOW: usize = 53;
pub const C_TUTORIAL_CLOSE: usize = 54;
pub const C_TUTORIAL_LAYOUT: usize = 55;
pub const C_TUTORIAL_OK_HIT_TEST: usize = 56;
pub const C_TUTORIAL_FRAME: usize = 57;
pub const C_TUTORIAL_DRAW: usize = 58;
pub const C_TUTORIAL_IS_ACTIVE: usize = 59;
pub const C_TUTORIAL_MOUSE_IN_PANEL: usize = 60;
pub const C_CREDITS_INIT: usize = 61;
pub const C_CREDITS_EXIT: usize = 62;
pub const C_CREDITS_GET_LINE_SIZE: usize = 63;
pub const C_CREDITS_LEAVE: usize = 64;
pub const C_CREDITS_MOUSE_IN_PANEL: usize = 65;
pub const C_CREDITS_FRAME: usize = 66;
pub const C_CREDITS_FINISH: usize = 67;
pub const C_CREDITS_DRAW: usize = 68;
pub const C_CREDITS_DRAW_LINES: usize = 69;
pub const C_COUNT: usize = 70;
/// Events after the functions: a scrollbar draw with a zero tile height (the C++ divides by zero and crashes; the Rust
/// draws no tiles and counts it), and journal_draw_description reading a split line past the 16 the split can return
/// (the C++ would read its own stack; the Rust draws an empty line and counts it). Neither is expected.
pub const C_EV_SCROLL_DIV0: usize = 70;
pub const C_EV_DESC_LINE_RANGE: usize = 71;
rs_counters!(rs_side_screens_counters, SideScreensCounters, C_COUNT + 2);

pub const JOURNAL_NUM_BUTTONS: usize = 19;
pub const ASSESS_NUM_BUTTONS: usize = 7;
pub const TUTORIAL_NUM_ENTRIES: usize = 5;
pub const TUTORIAL_MAX_LINES: i32 = 16;

// The keys (vsdk/os/key.h).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const Q: i32 = 0x10;
    pub const R: i32 = 0x13;
    pub const I: i32 = 0x17;
    pub const B: i32 = 0x30;
    pub const SPACE: i32 = 0x39;
}

// The console argument bits (vsdk/os/console.h).
pub const ARG_NONE: u32 = 0x01;
pub const ARG_TRUE: u32 = 0x40;
pub const ARG_FALSE: u32 = 0x80;

/// ui_button_def / screen_button_def (summoner/interface/interface.h): 0x40 bytes, the same layout.
#[repr(C)]
pub struct ButtonDef {
    pub name: [c_char; 0x24],
    pub pos: [[i32; 2]; 3],
    pub flags: i32,
}
const _: () = assert!(core::mem::size_of::<ButtonDef>() == 0x40);
const _: () = assert!(core::mem::offset_of!(ButtonDef, pos) == 0x24 && core::mem::offset_of!(ButtonDef, flags) == 0x3c);

/// ui_button_state (= screen_button): 0x18 bytes.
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

/// tutorial_entry (game/new_tutorial.cpp) in the 64-bit build: 0x30 bytes. `pages` points at an array of
/// tutorial_str_ref (a reference to a localize_strings slot: one pointer each); `cond` holds the public names, which the
/// glue defines. The unit asserts the same numbers under RUST_SIDE_SCREENS.
#[repr(C)]
pub struct TutorialEntry {
    pub cond: Option<unsafe extern "C" fn() -> bool>,
    pub pages: *const *mut *mut c_char,
    pub num_pages: i32,
    pub level: i32,
    pub script: i32,
    pub screen: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
}
const _: () = assert!(core::mem::size_of::<TutorialEntry>() == 0x30);
const _: () = assert!(core::mem::offset_of!(TutorialEntry, num_pages) == 0x10 && core::mem::offset_of!(TutorialEntry, w) == 0x28);

/// The scaled size of a bitmap: `(int)(w * scale + 0.5f)` in double, then cvttsd2si.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}
/// `(int)(w * scale)` (the scrollbar tiles: no + 0.5).
#[inline(always)]
pub fn scaled_trunc(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64)
}
/// `(int)((float)a / b * h + 0.5f)`: the journal's and assess's drag and thumb forms (the explicit cast rounds to f32,
/// the rest is double).
#[inline(always)]
pub fn frac_pos(a: i32, b: i32, h: i32) -> i32 {
    cvtt((a as f32) as f64 / b as f64 * h as f64 + 0.5)
}
/// assess_update_scrollbar's form: every operand cast to float.
#[inline(always)]
pub fn frac_pos3(a: i32, b: i32, h: i32) -> i32 {
    cvtt((a as f32) as f64 / (b as f32) as f64 * (h as f32) as f64 + 0.5)
}
/// `(int)(x * 100.0f + 0.5f)` of a float (protection, magic resistance).
#[inline(always)]
pub fn pct(x: f32) -> i32 {
    cvtt(x as f64 * 100.0 + 0.5)
}
/// credits_frame: `y -= speed * frametime * scale` in double, the store rounds to f32.
#[inline(always)]
pub fn credits_scroll(y: f32, speed: f32, ft: f32, scale: f32) -> f32 {
    (y as f64 - speed as f64 * ft as f64 * scale as f64) as f32
}
/// credits_draw_lines' fade: `(float)((float)num / (double)den)`.
#[inline(always)]
pub fn fade(num: i32, den: i32) -> f32 {
    ((num as f32) as f64 / den as f64) as f32
}
/// `(int)(float_min(float_max(alpha, 0.0f), 1.0f) * 255.0f)` (vector.h: `a > b ? a : b`, `a < b ? a : b`).
#[inline(always)]
pub fn alpha255(alpha: f32) -> i32 {
    let a = if alpha > 0.0 { alpha } else { 0.0 };
    let a = if a < 1.0 { a } else { 1.0 };
    cvtt(a as f64 * 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forms() {
        assert_eq!(scaled_size(100, 2.5), 250);
        assert_eq!(scaled_trunc(3, 0.5), 1);
        assert_eq!(frac_pos(1, 3, 81), 27);
        assert_eq!(frac_pos(0, 0, 81), i32::MIN); // 0/0 = NaN: cvttsd2si
        assert_eq!(frac_pos3(2, 12, 80), 13);
        assert_eq!(pct(0.125), 13);
        assert_eq!(alpha255(f32::NAN), 0); // NaN > 0 is false: 0
        assert_eq!(alpha255(2.0), 255);
        assert_eq!(fade(16, 64), 0.25);
        assert_eq!(credits_scroll(500.0, 20.0, 0.5, 1.6f32), (500.0f64 - 20.0 * 0.5 * (1.6f32 as f64)) as f32);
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
    // ---- journal (game/new_journal.cpp)
    static journal_list_pos: [[[i32; 2]; 2]; 3];
    static journal_list_width: [i32; 3];
    static journal_list_page: [i32; 3];
    static journal_desc_pos: [[i32; 2]; 3];
    static journal_desc_width: [i32; 3];
    static journal_desc_page: [i32; 3];
    static journal_list_track_pos: [[[i32; 2]; 2]; 3];
    static journal_desc_track_pos: [[i32; 2]; 3];
    static journal_list_track_h: [i32; 3];
    static journal_desc_track_h: [i32; 3];
    static journal_button_defs: [ButtonDef; JOURNAL_NUM_BUTTONS];
    static journal_scrollbar_names: [*const c_char; 2];
    static mut journal_desc_line_count: i32;
    static mut journal_desc_scrollbar_x: i32;
    static mut journal_desc_scrollbar_y: i32;
    static mut journal_selected_quest: *mut c_void;
    static mut journal_drag_start_y: i32;
    static mut journal_mouse_mode: i32;
    static mut journal_drag_start_thumb: i32;
    static mut journal_hover_quest: *mut c_void;
    static mut journal_list_scrollbar_size: [[i32; 2]; 2];
    static mut journal_pressed_button: i32;
    static mut journal_buttons: [ButtonState; JOURNAL_NUM_BUTTONS];
    static mut journal_scrollbar_bm: i32;
    static mut journal_desc_scrollbar_w: i32;
    static mut journal_desc_scrollbar_h: i32;
    static mut journal_list_scrollbar_visible: [bool; 2];
    static mut journal_desc_scrollbar_visible: bool;
    static mut journal_drag_scrollbar_index: i32;
    static mut journal_leave_flags: i32;
    static mut journal_list_scroll_pos: [i32; 2];
    static mut journal_scrollbar_bm_w: i32;
    static mut journal_scrollbar_bm_h: i32;
    static mut journal_thumb_pos: [[i32; 2]; 2];
    static mut journal_list_count: [i32; 2];
    static mut journal_desc_first_line: i32;
    // ---- assess (game/new_assess.cpp)
    static assess_button_defs: [ButtonDef; ASSESS_NUM_BUTTONS];
    static assess_text_origin: [[i32; 2]; 3];
    static assess_text_width: [i32; 3];
    static assess_page_size: [i32; 3];
    static assess_scrollbar_names: [*const c_char; 2];
    static assess_scrollbar_track: [[i32; 2]; 3];
    static assess_scrollbar_track_height: [i32; 3];
    static mut assess_scrollbar_w: i32;
    static mut assess_scrollbar_h: i32;
    static mut assess_scrollbar_x: i32;
    static mut assess_scrollbar_y: i32;
    static mut assess_paused_game: i32;
    static mut assess_pressed_button: i32;
    static mut assess_scrollbar_bm_w: i32;
    static mut assess_scrollbar_bm_h: i32;
    static mut assess_buttons: [ButtonState; ASSESS_NUM_BUTTONS];
    static mut assess_scroll_pos: i32;
    static mut assess_drag_start_thumb: i32;
    static mut assess_scrollbar_visible: bool;
    static mut assess_scrollbar_bm: i32;
    static mut assess_line_count: i32;
    static mut assess_drag_start_y: i32;
    static mut assess_text: [c_char; 256];
    static mut assess_mouse_mode: i32;
    // ---- tutorial (game/new_tutorial.cpp)
    static mut tutorial_was_paused: bool;
    static mut tutorial_page: i32;
    static mut tutorial_drawn: bool;
    static mut Ignore_tutorial: bool;
    static mut tutorial_current: *mut TutorialEntry;
    static mut tutorial_entries: [TutorialEntry; TUTORIAL_NUM_ENTRIES];
    static tutorial_box_width: [i32; 3];
    static tutorial_box_pos: [[[i32; 2]; TUTORIAL_NUM_ENTRIES]; 3];
    // ---- credits (game/new_credits.cpp)
    static credits_text_width: [i32; 3];
    static credits_column_x: [i32; 3];
    static credits_fade_top_start: [i32; 3];
    static credits_fade_top_end: [i32; 3];
    static credits_fade_bottom_start: [i32; 3];
    static credits_fade_bottom_end: [i32; 3];
    static credits_bkgrnd_names: [*const c_char; 2];
    static credits_scroll_speed: f32;
    static mut credits_lines: *mut c_char;
    static mut credits_left_align: i32;
    static mut credits_saved_mempool_offset: u32;
    static mut credits_line_count: i32;
    static mut credits_bkgrnd_bm: i32;
    static mut credits_scroll_y: f32;

    // ---- Other units' data the units read.
    static game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static reported_frametime: f32;
    static quest_count: i32;
    static cur_level_index: i32;
    static level_entered_by_load: bool;
    static ui_frame_border: [i32; 3];
    static ui_frame_inset_x: [i32; 3];
    static ui_frame_inset_y: [i32; 3];
    static mut ui_color_text: [u8; 4];
    static mut ui_color_highlight: [u8; 4];

    // ---- The glue's shims (modern/rust_side_screens.cpp).
    // Accessors.
    fn side_screens_cb_quest_at(i: i32) -> *mut c_void;
    fn side_screens_cb_quest_index(q: *mut c_void) -> i32;
    fn side_screens_cb_quest_side(q: *mut c_void) -> u8;
    fn side_screens_cb_quest_name(q: *mut c_void) -> *const c_char;
    fn side_screens_cb_quest_step_text(q: *mut c_void, step: i32) -> *const c_char;
    fn side_screens_cb_char_info_name(c: *mut c_void) -> *const c_char;
    fn side_screens_cb_char_level(c: *mut c_void) -> i32;
    fn side_screens_cb_char_hp(c: *mut c_void) -> f32;
    fn side_screens_cb_char_weapon(c: *mut c_void) -> *mut c_void;
    fn side_screens_cb_char_info_flags(c: *mut c_void) -> u32;
    fn side_screens_cb_weapon_damage(w: *mut c_void) -> i32;
    fn side_screens_cb_info_damage(c: *mut c_void) -> i32;
    fn side_screens_cb_info_resistance(c: *mut c_void, out: *mut i32);
    fn side_screens_cb_damage_type_name_slot(i: i32) -> *mut *mut c_char;
    fn side_screens_cb_resistance_level_name_slot(r: i32) -> *mut *mut c_char;
    fn side_screens_cb_char_live_next(c: *mut c_void) -> *mut c_void;
    fn side_screens_cb_living_inactive_head() -> *mut c_void;
    fn side_screens_cb_party_head() -> *mut c_void;
    fn side_screens_cb_player_next(p: *mut c_void) -> *mut c_void;
    fn side_screens_cb_player_species(p: *mut c_void) -> i32;
    fn side_screens_cb_level_session_time() -> f32;
    fn side_screens_cb_level_script_name() -> *const c_char;
    fn side_screens_cb_mempool_offset() -> u32;
    fn side_screens_cb_mempool_set_offset(off: u32);
    fn side_screens_cb_console_calling() -> i32;
    fn side_screens_cb_console_help() -> i32;
    fn side_screens_cb_console_status() -> i32;
    fn side_screens_cb_arg_type() -> u32;
    fn side_screens_cb_string_buffer() -> *mut c_char;
    // Calls.
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_ui_get_scale")] fn side_screens_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_gadget_progress_update")] fn side_screens_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_bitmaps_load")] fn side_screens_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_bitmaps_get_dimensions")] fn side_screens_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_level_load_game_is_paused")] fn side_screens_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_level_load_game_pause")] fn side_screens_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_level_load_game_unpause")] fn side_screens_cb_game_unpause();
    fn side_screens_cb_ui_screen_stop_player();
    fn side_screens_cb_get_quest_bit(i: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ls_core_quest_get_current_step")] fn side_screens_cb_quest_get_current_step(i: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_statscreen_refresh_anim")] fn side_screens_cb_statscreen_refresh_anim(c: *mut c_void);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_shops_set_shopkeeper_from_char")] fn side_screens_cb_shop_set_shopkeeper_from_char(c: *mut c_void);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_interface_set_screen")] fn side_screens_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_inventory_interface_close_screen")] fn side_screens_cb_interface_close_screen();
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_interface_get_screen")] fn side_screens_cb_interface_get_screen() -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_sound_game_play_sound")] fn side_screens_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_sound_sound_play_2d")] fn side_screens_cb_sound_play_2d(sound: i32, volume: f32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_shops_has_owner_character")] fn side_screens_cb_ui_has_owner_character() -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_point_in_rect")] fn side_screens_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_input_os_mouse_was_pressed")] fn side_screens_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_input_os_mouse_is_down")] fn side_screens_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_input_os_mouse_get_delta")] fn side_screens_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_input_os_mouse_flush")] fn side_screens_cb_mouse_flush();
    fn side_screens_cb_timer_invalidate(t: i32);
    fn side_screens_cb_timer_set_timeout(t: i32, ms: i32);
    fn side_screens_cb_timer_valid(t: i32) -> bool;
    fn side_screens_cb_timer_elapsed(t: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_split_str")] fn side_screens_cb_gr_split_str(lengths: *mut i32, starts: *mut i32, s: *const c_char, max_w: i32, max_lines: i32,
                                    ignore: c_char, font: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_get_font_height")] fn side_screens_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_get_string_size")] fn side_screens_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_set_color")] fn side_screens_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_set_color_ptr")] fn side_screens_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_set_alpha")] fn side_screens_cb_gr_set_alpha(a: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn side_screens_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_ui_bitmap_scaled")] fn side_screens_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "_Z14ui_gr_get_clipPiS_S_S_")] fn side_screens_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "_ZN2gr11ui_set_clipEiiii")] fn side_screens_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "_Z19ui_gr_screen_heightv")] fn side_screens_cb_gr_screen_height() -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_fade_in")] fn side_screens_cb_gr_fade_in(ms: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_gr2d_fade_out")] fn side_screens_cb_gr_fade_out(ms: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_parse_strings_gr_string_truncate_ellipsis")] fn side_screens_cb_gr_string_truncate_ellipsis(dest: *mut c_char, s: *const c_char, max_w: i32, font: i32) -> *mut c_char;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_localize_quest_name")] fn side_screens_cb_localize_quest_name(name: *const c_char) -> *mut c_char;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_localize_string_or_invalid")] fn side_screens_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ui_core_ui_draw_text_box")] fn side_screens_cb_ui_draw_text_box(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_char_records_display_name")] fn side_screens_cb_char_get_display_name(c: *mut c_void, buf: *mut c_char);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_char_harm_get_max_stat")] fn side_screens_cb_char_get_max_stat(c: *mut c_void, stat: i32) -> i32;
    fn side_screens_cb_char_get_protection(c: *mut c_void) -> f32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_char_harm_get_resistance")] fn side_screens_cb_char_get_resistance(c: *mut c_void, kind: i32) -> f32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_char_records_get_name")] fn side_screens_cb_char_get_name(c: *mut c_void) -> *const c_char;
    fn side_screens_cb_char_has_current_move(c: *mut c_void) -> bool;
    fn side_screens_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn side_screens_cb_strcspn(s: *const c_char, set: *const c_char) -> usize;
    fn side_screens_cb_sprintf_assess(out: *mut c_char, fmt: *const c_char, name: *const c_char, level: i32, hp: i32,
                                      max_hp: i32, damage: i32, protection: i32, magic: i32) -> i32;
    fn side_screens_cb_sprintf_ss(out: *mut c_char, fmt: *const c_char, a: *const c_char, b: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_console_saves_process_command")] fn side_screens_cb_process_command(arg_types: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_engine_misc_print_to_console")] fn side_screens_cb_print_to_console(text: *const c_char, flags: i32);
    fn side_screens_cb_get_flag(level: i32, name: *const c_char) -> i32;
    fn side_screens_cb_set_flag(level: i32, name: *const c_char, value: bool);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ls_common_script_object_find")] fn side_screens_cb_script_object_find(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ls_common_script_object_is_type5")] fn side_screens_cb_script_object_is_type5(obj: i32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ls_common_script_npc_near_player")] fn side_screens_cb_script_npc_near_player(name: *const c_char, dist: f32) -> bool;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_goals_doors_lobj_find_by_name")] fn side_screens_cb_lobj_find_by_name(name: *const c_char) -> i32;
    fn side_screens_cb_lobj_at(i: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_goals_doors_door_from_lobj")] fn side_screens_cb_door_from_lobj(l: *mut c_void) -> *mut c_void;
    fn side_screens_cb_two_stage_get(open: *mut bool, locked: *mut bool, l: *mut c_void);
    fn side_screens_cb_two_stage_set(open: bool, locked: bool, l: *mut c_void);
    fn side_screens_cb_lobj_set_open_pose(l: *mut c_void, door: *mut c_void);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_fx_fx_disable_by_effect_name")] fn side_screens_cb_fx_disable_by_effect_name(name: *const c_char);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_ls_core_level_script_find_index")] fn side_screens_cb_level_script_find_index(level: i32, name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_sound_music_find_by_name")] fn side_screens_cb_music_find_by_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_sound_music_play")] fn side_screens_cb_music_play(index: i32, looping: bool);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_sound_music_stop")] fn side_screens_cb_music_stop(fade_ms: i32);
    fn side_screens_cb_movie_play(name: *const c_char);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_game_misc_gameseq_set_state")] fn side_screens_cb_gameseq_set_state(state: i32);
    #[cfg_attr(feature = "retired_side_screens", link_name = "rs_tables_game_frame_credits_parse_table")] fn side_screens_cb_credits_parse_table();
}

/// The planted faults of the acceptance (set by the glue at the first frame from `[Debug] RustSideScreensFault`, as
/// ui_widgets' and status's fault keys; 0 or absent in every normal run). State faults change a value the screen
/// trace's part hashes; draw faults move one string by a pixel and change no state:
/// 1 journal state (journal_select_quest stores the line count + 1), 2 journal draw (a quest row 1 px right),
/// 3 assess state (assess_format_info counts one line more), 4 assess draw (the text 1 px lower),
/// 5 tutorial state (tutorial_show stores the box x + 1), 6 tutorial draw (the hint lines 1 px right),
/// 7 credits state (credits_init starts 1 px lower), 8 credits draw (each credits line 1 px right).
#[no_mangle]
pub static mut rs_side_screens_fault: i32 = 0;

// The timers of the glue's timer shims.
const T_JOURNAL: i32 = 0;
const T_ASSESS: i32 = 1;
const T_CREDITS: i32 = 2;

// ---- Small helpers ------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn ri() -> isize {
    resolution_index as isize
}
/// table[resolution_index] of a [i32; 3] table (unbounded, as the C++).
#[inline(always)]
unsafe fn t1(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(ri())
}
/// table[resolution_index][k] of a [[i32; 2]; 3] table.
#[inline(always)]
unsafe fn t2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    (*(t as *const [i32; 2]).offset(ri()))[k]
}
/// table[resolution_index][list][k] of a [[[i32; 2]; 2]; 3] table (list unbounded).
#[inline(always)]
unsafe fn t3(t: *const [[[i32; 2]; 2]; 3], list: i32, k: usize) -> i32 {
    *((t as *const i32).offset(ri() * 4 + list as isize * 2 + k as isize))
}
#[inline(always)]
unsafe fn hires_name(t: *const [*const c_char; 2]) -> *const c_char {
    *(t as *const *const c_char).offset(ui_hires as isize)
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn color(c: *mut [u8; 4]) {
    side_screens_cb_gr_set_color_ptr(c as *mut c_void);
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    side_screens_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn in_rect(x: i32, y: i32, w: i32, h: i32) -> bool {
    side_screens_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
/// strcpy on raw bytes.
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
/// strcat on raw bytes.
unsafe fn c_cat(dst: *mut c_char, src: *const c_char) {
    c_cpy(dst.add(c_len(dst)), src);
}
/// strncpy: copies up to n bytes, pads with NULs when the source is shorter.
unsafe fn c_ncpy(dst: *mut c_char, src: *const c_char, n: usize) {
    let mut k = 0;
    while k < n && *src.add(k) != 0 {
        *dst.add(k) = *src.add(k);
        k += 1;
    }
    while k < n {
        *dst.add(k) = 0;
        k += 1;
    }
}
#[inline(always)]
unsafe fn cs(s: &[u8]) -> *const c_char {
    s.as_ptr() as *const c_char
}
/// The bitmap name `name + suffix` into a 128-byte buffer (strcpy, strcat).
unsafe fn load_button_bitmap(name: *const c_char) -> i32 {
    let mut filename = [0 as c_char; 128];
    c_cpy(filename.as_mut_ptr(), name);
    c_cat(filename.as_mut_ptr(), hires_name(addr_of!(ui_bitmap_suffix_tga)));
    side_screens_cb_bm_load(filename.as_ptr(), path_interface, -1)
}
/// The thumb tiles of a scrollbar: whole tiles down the thumb, then one tile flush with its bottom. A zero tile height
/// (the C++ divides by zero) draws no whole tiles and is counted.
unsafe fn draw_thumb(bm: i32, x: i32, y: i32, h: i32, bm_h: i32) {
    side_screens_cb_gr_set_color(255, 255, 255, 255);
    let tiles = if bm_h == 0 {
        count(C_EV_SCROLL_DIV0);
        0
    } else {
        h.wrapping_div(bm_h)
    };
    for i in 0..tiles {
        side_screens_cb_ui_bitmap_scaled(bm, x, bm_h.wrapping_mul(i).wrapping_add(y), gr_bitmap_wrap_mode);
    }
    side_screens_cb_ui_bitmap_scaled(bm, x, y.wrapping_sub(bm_h).wrapping_add(h), gr_bitmap_wrap_mode);
}

// ================================================================== journal =========================================

#[inline(always)]
unsafe fn jbtn(i: isize) -> *mut ButtonState {
    (addr_of_mut!(journal_buttons) as *mut ButtonState).offset(i)
}
#[inline(always)]
unsafe fn jdef(i: isize) -> *const ButtonDef {
    (addr_of!(journal_button_defs) as *const ButtonDef).offset(i)
}
#[inline(always)]
unsafe fn jl_count(list: i32) -> *mut i32 {
    (addr_of_mut!(journal_list_count) as *mut i32).offset(list as isize)
}
#[inline(always)]
unsafe fn jl_scroll(list: i32) -> *mut i32 {
    (addr_of_mut!(journal_list_scroll_pos) as *mut i32).offset(list as isize)
}
#[inline(always)]
unsafe fn jl_thumb(list: i32, k: usize) -> *mut i32 {
    (addr_of_mut!(journal_thumb_pos) as *mut i32).offset(list as isize * 2 + k as isize)
}
#[inline(always)]
unsafe fn jl_size(list: i32, k: usize) -> *mut i32 {
    (addr_of_mut!(journal_list_scrollbar_size) as *mut i32).offset(list as isize * 2 + k as isize)
}
#[inline(always)]
unsafe fn jl_visible(list: i32) -> *mut bool {
    (addr_of_mut!(journal_list_scrollbar_visible) as *mut bool).offset(list as isize)
}
#[inline(always)]
unsafe fn jlist_page() -> i32 {
    t1(addr_of!(journal_list_page))
}
#[inline(always)]
unsafe fn jdesc_page() -> i32 {
    t1(addr_of!(journal_desc_page))
}

/// 0x41a960 journal_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_load_bitmaps() {
    count(C_JOURNAL_LOAD_BITMAPS);
    let scale = side_screens_cb_ui_get_scale();
    for i in 0..JOURNAL_NUM_BUTTONS as isize {
        let b = jbtn(i);
        let d = jdef(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        side_screens_cb_progress_update(0);
        if (*d).name[0] != 0 {
            (*b).bitmap = load_button_bitmap((*d).name.as_ptr());
            (*b).x = (*(addr_of!((*d).pos) as *const [i32; 2]).offset(ri()))[0];
            (*b).y = (*(addr_of!((*d).pos) as *const [i32; 2]).offset(ri()))[1];
            side_screens_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    journal_scrollbar_bm = side_screens_cb_bm_load(hires_name(addr_of!(journal_scrollbar_names)), path_interface, -1);
    side_screens_cb_bm_get_dimensions(journal_scrollbar_bm, addr_of_mut!(journal_scrollbar_bm_w), addr_of_mut!(journal_scrollbar_bm_h));
    journal_scrollbar_bm_w = scaled_trunc(journal_scrollbar_bm_w, scale);
    journal_scrollbar_bm_h = scaled_trunc(journal_scrollbar_bm_h, scale);
}

/// 0x41ab10 journal_init.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_init() {
    count(C_JOURNAL_INIT);
    journal_leave_flags = 6;
    if !side_screens_cb_game_is_paused() && (game_flags & 1) != 0 {
        journal_leave_flags |= 1;
        side_screens_cb_game_pause(0, 0);
    }
    journal_mouse_mode = 0;
    journal_pressed_button = -1;
    journal_drag_scrollbar_index = -1;
    journal_hover_quest = null_mut();
    rs_side_screens_journal_select_quest(null_mut());
    for i in 0..2 {
        *jl_scroll(i) = 0;
        *jl_count(i) = 0;
    }
    let mut i = 0;
    while i < quest_count {
        if side_screens_cb_get_quest_bit(i) != 0 {
            if side_screens_cb_quest_side(side_screens_cb_quest_at(i)) != 0 {
                *jl_count(1) = (*jl_count(1)).wrapping_add(1);
            } else {
                *jl_count(0) = (*jl_count(0)).wrapping_add(1);
            }
        }
        i += 1;
    }
    for i in 0..2 {
        rs_side_screens_journal_update_list_scrollbar(i);
    }
}

// The calls between the units' functions call the Rust exports directly (as status.rs does), so the Rust side of a
// check runs Rust all the way down; the tutorial conditions are called through the entry table (the public names).

/// 0x41abf0 journal_update_list_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_update_list_scrollbar(list: i32) {
    count(C_JOURNAL_UPDATE_LIST_SCROLLBAR);
    if list == -1 {
        return;
    }
    let count_ = *jl_count(list);
    let page = jlist_page();
    let up = jbtn(5 + list as isize * 4);
    let dn = jbtn(7 + list as isize * 4);
    if count_ <= page {
        *jl_visible(list) = false;
        (*up).flags |= 4;
        (*dn).flags |= 4;
        return;
    }
    *jl_visible(list) = true;
    (*up).flags &= !4;
    (*dn).flags &= !4;
    let track = addr_of!(journal_list_track_pos);
    let h = t1(addr_of!(journal_list_track_h));
    if count_ <= 0 {
        *jl_thumb(list, 0) = t3(track, list, 0);
        *jl_thumb(list, 1) = t3(track, list, 1);
        *jl_size(list, 0) = journal_scrollbar_bm_w;
        *jl_size(list, 1) = h;
    } else {
        *jl_thumb(list, 0) = t3(track, list, 0);
        *jl_thumb(list, 1) = frac_pos(*jl_scroll(list), count_, h).wrapping_add(t3(track, list, 1));
        *jl_size(list, 0) = journal_scrollbar_bm_w;
        *jl_size(list, 1) = frac_pos(page, count_, h);
    }
}

/// 0x41ad40 journal_select_quest.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_select_quest(quest: *mut c_void) {
    count(C_JOURNAL_SELECT_QUEST);
    journal_selected_quest = quest;
    journal_desc_line_count = 0;
    journal_desc_first_line = 0;
    if !quest.is_null() {
        let step = side_screens_cb_quest_get_current_step(side_screens_cb_quest_index(quest));
        if step >= 0 {
            let mut lengths = [0i32; 16];
            let mut starts = [0i32; 16];
            let text = side_screens_cb_quest_step_text(journal_selected_quest, step);
            journal_desc_line_count = side_screens_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), text,
                                                                  t1(addr_of!(journal_desc_width)), 16, 0, -1).wrapping_add(2);
        }
    }
    if rs_side_screens_fault == 1 {
        journal_desc_line_count = journal_desc_line_count.wrapping_add(1);
    }
    rs_side_screens_journal_update_desc_scrollbar();
}

/// 0x41ade0 journal_update_desc_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_update_desc_scrollbar() {
    count(C_JOURNAL_UPDATE_DESC_SCROLLBAR);
    let count_ = journal_desc_line_count;
    let page = jdesc_page();
    if count_ <= page {
        (*jbtn(13)).flags |= 4;
        (*jbtn(15)).flags |= 4;
        journal_desc_scrollbar_visible = false;
        return;
    }
    (*jbtn(13)).flags &= !4;
    journal_desc_scrollbar_visible = true;
    (*jbtn(15)).flags &= !4;
    let track = addr_of!(journal_desc_track_pos);
    let h = t1(addr_of!(journal_desc_track_h));
    if count_ <= 0 {
        journal_desc_scrollbar_x = t2(track, 0);
        journal_desc_scrollbar_y = t2(track, 1);
        journal_desc_scrollbar_w = journal_scrollbar_bm_w;
        journal_desc_scrollbar_h = h;
    } else {
        journal_desc_scrollbar_x = t2(track, 0);
        journal_desc_scrollbar_y = frac_pos(journal_desc_first_line, journal_desc_line_count, h).wrapping_add(t2(track, 1));
        journal_desc_scrollbar_w = journal_scrollbar_bm_w;
        journal_desc_scrollbar_h = frac_pos(page, journal_desc_line_count, h);
    }
}

/// 0x41aef0 journal_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_leave() {
    count(C_JOURNAL_LEAVE);
    if journal_leave_flags & 1 != 0 {
        side_screens_cb_game_unpause();
    }
    if journal_leave_flags & 2 != 0 {
        side_screens_cb_statscreen_refresh_anim(null_mut());
    }
    if journal_leave_flags & 4 != 0 {
        side_screens_cb_shop_set_shopkeeper_from_char(null_mut());
    }
}

/// journal_mouse_in_panel (folded into ui_return_true, 0x4063a0).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_JOURNAL_MOUSE_IN_PANEL);
    true
}

/// 0x41af30 journal_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_frame(key: i32) -> i32 {
    count(C_JOURNAL_FRAME);
    for i in 0..JOURNAL_NUM_BUTTONS as isize {
        (*jbtn(i)).flags &= !2;
    }
    match journal_mouse_mode {
        0 => return rs_side_screens_journal_handle_click(key),
        1 => {
            rs_side_screens_journal_update_buttons();
            return key;
        }
        2 => rs_side_screens_journal_drag_scrollbar(),
        _ => {}
    }
    key
}

/// 0x41af80 journal_handle_click (the key table: Esc / Q close, B the shop (with an owner character), I the inventory
/// with a zero page byte, R the status screen; the wheel pages the pane under the mouse).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_handle_click(key: i32) -> i32 {
    count(C_JOURNAL_HANDLE_CLICK);
    journal_pressed_button = -1;
    journal_drag_scrollbar_index = -1;
    journal_hover_quest = null_mut();

    for i in 0..JOURNAL_NUM_BUTTONS as isize {
        let d = jdef(i);
        let b = jbtn(i);
        if (*b).flags & 4 == 0 && (*d).flags & 3 != 0 && in_rect((*b).x, (*b).y, (*b).w, (*b).h) {
            journal_pressed_button = i as i32;
            (*b).flags |= 2;
            if (*d).flags & 1 != 0 {
                if side_screens_cb_mouse_was_pressed(0) {
                    journal_mouse_mode = 1;
                    side_screens_cb_timer_invalidate(T_JOURNAL);
                    return key;
                }
            } else if (*d).flags & 2 != 0 {
                if side_screens_cb_mouse_was_pressed(0) {
                    journal_mouse_mode = 1;
                    rs_side_screens_journal_button_action(journal_pressed_button.wrapping_add(1));
                    side_screens_cb_timer_set_timeout(T_JOURNAL, 500);
                    return key;
                }
            }
            break;
        }
    }

    for i in 0..2 {
        if in_rect(*jl_thumb(i, 0), *jl_thumb(i, 1), *jl_size(i, 0), *jl_size(i, 1)) && side_screens_cb_mouse_was_pressed(0) {
            journal_drag_scrollbar_index = i;
            journal_mouse_mode = 2;
            journal_drag_start_thumb = *jl_thumb(i, 1);
            journal_drag_start_y = game_mouse_y;
            return key;
        }
    }
    if in_rect(journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_desc_scrollbar_w, journal_desc_scrollbar_h)
        && side_screens_cb_mouse_was_pressed(0)
    {
        journal_mouse_mode = 2;
        journal_drag_start_thumb = journal_desc_scrollbar_y;
        journal_drag_scrollbar_index = 3;
        journal_drag_start_y = game_mouse_y;
        return key;
    }

    let font_h = side_screens_cb_gr_get_font_height(-1);
    let lpos = addr_of!(journal_list_pos);
    let lw = t1(addr_of!(journal_list_width));
    for i in 0..2 {
        let mut rows = *jl_count(i);
        if rows >= jlist_page() {
            rows = jlist_page();
        }
        if in_rect(t3(lpos, i, 0), t3(lpos, i, 1), lw, rows.wrapping_mul(font_h)) {
            journal_drag_scrollbar_index = i;
            let mut row = 0;
            let mut y = 0i32;
            while row < rows {
                if in_rect(t3(lpos, i, 0), t3(lpos, i, 1).wrapping_add(y), lw, font_h) {
                    journal_hover_quest = rs_side_screens_journal_get_quest(i, (*jl_scroll(i)).wrapping_add(row));
                    if side_screens_cb_mouse_was_pressed(0) {
                        rs_side_screens_journal_select_quest(journal_hover_quest);
                        return key;
                    }
                    break;
                }
                row += 1;
                y = y.wrapping_add(font_h);
            }
        }
    }

    {
        let mut lines = jdesc_page();
        if journal_desc_line_count < lines {
            lines = journal_desc_line_count;
        }
        let dpos = addr_of!(journal_desc_pos);
        if in_rect(t2(dpos, 0), t2(dpos, 1), t1(addr_of!(journal_desc_width)), lines.wrapping_mul(font_h)) {
            journal_drag_scrollbar_index = 3;
        }
    }

    match key {
        key::ESC | key::Q => {
            side_screens_cb_interface_set_screen(0, null_mut());
            sound(0x24);
            return 0;
        }
        key::B => {
            if side_screens_cb_ui_has_owner_character() {
                journal_leave_flags &= !6;
                side_screens_cb_interface_set_screen(7, null_mut());
                sound(0x27);
                return 0;
            }
        }
        key::I => {
            let mut page: c_char = 0;
            journal_leave_flags &= !6;
            side_screens_cb_interface_set_screen(1, addr_of_mut!(page) as *mut c_void);
            sound(0x27);
            return 0;
        }
        key::R => {
            journal_leave_flags &= !6;
            side_screens_cb_interface_set_screen(2, null_mut());
            sound(0x27);
            return 0;
        }
        _ => {}
    }

    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    side_screens_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        if journal_drag_scrollbar_index == 3 {
            rs_side_screens_journal_desc_page_up();
        } else {
            rs_side_screens_journal_list_page_up(journal_drag_scrollbar_index);
        }
    } else if dz < 0 {
        if journal_drag_scrollbar_index == 3 {
            rs_side_screens_journal_desc_page_down();
        } else {
            rs_side_screens_journal_list_page_down(journal_drag_scrollbar_index);
        }
    }
    key
}

/// 0x41b470 journal_get_quest: the n-th quest of a list whose quest bit is set.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_get_quest(list: i32, mut n: i32) -> *mut c_void {
    count(C_JOURNAL_GET_QUEST);
    let side = list == 1;
    let mut i = 0;
    while i < quest_count {
        let q = side_screens_cb_quest_at(i);
        if side_screens_cb_quest_side(q) as i32 == side as i32 && side_screens_cb_get_quest_bit(i) != 0 {
            if n == 0 {
                return q;
            }
            n = n.wrapping_sub(1);
        }
        i += 1;
    }
    null_mut()
}

/// 0x41b4d0 journal_list_page_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_list_page_up(list: i32) {
    count(C_JOURNAL_LIST_PAGE_UP);
    if list == -1 {
        return;
    }
    let p = jl_scroll(list);
    if *p > 0 {
        *p = (*p).wrapping_sub(jlist_page());
        *p = if *p > 0 { *p } else { 0 };
        rs_side_screens_journal_update_list_scrollbar(list);
    }
}

/// 0x41b520 journal_list_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_list_page_down(list: i32) {
    count(C_JOURNAL_LIST_PAGE_DOWN);
    if list == -1 {
        return;
    }
    let last = (*jl_count(list)).wrapping_sub(jlist_page());
    let p = jl_scroll(list);
    if *p < last {
        *p = (*p).wrapping_add(jlist_page());
        *p = if *p < last { *p } else { last };
        rs_side_screens_journal_update_list_scrollbar(list);
    }
}

/// 0x41b570 journal_desc_page_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_desc_page_up() {
    count(C_JOURNAL_DESC_PAGE_UP);
    if journal_desc_first_line > 0 {
        journal_desc_first_line = journal_desc_first_line.wrapping_sub(jdesc_page());
        journal_desc_first_line &= ((journal_desc_first_line <= 0) as i32).wrapping_sub(1);
        rs_side_screens_journal_update_desc_scrollbar();
    }
}

/// 0x41b5a0 journal_desc_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_desc_page_down() {
    count(C_JOURNAL_DESC_PAGE_DOWN);
    let first = journal_desc_first_line;
    let page = jdesc_page();
    let mut last = journal_desc_line_count.wrapping_sub(page);
    if first < last {
        let line = first.wrapping_add(page);
        if line < last {
            last = line;
        }
        journal_desc_first_line = last;
        rs_side_screens_journal_update_desc_scrollbar();
    }
}

/// 0x41b5d0 journal_button_action.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_button_action(button: i32) {
    count(C_JOURNAL_BUTTON_ACTION);
    match button {
        2 => {
            rs_side_screens_journal_goto_shop_or_status();
            sound(0x27);
        }
        4 => {
            rs_side_screens_journal_goto_inventory();
            sound(0x27);
        }
        6 => {
            rs_side_screens_journal_list_scroll_up(0);
            sound(0x25);
        }
        8 => {
            rs_side_screens_journal_list_scroll_down(0);
            sound(0x25);
        }
        10 => {
            rs_side_screens_journal_list_scroll_up(1);
            sound(0x25);
        }
        12 => {
            rs_side_screens_journal_list_scroll_down(1);
            sound(0x25);
        }
        14 => {
            rs_side_screens_journal_desc_scroll_up();
            sound(0x25);
        }
        16 => {
            rs_side_screens_journal_desc_scroll_down();
            sound(0x25);
        }
        18 => {
            side_screens_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x41b6f0 journal_goto_shop_or_status.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_goto_shop_or_status() {
    count(C_JOURNAL_GOTO_SHOP_OR_STATUS);
    journal_leave_flags &= !6;
    if side_screens_cb_ui_has_owner_character() {
        side_screens_cb_interface_set_screen(7, null_mut());
    } else {
        side_screens_cb_interface_set_screen(2, null_mut());
    }
}

/// 0x41b720 journal_goto_inventory.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_goto_inventory() {
    count(C_JOURNAL_GOTO_INVENTORY);
    let mut page = [0 as c_char; 4];
    journal_leave_flags &= !6;
    page[0] = 0;
    side_screens_cb_interface_set_screen(1, page.as_mut_ptr() as *mut c_void);
}

/// 0x41b750 journal_list_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_list_scroll_up(list: i32) {
    count(C_JOURNAL_LIST_SCROLL_UP);
    if list == -1 {
        return;
    }
    let p = jl_scroll(list);
    if *p > 0 {
        *p = (*p).wrapping_sub(1);
        rs_side_screens_journal_update_list_scrollbar(list);
    }
}

/// 0x41b780 journal_list_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_list_scroll_down(list: i32) {
    count(C_JOURNAL_LIST_SCROLL_DOWN);
    if list == -1 {
        return;
    }
    let p = jl_scroll(list);
    if *p < (*jl_count(list)).wrapping_sub(jlist_page()) {
        *p = (*p).wrapping_add(1);
        rs_side_screens_journal_update_list_scrollbar(list);
    }
}

/// 0x41b7c0 journal_desc_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_desc_scroll_up() {
    count(C_JOURNAL_DESC_SCROLL_UP);
    if journal_desc_first_line > 0 {
        journal_desc_first_line = journal_desc_first_line.wrapping_sub(1);
        rs_side_screens_journal_update_desc_scrollbar();
    }
}

/// 0x41b7e0 journal_desc_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_desc_scroll_down() {
    count(C_JOURNAL_DESC_SCROLL_DOWN);
    if journal_desc_first_line < journal_desc_line_count.wrapping_sub(jdesc_page()) {
        journal_desc_first_line = journal_desc_first_line.wrapping_add(1);
        rs_side_screens_journal_update_desc_scrollbar();
    }
}

/// 0x41b810 journal_update_buttons: the Press record after the pressed HiLite acts on release (timer not running) or
/// every 100 ms while held once the 500 ms delay has passed.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_update_buttons() {
    count(C_JOURNAL_UPDATE_BUTTONS);
    let button = journal_pressed_button.wrapping_add(1);
    if journal_pressed_button >= 0 && journal_pressed_button < JOURNAL_NUM_BUTTONS as i32 {
        let b = jbtn(button as isize);
        if in_rect((*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !side_screens_cb_mouse_is_down(0) {
            if (*b).flags & 2 != 0 && !side_screens_cb_timer_valid(T_JOURNAL) {
                rs_side_screens_journal_button_action(button);
            }
        } else {
            if side_screens_cb_timer_valid(T_JOURNAL) && side_screens_cb_timer_elapsed(T_JOURNAL) && (*b).flags & 2 != 0 {
                rs_side_screens_journal_button_action(button);
                side_screens_cb_timer_set_timeout(T_JOURNAL, 100);
            }
            return;
        }
    }
    journal_mouse_mode = 0;
}

/// 0x41b8e0 journal_drag_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_drag_scrollbar() {
    count(C_JOURNAL_DRAG_SCROLLBAR);
    let y = journal_drag_start_thumb.wrapping_add(game_mouse_y.wrapping_sub(journal_drag_start_y));
    if journal_drag_scrollbar_index == 3 {
        let mut line = frac_pos(y.wrapping_sub(t2(addr_of!(journal_desc_track_pos), 1)), t1(addr_of!(journal_desc_track_h)),
                                journal_desc_line_count);
        line = if line > 0 { line } else { 0 };
        let mut last = journal_desc_line_count.wrapping_sub(jdesc_page());
        if line < last {
            last = line;
        }
        journal_desc_first_line = last;
        rs_side_screens_journal_update_desc_scrollbar();
    } else {
        let list = journal_drag_scrollbar_index;
        let mut count_ = *jl_count(list);
        let p = jl_scroll(list);
        *p = frac_pos(y.wrapping_sub(t3(addr_of!(journal_list_track_pos), list, 1)), t1(addr_of!(journal_list_track_h)), count_);
        *p = if *p > 0 { *p } else { 0 };
        count_ = count_.wrapping_sub(jlist_page());
        *p = if *p < count_ { *p } else { count_ };
        rs_side_screens_journal_update_list_scrollbar(list);
    }
    if !side_screens_cb_mouse_is_down(0) {
        journal_mouse_mode = 0;
    }
}

/// 0x41b9f0 journal_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_draw() {
    count(C_JOURNAL_DRAW);
    side_screens_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..JOURNAL_NUM_BUTTONS as isize {
        let b = jbtn(i);
        if (*b).flags & 3 != 0 {
            side_screens_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_side_screens_journal_draw_quest_list();
    rs_side_screens_journal_draw_description();
    for i in 0..2 {
        rs_side_screens_journal_draw_list_scrollbar(i);
    }
    rs_side_screens_journal_draw_desc_scrollbar();
}

/// 0x41ba60 journal_draw_quest_list: rows before the scroll position are counted but not drawn; the loop ends once both
/// lists are past their page.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_draw_quest_list() {
    count(C_JOURNAL_DRAW_QUEST_LIST);
    let mut buf = [0 as c_char; 128];
    let font_h = side_screens_cb_gr_get_font_height(-1);
    let lpos = addr_of!(journal_list_pos);
    let mut pos = [[t3(lpos, 0, 0), t3(lpos, 0, 1)], [t3(lpos, 1, 0), t3(lpos, 1, 1)]];
    let mut row = [0i32; 2];
    for k in 0..2 {
        row[k] = (*jl_scroll(k as i32)).wrapping_neg();
    }
    let mut i = 0;
    while i < quest_count {
        let quest = side_screens_cb_quest_at(i);
        if side_screens_cb_get_quest_bit(i) == 0 {
            i += 1;
            continue;
        }
        let list = (side_screens_cb_quest_side(quest) != 0) as usize;
        if row[list] >= 0 && row[list] < jlist_page() {
            if quest == journal_hover_quest || quest == journal_selected_quest {
                color(addr_of_mut!(ui_color_highlight));
            } else {
                color(addr_of_mut!(ui_color_text));
            }
            side_screens_cb_gr_string_truncate_ellipsis(buf.as_mut_ptr(), side_screens_cb_localize_quest_name(side_screens_cb_quest_name(quest)),
                                                       t1(addr_of!(journal_list_width)), -1);
            let x = if rs_side_screens_fault == 2 { pos[list][0].wrapping_add(1) } else { pos[list][0] };
            side_screens_cb_gr_string(x, pos[list][1], buf.as_ptr(), -1, gr_string_mode);
            pos[list][1] = pos[list][1].wrapping_add(font_h);
        }
        row[list] = row[list].wrapping_add(1);
        let mut k = 0;
        while k < 2 {
            if row[k] < jlist_page() {
                break;
            }
            k += 1;
        }
        if k >= 2 {
            break;
        }
        i += 1;
    }
}

/// 0x41bbf0 journal_draw_description: line 0 the quest name, line 1 blank, lines 2.. the split lines of the step text.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_draw_description() {
    count(C_JOURNAL_DRAW_DESCRIPTION);
    let mut lengths = [0i32; 16];
    let mut starts = [0i32; 16];
    let mut line = [0 as c_char; 256];
    if journal_selected_quest.is_null() {
        return;
    }
    let dpos = addr_of!(journal_desc_pos);
    let x = t2(dpos, 0);
    let mut y = t2(dpos, 1);
    let font_h = side_screens_cb_gr_get_font_height(-1);
    let step = side_screens_cb_quest_get_current_step(side_screens_cb_quest_index(journal_selected_quest));
    if step < 0 {
        return;
    }
    color(addr_of_mut!(ui_color_text));
    let text = side_screens_cb_quest_step_text(journal_selected_quest, step);
    let mut cnt = side_screens_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), text, t1(addr_of!(journal_desc_width)), 16, 0, -1)
        .wrapping_add(2);
    if cnt >= jdesc_page() {
        cnt = jdesc_page();
    }
    let end = cnt.wrapping_add(journal_desc_first_line);
    let mut i = journal_desc_first_line;
    while i < end {
        if i == 0 {
            side_screens_cb_gr_string(x, y, side_screens_cb_localize_quest_name(side_screens_cb_quest_name(journal_selected_quest)), -1,
                                      gr_string_mode);
        } else if i >= 2 {
            let k = i - 2;
            if (k as usize) < 16 {
                let n = lengths[k as usize];
                c_ncpy(line.as_mut_ptr(), text.offset(starts[k as usize] as isize), n as usize);
                *line.as_mut_ptr().offset(n as isize) = 0;
            } else {
                count(C_EV_DESC_LINE_RANGE);
                line[0] = 0;
            }
            side_screens_cb_gr_string(x, y, line.as_ptr(), -1, gr_string_mode);
        }
        y = y.wrapping_add(font_h);
        i += 1;
    }
}

/// 0x41bd40 journal_draw_list_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_draw_list_scrollbar(list: i32) {
    count(C_JOURNAL_DRAW_LIST_SCROLLBAR);
    if list == -1 || !*jl_visible(list) {
        return;
    }
    draw_thumb(journal_scrollbar_bm, *jl_thumb(list, 0), *jl_thumb(list, 1), *jl_size(list, 1), journal_scrollbar_bm_h);
}

/// 0x41be00 journal_draw_desc_scrollbar: no visibility test (the original's: the thumb of the last scrolling quest).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_journal_draw_desc_scrollbar() {
    count(C_JOURNAL_DRAW_DESC_SCROLLBAR);
    draw_thumb(journal_scrollbar_bm, journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_desc_scrollbar_h, journal_scrollbar_bm_h);
}

// ================================================================== assess ==========================================

#[inline(always)]
unsafe fn abtn(i: isize) -> *mut ButtonState {
    (addr_of_mut!(assess_buttons) as *mut ButtonState).offset(i)
}
#[inline(always)]
unsafe fn adef(i: isize) -> *const ButtonDef {
    (addr_of!(assess_button_defs) as *const ButtonDef).offset(i)
}
#[inline(always)]
unsafe fn apage() -> i32 {
    t1(addr_of!(assess_page_size))
}

/// 0x4011d0 assess_load_bitmaps (one more progress_update after the loop than the journal's).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_load_bitmaps() {
    count(C_ASSESS_LOAD_BITMAPS);
    let scale = side_screens_cb_ui_get_scale();
    for i in 0..ASSESS_NUM_BUTTONS as isize {
        let b = abtn(i);
        let d = adef(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        side_screens_cb_progress_update(0);
        if (*d).name[0] == 0 {
            continue;
        }
        (*b).bitmap = load_button_bitmap((*d).name.as_ptr());
        (*b).x = (*(addr_of!((*d).pos) as *const [i32; 2]).offset(ri()))[0];
        (*b).y = (*(addr_of!((*d).pos) as *const [i32; 2]).offset(ri()))[1];
        side_screens_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
        (*b).w = scaled_size((*b).w, scale);
        (*b).h = scaled_size((*b).h, scale);
        if i == 0 {
            (*b).flags |= 1;
        }
    }
    side_screens_cb_progress_update(0);
    assess_scrollbar_bm = side_screens_cb_bm_load(hires_name(addr_of!(assess_scrollbar_names)), path_interface, -1);
    side_screens_cb_bm_get_dimensions(assess_scrollbar_bm, addr_of_mut!(assess_scrollbar_bm_w), addr_of_mut!(assess_scrollbar_bm_h));
    assess_scrollbar_bm_w = scaled_trunc(assess_scrollbar_bm_w, scale);
    assess_scrollbar_bm_h = scaled_trunc(assess_scrollbar_bm_h, scale);
}

/// 0x401380 assess_init (screen 20 init; interface_set_screen passes the target).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_init(target: *mut c_void) {
    count(C_ASSESS_INIT);
    assess_paused_game = 0;
    if game_flags & 1 != 0 {
        if !side_screens_cb_game_is_paused() {
            assess_paused_game |= 1;
            side_screens_cb_game_pause(0, 0);
        }
    } else {
        side_screens_cb_ui_screen_stop_player();
    }
    rs_side_screens_assess_format_info(target);
    assess_scroll_pos = 0;
    rs_side_screens_assess_update_scrollbar();
    assess_mouse_mode = 0;
    assess_pressed_button = -1;
}

/// 0x4013f0 assess_format_info: the L828 block, then one "<damage type>: <level>" line per resistance that is not
/// standard (2), magic (3) skipped; then the line count.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_format_info(target: *mut c_void) {
    count(C_ASSESS_FORMAT_INFO);
    let mut name = [0 as c_char; 64];
    if game_flags & 2 != 0 {
        let iname = side_screens_cb_char_info_name(target);
        if side_screens_cb_stricmp(iname, cs(b"onif\0")) == 0 {
            c_cpy(name.as_mut_ptr(), xstr(351));
        } else {
            let n = side_screens_cb_strcspn(side_screens_cb_char_info_name(target), cs(b"#01234567890\0"));
            if n != 0 {
                c_ncpy(name.as_mut_ptr(), side_screens_cb_char_info_name(target), n);
                *name.as_mut_ptr().add(n) = 0;
            } else {
                c_cpy(name.as_mut_ptr(), side_screens_cb_char_info_name(target));
            }
        }
    } else {
        side_screens_cb_char_get_display_name(target, name.as_mut_ptr());
    }

    let level = side_screens_cb_char_level(target);
    let hp = cvtt(side_screens_cb_char_hp(target) as f64);
    let max_hp = side_screens_cb_char_get_max_stat(target, 0);
    let weapon = side_screens_cb_char_weapon(target);
    let damage = if !weapon.is_null() && side_screens_cb_char_info_flags(target) & 0x200 == 0 {
        side_screens_cb_weapon_damage(weapon)
    } else {
        side_screens_cb_info_damage(target)
    };
    let protection = pct(side_screens_cb_char_get_protection(target));
    let magic = pct(side_screens_cb_char_get_resistance(target, 3));
    let mut res = [0i32; 7];
    side_screens_cb_info_resistance(target, res.as_mut_ptr());

    let text = addr_of_mut!(assess_text) as *mut c_char;
    side_screens_cb_sprintf_assess(text, xstr(828), name.as_ptr(), level, hp, max_hp, damage, protection, magic);
    for i in 0..7 {
        if i == 3 {
            continue;
        }
        let r = res[i];
        if r == 2 {
            continue;
        }
        c_cat(text, cs(b"\n\0"));
        c_cat(text, side_screens_cb_localize_string_or_invalid(side_screens_cb_damage_type_name_slot(i as i32)));
        c_cat(text, cs(b": \0"));
        c_cat(text, side_screens_cb_localize_string_or_invalid(side_screens_cb_resistance_level_name_slot(r)));
    }

    assess_line_count = 1;
    let len = c_len(text);
    for j in 0..len {
        if *text.add(j) == b'\n' as c_char {
            assess_line_count = assess_line_count.wrapping_add(1);
        }
    }
    if rs_side_screens_fault == 3 {
        assess_line_count = assess_line_count.wrapping_add(1);
    }
}

/// 0x4016d0 assess_update_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_update_scrollbar() {
    count(C_ASSESS_UPDATE_SCROLLBAR);
    let page = apage();
    if assess_line_count <= page {
        assess_scrollbar_visible = false;
        (*abtn(1)).flags |= 4;
        (*abtn(3)).flags |= 4;
        return;
    }
    (*abtn(1)).flags &= !4;
    (*abtn(3)).flags &= !4;
    assess_scrollbar_visible = true;
    let track = addr_of!(assess_scrollbar_track);
    let h = t1(addr_of!(assess_scrollbar_track_height));
    if assess_line_count <= 0 {
        assess_scrollbar_x = t2(track, 0);
        assess_scrollbar_y = t2(track, 1);
        assess_scrollbar_w = assess_scrollbar_bm_w;
        assess_scrollbar_h = h;
    } else {
        assess_scrollbar_x = t2(track, 0);
        assess_scrollbar_y = frac_pos3(assess_scroll_pos, assess_line_count, h).wrapping_add(t2(track, 1));
        assess_scrollbar_w = assess_scrollbar_bm_w;
        assess_scrollbar_h = frac_pos3(page, assess_line_count, h);
    }
}

/// 0x4017e0 assess_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_leave() {
    count(C_ASSESS_LEAVE);
    if assess_paused_game & 1 != 0 {
        side_screens_cb_game_unpause();
    }
}

/// 0x4017f0 assess_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_frame(key: i32) -> i32 {
    count(C_ASSESS_FRAME);
    for i in 0..ASSESS_NUM_BUTTONS as isize {
        (*abtn(i)).flags &= !2;
    }
    match assess_mouse_mode {
        0 => return rs_side_screens_assess_handle_click(key),
        1 => {
            rs_side_screens_assess_update_buttons();
            return key;
        }
        2 => rs_side_screens_assess_drag_scrollbar(),
        _ => {}
    }
    key
}

/// 0x401840 assess_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_handle_click(key: i32) -> i32 {
    count(C_ASSESS_HANDLE_CLICK);
    assess_pressed_button = -1;
    for i in 0..ASSESS_NUM_BUTTONS as isize {
        let b = abtn(i);
        let d = adef(i);
        if (*b).flags & 4 == 0 && (*d).flags & 5 != 0 && in_rect((*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
            assess_pressed_button = i as i32;
            if (*d).flags & 1 != 0 {
                if side_screens_cb_mouse_was_pressed(0) {
                    assess_mouse_mode = 1;
                    side_screens_cb_timer_invalidate(T_ASSESS);
                    return key;
                }
            } else if (*d).flags & 4 != 0 {
                if side_screens_cb_mouse_was_pressed(0) {
                    assess_mouse_mode = 1;
                    rs_side_screens_assess_button_action(assess_pressed_button.wrapping_add(1));
                    side_screens_cb_timer_set_timeout(T_ASSESS, 500);
                    return key;
                }
            }
            break;
        }
    }
    if in_rect(assess_scrollbar_x, assess_scrollbar_y, assess_scrollbar_w, assess_scrollbar_h) && side_screens_cb_mouse_was_pressed(0) {
        assess_mouse_mode = 2;
        assess_drag_start_thumb = assess_scrollbar_y;
        assess_drag_start_y = game_mouse_y;
        return key;
    }
    if key == key::ESC {
        side_screens_cb_interface_close_screen();
        sound(0x24);
        return 0;
    }
    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    side_screens_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_side_screens_assess_page_up();
    } else if dz < 0 {
        rs_side_screens_assess_page_down();
    }
    key
}

/// 0x401a20 assess_page_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_page_up() {
    count(C_ASSESS_PAGE_UP);
    if assess_scroll_pos > 0 {
        assess_scroll_pos = assess_scroll_pos.wrapping_sub(apage());
        assess_scroll_pos &= ((assess_scroll_pos <= 0) as i32).wrapping_sub(1);
        rs_side_screens_assess_update_scrollbar();
    }
}

/// 0x401a50 assess_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_page_down() {
    count(C_ASSESS_PAGE_DOWN);
    let mut pos = assess_scroll_pos;
    let page = apage();
    let mut last = assess_line_count.wrapping_sub(page);
    if pos < last {
        pos = pos.wrapping_add(page);
        if pos < last {
            last = pos;
        }
        assess_scroll_pos = last;
        rs_side_screens_assess_update_scrollbar();
    }
}

/// 0x401a80 assess_button_action (2 up, 4 down, 6 close).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_button_action(id: i32) {
    count(C_ASSESS_BUTTON_ACTION);
    match id {
        2 => {
            rs_side_screens_assess_scroll_up();
            sound(0x25);
        }
        4 => {
            rs_side_screens_assess_scroll_down();
            sound(0x25);
        }
        6 => {
            side_screens_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x401ad0 assess_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_scroll_up() {
    count(C_ASSESS_SCROLL_UP);
    if assess_scroll_pos > 0 {
        assess_scroll_pos = assess_scroll_pos.wrapping_sub(1);
        rs_side_screens_assess_update_scrollbar();
    }
}

/// 0x401af0 assess_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_scroll_down() {
    count(C_ASSESS_SCROLL_DOWN);
    if assess_scroll_pos < assess_line_count.wrapping_sub(apage()) {
        assess_scroll_pos = assess_scroll_pos.wrapping_add(1);
        rs_side_screens_assess_update_scrollbar();
    }
}

/// 0x401b20 assess_update_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_update_buttons() {
    count(C_ASSESS_UPDATE_BUTTONS);
    let id = assess_pressed_button.wrapping_add(1);
    if assess_pressed_button >= 0 && assess_pressed_button < ASSESS_NUM_BUTTONS as i32 {
        let b = abtn(id as isize);
        if in_rect((*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !side_screens_cb_mouse_is_down(0) {
            if (*b).flags & 2 != 0 && !side_screens_cb_timer_valid(T_ASSESS) {
                rs_side_screens_assess_button_action(id);
            }
        } else {
            if side_screens_cb_timer_valid(T_ASSESS) && side_screens_cb_timer_elapsed(T_ASSESS) && (*b).flags & 2 != 0 {
                rs_side_screens_assess_button_action(id);
                side_screens_cb_timer_set_timeout(T_ASSESS, 100);
            }
            return;
        }
    }
    assess_mouse_mode = 0;
}

/// 0x401bf0 assess_drag_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_drag_scrollbar() {
    count(C_ASSESS_DRAG_SCROLLBAR);
    let offset = assess_drag_start_thumb
        .wrapping_add(game_mouse_y.wrapping_sub(t2(addr_of!(assess_scrollbar_track), 1)).wrapping_sub(assess_drag_start_y));
    let mut pos = frac_pos(offset, t1(addr_of!(assess_scrollbar_track_height)), assess_line_count);
    pos = if pos > 0 { pos } else { 0 };
    let mut last = assess_line_count.wrapping_sub(apage());
    if pos < last {
        last = pos;
    }
    assess_scroll_pos = last;
    rs_side_screens_assess_update_scrollbar();
    if !side_screens_cb_mouse_is_down(0) {
        assess_mouse_mode = 0;
    }
}

/// 0x401c80 assess_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_draw() {
    count(C_ASSESS_DRAW);
    side_screens_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..ASSESS_NUM_BUTTONS as isize {
        let b = abtn(i);
        if (*b).flags & 3 != 0 {
            side_screens_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_side_screens_assess_draw_text();
    rs_side_screens_assess_draw_scrollbar();
}

/// 0x401ce0 assess_draw_text (two gr_get_font_height calls, as the binary).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_draw_text() {
    count(C_ASSESS_DRAW_TEXT);
    let (mut clip_x, mut clip_y, mut clip_w, mut clip_h) = (0i32, 0i32, 0i32, 0i32);
    let fh = side_screens_cb_gr_get_font_height(-1);
    let mut y = side_screens_cb_gr_get_font_height(-1).wrapping_mul(assess_scroll_pos).wrapping_neg();
    let h = apage().wrapping_mul(fh);
    side_screens_cb_gr_get_clip(&mut clip_x, &mut clip_y, &mut clip_w, &mut clip_h);
    let o = addr_of!(assess_text_origin);
    side_screens_cb_gr_set_clip(t2(o, 0), t2(o, 1), t1(addr_of!(assess_text_width)), h);
    color(addr_of_mut!(ui_color_text));
    if rs_side_screens_fault == 4 {
        y = y.wrapping_add(1);
    }
    side_screens_cb_gr_string(0, y, addr_of!(assess_text) as *const c_char, -1, gr_string_mode);
    side_screens_cb_gr_set_clip(clip_x, clip_y, clip_w, clip_h);
}

/// 0x401da0 assess_draw_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_draw_scrollbar() {
    count(C_ASSESS_DRAW_SCROLLBAR);
    if !assess_scrollbar_visible {
        return;
    }
    draw_thumb(assess_scrollbar_bm, assess_scrollbar_x, assess_scrollbar_y, assess_scrollbar_h, assess_scrollbar_bm_h);
}

/// 0x401e50 assess_mouse_in_panel: inside the background bitmap.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_assess_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_ASSESS_MOUSE_IN_PANEL);
    let b = abtn(0);
    side_screens_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

// ================================================================== tutorial ========================================

/// 0x42e910 cmd_Ignore_tutorial (the automap toggles' template).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_cmd_Ignore_tutorial() {
    count(C_CMD_IGNORE_TUTORIAL);
    if side_screens_cb_console_calling() != 0 {
        side_screens_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as i32); console_stop!();
        let t = side_screens_cb_arg_type();
        if t & ARG_TRUE != 0 {
            Ignore_tutorial = true;
        } else if t & ARG_FALSE != 0 {
            Ignore_tutorial = false;
        } else if t & ARG_NONE != 0 {
            Ignore_tutorial = !Ignore_tutorial;
        }
    }
    if side_screens_cb_console_help() != 0 {
        let sb = side_screens_cb_string_buffer();
        side_screens_cb_sprintf_ss(sb, cs(b"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n\0"),
                                   cs(b"Ignore_tutorial\0"), cs(b"Ignore_tutorial\0"));
        side_screens_cb_print_to_console(sb, 0);
    }
    if side_screens_cb_console_status() != 0 {
        let sb = side_screens_cb_string_buffer();
        side_screens_cb_sprintf_ss(sb, cs(b"%s is %s\n\0"), cs(b"Ignore_tutorial\0"),
                                   if Ignore_tutorial { cs(b"TRUE\0") } else { cs(b"FALSE\0") });
        side_screens_cb_print_to_console(sb, 0);
    }
}

/// 0x42e9d0 tutorial_cond_basic_controls: half a second into the level after the intro.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_cond_basic_controls() -> bool {
    count(C_TUTORIAL_COND_BASIC_CONTROLS);
    if side_screens_cb_get_flag(cur_level_index, cs(b"masad_basic_controls_tutorial\0")) == 0
        && side_screens_cb_get_flag(cur_level_index, cs(b"masad_intro\0")) != 0
        && !((side_screens_cb_level_session_time() as f64) < 0.5)
    {
        side_screens_cb_set_flag(cur_level_index, cs(b"masad_basic_controls_tutorial\0"), true);
        return true;
    }
    false
}

/// 0x42ea40 tutorial_cond_combat_part1: the scout alive (type 5) and within 5 units.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_cond_combat_part1() -> bool {
    count(C_TUTORIAL_COND_COMBAT_PART1);
    if side_screens_cb_get_flag(cur_level_index, cs(b"masad_basic_combat_tutorial_part1\0")) == 0
        && side_screens_cb_get_flag(cur_level_index, cs(b"masad_basic_controls_tutorial\0")) != 0
    {
        let obj = side_screens_cb_script_object_find(cs(b"Orenian Scout#$npc002\0"));
        if obj >= 0
            && side_screens_cb_script_object_is_type5(obj)
            && side_screens_cb_script_npc_near_player(cs(b"Orenian Scout#$npc002\0"), 5.0)
        {
            side_screens_cb_set_flag(cur_level_index, cs(b"masad_basic_combat_tutorial_part1\0"), true);
            return true;
        }
    }
    false
}

/// 0x42ead0 tutorial_cond_combat_part2: once the dead scout's death move has finished, the door "invis-door01" opens for
/// good and the fire effect before it goes out.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_cond_combat_part2() -> bool {
    count(C_TUTORIAL_COND_COMBAT_PART2);
    if side_screens_cb_get_flag(cur_level_index, cs(b"masad_basic_combat_tutorial_part2\0")) != 0
        || side_screens_cb_get_flag(cur_level_index, cs(b"masad_basic_combat_tutorial_part1\0")) == 0
    {
        return false;
    }
    let head = side_screens_cb_living_inactive_head();
    let mut c = side_screens_cb_char_live_next(head);
    while c != head {
        if side_screens_cb_stricmp(side_screens_cb_char_get_name(c), cs(b"Orenian Scout#$npc002\0")) == 0 {
            break;
        }
        c = side_screens_cb_char_live_next(c);
    }
    if c == head || side_screens_cb_char_has_current_move(c) {
        return false;
    }
    side_screens_cb_set_flag(cur_level_index, cs(b"masad_basic_combat_tutorial_part2\0"), true);
    let l = side_screens_cb_lobj_at(side_screens_cb_lobj_find_by_name(cs(b"invis-door01\0")));
    let door = side_screens_cb_door_from_lobj(l);
    let mut open = false;
    let mut flag2 = false;
    side_screens_cb_two_stage_get(&mut open, &mut flag2, l);
    side_screens_cb_two_stage_set(true, flag2, l);
    side_screens_cb_lobj_set_open_pose(l, door);
    side_screens_cb_fx_disable_by_effect_name(cs(b"masad-firedoor2.vfx\0"));
    true
}

/// 0x42ec00 tutorial_cond_sewer_flece.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_cond_sewer_flece() -> bool {
    count(C_TUTORIAL_COND_SEWER_FLECE);
    if side_screens_cb_get_flag(cur_level_index, cs(b"sewer_flece_tutorial\0")) != 0 {
        return false;
    }
    let head = side_screens_cb_party_head();
    let mut p = side_screens_cb_player_next(head);
    while p != head {
        if side_screens_cb_player_species(p) == SPECIES_FLECE {
            break;
        }
        p = side_screens_cb_player_next(p);
    }
    if p == head {
        return false;
    }
    if (side_screens_cb_level_session_time() as f64) < 0.5 {
        return false;
    }
    side_screens_cb_set_flag(cur_level_index, cs(b"sewer_flece_tutorial\0"), true);
    true
}
/// engine/characterinfo/characterinfo.h (the glue asserts it).
pub const SPECIES_FLECE: i32 = 2;

/// 0x42ec90 tutorial_cond_ring.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_cond_ring() -> bool {
    count(C_TUTORIAL_COND_RING);
    if side_screens_cb_get_flag(cur_level_index, cs(b"lpalaceint_ring_tutorial_part1\0")) == 0
        && side_screens_cb_get_flag(cur_level_index, cs(b"got_ring_of_darkness\0")) != 0
    {
        side_screens_cb_set_flag(cur_level_index, cs(b"lpalaceint_ring_tutorial_part1\0"), true);
        return true;
    }
    false
}

/// 0x42ecf0 tutorial_reset.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_reset() {
    count(C_TUTORIAL_RESET);
    tutorial_current = null_mut();
}

#[inline(always)]
unsafe fn entry(i: i32) -> *mut TutorialEntry {
    (addr_of_mut!(tutorial_entries) as *mut TutorialEntry).offset(i as isize)
}
#[inline(always)]
unsafe fn box_pos(entry: i32, k: usize) -> i32 {
    *((addr_of!(tutorial_box_pos) as *const i32).offset(ri() * (TUTORIAL_NUM_ENTRIES as isize * 2) + entry as isize * 2 + k as isize))
}

/// 0x42ed00 tutorial_show: pauses the game.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_show(e: i32) {
    count(C_TUTORIAL_SHOW);
    if e < 0 || e >= TUTORIAL_NUM_ENTRIES as i32 {
        return;
    }
    tutorial_page = 0;
    tutorial_current = entry(e);
    (*tutorial_current).x = box_pos(e, 0);
    if rs_side_screens_fault == 5 {
        (*tutorial_current).x = (*tutorial_current).x.wrapping_add(1);
    }
    (*tutorial_current).y = box_pos(e, 1);
    (*tutorial_current).w = t1(addr_of!(tutorial_box_width));
    tutorial_was_paused = side_screens_cb_game_is_paused();
    if !tutorial_was_paused {
        side_screens_cb_game_pause(0, 0);
    }
}

/// 0x42ed90 tutorial_close.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_close() {
    count(C_TUTORIAL_CLOSE);
    tutorial_current = null_mut();
    if !tutorial_was_paused {
        side_screens_cb_game_unpause();
    }
}

/// The current page's text slot (a localize_strings slot).
#[inline(always)]
unsafe fn page_slot(pages: *const *mut *mut c_char) -> *mut *mut c_char {
    *pages.offset(tutorial_page as isize)
}
#[inline(always)]
unsafe fn wrap_width() -> i32 {
    (*tutorial_current).w.wrapping_sub(t1(addr_of!(ui_frame_border)).wrapping_mul(2)).wrapping_sub(t1(addr_of!(ui_frame_inset_x)))
}
#[inline(always)]
unsafe fn box_height(lines: i32, font_h: i32) -> i32 {
    lines.wrapping_mul(font_h)
        .wrapping_add(t1(addr_of!(ui_frame_inset_y)).wrapping_add(t1(addr_of!(ui_frame_border))).wrapping_mul(2))
}

/// 0x42edb0 tutorial_layout: the box rect of the current page.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_layout(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32, offsets: *mut i32,
                                                         lengths: *mut i32) {
    count(C_TUTORIAL_LAYOUT);
    *h = 0;
    *w = 0;
    *y = 0;
    *x = 0;
    let font_h = side_screens_cb_gr_get_font_height(-1);
    if !tutorial_current.is_null() {
        let pages = (*tutorial_current).pages;
        if !pages.is_null() {
            let lines = side_screens_cb_gr_split_str(lengths, offsets, side_screens_cb_localize_string_or_invalid(page_slot(pages)), wrap_width(),
                                                     TUTORIAL_MAX_LINES, 0, -1);
            *x = (*tutorial_current).x;
            *y = (*tutorial_current).y;
            *w = (*tutorial_current).w;
            *h = box_height(lines, font_h);
        }
    }
}

/// 0x42eea0 tutorial_ok_hit_test: the whole box is the OK area.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_ok_hit_test() -> bool {
    count(C_TUTORIAL_OK_HIT_TEST);
    let (mut x, mut y, mut w, mut h) = (0i32, 0i32, 0i32, 0i32);
    let mut lengths = [0i32; 20];
    let mut offsets = [0i32; 20];
    rs_side_screens_tutorial_layout(&mut x, &mut y, &mut w, &mut h, offsets.as_mut_ptr(), lengths.as_mut_ptr());
    in_rect(x, y, w, h)
}

/// 0x42ef00 tutorial_frame: shows the first entry whose condition fires; Space or a click on the box turns the page, Esc
/// closes. The conditions are called through the entry table (the public names, as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_frame(key: i32) -> bool {
    count(C_TUTORIAL_FRAME);
    let mut used = false;
    let screen = side_screens_cb_interface_get_screen();
    if !level_entered_by_load || Ignore_tutorial {
        return false;
    }
    for i in 0..TUTORIAL_NUM_ENTRIES as i32 {
        let t = entry(i);
        if (*t).screen == screen
            && (*t).level == cur_level_index
            && (*t).script == side_screens_cb_level_script_find_index(cur_level_index, side_screens_cb_level_script_name())
            && ((*t).cond.unwrap_unchecked())()
        {
            rs_side_screens_tutorial_show(i);
            break;
        }
    }
    if !tutorial_current.is_null() {
        used = true;
        if !(*tutorial_current).pages.is_null() {
            let mut next = key == key::SPACE;
            if !next {
                next = side_screens_cb_mouse_was_pressed(0) && rs_side_screens_tutorial_ok_hit_test();
            }
            if next {
                side_screens_cb_sound_play_2d(0x23, 1.0);
                tutorial_page = tutorial_page.wrapping_add(1);
                if tutorial_page >= (*tutorial_current).num_pages {
                    rs_side_screens_tutorial_close();
                    side_screens_cb_mouse_flush();
                }
            } else if key == key::ESC {
                side_screens_cb_sound_play_2d(0x24, 1.0);
                rs_side_screens_tutorial_close();
                side_screens_cb_mouse_flush();
            }
        }
    }
    used
}

/// 0x42f020 tutorial_draw (tutorial_layout's code inlined, as the binary).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_draw() {
    count(C_TUTORIAL_DRAW);
    let font_h = side_screens_cb_gr_get_font_height(-1);
    let mut lengths = [0i32; TUTORIAL_MAX_LINES as usize];
    let mut offsets = [0i32; TUTORIAL_MAX_LINES as usize];
    let mut line = [0 as c_char; 256];
    if level_entered_by_load && !Ignore_tutorial && !tutorial_current.is_null() && !(*tutorial_current).pages.is_null() {
        let cur = tutorial_current;
        let lines = side_screens_cb_gr_split_str(lengths.as_mut_ptr(), offsets.as_mut_ptr(),
                                                 side_screens_cb_localize_string_or_invalid(page_slot((*cur).pages)), wrap_width(),
                                                 TUTORIAL_MAX_LINES, 0, -1);
        side_screens_cb_ui_draw_text_box((*cur).x, (*cur).y, (*cur).w, box_height(lines, font_h));
        side_screens_cb_gr_set_color(220, 220, 220, 220);
        let mut i = 0;
        while i < lines {
            // lines <= 16 (the split's max_lines): the arrays' own bound.
            let k = (i as usize) & 15;
            c_ncpy(line.as_mut_ptr(),
                   side_screens_cb_localize_string_or_invalid(page_slot((*cur).pages)).offset(offsets[k] as isize),
                   lengths[k] as usize);
            *line.as_mut_ptr().offset(lengths[k] as isize) = 0;
            let border = t1(addr_of!(ui_frame_border));
            let mut x = (*cur).x.wrapping_add(t1(addr_of!(ui_frame_inset_x))).wrapping_add(border);
            if rs_side_screens_fault == 6 {
                x = x.wrapping_add(1);
            }
            side_screens_cb_gr_string(x,
                                      (*cur).y.wrapping_add(t1(addr_of!(ui_frame_inset_y))).wrapping_add(i.wrapping_mul(font_h)).wrapping_add(border),
                                      line.as_ptr(), -1, gr_string_mode);
            i += 1;
        }
        tutorial_drawn = true;
    }
}

/// 0x42f1c0 tutorial_is_active.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_is_active() -> bool {
    count(C_TUTORIAL_IS_ACTIVE);
    !tutorial_current.is_null()
}

/// 0x42f1d0 tutorial_mouse_in_panel (the arguments ignored).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_tutorial_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_TUTORIAL_MOUSE_IN_PANEL);
    !tutorial_current.is_null()
}

// ================================================================== credits =========================================

/// 0x4085b0 credits_init (screen 21).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_init() {
    count(C_CREDITS_INIT);
    credits_bkgrnd_bm = side_screens_cb_bm_load(hires_name(addr_of!(credits_bkgrnd_names)), -1, -1);
    credits_saved_mempool_offset = side_screens_cb_mempool_offset();
    side_screens_cb_credits_parse_table();
    credits_scroll_y = ((side_screens_cb_gr_screen_height() as f32) as f64 + 10.0) as f32;
    if rs_side_screens_fault == 7 {
        credits_scroll_y += 1.0;
    }
    side_screens_cb_music_play(side_screens_cb_music_find_by_name(cs(b"Credits\0")), true);
    side_screens_cb_timer_invalidate(T_CREDITS);
}

/// 0x408970 credits_exit.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_exit() {
    count(C_CREDITS_EXIT);
    side_screens_cb_gameseq_set_state(1);
}

/// 0x408980 credits_get_line_size: a leading '*' (heading marker) is not measured.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_get_line_size(w: *mut i32, h: *mut i32, s: *mut c_char) {
    count(C_CREDITS_GET_LINE_SIZE);
    if *s == b'*' as c_char {
        side_screens_cb_gr_get_string_size(w, h, s.add(1), -1, -1);
    } else {
        side_screens_cb_gr_get_string_size(w, h, s, -1, -1);
    }
}

/// 0x4089c0 credits_leave: frees credits_lines by rewinding the level pool.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_leave() {
    count(C_CREDITS_LEAVE);
    side_screens_cb_gr_fade_in(0);
    side_screens_cb_mempool_set_offset(credits_saved_mempool_offset);
    side_screens_cb_music_play(side_screens_cb_music_find_by_name(cs(b"Title\0")), true);
}

/// credits_mouse_in_panel (folded into ui_return_true, 0x4063a0).
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_CREDITS_MOUSE_IN_PANEL);
    true
}

/// 0x4089f0 credits_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_frame(key: i32) -> i32 {
    count(C_CREDITS_FRAME);
    if side_screens_cb_timer_valid(T_CREDITS) {
        if side_screens_cb_timer_elapsed(T_CREDITS) {
            side_screens_cb_gr_fade_in(0);
            side_screens_cb_music_stop(0);
            side_screens_cb_movie_play(cs(b"geeks.bik\0"));
            rs_side_screens_credits_exit();
        }
        return key;
    }
    let scale: f32 = match resolution_index {
        2 => 1.6,
        1 => 1.25,
        _ => 1.0,
    };
    credits_scroll_y = credits_scroll(credits_scroll_y, credits_scroll_speed, reported_frametime, scale);
    if key == key::ESC {
        rs_side_screens_credits_finish();
        return 0;
    }
    key
}

/// 0x408a90 credits_finish: the 500 ms fade out; credits_frame plays geeks.bik when the 800 ms timer ends.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_finish() {
    count(C_CREDITS_FINISH);
    side_screens_cb_gr_fade_in(0);
    side_screens_cb_gr_fade_out(500);
    side_screens_cb_music_stop(500);
    side_screens_cb_timer_set_timeout(T_CREDITS, 800);
}

/// 0x408ac0 credits_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_draw() {
    count(C_CREDITS_DRAW);
    side_screens_cb_gr_set_color(255, 255, 255, 255);
    side_screens_cb_ui_bitmap_scaled(credits_bkgrnd_bm, 0, 0, gr_bitmap_wrap_mode);
    let screen_h = side_screens_cb_gr_screen_height();
    let font_h = side_screens_cb_gr_get_font_height(-1);
    let mut y = cvtt(credits_scroll_y as f64);
    let mut s = credits_lines;
    let (mut w, mut h) = (0i32, 0i32);
    credits_left_align = 0;
    let mut i = 0;
    while i < credits_line_count && y <= screen_h {
        rs_side_screens_credits_get_line_size(&mut w, &mut h, s);
        y = rs_side_screens_credits_draw_lines(w, y, s).wrapping_add(font_h);
        s = s.add(c_len(s) + 1);
        i += 1;
    }
    if !side_screens_cb_timer_valid(T_CREDITS) && y < -20 {
        rs_side_screens_credits_finish();
    }
}

/// 0x408ba0 credits_draw_lines: one line with its prefixes ('-' ends '@' mode, '!' this line left-aligned, '@' this and
/// the following lines left-aligned; then '&' right column on the previous row, '^' right column on this row; then '*'
/// the heading colour and half a line after it), faded near the top and bottom. Returns the y used.
#[no_mangle]
pub unsafe extern "C" fn rs_side_screens_credits_draw_lines(w: i32, mut y: i32, s: *mut c_char) -> i32 {
    count(C_CREDITS_DRAW_LINES);
    let mut p = s;
    let mut heading = false;
    let column;
    let mut x;
    let c0 = *s as u8;
    if c0 == b'-' {
        credits_left_align = 0;
    }
    if c0 != b'!' && c0 != b'@' && credits_left_align == 0 {
        column = t1(addr_of!(credits_column_x));
        x = column.wrapping_sub(w / 2);
    } else {
        column = t1(addr_of!(credits_column_x));
        x = column.wrapping_sub(t1(addr_of!(credits_text_width)) / 2);
        if c0 == b'@' {
            credits_left_align = 1;
        }
        if c0 == b'!' || c0 == b'@' {
            p = s.add(1);
        }
    }
    if *p as u8 == b'&' || *p as u8 == b'^' {
        x = column;
        if *p as u8 == b'&' {
            y = y.wrapping_sub(side_screens_cb_gr_get_font_height(-1));
        }
        p = p.add(1);
    }
    if *p as u8 == b'*' {
        color(addr_of_mut!(ui_color_highlight));
        heading = true;
        p = p.add(1);
    } else {
        color(addr_of_mut!(ui_color_text));
    }
    let mid = (side_screens_cb_gr_get_font_height(-1) / 2).wrapping_add(y);
    let mut alpha: f32 = 1.0;
    let top_s = t1(addr_of!(credits_fade_top_start));
    let top_e = t1(addr_of!(credits_fade_top_end));
    let bot_s = t1(addr_of!(credits_fade_bottom_start));
    let bot_e = t1(addr_of!(credits_fade_bottom_end));
    if mid < top_e {
        alpha = fade(mid.wrapping_sub(top_s), top_e.wrapping_sub(top_s));
    } else if mid > bot_s {
        alpha = fade(bot_e.wrapping_sub(mid), bot_e.wrapping_sub(bot_s));
    }
    side_screens_cb_gr_set_alpha(alpha255(alpha));
    if y > -20 {
        let dx = if rs_side_screens_fault == 8 { x.wrapping_add(1) } else { x };
        side_screens_cb_gr_string(dx, y, p, -1, gr_string_mode);
    }
    if heading {
        y = y.wrapping_add(side_screens_cb_gr_get_font_height(-1) / 2);
    }
    y
}

} // mod game
