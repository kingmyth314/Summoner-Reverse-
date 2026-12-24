//! Round 8 of the parallel Rust port, module status (2026-12-17; src/rust/notes/status.md): the status screen
//! (screen 2, the Character screen: game/new_status.cpp, Sum.exe 0x42b1c0-0x42e62e) in Rust. Not original code.
//!
//! All 51 addressed functions and the folded status_mouse_in_panel (52). The static inline status_set_bonus_color
//! has no public name and is `bonus_color` here. The three dynamic initialisers (status_cameras, the modifier key
//! table, the button timer) stay C++ (static initialisers).
//!
//! The data stays C++'s: every table and .bss variable of the unit is read and written here by its plain name (the
//! ten .rdata tables get extern declarations under RUST_STATUS). The Character, Player, item and screen structures
//! are read through the glue's accessor shims (their 64-bit layouts differ from the comments' 32-bit offsets); only
//! the unit's own records (the button definition and state, the skill row), the light record (constructed by the
//! glue) and Color (4 bytes) are mirrored, each with size and offset asserts here and in status_rust.h. Every call
//! into other C++ goes through the glue's extern "C" shims status_cb_* (modern/rust_status.cpp). Exports:
//! rs_status_<name>.
//!
//! Float semantics (-ffp-eval-method=double): float expressions evaluate in f64 and round to f32 at stores,
//! arguments, casts and returns; a float literal is the f32 value widened (0.1f, 0.02f). Every float to int
//! conversion is cvttsd2si (glue::cvtt: NaN and out of range give i32::MIN, where `as` saturates): the bar fractions
//! can be 0/0 or x/0.
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! layout table [resolution_index], the bitmap name tables [ui_hires], status_skill_entries[scroll + row] (the rows
//! are clamped by the page, not by status_num_skills: stale rows are read as the C++ reads them), status_buttons
//! [pressed + 1] (status_update_buttons: pressed 20 touches record 21, past the array, as in the original),
//! Character.skill[skill], skill_table[skill], ai_combat_style_names[style], status_effect_names[i] and the chain key
//! slots.

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_CAMERAS_PARSE_TABLE: usize = 0;
pub const C_LOAD_BITMAPS: usize = 1;
pub const C_INIT: usize = 2;
pub const C_UPDATE_SPECIES_TAB: usize = 3;
pub const C_UPDATE_MEMBER_BUTTONS: usize = 4;
pub const C_BUILD_SKILL_LIST: usize = 5;
pub const C_UPDATE_SCROLLBAR: usize = 6;
pub const C_LEAVE: usize = 7;
pub const C_MOUSE_IN_PANEL: usize = 8;
pub const C_APPLY_SKILL_POINTS: usize = 9;
pub const C_CANCEL_SKILL_POINTS: usize = 10;
pub const C_FRAME: usize = 11;
pub const C_HANDLE_CLICK: usize = 12;
pub const C_GET_SKILL_POINTS: usize = 13;
pub const C_CONFIRM_SKILLS: usize = 14;
pub const C_GOTO_PENDING_SCREEN: usize = 15;
pub const C_CONFIRM_SKILLS_CB: usize = 16;
pub const C_PAGE_UP: usize = 17;
pub const C_PAGE_DOWN: usize = 18;
pub const C_BUTTON_ACTION: usize = 19;
pub const C_CONFIRM_INVENTORY: usize = 20;
pub const C_GOTO_SHOP_OR_INVENTORY: usize = 21;
pub const C_CONFIRM_SKILLS_SWITCH_MEMBER: usize = 22;
pub const C_SHOW_PREV_MEMBER: usize = 23;
pub const C_CONFIRM_SKILLS_B_CB: usize = 24;
pub const C_SHOW_NEXT_MEMBER: usize = 25;
pub const C_CONFIRM_SKILLS_B_CB2: usize = 26;
pub const C_SCROLL_UP: usize = 27;
pub const C_SCROLL_DOWN: usize = 28;
pub const C_AI_POPUP_SHOW: usize = 29;
pub const C_CONFIRM_CLOSE: usize = 30;
pub const C_SHOW_SKILL_TOOLTIP: usize = 31;
pub const C_UPDATE_BUTTONS: usize = 32;
pub const C_DRAG_SCROLLBAR: usize = 33;
pub const C_AI_POPUP_FRAME: usize = 34;
pub const C_HANDLE_SKILL_BUTTONS: usize = 35;
pub const C_SKILL_INCREMENT: usize = 36;
pub const C_SKILL_DECREMENT: usize = 37;
pub const C_CHAIN_POPUP_FRAME: usize = 38;
pub const C_DRAW: usize = 39;
pub const C_DRAW_MODEL: usize = 40;
pub const C_MODEL_VIEW_BEGIN: usize = 41;
pub const C_MODEL_VIEW_END: usize = 42;
pub const C_DRAW_LEVEL: usize = 43;
pub const C_DRAW_STATS: usize = 44;
pub const C_DRAW_SKILLS: usize = 45;
pub const C_DRAW_SCROLLBAR: usize = 46;
pub const C_DRAW_SKILL_POINTS: usize = 47;
pub const C_DRAW_RESISTANCES: usize = 48;
pub const C_DRAW_STATUS_EFFECTS: usize = 49;
pub const C_DRAW_COMBAT_STYLE: usize = 50;
pub const C_REFRESH_FOR_CHARACTER: usize = 51;
pub const C_COUNT: usize = 52;
/// An event slot after the functions: status_draw_scrollbar with a zero tile height (the C++ divides by zero there and
/// crashes; the Rust draws no tiles and counts it). Never expected: the tile height is a loaded bitmap's.
pub const C_EV_SCROLL_DIV0: usize = 52;
rs_counters!(rs_status_counters, StatusCounters, C_COUNT + 1);

pub const STATUS_NUM_BUTTONS: usize = 21;
pub const STATUS_MAX_SKILLS: i32 = 35;

// The keys (vsdk/os/key.h).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const Q: i32 = 0x10;
    pub const R: i32 = 0x13;
    pub const I: i32 = 0x17;
    pub const B: i32 = 0x30;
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

/// status_skill_entry (game/new_status.cpp): one row of the skill list, 0x14 bytes.
#[repr(C)]
pub struct SkillEntry {
    pub is_chain: bool,
    pub skill: i32,
    pub base_level: i32,
    pub level: i32,
    pub pending: i32,
}
const _: () = assert!(core::mem::size_of::<SkillEntry>() == 0x14);
const _: () = assert!(core::mem::offset_of!(SkillEntry, skill) == 4 && core::mem::offset_of!(SkillEntry, pending) == 0x10);

/// gr_light_desc (vsdk/gr/gr.h) in the 64-bit build: 0x28 bytes (model_prefix at +0x20). Constructed by the glue
/// (the C++ constructor); status_rust.h asserts the same numbers.
#[repr(C)]
pub struct LightDesc {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: f32,
    pub appearance: *mut core::ffi::c_void,
    pub f14: f32,
    pub tint: [u8; 3],
    pub pad1b: u8,
    pub model_prefix: *const c_char,
}
const _: () = assert!(core::mem::size_of::<LightDesc>() == 0x28);
const _: () = assert!(core::mem::offset_of!(LightDesc, appearance) == 0x10 && core::mem::offset_of!(LightDesc, model_prefix) == 0x20);

/// The scaled size of a bitmap: int and float to double, one multiply and add in double, then cvttsd2si, as clang
/// compiles `(int)(b->w * scale + 0.5f)` under -ffp-eval-method=double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// `(int)(x * 100.0f + 0.5f)` of a float (resistances, protection).
#[inline(always)]
pub fn pct(x: f32) -> i32 {
    cvtt(x as f64 * 100.0 + 0.5)
}

/// The bar fraction's clamp (`if (f <= 0) f = 0; else if (f >= 1) f = 1;`): a NaN stays NaN.
#[inline(always)]
pub fn clamp01(f: f32) -> f32 {
    if f <= 0.0 {
        0.0
    } else if f >= 1.0 {
        1.0
    } else {
        f
    }
}

/// The bar width `(int)(size * frac + 0.5f)`.
#[inline(always)]
pub fn bar_width(size: i32, frac: f32) -> i32 {
    cvtt(size as f64 * frac as f64 + 0.5)
}

/// status_draw_resistances' magic bonus: magic - (int)((Magic resist * 0.5f + level * 0.02f) * 100.0f + 0.5f), all
/// in double.
#[inline(always)]
pub fn magic_bonus(magic: i32, magic_resist: f32, level: i32) -> i32 {
    magic.wrapping_sub(cvtt((magic_resist as f64 * 0.5 + level as f64 * (0.02f32 as f64)) * 100.0 + 0.5))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_size_is_f64() {
        assert_eq!(scaled_size(100, 2.5), 250);
        assert_eq!(scaled_size(3, 0.5), 2);
    }
    #[test]
    fn clamp_keeps_nan() {
        assert!(clamp01(f32::NAN).is_nan());
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
        assert_eq!(bar_width(100, f32::NAN), i32::MIN);
    }
    #[test]
    fn magic_bonus_uses_f32_literal() {
        // 0.02f widened is not 0.02: level 50 gives 1.0000000149 * 100 rounded the same, but the form is pinned.
        assert_eq!(magic_bonus(150, 1.0, 50), 150 - 150);
        assert_eq!(pct(0.125), 13);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut};

extern "C" {
    // The unit's data (game/new_status.cpp).
    static status_button_defs: [ButtonDef; STATUS_NUM_BUTTONS];
    static status_level_pos: [[i32; 2]; 3];
    static status_skill_list_pos: [[i32; 2]; 3];
    static status_resist_pos: [[i32; 2]; 3];
    static status_resist2_pos: [[i32; 2]; 3];
    static status_resist_value_right: [i32; 3];
    static status_effects_pos: [[i32; 2]; 3];
    static status_effects_width: [i32; 3];
    static status_combat_style_pos: [[i32; 2]; 3];
    static status_ai_popup_dy: [i32; 3];
    static status_model_view_xy: [[i32; 2]; 3];
    static status_model_view_wh: [[i32; 2]; 3];
    static status_model_offset: [[i32; 2]; 3];
    static status_model_offset_mp: [[i32; 2]; 3];
    static status_level_value_right: [i32; 3];
    static status_xp_bar_pos: [[i32; 2]; 3];
    static status_xp_bar_size: [[i32; 2]; 3];
    static status_stats_pos: [[i32; 2]; 3];
    static status_stats_value_right: [i32; 3];
    static status_hp_bar_pos: [[i32; 2]; 3];
    static status_ap_bar_pos: [[i32; 2]; 3];
    static status_bar_size: [[i32; 2]; 3];
    static status_skill_row_right: [i32; 3];
    static status_page_size: [i32; 3];
    static status_skill_row_names: [*const c_char; 2];
    static status_skill_up_names: [*const c_char; 2];
    static status_skill_dn_names: [*const c_char; 2];
    static status_skill_button_pos: [[i32; 2]; 3];
    static status_scrollbar_names: [*const c_char; 2];
    static status_scrollbar_track: [[i32; 2]; 3];
    static status_scrollbar_track_height: [i32; 3];
    static status_skill_points_pos: [[i32; 2]; 3];
    static mut status_skills_dirty: i32;
    static mut status_scrollbar_bm: i32;
    static mut status_cameras: u8; // new_icam_table: only its address is passed
    static mut status_skill_entries: [SkillEntry; 35];
    static mut status_thumb_x: i32;
    static mut status_thumb_y: i32;
    static mut status_num_skills: i32;
    static mut status_flags: u32;
    static mut status_pressed_button: i32;
    static mut status_scroll_pos: i32;
    static mut status_skill_buttons_shown: bool;
    static mut status_mouse_mode: i32;
    static mut status_skill_row_bm: i32;
    static mut status_drag_start_mouse_y: i32;
    static mut status_pending_screen: i32;
    static mut status_buttons: [ButtonState; STATUS_NUM_BUTTONS];
    static mut status_hover_row: i32;
    static mut status_skill_button_pressed: bool;
    static mut status_thumb_bm_w: i32;
    static mut status_thumb_bm_h: i32;
    static mut status_skill_button_bm: i32;
    static mut status_thumb_w: i32;
    static mut status_thumb_h: i32;
    static mut status_scrollbar_visible: bool;
    static mut status_saved_gr_offset_x: i32;
    static mut status_saved_gr_offset_y: i32;
    static mut status_skill_button2_bm: i32;
    static mut status_skill_button_side: bool;
    static mut status_drag_start_thumb_y: i32;
    static mut status_skill_row_bm_w: i32;
    static mut status_skill_row_bm_h: i32;
    static status_modifier_key_names: [*mut *mut c_char; 4]; // status_str_ref: a reference (one pointer) each
    // Other units' data read by the unit.
    static status_character: *mut c_void;
    static game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static ui_choice_popup_flags: u32;
    static ui_choice_popup_margin: [i32; 3];
    static ai_combat_style_names: [*mut *mut c_char; 6];
    static status_effect_names: [*mut *mut c_char; 18];
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    static gr_mode_flat_alpha: u32;
    static gr_byte_25d921d: bool;
    static reported_frametime: f32;
    static mut living_list: u8; // the sentinel Character: only its address is used
    static mut ui_color_text: [u8; 4];
    static mut ui_color_blue: [u8; 4];
    static mut ui_color_red: [u8; 4];
    static mut ui_color_highlight: [u8; 4];
    static mut ui_color_dark_green: [u8; 4];
    static mut ui_color_dark_red: [u8; 4];
    static mut ui_color_dark_blue: [u8; 4];
    static mut ui_color_white: [u8; 4];
    static mut ui_color_disabled: [u8; 4];

    // The glue's shims (modern/rust_status.cpp).
    static status_cb_ptr_confirm_skills_cb: extern "C" fn(i32);
    static status_cb_ptr_confirm_skills_b_cb: extern "C" fn(i32);
    static status_cb_ptr_confirm_skills_b_cb2: extern "C" fn(i32);
    // Accessors (Character c, Player p, item w).
    fn status_cb_char_handle(c: *mut c_void) -> i32;
    fn status_cb_char_level(c: *mut c_void) -> i32;
    fn status_cb_char_xp(c: *mut c_void) -> i32;
    fn status_cb_char_hp(c: *mut c_void) -> f32;
    fn status_cb_char_ap(c: *mut c_void) -> i32;
    fn status_cb_char_skill_ptr(c: *mut c_void) -> *mut u8;
    fn status_cb_char_type(c: *mut c_void) -> i32;
    fn status_cb_char_flags(c: *mut c_void) -> u32;
    fn status_cb_char_live_next(c: *mut c_void) -> *mut c_void;
    fn status_cb_char_species(c: *mut c_void) -> i32;
    fn status_cb_char_info(c: *mut c_void) -> *mut c_void;
    fn status_cb_char_info_name(c: *mut c_void) -> *const c_char;
    fn status_cb_char_info_flags(c: *mut c_void) -> u32;
    fn status_cb_char_instance(c: *mut c_void) -> *mut c_void;
    fn status_cb_char_weapon(c: *mut c_void) -> *mut c_void;
    fn status_cb_weapon_damage(w: *mut c_void) -> i32;
    fn status_cb_player_skill_points_ptr(p: *mut c_void) -> *mut i32;
    fn status_cb_player_num_progression(p: *mut c_void) -> i32;
    fn status_cb_player_progression(p: *mut c_void, i: i32, level: *mut i32, skill: *mut i32);
    fn status_cb_summon_player() -> *mut c_void;
    fn status_cb_skill_name_slot(skill: i32) -> *mut *mut c_char;
    fn status_cb_skill_description_slot(skill: i32) -> *mut *mut c_char;
    fn status_cb_gr_offset_ptr(y: bool) -> *mut i32;
    fn status_cb_gr_max_w() -> i32;
    fn status_cb_gr_max_h() -> i32;
    // Calls.
    fn status_cb_new_icam_load(table: *mut c_void, filename: *const c_char);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_new_icam_get")] fn status_cb_new_icam_get(table: *mut c_void, name: *const c_char, orient: *mut f32, pos: *mut f32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_get_scale")] fn status_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_gadget_progress_update")] fn status_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_bitmaps_load")] fn status_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_bitmaps_get_dimensions")] fn status_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_level_load_game_is_paused")] fn status_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_level_load_game_pause")] fn status_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_level_load_game_unpause")] fn status_cb_game_unpause();
    fn status_cb_ui_screen_stop_player();
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_statscreen_refresh_anim")] fn status_cb_statscreen_refresh_anim(c: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_statscreen_unload_anim")] fn status_cb_statscreen_unload_anim(c: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_statscreen_show_next_member")] fn status_cb_statscreen_show_next_member(skip_summon: bool);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_statscreen_show_prev_member")] fn status_cb_statscreen_show_prev_member(skip_summon: bool);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_interface_set_screen")] fn status_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_party_count_active")] fn status_cb_party_count_active() -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_player_from_handle")] fn status_cb_player_from_handle(handle: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_get_skill")] fn status_cb_get_skill(c: *mut c_void, skill: i32) -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_chain_count_unlocked_skills")] fn status_cb_chain_count_unlocked_skills(p: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_chain_get_unlocked_skill")] fn status_cb_chain_get_unlocked_skill(p: *mut c_void, n: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_chain_config_find_skill")] fn status_cb_chain_config_find_skill(p: *mut c_void, skill: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_character_set_chain_skill")] fn status_cb_character_set_chain_skill(p: *mut c_void, slot: i32, skill: i32);
    fn status_cb_mp_send_character_skills(c: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_shops_set_shopkeeper_from_char")] fn status_cb_shop_set_shopkeeper_from_char(c: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_message_box_is_active")] fn status_cb_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_message_box_show")] fn status_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                     buttons: *mut *mut c_char, callback: Option<extern "C" fn(i32)>, flags: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_point_in_rect")] fn status_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_input_os_mouse_was_pressed")] fn status_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_input_os_mouse_is_down")] fn status_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_input_os_mouse_get_delta")] fn status_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    fn status_cb_timer_invalidate();
    fn status_cb_timer_set_timeout(ms: i32);
    fn status_cb_timer_valid() -> bool;
    fn status_cb_timer_elapsed() -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_localize_string_or_invalid")] fn status_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_choice_popup_show")] fn status_cb_ui_choice_popup_show(title: *const c_char, x: i32, y: i32, num: i32, items: *mut *mut c_char, a: i32,
                                      b: i32, c: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_choice_popup_frame")] fn status_cb_ui_choice_popup_frame(key: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_choice_popup_draw")] fn status_cb_ui_choice_popup_draw();
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_interface_input_ready")] fn status_cb_interface_input_ready() -> bool;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_tooltip_set")] fn status_cb_ui_tooltip_set(x: i32, y: i32, w: i32, h: i32, text: *const c_char);
    #[cfg_attr(feature = "retired_status", link_name = "rs_game_sound_game_play_sound")] fn status_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_shops_has_owner_character")] fn status_cb_ui_has_owner_character() -> bool;
    fn status_cb_ai_set_18(c: *mut c_void, style: i32);
    fn status_cb_ai_get_combat_style(c: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_gameplay_xp_level_skill_cap")] fn status_cb_xp_level_skill_cap(level: i32) -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_gameplay_xp_for_level")] fn status_cb_xp_for_level(level: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_parse_strings_int_to_string_with_commas")] fn status_cb_int_to_string_with_commas(dest: *mut c_char, size: i32, value: i32) -> *mut c_char;
    fn status_cb_sprintf_i(out: *mut c_char, fmt: *const c_char, a: i32) -> i32;
    fn status_cb_sprintf_ii(out: *mut c_char, fmt: *const c_char, a: i32, b: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr2d_set_color")] fn status_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr2d_set_color_ptr")] fn status_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr2d_get_font_height")] fn status_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr2d_get_string_size")] fn status_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_status", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn status_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_status", link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf")] fn status_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[cfg_attr(feature = "retired_status", link_name = "_Z12ui_gr_bitmapiiiN2gr4ModeE")] fn status_cb_gr_bitmap(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_bitmap_scaled")] fn status_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_status", link_name = "_Z14ui_gr_get_clipPiS_S_S_")] fn status_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_status", link_name = "_ZN2gr11ui_set_clipEiiii")] fn status_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    fn status_cb_gr_set_alpha_test(enable: bool);
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr3d_setup_3d")] fn status_cb_gr_setup_3d(orient: *mut f32, pos: *mut f32, fov: f32, zbuffer: bool, a5: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_gr2d_split_str")] fn status_cb_gr_split_str(lengths: *mut i32, starts: *mut i32, s: *const c_char, max_w: i32, max_lines: i32,
                              ignore: c_char, font: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_apply_pulse_rgb")] fn status_cb_ui_apply_pulse_rgb(r: *mut f32, g: *mut f32, b: *mut f32, offset: f32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_3d_begin")] fn status_cb_ui_3d_begin(pos: *mut f32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_ui_core_ui_3d_end")] fn status_cb_ui_3d_end();
    #[cfg_attr(feature = "retired_status", link_name = "rs_matrix_make_identity")] fn status_cb_matrix_make_identity(m: *mut f32);
    fn status_cb_light_init(light: *mut LightDesc);
    fn status_cb_hero_model_prefix(c: *mut c_void) -> *const c_char;
    #[cfg_attr(feature = "retired_status", link_name = "rs_characterinfo_charinfo_get_multi_appearance")] fn status_cb_charinfo_get_multi_appearance(info: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_status", link_name = "rs_ci_process")] fn status_cb_instance_process(inst: *mut c_void, frametime: f32, culled: bool, lod: i32);
    #[cfg_attr(feature = "retired_status", link_name = "rs_lights_ci_render")] fn status_cb_instance_render(inst: *mut c_void, pos: *mut f32, orient: *mut f32, light: *mut LightDesc);
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_get_max_stat")] fn status_cb_get_max_stat(c: *mut c_void, stat: i32) -> i32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_equip_bonus")] fn status_cb_equip_bonus(c: *mut c_void, stat: i32) -> i32;
    fn status_cb_get_protection(c: *mut c_void) -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_get_resistance")] fn status_cb_get_resistance(c: *mut c_void, kind: i32) -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_resist_equip_bonus")] fn status_cb_resist_equip_bonus(c: *mut c_void, kind: i32) -> f32;
    #[cfg_attr(feature = "retired_status", link_name = "rs_char_harm_has_status")] fn status_cb_has_status(c: *mut c_void, status: i32) -> bool;
    fn status_cb_strcat(dst: *mut c_char, src: *const c_char);
}

/// The planted faults of the acceptance (set by the glue at the first frame from `[Debug] RustStatusFault`, as
/// ui_widgets' fault key; 0 or absent in every normal run): 1 = a state fault (status_build_skill_list stores row 0's
/// level one higher: the screen trace's R2 part and the drawn number see it), 2 = a draw fault (status_draw_level
/// draws the "Level:" value one pixel to the right; no state changes).
#[no_mangle]
pub static mut rs_status_fault: i32 = 0;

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
/// names[ui_hires] of a two-entry name table.
#[inline(always)]
unsafe fn hires_name(t: *const [*const c_char; 2]) -> *const c_char {
    *(t as *const *const c_char).offset(ui_hires as isize)
}
#[inline(always)]
unsafe fn btn(i: isize) -> *mut ButtonState {
    (addr_of_mut!(status_buttons) as *mut ButtonState).offset(i)
}
#[inline(always)]
unsafe fn def(i: isize) -> *const ButtonDef {
    (addr_of!(status_button_defs) as *const ButtonDef).offset(i)
}
#[inline(always)]
unsafe fn entry(i: i32) -> *mut SkillEntry {
    (addr_of_mut!(status_skill_entries) as *mut SkillEntry).offset(i as isize)
}
#[inline(always)]
unsafe fn sc() -> *mut c_void {
    status_character
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    status_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn color(c: *mut [u8; 4]) {
    status_cb_gr_set_color_ptr(c as *mut c_void);
}
#[inline(always)]
unsafe fn page_size() -> i32 {
    t1(addr_of!(status_page_size))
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
/// The skill byte of the status character (Character.skill[skill], unbounded).
#[inline(always)]
unsafe fn skill_byte(c: *mut c_void, skill: i32) -> *mut u8 {
    status_cb_char_skill_ptr(c).offset(skill as isize)
}

/// status_set_bonus_color (static inline in the C++, inlined at every use): blue above, red below, else the text
/// colour; the int bonus is converted to float first.
#[inline(always)]
unsafe fn bonus_color(bonus: i32) {
    let b = bonus as f32;
    if b > 0.0 {
        color(addr_of_mut!(ui_color_blue));
    } else if b < 0.0 {
        color(addr_of_mut!(ui_color_red));
    } else {
        color(addr_of_mut!(ui_color_text));
    }
}

/// A string right-aligned at x + right: gr_get_string_size, then gr_string at right - w + x.
#[inline(always)]
unsafe fn right_aligned(right: i32, x: i32, y: i32, buf: *const c_char) {
    let (mut w, mut h) = (0, 0);
    status_cb_gr_get_string_size(&mut w, &mut h, buf, -1, -1);
    status_cb_gr_string(right.wrapping_sub(w).wrapping_add(x), y, buf, -1, gr_string_mode);
}

// ---- Loading, opening, leaving --------------------------------------------------------------------------------------

/// 0x42b240 status_cameras_parse_table.
#[no_mangle]
pub unsafe extern "C" fn rs_status_cameras_parse_table() {
    count(C_CAMERAS_PARSE_TABLE);
    status_cb_new_icam_load(addr_of_mut!(status_cameras) as *mut c_void, c"status_cameras.tbl".as_ptr());
}

/// 0x42b260 status_load_bitmaps: the 21 records (scaled with + 0.5), the +/- bitmaps (not scaled), the scrollbar tile
/// (scaled without + 0.5).
#[no_mangle]
pub unsafe extern "C" fn rs_status_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = status_cb_ui_get_scale();
    for i in 0..STATUS_NUM_BUTTONS as isize {
        let b = btn(i);
        let d = def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        status_cb_progress_update(0);
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            let mut filename = [0 as c_char; 128];
            let f = filename.as_mut_ptr();
            c_cpy(f, name);
            c_cpy(f.add(c_len(f)), hires_name(addr_of!(ui_bitmap_suffix_tga)));
            (*b).bitmap = status_cb_bm_load(f, path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(ri());
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            status_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    status_skill_row_bm = status_cb_bm_load(hires_name(addr_of!(status_skill_row_names)), path_interface, -1);
    status_cb_bm_get_dimensions(status_skill_row_bm, addr_of_mut!(status_skill_row_bm_w), addr_of_mut!(status_skill_row_bm_h));
    status_skill_button_bm = status_cb_bm_load(hires_name(addr_of!(status_skill_up_names)), path_interface, -1);
    status_skill_button2_bm = status_cb_bm_load(hires_name(addr_of!(status_skill_dn_names)), path_interface, -1);
    status_cb_progress_update(0);
    status_scrollbar_bm = status_cb_bm_load(hires_name(addr_of!(status_scrollbar_names)), path_interface, -1);
    status_cb_bm_get_dimensions(status_scrollbar_bm, addr_of_mut!(status_thumb_bm_w), addr_of_mut!(status_thumb_bm_h));
    status_thumb_bm_w = cvtt(status_thumb_bm_w as f64 * scale as f64);
    status_thumb_bm_h = cvtt(status_thumb_bm_h as f64 * scale as f64);
}

/// 0x42b480 status_init: pauses the game (single player) or stops the player; without a status character the first
/// party member (type 7, flags 0x108 clear) is shown; with none the screen closes.
#[no_mangle]
pub unsafe extern "C" fn rs_status_init() {
    count(C_INIT);
    status_flags = 6;
    if (game_flags & 1) != 0 {
        if !status_cb_game_is_paused() {
            status_flags |= 1;
            status_cb_game_pause(0, 0);
        }
    } else {
        status_cb_ui_screen_stop_player();
    }
    status_skill_buttons_shown = false;
    status_scroll_pos = 0;
    status_mouse_mode = 0;
    status_pressed_button = -1;
    if !sc().is_null() {
        status_cb_statscreen_refresh_anim(sc());
    } else {
        let head = addr_of_mut!(living_list) as *mut c_void;
        let mut c = status_cb_char_live_next(head);
        while c != head {
            if status_cb_char_type(c) == 7 && (status_cb_char_flags(c) & 0x108) == 0 {
                status_cb_statscreen_refresh_anim(c);
                break;
            }
            c = status_cb_char_live_next(c);
        }
        if c == head {
            status_cb_interface_set_screen(0, core::ptr::null_mut());
            return;
        }
    }
    rs_status_update_species_tab();
    rs_status_update_member_buttons();
    rs_status_build_skill_list();
    rs_status_update_scrollbar();
}

/// 0x42b570 status_update_species_tab (jump table over the species 0..3).
#[no_mangle]
pub unsafe extern "C" fn rs_status_update_species_tab() {
    count(C_UPDATE_SPECIES_TAB);
    for i in 1..=4 {
        (*btn(i)).flags &= !1;
    }
    if !sc().is_null() {
        let s = status_cb_char_species(sc());
        if (0..=3).contains(&s) {
            (*btn(s as isize + 1)).flags |= 1;
        }
    }
}

/// 0x42b610 status_update_member_buttons: the summon does not count as a member.
#[no_mangle]
pub unsafe extern "C" fn rs_status_update_member_buttons() {
    count(C_UPDATE_MEMBER_BUTTONS);
    let mut n = status_cb_party_count_active();
    if !status_cb_summon_player().is_null() {
        n = n.wrapping_sub(1);
    }
    if n > 1 && (game_flags & 2) == 0 {
        (*btn(9)).flags &= !4;
        (*btn(11)).flags &= !4;
    } else {
        (*btn(9)).flags |= 4;
        (*btn(11)).flags |= 4;
    }
}

/// 0x42b680 status_build_skill_list: the progression entries reached at the character's level (multiplayer hides
/// pick lock and appraise; negative values are left out), then the unlocked chain attacks (only is_chain and skill
/// written: the other fields of a chain row keep what they held).
#[no_mangle]
pub unsafe extern "C" fn rs_status_build_skill_list() {
    count(C_BUILD_SKILL_LIST);
    status_num_skills = 0;
    status_skills_dirty = 0;
    if sc().is_null() {
        return;
    }
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return;
    }
    let mut i = 0;
    while i < status_cb_player_num_progression(player) && status_num_skills < STATUS_MAX_SKILLS {
        let (mut level, mut skill) = (0, 0);
        status_cb_player_progression(player, i, &mut level, &mut skill);
        if status_cb_char_level(sc()) >= level {
            if (game_flags & 2) != 0 && (skill == 0x15 || skill == 0x14) {
                i += 1;
                continue;
            }
            let value = status_cb_get_skill(sc(), skill);
            if value >= 0.0 {
                let base = *skill_byte(sc(), skill);
                let e = entry(status_num_skills);
                (*e).is_chain = false;
                (*e).skill = skill;
                (*e).base_level = cvtt(base as f64 * (0.1f32 as f64) + 0.5);
                (*e).level = cvtt(value as f64 * 10.0 + 0.5);
                if rs_status_fault == 1 && status_num_skills == 0 {
                    (*e).level += 1; // the planted state fault (acceptance only)
                }
                (*e).pending = 0;
                status_num_skills += 1;
            }
        }
        i += 1;
    }
    let n = status_cb_chain_count_unlocked_skills(player);
    let mut i = 0;
    while i < n && status_num_skills < STATUS_MAX_SKILLS {
        let e = entry(status_num_skills);
        (*e).is_chain = true;
        (*e).skill = status_cb_chain_get_unlocked_skill(player, i);
        status_num_skills += 1;
        i += 1;
    }
}

/// 0x42b800 status_update_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_status_update_scrollbar() {
    count(C_UPDATE_SCROLLBAR);
    let n = status_num_skills;
    let page = page_size();
    if n <= page {
        status_scrollbar_visible = false;
        (*btn(13)).flags |= 4;
        (*btn(15)).flags |= 4;
        return;
    }
    (*btn(13)).flags &= !4;
    status_scrollbar_visible = true;
    (*btn(15)).flags &= !4;
    let track = addr_of!(status_scrollbar_track);
    let height = t1(addr_of!(status_scrollbar_track_height));
    if n <= 0 {
        status_thumb_x = t2(track, 0);
        status_thumb_y = t2(track, 1);
        status_thumb_w = status_thumb_bm_w;
        status_thumb_h = height;
    } else {
        status_thumb_x = t2(track, 0);
        status_thumb_y = cvtt((status_scroll_pos as f32) as f64 / status_num_skills as f64 * height as f64 + 0.5)
            .wrapping_add(t2(track, 1));
        status_thumb_w = status_thumb_bm_w;
        status_thumb_h = cvtt((page as f32) as f64 / status_num_skills as f64 * height as f64 + 0.5);
    }
}

/// 0x42b910 status_leave: applies the pending points when the dirty flag is set, else returns them.
#[no_mangle]
pub unsafe extern "C" fn rs_status_leave() {
    count(C_LEAVE);
    if status_skills_dirty != 0 {
        rs_status_apply_skill_points();
    } else {
        rs_status_cancel_skill_points();
    }
    if !sc().is_null() {
        status_cb_statscreen_unload_anim(sc());
    }
    if (status_flags & 1) != 0 {
        status_cb_game_unpause();
    }
    if (status_flags & 2) != 0 {
        status_cb_statscreen_refresh_anim(core::ptr::null_mut());
    }
    if (status_flags & 4) != 0 {
        status_cb_shop_set_shopkeeper_from_char(core::ptr::null_mut());
    }
}

/// status_mouse_in_panel (folded into ui_return_true, 0x4063a0): the screen has no panel of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_status_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    true
}

/// 0x42b970 status_apply_skill_points: one level is 10 in the skill byte (the byte wraps as the C++'s); the pending
/// counts are not cleared. No NULL test of status_character (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_status_apply_skill_points() {
    count(C_APPLY_SKILL_POINTS);
    if status_cb_player_from_handle(status_cb_char_handle(sc())).is_null() {
        return;
    }
    for i in 0..status_num_skills {
        let e = entry(i);
        if !(*e).is_chain {
            let p = skill_byte(sc(), (*e).skill);
            *p = (*p).wrapping_add(((*e).pending.wrapping_mul(10)) as u8);
        }
    }
    if (game_flags & 2) != 0 {
        status_cb_mp_send_character_skills(sc());
    }
}

/// 0x42b9f0 status_cancel_skill_points: every row's pending count (chain rows' stale ones included) back to the
/// player's points.
#[no_mangle]
pub unsafe extern "C" fn rs_status_cancel_skill_points() {
    count(C_CANCEL_SKILL_POINTS);
    if sc().is_null() {
        return;
    }
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return;
    }
    let pts = status_cb_player_skill_points_ptr(player);
    for i in 0..status_num_skills {
        let e = entry(i);
        *pts = (*pts).wrapping_add((*e).pending);
        (*e).pending = 0;
    }
}

// ---- Input ----------------------------------------------------------------------------------------------------------

/// 0x42ba50 status_frame (jump table over the mouse modes 0..5).
#[no_mangle]
pub unsafe extern "C" fn rs_status_frame(key: i32) -> i32 {
    count(C_FRAME);
    for i in 0..STATUS_NUM_BUTTONS as isize {
        (*btn(i)).flags &= !2;
    }
    if status_cb_ui_message_box_is_active() {
        return key;
    }
    match status_mouse_mode {
        0 => rs_status_handle_click(key),
        1 => {
            rs_status_update_buttons();
            key
        }
        2 => {
            rs_status_drag_scrollbar();
            key
        }
        3 => rs_status_ai_popup_frame(key),
        4 => {
            rs_status_handle_skill_buttons();
            key
        }
        5 => rs_status_chain_popup_frame(key),
        _ => key,
    }
}

/// 0x42bb00 status_handle_click: the buttons, the scrollbar thumb, the skill rows (the +/- halves, the chain key
/// popup, the tooltip), the keys (Esc / R close, B buy/sell, I inventory, Q journal), the wheel.
#[no_mangle]
pub unsafe extern "C" fn rs_status_handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    let _first_font_h = status_cb_gr_get_font_height(-1); // dead in the original too (the call is kept)
    status_hover_row = -1;
    status_pressed_button = -1;
    for i in 0..STATUS_NUM_BUTTONS as isize {
        let b = btn(i);
        let d = def(i);
        if ((*b).flags & 4) == 0
            && ((*d).flags & 3) != 0
            && status_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h)
        {
            status_pressed_button = i as i32;
            (*b).flags |= 2;
            if ((*d).flags & 1) != 0 {
                if status_cb_mouse_was_pressed(0) {
                    status_mouse_mode = 1;
                    status_cb_timer_invalidate();
                    return key;
                }
            } else if ((*d).flags & 2) != 0 && status_cb_mouse_was_pressed(0) {
                status_mouse_mode = 1;
                rs_status_button_action(status_pressed_button + 1);
                status_cb_timer_set_timeout(500);
                return key;
            }
            break;
        }
    }
    if status_cb_point_in_rect(game_mouse_x, game_mouse_y, status_thumb_x, status_thumb_y, status_thumb_w, status_thumb_h)
        && status_cb_mouse_was_pressed(0)
    {
        status_mouse_mode = 2;
        status_drag_start_thumb_y = status_thumb_y;
        status_drag_start_mouse_y = game_mouse_y;
        return key;
    }
    let mut rows = status_num_skills;
    if rows >= page_size() {
        rows = page_size();
    }
    let font_h = status_cb_gr_get_font_height(-1);
    let list = addr_of!(status_skill_list_pos);
    let right = t1(addr_of!(status_skill_row_right));
    if status_cb_point_in_rect(game_mouse_x, game_mouse_y, t2(list, 0), t2(list, 1), right, rows.wrapping_mul(font_h)) {
        let mut i = 0;
        while i < rows {
            if status_cb_point_in_rect(game_mouse_x, game_mouse_y, t2(list, 0), t2(list, 1).wrapping_add(i.wrapping_mul(font_h)),
                                       right, font_h)
            {
                status_hover_row = i;
                let e = entry(status_scroll_pos.wrapping_add(i));
                if status_cb_mouse_was_pressed(0) && rs_status_get_skill_points(status_scroll_pos.wrapping_add(i)) {
                    let bpos = addr_of!(status_skill_button_pos);
                    let x = t2(bpos, 0).wrapping_add(t2(list, 0));
                    let y = t2(bpos, 1).wrapping_add(t2(list, 1)).wrapping_add(i.wrapping_mul(font_h));
                    let half = cvtt((status_skill_row_bm_w as f64 + 1.0) * 0.5);
                    if status_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, half, status_skill_row_bm_h) {
                        status_skill_button_side = true;
                        status_mouse_mode = 4;
                        return key;
                    }
                    if status_cb_point_in_rect(game_mouse_x, game_mouse_y, x.wrapping_add(half), y, half, status_skill_row_bm_h) {
                        status_skill_button_side = false;
                        status_mouse_mode = 4;
                        return key;
                    }
                } else if status_cb_mouse_was_pressed(1) && (*e).is_chain {
                    let mut names: [*mut c_char; 4] = [core::ptr::null_mut(); 4];
                    for k in 0..4 {
                        names[k] = status_cb_localize_string_or_invalid(status_modifier_key_names[k]);
                    }
                    status_cb_ui_choice_popup_show(core::ptr::null(), game_mouse_x, game_mouse_y, 4, names.as_mut_ptr(), 0, 0, 0);
                    status_mouse_mode = 5;
                    return key;
                } else if status_cb_interface_input_ready() {
                    rs_status_show_skill_tooltip(i);
                }
                break;
            }
            i += 1;
        }
    }
    match key {
        key::ESC | key::R => {
            rs_status_confirm_skills(0);
            sound(0x24);
            return 0;
        }
        key::B => {
            if status_cb_ui_has_owner_character() {
                rs_status_confirm_skills(7);
                sound(0x27);
                return 0;
            }
        }
        key::I => {
            rs_status_confirm_skills(1);
            sound(0x27);
            return 0;
        }
        key::Q => {
            if (game_flags & 1) != 0 {
                rs_status_confirm_skills(10);
                sound(0x27);
                return 0;
            }
        }
        _ => {}
    }
    let (mut dx, mut dy, mut dz) = (0, 0, 0);
    status_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_status_page_up();
    } else if dz < 0 {
        rs_status_page_down();
    }
    key
}

/// 0x42bfc0 status_get_skill_points: whether a skill row shows the +/- buttons. The latch stays true until the
/// screen opens again or the member changes. No NULL test of status_character (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_status_get_skill_points(row: i32) -> bool {
    count(C_GET_SKILL_POINTS);
    if row < 0 || row >= status_num_skills || (*entry(row)).is_chain {
        return false;
    }
    if status_skill_buttons_shown {
        return true;
    }
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return false;
    }
    status_skill_buttons_shown = *status_cb_player_skill_points_ptr(player) > 0;
    status_skill_buttons_shown
}

/// The "Accept changes to skills?" box with the given callback (Yes 654, No 655, title 677, text 738).
unsafe fn accept_box(cb: extern "C" fn(i32)) {
    let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)];
    status_cb_ui_message_box_show(xstr(677), xstr(738), -1, -1, 2, buttons.as_mut_ptr(), Some(cb), 0);
}

/// 0x42c020 status_confirm_skills: screen 0 HUD (close), 1 inventory, 7 buy/sell, 10 journal.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_skills(screen: i32) {
    count(C_CONFIRM_SKILLS);
    status_pending_screen = screen;
    if status_skills_dirty != 0 {
        accept_box(status_cb_ptr_confirm_skills_cb);
    } else {
        rs_status_goto_pending_screen();
    }
}

/// 0x42c080 status_goto_pending_screen: any other screen keeps the status model and the shopkeeper (bits 2 and 4).
/// Screen 1 gets a pointer to a page byte (0; the other three bytes zero-filled here, never read).
#[no_mangle]
pub unsafe extern "C" fn rs_status_goto_pending_screen() {
    count(C_GOTO_PENDING_SCREEN);
    if status_pending_screen != 0 {
        status_flags &= !6;
    }
    if status_pending_screen == 1 {
        let mut page = [0u8; 4];
        status_cb_interface_set_screen(1, page.as_mut_ptr() as *mut c_void);
    } else {
        status_cb_interface_set_screen(status_pending_screen, core::ptr::null_mut());
    }
}

/// 0x42c0c0 status_confirm_skills_cb: Yes (0) keeps the dirty flag, No (1) clears it; -2 = dismissed.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_skills_cb(button: i32) {
    count(C_CONFIRM_SKILLS_CB);
    if button == -2 {
        return;
    }
    if button == 1 {
        status_skills_dirty = 0;
    }
    rs_status_goto_pending_screen();
}

/// 0x42c0e0 status_page_up (the clamp `&= (x <= 0) - 1`).
#[no_mangle]
pub unsafe extern "C" fn rs_status_page_up() {
    count(C_PAGE_UP);
    if status_scroll_pos > 0 {
        status_scroll_pos = status_scroll_pos.wrapping_sub(page_size());
        if status_scroll_pos <= 0 {
            status_scroll_pos = 0;
        }
        rs_status_update_scrollbar();
    }
}

/// 0x42c110 status_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_status_page_down() {
    count(C_PAGE_DOWN);
    let mut pos = status_scroll_pos;
    let mut last = status_num_skills.wrapping_sub(page_size());
    if pos < last {
        pos = pos.wrapping_add(page_size());
        if pos < last {
            last = pos;
        }
        status_scroll_pos = last;
        rs_status_update_scrollbar();
    }
}

/// 0x42c140 status_button_action (the button is the pressed record + 1).
#[no_mangle]
pub unsafe extern "C" fn rs_status_button_action(button: i32) {
    count(C_BUTTON_ACTION);
    match button {
        6 => {
            rs_status_confirm_inventory();
            sound(0x27);
        }
        8 => {
            rs_status_goto_shop_or_inventory();
            sound(0x27);
        }
        10 => {
            rs_status_confirm_skills_switch_member(false);
            sound(0x28);
        }
        12 => {
            rs_status_confirm_skills_switch_member(true);
            sound(0x28);
        }
        14 => {
            rs_status_scroll_up();
            sound(0x25);
        }
        16 => {
            rs_status_scroll_down();
            sound(0x25);
        }
        18 => {
            rs_status_ai_popup_show();
            sound(0x23);
        }
        20 => {
            rs_status_confirm_close();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x42c260 status_confirm_inventory.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_inventory() {
    count(C_CONFIRM_INVENTORY);
    rs_status_confirm_skills(1);
}

/// 0x42c270 status_goto_shop_or_inventory: buy/sell (7) with a shopkeeper, else the journal (10) in single player,
/// the inventory (1) in multiplayer.
#[no_mangle]
pub unsafe extern "C" fn rs_status_goto_shop_or_inventory() {
    count(C_GOTO_SHOP_OR_INVENTORY);
    status_flags &= !6;
    if (game_flags & 1) != 0 {
        if status_cb_ui_has_owner_character() {
            rs_status_confirm_skills(7);
        } else {
            rs_status_confirm_skills(10);
        }
    } else if status_cb_ui_has_owner_character() {
        rs_status_confirm_skills(7);
    } else {
        rs_status_confirm_skills(1);
    }
}

/// 0x42c2d0 status_confirm_skills_switch_member.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_skills_switch_member(next: bool) {
    count(C_CONFIRM_SKILLS_SWITCH_MEMBER);
    if next {
        if status_skills_dirty != 0 {
            accept_box(status_cb_ptr_confirm_skills_b_cb2);
        } else {
            rs_status_show_next_member();
        }
    } else if status_skills_dirty != 0 {
        accept_box(status_cb_ptr_confirm_skills_b_cb);
    } else {
        rs_status_show_prev_member();
    }
}

/// 0x42c380 status_show_prev_member.
#[no_mangle]
pub unsafe extern "C" fn rs_status_show_prev_member() {
    count(C_SHOW_PREV_MEMBER);
    status_scroll_pos = 0;
    status_skill_buttons_shown = false;
    status_cb_statscreen_show_prev_member(true);
}

/// 0x42c3a0 status_confirm_skills_b_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_skills_b_cb(button: i32) {
    count(C_CONFIRM_SKILLS_B_CB);
    if button == -2 {
        return;
    }
    if button == 0 {
        rs_status_apply_skill_points();
    } else {
        rs_status_cancel_skill_points();
    }
    rs_status_show_prev_member();
}

/// 0x42c3c0 status_show_next_member.
#[no_mangle]
pub unsafe extern "C" fn rs_status_show_next_member() {
    count(C_SHOW_NEXT_MEMBER);
    status_scroll_pos = 0;
    status_skill_buttons_shown = false;
    status_cb_statscreen_show_next_member(true);
}

/// 0x42c3e0 status_confirm_skills_b_cb2.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_skills_b_cb2(button: i32) {
    count(C_CONFIRM_SKILLS_B_CB2);
    if button == -2 {
        return;
    }
    if button == 0 {
        rs_status_apply_skill_points();
    } else {
        rs_status_cancel_skill_points();
    }
    rs_status_show_next_member();
}

/// 0x42c400 status_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_status_scroll_up() {
    count(C_SCROLL_UP);
    if status_scroll_pos > 0 {
        status_scroll_pos -= 1;
        rs_status_update_scrollbar();
    }
}

/// 0x42c420 status_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_status_scroll_down() {
    count(C_SCROLL_DOWN);
    if status_scroll_pos < status_num_skills.wrapping_sub(page_size()) {
        status_scroll_pos += 1;
        rs_status_update_scrollbar();
    }
}

/// 0x42c450 status_ai_popup_show: the six combat styles above the combat style line.
#[no_mangle]
pub unsafe extern "C" fn rs_status_ai_popup_show() {
    count(C_AI_POPUP_SHOW);
    let mut names: [*mut c_char; 6] = [core::ptr::null_mut(); 6];
    for i in 0..6 {
        names[i] = status_cb_localize_string_or_invalid(ai_combat_style_names[i]);
    }
    let pos = addr_of!(status_combat_style_pos);
    status_cb_ui_choice_popup_show(core::ptr::null(), t2(pos, 0).wrapping_sub(t1(addr_of!(ui_choice_popup_margin))),
                                   t1(addr_of!(status_ai_popup_dy)).wrapping_add(t2(pos, 1)), 6, names.as_mut_ptr(), 0, 0, 0);
}

/// 0x42c4c0 status_confirm_close.
#[no_mangle]
pub unsafe extern "C" fn rs_status_confirm_close() {
    count(C_CONFIRM_CLOSE);
    rs_status_confirm_skills(0);
}

/// 0x42c4d0 status_show_skill_tooltip (row on the page).
#[no_mangle]
pub unsafe extern "C" fn rs_status_show_skill_tooltip(row: i32) {
    count(C_SHOW_SKILL_TOOLTIP);
    let font_h = status_cb_gr_get_font_height(-1);
    let list = addr_of!(status_skill_list_pos);
    let x = t2(list, 0);
    let y = t2(list, 1).wrapping_add(font_h.wrapping_mul(row));
    let w = t1(addr_of!(status_skill_row_right));
    let e = entry(status_scroll_pos.wrapping_add(row));
    status_cb_ui_tooltip_set(x, y, w, font_h,
                             status_cb_localize_string_or_invalid(status_cb_skill_description_slot((*e).skill)));
}

/// 0x42c540 status_update_buttons: acts on release (or on the auto-repeat timer) through record pressed + 1 (raw:
/// pressed 20 touches record 21, past the array, as the original); mode 3 while the choice popup is up.
#[no_mangle]
pub unsafe extern "C" fn rs_status_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let button = status_pressed_button.wrapping_add(1);
    if status_pressed_button >= 0 && status_pressed_button < STATUS_NUM_BUTTONS as i32 {
        let b = btn(button as isize);
        if status_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !status_cb_mouse_is_down(0) {
            if ((*b).flags & 2) != 0 && !status_cb_timer_valid() {
                rs_status_button_action(button);
            }
            status_mouse_mode = if (ui_choice_popup_flags & 0x8000_0000) != 0 { 3 } else { 0 };
        } else if status_cb_timer_valid() && status_cb_timer_elapsed() && ((*b).flags & 2) != 0 {
            rs_status_button_action(button);
            status_cb_timer_set_timeout(100);
        }
        return;
    }
    status_mouse_mode = 0;
}

/// 0x42c630 status_drag_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_status_drag_scrollbar() {
    count(C_DRAG_SCROLLBAR);
    let track = addr_of!(status_scrollbar_track);
    let y = status_drag_start_thumb_y.wrapping_sub(t2(track, 1)).wrapping_sub(status_drag_start_mouse_y).wrapping_add(game_mouse_y);
    let mut pos = cvtt((y as f32) as f64 / t1(addr_of!(status_scrollbar_track_height)) as f64 * status_num_skills as f64 + 0.5);
    pos = if pos > 0 { pos } else { 0 };
    let mut last = status_num_skills.wrapping_sub(page_size());
    if pos < last {
        last = pos;
    }
    status_scroll_pos = last;
    rs_status_update_scrollbar();
    if !status_cb_mouse_is_down(0) {
        status_mouse_mode = 0;
    }
}

/// 0x42c6c0 status_ai_popup_frame: the chosen style goes to ai_state +0x18 (ai_set_18).
#[no_mangle]
pub unsafe extern "C" fn rs_status_ai_popup_frame(key: i32) -> i32 {
    count(C_AI_POPUP_FRAME);
    let choice = status_cb_ui_choice_popup_frame(key);
    if choice == -1 {
        return key;
    }
    if choice == -2 {
        status_mouse_mode = 0;
        return 0;
    }
    if choice >= 0 {
        status_cb_ai_set_18(sc(), choice);
    }
    status_mouse_mode = 0;
    key
}

/// 0x42c710 status_handle_skill_buttons: acts on release over the half that was pressed.
#[no_mangle]
pub unsafe extern "C" fn rs_status_handle_skill_buttons() {
    count(C_HANDLE_SKILL_BUTTONS);
    let font_h = status_cb_gr_get_font_height(-1);
    let list = addr_of!(status_skill_list_pos);
    let bpos = addr_of!(status_skill_button_pos);
    let mut x = t2(list, 0).wrapping_add(t2(bpos, 0));
    let y = t2(list, 1).wrapping_add(t2(bpos, 1)).wrapping_add(status_hover_row.wrapping_mul(font_h));
    let half = cvtt((status_skill_row_bm_w as f64 + 1.0) * 0.5);
    if !status_skill_button_side {
        x = x.wrapping_add(half);
    }
    if !status_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, half, status_skill_row_bm_h) {
        status_skill_button_pressed = false;
        if !status_cb_mouse_is_down(0) {
            status_mouse_mode = 0;
        }
    } else {
        status_skill_button_pressed = true;
        if status_cb_mouse_is_down(0) {
            return;
        }
        status_mouse_mode = 0;
        if status_skill_button_side {
            rs_status_skill_increment(status_scroll_pos.wrapping_add(status_hover_row));
        } else {
            rs_status_skill_decrement(status_scroll_pos.wrapping_add(status_hover_row));
        }
        sound(0x23);
    }
}

/// 0x42c820 status_skill_increment: not past the level's skill cap (xp_level_skill_cap, in levels).
#[no_mangle]
pub unsafe extern "C" fn rs_status_skill_increment(row: i32) {
    count(C_SKILL_INCREMENT);
    if row < 0 || row >= status_num_skills {
        return;
    }
    let e = entry(row);
    if (*e).is_chain {
        return;
    }
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return;
    }
    let pts = status_cb_player_skill_points_ptr(player);
    if *pts <= 0 {
        return;
    }
    let level = (*e).base_level.wrapping_add((*e).pending).wrapping_mul(10);
    if level < cvtt(status_cb_xp_level_skill_cap(status_cb_char_level(sc())) as f64 * 10.0 + 0.5) {
        (*e).pending += 1;
        *pts -= 1;
        status_skills_dirty = 1;
    }
}

/// 0x42c8d0 status_skill_decrement.
#[no_mangle]
pub unsafe extern "C" fn rs_status_skill_decrement(row: i32) {
    count(C_SKILL_DECREMENT);
    if row < 0 || row >= status_num_skills {
        return;
    }
    let e = entry(row);
    if (*e).is_chain {
        return;
    }
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return;
    }
    if (*e).pending > 0 {
        (*e).pending -= 1;
        let pts = status_cb_player_skill_points_ptr(player);
        *pts = (*pts).wrapping_add(1);
        status_skills_dirty = 1;
    }
}

/// 0x42c940 status_chain_popup_frame: the chosen modifier key slot (0 CAPS .. 3 ALT) gets the hovered chain skill.
#[no_mangle]
pub unsafe extern "C" fn rs_status_chain_popup_frame(key: i32) -> i32 {
    count(C_CHAIN_POPUP_FRAME);
    let choice = status_cb_ui_choice_popup_frame(key);
    if choice == -1 {
        return key;
    }
    if choice == -2 {
        status_mouse_mode = 0;
        return 0;
    }
    if choice >= 0 {
        let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
        if !player.is_null() {
            status_cb_character_set_chain_skill(player, choice,
                                                (*entry(status_scroll_pos.wrapping_add(status_hover_row))).skill);
        }
    }
    status_mouse_mode = 0;
    key
}

// ---- Drawing --------------------------------------------------------------------------------------------------------

/// 0x42c9c0 status_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw() {
    count(C_DRAW);
    status_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..STATUS_NUM_BUTTONS as isize {
        let b = btn(i);
        if ((*b).flags & 3) != 0 {
            status_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_status_draw_model();
    rs_status_draw_level();
    rs_status_draw_stats();
    rs_status_draw_skills();
    rs_status_draw_scrollbar();
    rs_status_draw_skill_points();
    rs_status_draw_resistances();
    rs_status_draw_status_effects();
    rs_status_draw_combat_style();
    if status_mouse_mode == 3 || status_mouse_mode == 5 {
        status_cb_ui_choice_popup_draw();
    }
}

/// 0x42ca50 status_draw_model: the model (animated in single player) through the status camera; with
/// gr_byte_25d921d the screen outside the view is filled black first (left, top, bottom, right). cam_orient and
/// cam_pos start at zero (the settle site: new_icam_get stores nothing for a name not in the table).
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_model() {
    count(C_DRAW_MODEL);
    let (mut clip_x, mut clip_y, mut clip_w, mut clip_h) = (0, 0, 0, 0);
    let mut view_pos = [0f32; 3];
    let mut cam_pos = [0f32; 3];
    let mut view_orient = [0f32; 9];
    let mut cam_orient = [0f32; 9];
    // Zeroed first: the C++ constructor leaves +0x0c and the tint alone (render writes the tint before any read).
    let mut light = core::mem::MaybeUninit::<LightDesc>::zeroed();
    status_cb_light_init(light.as_mut_ptr());
    let light = light.as_mut_ptr();
    if (game_flags & 1) != 0 {
        status_cb_instance_process(status_cb_char_instance(sc()), reported_frametime, false, 0);
    }
    status_cb_new_icam_get(addr_of_mut!(status_cameras) as *mut c_void, status_cb_char_info_name(sc()),
                           cam_orient.as_mut_ptr(), cam_pos.as_mut_ptr());
    view_pos[0] = 0.0;
    view_pos[1] = 0.0;
    view_pos[2] = -3.0;
    status_cb_matrix_make_identity(view_orient.as_mut_ptr());
    status_cb_gr_setup_3d(view_orient.as_mut_ptr(), view_pos.as_mut_ptr(), 60.0, true, 1);
    (*light).model_prefix = status_cb_hero_model_prefix(sc());
    if (status_cb_char_info_flags(sc()) & 0x10000) != 0 {
        (*light).appearance = status_cb_charinfo_get_multi_appearance(status_cb_char_info(sc()));
    }
    let xy = addr_of!(status_model_view_xy);
    let wh = addr_of!(status_model_view_wh);
    if gr_byte_25d921d {
        status_cb_gr_set_color(0, 0, 0, 0);
        status_cb_gr_set_alpha_test(false);
        let max_h = status_cb_gr_max_h();
        status_cb_gr_rect(0, 0, t2(xy, 0), max_h, gr_mode_flat_alpha, f32::MAX);
        status_cb_gr_rect(t2(xy, 0), 0, t2(wh, 0), t2(xy, 1), gr_mode_flat_alpha, f32::MAX);
        let max_h = status_cb_gr_max_h();
        status_cb_gr_rect(t2(xy, 0), t2(wh, 1).wrapping_add(t2(xy, 1)), t2(wh, 0),
                          max_h.wrapping_sub(t2(wh, 1)).wrapping_sub(t2(xy, 1)), gr_mode_flat_alpha, f32::MAX);
        let max_w = status_cb_gr_max_w();
        let max_h = status_cb_gr_max_h();
        status_cb_gr_rect(t2(wh, 0).wrapping_add(t2(xy, 0)), 0, max_w.wrapping_sub(t2(wh, 0)).wrapping_sub(t2(xy, 0)), max_h,
                          gr_mode_flat_alpha, f32::MAX);
        status_cb_gr_set_color(255, 255, 255, 255);
        status_cb_gr_set_alpha_test(true);
    }
    status_cb_gr_get_clip(&mut clip_x, &mut clip_y, &mut clip_w, &mut clip_h);
    status_cb_gr_set_clip(t2(xy, 0), t2(xy, 1), t2(wh, 0), t2(wh, 1));
    rs_status_model_view_begin();
    status_cb_ui_3d_begin(cam_pos.as_mut_ptr());
    status_cb_instance_render(status_cb_char_instance(sc()), cam_pos.as_mut_ptr(), cam_orient.as_mut_ptr(), light);
    status_cb_ui_3d_end();
    rs_status_model_view_end();
    status_cb_gr_set_clip(clip_x, clip_y, clip_w, clip_h);
}

/// 0x42cce0 status_model_view_begin: Jekhar (species 1) gets an extra offset in multiplayer.
#[no_mangle]
pub unsafe extern "C" fn rs_status_model_view_begin() {
    count(C_MODEL_VIEW_BEGIN);
    let ox = status_cb_gr_offset_ptr(false);
    let oy = status_cb_gr_offset_ptr(true);
    status_saved_gr_offset_x = *ox;
    status_saved_gr_offset_y = *oy;
    let off = addr_of!(status_model_offset);
    *ox = (*ox).wrapping_add(t2(off, 0));
    *oy = (*oy).wrapping_add(t2(off, 1));
    if (game_flags & 2) != 0 && status_cb_char_species(sc()) == 1 {
        let mp = addr_of!(status_model_offset_mp);
        *ox = (*ox).wrapping_add(t2(mp, 0));
        *oy = (*oy).wrapping_add(t2(mp, 1));
    }
}

/// 0x42cd60 status_model_view_end.
#[no_mangle]
pub unsafe extern "C" fn rs_status_model_view_end() {
    count(C_MODEL_VIEW_END);
    *status_cb_gr_offset_ptr(false) = status_saved_gr_offset_x;
    *status_cb_gr_offset_ptr(true) = status_saved_gr_offset_y;
}

/// 0x42cd80 status_draw_level: level, experience, to next level (right-aligned values) and the XP bar.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_level() {
    count(C_DRAW_LEVEL);
    let font_h = status_cb_gr_get_font_height(-1);
    let lp = addr_of!(status_level_pos);
    let x = t2(lp, 0);
    let mut y = t2(lp, 1);
    let xp_this = status_cb_xp_for_level(status_cb_char_level(sc()));
    let mut xp_next = status_cb_xp_for_level(status_cb_char_level(sc()) + 1);
    let mut buf = [0 as c_char; 16];
    let b = buf.as_mut_ptr();
    if xp_next <= 0 {
        xp_next = 0;
    }
    let num = (status_cb_char_xp(sc()).wrapping_sub(xp_this)) as f32;
    let frac = clamp01((num as f64 / xp_next.wrapping_sub(xp_this) as f64) as f32);
    let right = t1(addr_of!(status_level_value_right));
    let plant = if rs_status_fault == 2 { 1 } else { 0 }; // the planted draw fault (acceptance only)
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(739), -1, gr_string_mode);
    status_cb_sprintf_i(b, c"%d".as_ptr(), status_cb_char_level(sc()));
    right_aligned(right, x + plant, y, b);
    y = y.wrapping_add(font_h);
    status_cb_gr_string(x, y, xstr(740), -1, gr_string_mode);
    status_cb_int_to_string_with_commas(b, 16, status_cb_char_xp(sc()));
    right_aligned(right, x, y, b);
    y = y.wrapping_add(font_h);
    status_cb_gr_string(x, y, xstr(741), -1, gr_string_mode);
    status_cb_int_to_string_with_commas(b, 16, xp_next);
    right_aligned(right, x, y, b);
    color(addr_of_mut!(ui_color_dark_green));
    let bp = addr_of!(status_xp_bar_pos);
    let bs = addr_of!(status_xp_bar_size);
    status_cb_gr_rect(t2(bp, 0), t2(bp, 1), bar_width(t2(bs, 0), frac), t2(bs, 1), gr_rect_mode, 1.0);
}

/// "cur/max": the whole right-aligned, "cur/" in the current colour, the maximum in its bonus colour.
unsafe fn cur_max_line(x: i32, y: i32, right: i32, cur: i32, max: i32, bonus: i32) {
    let mut buf = [0 as c_char; 16];
    let b = buf.as_mut_ptr();
    let (mut w, mut h, mut w2, mut h2) = (0, 0, 0, 0);
    status_cb_sprintf_ii(b, c"%d/%d".as_ptr(), cur, max);
    status_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
    status_cb_sprintf_i(b, c"%d/".as_ptr(), cur);
    status_cb_gr_get_string_size(&mut w2, &mut h2, b, -1, -1);
    status_cb_gr_string(right.wrapping_sub(w).wrapping_add(x), y, b, -1, gr_string_mode);
    bonus_color(bonus);
    status_cb_sprintf_i(b, c"%d".as_ptr(), max);
    status_cb_gr_string(right.wrapping_sub(w).wrapping_add(w2).wrapping_add(x), y, b, -1, gr_string_mode);
}

/// 0x42cff0 status_draw_stats: HP, AP, speed, damage, protection, and the HP / AP bars. The value computations in the
/// C++'s statement order (the calls' order).
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_stats() {
    count(C_DRAW_STATS);
    let font_h = status_cb_gr_get_font_height(-1);
    let sp = addr_of!(status_stats_pos);
    let x = t2(sp, 0);
    let mut y = t2(sp, 1);
    let max_hp = status_cb_get_max_stat(sc(), 0);
    let hp_bonus = status_cb_equip_bonus(sc(), 0);
    let max_ap = status_cb_get_max_stat(sc(), 1);
    let ap_bonus = status_cb_equip_bonus(sc(), 1);
    let speed = cvtt(status_cb_get_skill(sc(), 2) as f64 * 1000.0 + 0.5);
    let speed_bonus = speed.wrapping_sub((*skill_byte(sc(), 2) as i32) * 10);
    let weapon = status_cb_char_weapon(sc());
    let damage = if !weapon.is_null() { status_cb_weapon_damage(weapon) } else { 0 };
    let protection = pct(status_cb_get_protection(sc()));
    let hp_frac = clamp01((status_cb_char_hp(sc()) as f64 / max_hp as f64) as f32);
    let ap_frac = clamp01(((status_cb_char_ap(sc()) as f32) as f64 / max_ap as f64) as f32);
    let right = t1(addr_of!(status_stats_value_right));
    let mut buf = [0 as c_char; 16];
    let b = buf.as_mut_ptr();

    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(742), -1, gr_string_mode);
    cur_max_line(x, y, right, cvtt(status_cb_char_hp(sc()) as f64), max_hp, hp_bonus);

    y = y.wrapping_add(font_h);
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(743), -1, gr_string_mode);
    cur_max_line(x, y, right, status_cb_char_ap(sc()), max_ap, ap_bonus);

    y = y.wrapping_add(font_h);
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(744), -1, gr_string_mode);
    bonus_color(speed_bonus);
    status_cb_sprintf_i(b, c"%d%%".as_ptr(), speed);
    right_aligned(right, x, y, b);

    y = y.wrapping_add(font_h);
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(745), -1, gr_string_mode);
    status_cb_sprintf_i(b, c"%d".as_ptr(), damage);
    right_aligned(right, x, y, b);

    y = y.wrapping_add(font_h);
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, xstr(746), -1, gr_string_mode);
    status_cb_sprintf_i(b, c"%d".as_ptr(), protection);
    right_aligned(right, x, y, b);

    let bs = addr_of!(status_bar_size);
    let hp = addr_of!(status_hp_bar_pos);
    let ap = addr_of!(status_ap_bar_pos);
    color(addr_of_mut!(ui_color_dark_red));
    status_cb_gr_rect(t2(hp, 0), t2(hp, 1), bar_width(t2(bs, 0), hp_frac), t2(bs, 1), gr_rect_mode, 1.0);
    color(addr_of_mut!(ui_color_dark_blue));
    status_cb_gr_rect(t2(ap, 0), t2(ap, 1), bar_width(t2(bs, 0), ap_frac), t2(bs, 1), gr_rect_mode, 1.0);
}

/// 0x42d640 status_draw_skills: chain rows show their modifier key (read from localize_strings directly), skill rows
/// the level with pending points in the bonus colour and, when points can be spent, the +/- pair.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_skills() {
    count(C_DRAW_SKILLS);
    if status_num_skills <= 0 {
        return;
    }
    let list = addr_of!(status_skill_list_pos);
    let x = t2(list, 0);
    let mut y = t2(list, 1);
    let rows = if status_num_skills < page_size() { status_num_skills } else { page_size() };
    let font_h = status_cb_gr_get_font_height(-1);
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    let right = t1(addr_of!(status_skill_row_right));
    let bpos = addr_of!(status_skill_button_pos);
    let mut buf = [0 as c_char; 16];
    let b = buf.as_mut_ptr();
    let mut i = 0;
    while i < rows {
        let row = status_scroll_pos.wrapping_add(i);
        let e = entry(row);
        let skill = (*e).skill;
        if i == status_hover_row {
            color(addr_of_mut!(ui_color_highlight));
        } else {
            color(addr_of_mut!(ui_color_text));
        }
        status_cb_gr_string(x, y, status_cb_localize_string_or_invalid(status_cb_skill_name_slot(skill)), -1, gr_string_mode);
        if (*e).is_chain {
            if !player.is_null() {
                match status_cb_chain_config_find_skill(player, (*e).skill) {
                    0 => c_cpy(b, xstr(734)),
                    1 => c_cpy(b, xstr(735)),
                    2 => c_cpy(b, xstr(736)),
                    3 => c_cpy(b, xstr(737)),
                    _ => *b = 0,
                }
                if c_len(b) != 0 {
                    right_aligned(right, x, y, b);
                }
            }
        } else {
            bonus_color((*e).level.wrapping_sub((*e).base_level));
            status_cb_sprintf_i(b, c"%d".as_ptr(), (*e).pending.wrapping_add((*e).level));
            right_aligned(right, x, y, b);
            status_cb_gr_set_color(255, 255, 255, 255);
            if rs_status_get_skill_points(row) {
                let bx = t2(bpos, 0).wrapping_add(x);
                let by = t2(bpos, 1).wrapping_add(y);
                if status_mouse_mode == 4 && i == status_hover_row && status_skill_button_pressed {
                    if status_skill_button_side {
                        status_cb_gr_bitmap(status_skill_button_bm, bx, by, gr_bitmap_wrap_mode);
                    } else {
                        status_cb_gr_bitmap(status_skill_button2_bm, bx, by, gr_bitmap_wrap_mode);
                    }
                } else {
                    status_cb_gr_bitmap(status_skill_row_bm, bx, by, gr_bitmap_wrap_mode);
                }
            }
        }
        y = y.wrapping_add(font_h);
        i += 1;
    }
}

/// 0x42da10 status_draw_scrollbar: the tiles, then the last one flush with the thumb's bottom. A zero tile height
/// would divide by zero in the C++ (a crash); not reached with a loaded bitmap.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_scrollbar() {
    count(C_DRAW_SCROLLBAR);
    if !status_scrollbar_visible {
        return;
    }
    status_cb_gr_set_color(255, 255, 255, 255);
    let tiles = if status_thumb_bm_h == 0 {
        count(C_EV_SCROLL_DIV0);
        0
    } else {
        status_thumb_h.wrapping_div(status_thumb_bm_h)
    };
    for i in 0..tiles {
        status_cb_ui_bitmap_scaled(status_scrollbar_bm, status_thumb_x, status_thumb_bm_h.wrapping_mul(i).wrapping_add(status_thumb_y),
                                   gr_bitmap_wrap_mode);
    }
    status_cb_ui_bitmap_scaled(status_scrollbar_bm, status_thumb_x,
                               status_thumb_y.wrapping_sub(status_thumb_bm_h).wrapping_add(status_thumb_h), gr_bitmap_wrap_mode);
}

/// 0x42dac0 status_draw_skill_points: "Skill points: %d" centred; the number pulses between the disabled grey and
/// white while points are left.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_skill_points() {
    count(C_DRAW_SKILL_POINTS);
    let player = status_cb_player_from_handle(status_cb_char_handle(sc()));
    if player.is_null() {
        return;
    }
    let mut buf = [0 as c_char; 32];
    let b = buf.as_mut_ptr();
    let (mut w, mut h) = (0, 0);
    let pts = status_cb_player_skill_points_ptr(player);
    let pp = addr_of!(status_skill_points_pos);
    status_cb_sprintf_i(b, xstr(747), *pts);
    status_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
    let mut x = t2(pp, 0).wrapping_sub(w / 2);
    c_cpy(b, xstr(748));
    status_cb_gr_get_string_size(&mut w, &mut h, b, -1, -1);
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, t2(pp, 1), b, -1, gr_string_mode);
    x = x.wrapping_add(w);
    status_cb_sprintf_i(b, c"%d".as_ptr(), *pts);
    if *pts > 0 {
        let (mut r, mut g, mut bl) = (1.0f32, 1.0f32, 1.0f32);
        status_cb_ui_apply_pulse_rgb(&mut r, &mut g, &mut bl, 0.0);
        let wh = &*addr_of!(ui_color_white);
        let ds = &*addr_of!(ui_color_disabled);
        let lerp = |k: usize, t: f32| cvtt((wh[k] as i32 - ds[k] as i32) as f64 * t as f64 + ds[k] as f64 + 0.5);
        status_cb_gr_set_color(lerp(0, r), lerp(1, g), lerp(2, bl), 255);
    }
    status_cb_gr_string(x, t2(pp, 1), b, -1, gr_string_mode);
}

/// 0x42dcd0 status_draw_resistances: fire, ice, energy, magic; slashing, piercing, blunt. The fourteen values in the
/// C++'s statement order (the calls' order); the magic bonus takes out the skill and level part.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_resistances() {
    count(C_DRAW_RESISTANCES);
    let c = sc();
    let fire = pct(status_cb_get_resistance(c, 0));
    let fire_bonus = pct(status_cb_resist_equip_bonus(c, 0));
    let ice = pct(status_cb_get_resistance(c, 1));
    let ice_bonus = pct(status_cb_resist_equip_bonus(c, 1));
    let energy = pct(status_cb_get_resistance(c, 2));
    let energy_bonus = pct(status_cb_resist_equip_bonus(c, 2));
    let magic = pct(status_cb_get_resistance(c, 3));
    let magic_b = magic_bonus(magic, status_cb_get_skill(c, 0x23), status_cb_char_level(c));
    let slashing = pct(status_cb_get_resistance(c, 4));
    let slashing_bonus = pct(status_cb_resist_equip_bonus(c, 4));
    let piercing = pct(status_cb_get_resistance(c, 5));
    let piercing_bonus = pct(status_cb_resist_equip_bonus(c, 5));
    let blunt = pct(status_cb_get_resistance(c, 6));
    let blunt_bonus = pct(status_cb_resist_equip_bonus(c, 6));
    let font_h = status_cb_gr_get_font_height(-1);
    let rp = addr_of!(status_resist_pos);
    let r2 = addr_of!(status_resist2_pos);
    let right = t1(addr_of!(status_resist_value_right));
    let mut buf = [0 as c_char; 16];
    let b = buf.as_mut_ptr();
    let rows: [(i32, usize, i32, i32); 7] = [
        (0, 749, fire_bonus, fire),
        (1, 750, ice_bonus, ice),
        (2, 751, energy_bonus, energy),
        (3, 752, magic_b, magic),
        (4, 753, slashing_bonus, slashing),
        (5, 754, piercing_bonus, piercing),
        (6, 755, blunt_bonus, blunt),
    ];
    let mut x = t2(rp, 0);
    let mut y = t2(rp, 1);
    for &(k, text, bonus, value) in rows.iter() {
        if k == 4 {
            x = t2(r2, 0);
            y = t2(r2, 1);
        } else if k != 0 {
            y = y.wrapping_add(font_h);
        }
        color(addr_of_mut!(ui_color_text));
        status_cb_gr_string(x, y, xstr(text), -1, gr_string_mode);
        bonus_color(bonus);
        status_cb_sprintf_i(b, c"%d%%".as_ptr(), value);
        right_aligned(right, x, y, b);
    }
}

/// 0x42e410 status_draw_status_effects: the active effects (not 14, 15, 17) as one comma-separated text, wrapped into
/// at most 8 lines.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_status_effects() {
    count(C_DRAW_STATUS_EFFECTS);
    let mut lengths = [0i32; 8];
    let mut starts = [0i32; 8];
    let mut line = [0 as c_char; 256];
    let mut text = [0 as c_char; 512];
    let t = text.as_mut_ptr();
    let mut n = 0;
    for i in 0..18 {
        if !status_cb_has_status(sc(), i) {
            continue;
        }
        match i {
            14 | 15 | 17 => {}
            _ => {
                if n > 0 {
                    status_cb_strcat(t, c", ".as_ptr());
                }
                status_cb_strcat(t, status_cb_localize_string_or_invalid(status_effect_names[i as usize]));
                n += 1;
            }
        }
    }
    if n > 0 {
        let font_h = status_cb_gr_get_font_height(-1);
        let ep = addr_of!(status_effects_pos);
        let x = t2(ep, 0);
        let mut y = t2(ep, 1);
        color(addr_of_mut!(ui_color_text));
        let lines = status_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), t, t1(addr_of!(status_effects_width)), 8,
                                           0, -1);
        let mut i = 0;
        while i < lines {
            // strncpy(line, text + start, len) then line[len] = 0 (the bytes past the copied ones: strncpy pads to
            // len with zeros when the source ends first).
            let len = lengths[i as usize];
            let src = t.offset(starts[i as usize] as isize);
            let mut k = 0;
            let mut ended = false;
            while k < len {
                let ch = if ended { 0 } else { *src.offset(k as isize) };
                if ch == 0 {
                    ended = true;
                }
                *line.as_mut_ptr().offset(k as isize) = ch;
                k += 1;
            }
            *line.as_mut_ptr().offset(len as isize) = 0;
            status_cb_gr_string(x, y, line.as_ptr(), -1, gr_string_mode);
            i += 1;
            y = y.wrapping_add(font_h);
        }
    }
}

/// 0x42e5c0 status_draw_combat_style.
#[no_mangle]
pub unsafe extern "C" fn rs_status_draw_combat_style() {
    count(C_DRAW_COMBAT_STYLE);
    let pos = addr_of!(status_combat_style_pos);
    let x = t2(pos, 0);
    let y = t2(pos, 1);
    let style = status_cb_ai_get_combat_style(sc());
    color(addr_of_mut!(ui_color_text));
    status_cb_gr_string(x, y, status_cb_localize_string_or_invalid(
        *(addr_of!(ai_combat_style_names) as *const *mut *mut c_char).offset(style as isize)), -1, gr_string_mode);
}

/// 0x42e620 status_refresh_for_character (entry 2 of the per-screen refresh table).
#[no_mangle]
pub unsafe extern "C" fn rs_status_refresh_for_character() {
    count(C_REFRESH_FOR_CHARACTER);
    rs_status_update_species_tab();
    rs_status_build_skill_list();
    rs_status_update_scrollbar();
}
}
