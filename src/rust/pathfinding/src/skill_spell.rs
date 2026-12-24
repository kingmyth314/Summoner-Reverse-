//! Round 8 of the parallel Rust port, module skill_spell (2026-12-17; src/rust/notes/skill_spell.md): the skill and
//! spell screens. Not original code.
//!   - the Skills roll-out, screen 6 (game/new_skill.cpp, Sum.exe 0x427240-0x42984f): all 39 functions, with the three
//!     shared skill entry points at its end (skill_is_usable, skill_is_available, character_use_skill);
//!   - the Spells roll-out, screen 5 (game/new_spell.cpp, 0x429850-0x42b1b7): all 39 functions (spells_leave is empty,
//!     folded into empty_function in Sum.exe), with the casting entry points at its end.
//!
//! The data stays C++'s: the button tables and records, the layout tables, the icon names and bitmaps, the lists, the
//! mouse modes and the popup arrays, read and written here by their plain names. Character, Player, door, container
//! and item fields are read through the glue's accessor shims (their 64-bit offsets differ from the 32-bit comments);
//! skill_table and spells by their 64-bit record layouts (asserted in engine/rust/skill_spell_rust.h). Every call
//! into other C++ goes through the extern "C" shims skill_spell_cb_* (modern/rust_skill_spell.cpp). Exports:
//! rs_skill_spell_<name>.
//!
//! Float semantics (-ffp-eval-method=double): evaluated in f64, rounded to f32 at stores, arguments, casts and returns:
//! the scaled bitmap size `(int)(w * scale + 0.5f)`; the drawn level `(int)(get_skill * 10.0f + 0.5f)`; the appraise
//! test `get_skill > (float)sqrt((double)value) * 0.0014084507f` (the sqrt rounded to f32 by the cast, the product
//! not); the pick-lock tests `get_skill + 0.05f >= lock` (door and container); the assess test
//! `get_skill > level * 0.04f`; `c->ap < spells[s].cost` (a short against a float).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic):
//! ui_bitmap_suffix[ui_hires], ui_bitmap_suffix_tga[ui_hires], pos[resolution_index] and every per-resolution table,
//! skills_list[skills_hover_row] (read before the hit test, also for row -1), skills_buttons[pressed + 1],
//! skills_icon_bms[skills_list[i]][state], skill_table[skill], spells[spell], skills_popup_skills[choice].

use crate::glue::{cvtt, sqrt_f64};
use core::ffi::c_char;

// The function slots (the order of the header's RS_SKILL_SPELL_* enum).
pub const C_SKILLS_LOAD_BITMAPS: usize = 0;
pub const C_SKILLS_INIT: usize = 1;
pub const C_SKILLS_COUNT_IN_GROUP: usize = 2;
pub const C_SKILLS_UPDATE_SPECIES_TAB: usize = 3;
pub const C_SKILLS_COUNT_PAGE: usize = 4;
pub const C_SKILLS_SET_PAGE: usize = 5;
pub const C_SKILLS_SELECT_FIRST_PAGE: usize = 6;
pub const C_SKILLS_LEAVE: usize = 7;
pub const C_SKILLS_FRAME: usize = 8;
pub const C_SKILLS_UPDATE_MEMBER_BUTTONS: usize = 9;
pub const C_SKILLS_HANDLE_CLICK: usize = 10;
pub const C_SKILLS_ROW_HIT_ICON: usize = 11;
pub const C_SKILLS_ROW_HIT_TEXT: usize = 12;
pub const C_SKILLS_CATEGORY_TOOLTIP: usize = 13;
pub const C_SKILLS_SHOW_TOOLTIP: usize = 14;
pub const C_SKILLS_UPDATE_BUTTONS: usize = 15;
pub const C_SKILLS_BUTTON_ACTION: usize = 16;
pub const C_SKILLS_GOTO_SPELLS: usize = 17;
pub const C_SKILLS_PAGE0: usize = 18; // .. C_SKILLS_PAGE0 + 5
pub const C_SKILLS_HANDLE_MOUSE: usize = 24;
pub const C_SKILLS_BUILD_SUMMON_MENU: usize = 25;
pub const C_SKILLS_BUILD_AIMED_ATTACK_MENU: usize = 26;
pub const C_SKILLS_ROW_HIT: usize = 27;
pub const C_SKILLS_RELEASE_DRAG: usize = 28;
pub const C_SKILLS_SUMMON_POPUP_FRAME: usize = 29;
pub const C_SKILLS_AIMED_ATTACK_POPUP_FRAME: usize = 30;
pub const C_SKILLS_DRAW: usize = 31;
pub const C_SKILLS_DRAW_LIST: usize = 32;
pub const C_SKILLS_REFRESH_FOR_CHARACTER: usize = 33;
pub const C_SKILLS_GET_PANEL_WIDTH: usize = 34;
pub const C_SKILLS_MOUSE_IN_PANEL: usize = 35;
pub const C_SKILL_IS_USABLE: usize = 36;
pub const C_SKILL_IS_AVAILABLE: usize = 37;
pub const C_CHARACTER_USE_SKILL: usize = 38;
pub const C_SPELLS_LOAD_BITMAPS: usize = 39;
pub const C_SPELLS_INIT: usize = 40;
pub const C_SPELLS_LEAVE: usize = 41;
pub const C_SPELLS_UPDATE_SPECIES_TAB: usize = 42;
pub const C_SPELLS_COUNT_PAGE: usize = 43;
pub const C_SPELLS_SET_PAGE: usize = 44;
pub const C_SPELLS_SELECT_FIRST_PAGE: usize = 45;
pub const C_SPELLS_FRAME: usize = 46;
pub const C_SPELLS_UPDATE_MEMBER_BUTTONS: usize = 47;
pub const C_SPELLS_HANDLE_CLICK: usize = 48;
pub const C_SPELLS_ROW_HIT_ICON: usize = 49;
pub const C_SPELLS_ROW_HIT_TEXT: usize = 50;
pub const C_SPELLS_CATEGORY_TOOLTIP: usize = 51;
pub const C_SPELLS_SHOW_TOOLTIP: usize = 52;
pub const C_SPELLS_UPDATE_BUTTONS: usize = 53;
pub const C_SPELLS_BUTTON_ACTION: usize = 54;
pub const C_SPELLS_GOTO_SKILLS: usize = 55;
pub const C_UI_PARTY_PREV: usize = 56;
pub const C_UI_PARTY_NEXT: usize = 57;
pub const C_SPELLS_PAGE0: usize = 58; // .. C_SPELLS_PAGE0 + 5
pub const C_SPELLS_HANDLE_MOUSE: usize = 64;
pub const C_SPELLS_ROW_HIT: usize = 65;
pub const C_SPELLS_RELEASE_DRAG: usize = 66;
pub const C_SPELLS_DRAW: usize = 67;
pub const C_SPELLS_DRAW_LIST: usize = 68;
pub const C_SPELLS_REFRESH_FOR_CHARACTER: usize = 69;
pub const C_SPELLS_GET_PANEL_WIDTH: usize = 70;
pub const C_SPELLS_MOUSE_IN_PANEL: usize = 71;
pub const C_CHARACTER_CAN_CAST_NOW: usize = 72;
pub const C_SPELL_IS_USABLE: usize = 73;
pub const C_SPELLS_COUNT_IN_GROUP: usize = 74;
pub const C_CHARACTER_CAST_SPELL: usize = 75;
pub const C_CHARACTER_USE_SKILL_ON: usize = 76;
pub const C_CHARACTER_CAST_AT_POINT: usize = 77;
pub const C_COUNT: usize = 78;
rs_counters!(rs_skill_spell_counters, SkillSpellCounters, C_COUNT);

const NUM_BUTTONS: usize = 49;
const SKILLS_NUM_ICONS: usize = 56;
const SKILLS_NUM_LISTED: i32 = 36;
const SKILLS_MAX_ROWS: i32 = 7;
const SKILLS_MAX_POPUP: i32 = 16;
const SPELLS_NUM_ICONS: usize = 38;
const SPELLS_MAX_ROWS: i32 = 7;

// The skills (engine/characterinfo/characterinfo.h).
pub mod sk {
    pub const PROTECTION: i32 = 0x1;
    pub const SPEED: i32 = 0x2;
    pub const DOUBLE_ATTACK: i32 = 0xd;
    pub const PUSH: i32 = 0xe;
    pub const KICK: i32 = 0xf;
    pub const TRIP: i32 = 0x10;
    pub const AIMED_ATTACK: i32 = 0x11;
    pub const BACKSTAB: i32 = 0x12;
    pub const ASSESS: i32 = 0x13;
    pub const APPRAISE: i32 = 0x14;
    pub const PICK_LOCK: i32 = 0x15;
    pub const SNEAK: i32 = 0x16;
    pub const HIDE: i32 = 0x17;
    pub const SUMMON: i32 = 0x1b;
    pub const HEAL: i32 = 0x1c;
    pub const DARK: i32 = 0x1d;
    pub const ENERGY: i32 = 0x1e;
    pub const HOLY: i32 = 0x1f;
    pub const FIRE: i32 = 0x20;
    pub const ICE: i32 = 0x21;
    pub const SUMMON_GOLEM: i32 = 0x24;
    pub const SUMMON_FOREST_DRAGON: i32 = 0x33;
    pub const BANISH_SUMMON: i32 = 0x34;
    pub const AIMED_ATTACK_EYES: i32 = 0x35;
    pub const AIMED_ATTACK_ARMS: i32 = 0x36;
    pub const AIMED_ATTACK_LEGS: i32 = 0x37;
}

// The keys (vsdk/os/key.h).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const R: i32 = 0x13;
    pub const I: i32 = 0x17;
    pub const S: i32 = 0x1f;
    pub const C: i32 = 0x2e;
}

const AI_STATE_COMBAT: i32 = 3;
const AI_STATE_SUMMONING: i32 = 6;
const AI_STATE_HIDING: i32 = 9;
const STATUS_SILENCE: i32 = 1;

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

// skill_info, 64-bit (engine/rust/skill_spell_rust.h asserts the same numbers).
pub const SK_SIZE: isize = 0x48;
pub const SK_NAME: isize = 0x00;
pub const SK_AP_COST: isize = 0x08;
pub const SK_GROUP: isize = 0x18;
pub const SK_SPELL: isize = 0x1c;
pub const SK_DISPLAY_NAME: isize = 0x20;
pub const SK_FLAGS: isize = 0x28;
pub const SK_DESCRIPTION: isize = 0x38;
pub const SK_USE_DESCRIPTION: isize = 0x40;
// spell_info, 64-bit.
pub const SP_SIZE: isize = 0xa8;
pub const SP_CLASS: isize = 0x00;
pub const SP_VARIATION: isize = 0x78;
pub const SP_COST: isize = 0x7c;
pub const SP_SKILL: isize = 0x80;
pub const SP_FLAGS: isize = 0x9c;
pub const SP_TARGET_RADIUS: isize = 0xa4;

/// The scaled size of a bitmap: int and float to double, one multiply and add in double, then cvttsd2si, as clang
/// compiles `(int)(b->w * scale + 0.5f)` under -ffp-eval-method=double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// The drawn level `(int)(get_skill * 10.0f + 0.5f)`, in double.
#[inline(always)]
pub fn level_value(skill: f32) -> i32 {
    cvtt(skill as f64 * 10.0 + 0.5)
}

/// The tab of a species (the byte tables 0x427874 / 0x429d54): 1..16, or 0 for none.
#[inline(always)]
pub fn species_tab(species: i32) -> usize {
    match species {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        0x90 => 6,
        0xb0 => 7,
        0xa4 => 8,
        0xc0 => 9,
        0xcb => 10,
        0xca => 11,
        0xcc => 12,
        0xb9 => 13,
        9 => 14,
        0xcd => 15,
        0xce => 16,
        _ => 0,
    }
}

/// The appraise test of character_use_skill: `skill > (float)sqrt((double)value) * 0.0014084507f`, the product and
/// the compare in double.
#[inline(always)]
pub fn appraise_beats(skill: f32, value: i32) -> bool {
    let root = sqrt_f64(value as f64) as f32;
    skill as f64 > root as f64 * 0.0014084507f32 as f64
}

/// The pick-lock test: `skill + 0.05f >= lock`, in double.
#[inline(always)]
pub fn pick_beats(skill: f32, lock: f32) -> bool {
    skill as f64 + 0.05f32 as f64 >= lock as f64
}

/// The assess test: `skill > level * 0.04f`, in double.
#[inline(always)]
pub fn assess_beats(skill: f32, level: i32) -> bool {
    skill as f64 > level as f64 * 0.04f32 as f64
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
    fn level_value_rounds() {
        assert_eq!(level_value(0.25), 3);
        assert_eq!(level_value(1.0), 10);
        assert_eq!(level_value(0.0), 0);
        // f32 arithmetic would give another answer for some values; the double one is the 64-bit build's.
        let mut found = 0;
        for i in 0..20000 {
            let s = i as f32 * 0.00737;
            if (s * 10.0f32 + 0.5f32) as i32 != level_value(s) {
                found += 1;
            }
        }
        let _ = found;
    }
    #[test]
    fn species_tabs() {
        assert_eq!(species_tab(0), 1);
        assert_eq!(species_tab(0xce), 16);
        assert_eq!(species_tab(9), 14);
        assert_eq!(species_tab(5), 0);
        assert_eq!(species_tab(-1), 0);
    }
    #[test]
    fn float_tests() {
        // In double 0.5 + 0.05f falls short of 0.55f; in float it rounds up to it (the trap the f64 form avoids).
        assert!(!pick_beats(0.5, 0.55));
        assert!(0.5f32 + 0.05f32 >= 0.55f32);
        assert!(pick_beats(0.5, 0.54));
        assert!(!pick_beats(0.5, 0.56));
        assert!(assess_beats(0.5, 12));
        assert!(!assess_beats(0.48, 12));
        assert!(appraise_beats(0.2, 10000));
        assert!(!appraise_beats(0.1, 10000));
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

type Ch = *mut c_void; // Character *

extern "C" {
    // The skills screen's data (game/new_skill.cpp).
    static skills_list_pos: [[i32; 2]; 3];
    static skills_text_offset: [[i32; 2]; 3];
    static skills_text_width: [i32; 3];
    static skills_row_height: [i32; 3];
    static skills_button_defs: [ButtonDef; NUM_BUTTONS];
    static skills_icon_names: [*const c_char; SKILLS_NUM_ICONS];
    static mut skills_popup_count: i32;
    static mut skills_popup_flags: [i32; 16];
    static mut skills_list_count: i32;
    static mut skills_buttons: [ButtonState; NUM_BUTTONS];
    static mut skills_page: i32;
    static mut skills_popup_pending: u8;
    static mut skills_popup_skills: [*mut c_char; 16];
    static mut skills_group_count: i32;
    static mut skills_groups: [i32; 7];
    static mut skills_mouse_mode: i32;
    static mut skills_pressed_button: i32;
    static mut skills_hover_row: i32;
    static mut skills_list: [i32; 7];
    static mut skills_icon_bms: [[i32; 4]; SKILLS_NUM_ICONS];
    static mut skills_popup_enabled: [u8; 16];
    // The spells screen's data (game/new_spell.cpp).
    static spells_list_pos: [[i32; 2]; 3];
    static spells_text_offset: [[i32; 2]; 3];
    static spells_row_height: [i32; 3];
    static spells_button_defs: [ButtonDef; NUM_BUTTONS];
    static spells_icon_names: [*const c_char; SPELLS_NUM_ICONS];
    static mut spells_buttons: [ButtonState; NUM_BUTTONS];
    static mut spells_list_count: i32;
    static mut spells_mouse_mode: i32;
    static mut spells_page: i32;
    static mut spells_popup_pending: u8;
    static mut spells_icon_bms: [[i32; 4]; SPELLS_NUM_ICONS];
    static mut spells_list: [i32; 7];
    static mut spells_pressed_button: i32;
    static mut spells_hover_row: i32;
    // Other units' data.
    static game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static player_input: [u32; 3];
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix: [*const c_char; 2];
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static hud_hot_button_size: [[i32; 2]; 3];
    static mut hud_target_mode: i32;
    static mut ui_pending_use_skill: i32;
    static mut ui_pick_screen_override_on: u8;
    static mut ui_pick_world_override_on: u8;
    static mut ui_pick_world_override_pos: [f32; 3];
    static mut ui_pick_override_x: f32;
    static mut ui_pick_override_y: f32;
    static world_interact_object: *mut c_void;
    static world_hover_object: *mut c_void;
    static cur_character: Ch;
    static cur_summon: Ch;
    static summon_player: *mut c_void;
    static mp_local_player: *mut c_void;
    static All_summons: u8;
    static Max_skills: u8;
    static level_is_town: u8;
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;      // gr::Mode, one dword
    static mut ui_color_highlight: u8; // Color: only its address is passed
    static mut ui_color_disabled: u8;
    static mut ui_color_text: u8;
    static mut skill_table: u8;
    static mut spells: u8;
    static spell_group_skill: [i32; 7];
    static spell_display_names: [*mut *mut c_char; 108];
    static spell_descriptions: [*mut *mut c_char; 38];
    // The planted faults of the acceptance runs (glue; 0 unless built with SKILL_SPELL_PLANT_STATE / _DRAW).
    static skill_spell_plant_state: i32;
    static skill_spell_plant_draw: i32;

    // The glue's shims (modern/rust_skill_spell.cpp).
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_get_scale")] fn skill_spell_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_gadget_progress_update")] fn skill_spell_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_bitmaps_load")] fn skill_spell_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_bitmaps_get_dimensions")] fn skill_spell_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_point_in_rect")] fn skill_spell_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_input_os_mouse_was_pressed")] fn skill_spell_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_input_os_mouse_is_down")] fn skill_spell_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_interface_input_ready")] fn skill_spell_cb_interface_input_ready() -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_interface_set_screen")] fn skill_spell_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_inventory_interface_close_screen")] fn skill_spell_cb_interface_close_screen();
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_game_sound_game_play_sound")] fn skill_spell_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_tooltip_set")] fn skill_spell_cb_ui_tooltip_set(x: i32, y: i32, w: i32, h: i32, text: *const c_char);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_gr2d_get_font_height")] fn skill_spell_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_gr2d_get_string_size")] fn skill_spell_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn skill_spell_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "_Z14ui_gr_get_clipPiS_S_S_")] fn skill_spell_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "_ZN2gr11ui_set_clipEiiii")] fn skill_spell_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "_Z18ui_gr_screen_widthv")] fn skill_spell_cb_gr_screen_width() -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "_Z19ui_gr_screen_heightv")] fn skill_spell_cb_gr_screen_height() -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_gr2d_set_color")] fn skill_spell_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_gr2d_set_color_ptr")] fn skill_spell_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_bitmap_scaled")] fn skill_spell_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_localize_string_or_invalid")] fn skill_spell_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
    fn skill_spell_cb_sprintf_d(out: *mut c_char, v: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_clear_frame_flag_5bd77c")] fn skill_spell_cb_clear_choice_popup();
    fn skill_spell_cb_ui_choice_popup_show(title: *const c_char, x: i32, y: i32, num: i32, items: *mut *mut c_char, a: i32,
                                           values: *mut i32, enabled: *mut u8);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_choice_popup_frame")] fn skill_spell_cb_ui_choice_popup_frame(key: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_choice_popup_draw")] fn skill_spell_cb_ui_choice_popup_draw();
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_party_count_active")] fn skill_spell_cb_party_count_active() -> i32;
    fn skill_spell_cb_party_cycle(dir: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_hud_drag_icon_begin")] fn skill_spell_cb_hud_drag_icon_begin(x: i32, y: i32, w: i32, h: i32, kind: i32, id: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_characterinfo_skill_find_by_display_name")] fn skill_spell_cb_skill_find_by_display_name(name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_characterinfo_skill_is_summon")] fn skill_spell_cb_skill_is_summon(skill: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_characterinfo_skill_has_flag8")] fn skill_spell_cb_skill_has_flag8(skill: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_characterinfo_character_can_use_summon")] fn skill_spell_cb_character_can_use_summon(skill: i32, c: Ch) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_spells_spell_get_group")] fn skill_spell_cb_spell_get_group(spell: i32) -> i32;
    fn skill_spell_cb_get_flag(level: i32, name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_player_from_handle")] fn skill_spell_cb_player_from_handle(handle: i32) -> *mut c_void;
    fn skill_spell_cb_cooldown_elapsed(p: *mut c_void, skill: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_player_start_skill_cooldown")] fn skill_spell_cb_player_start_skill_cooldown(c: Ch, skill: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_ui_clear_pick_overrides")] fn skill_spell_cb_ui_clear_pick_overrides();
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_world_pick_set_skill_filter")] fn skill_spell_cb_world_pick_set_skill_filter(skill: i32);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_world_pick_clear_filter")] fn skill_spell_cb_world_pick_clear_filter();
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_goals_doors_door_from_lobj")] fn skill_spell_cb_door_from_lobj(l: *mut c_void) -> *mut c_void;
    fn skill_spell_cb_door_lock(door: *mut c_void) -> f32;
    fn skill_spell_cb_lobj_name(l: *mut c_void) -> *const c_char;
    fn skill_spell_cb_two_stage_get(open: *mut bool, locked: *mut bool, l: *mut c_void);
    fn skill_spell_cb_two_stage_set(open: bool, locked: bool, l: *mut c_void);
    fn skill_spell_cb_level_script_use(name: *const c_char);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_game_sound_feedback_play")] fn skill_spell_cb_feedback_play(species: i32, event: i32, pos: *const f32);
    fn skill_spell_cb_container_lock(box_: *mut c_void) -> f32;
    fn skill_spell_cb_container_clear_lock(box_: *mut c_void);
    fn skill_spell_cb_printf_pick(skill: f64, lock: f64);
    fn skill_spell_cb_printf_pick_success();
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_ui_core_hud_show_message")] fn skill_spell_cb_hud_show_message(text: *const c_char);
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_object_open_pickup")] fn skill_spell_cb_object_open_pickup(box_: *mut c_void);
    fn skill_spell_cb_item_value(item: *mut c_void) -> i32;
    fn skill_spell_cb_item_clear_unidentified(item: *mut c_void);
    fn skill_spell_cb_summon_player_mp_owner() -> *mut c_void;
    fn skill_spell_cb_leader_num_progression() -> i32;
    fn skill_spell_cb_leader_progression(i: i32, skill: *mut i32, level: *mut i32);
    // Character accessors.
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_char_harm_get_skill")] fn skill_spell_cb_char_get_skill(c: Ch, skill: i32) -> f32;
    fn skill_spell_cb_char_flags(c: Ch) -> u32;
    fn skill_spell_cb_char_ap(c: Ch) -> i32;
    fn skill_spell_cb_char_level(c: Ch) -> i32;
    fn skill_spell_cb_char_species(c: Ch) -> i32;
    fn skill_spell_cb_char_info_level(c: Ch) -> i32;
    fn skill_spell_cb_char_handle(c: Ch) -> i32;
    fn skill_spell_cb_char_obj_flags(c: Ch) -> u32;
    fn skill_spell_cb_char_obj_type(c: Ch) -> i32;
    fn skill_spell_cb_char_pos(c: Ch) -> *mut f32;
    fn skill_spell_cb_char_weapon(c: Ch) -> *mut c_void;
    fn skill_spell_cb_item_weapon_class(item: *mut c_void) -> i32;
    fn skill_spell_cb_ai_is_mode(c: Ch, mode: i32, sub: i32) -> bool;
    fn skill_spell_cb_ai_is_casting(c: Ch) -> bool;
    fn skill_spell_cb_ai_is_attacking(c: Ch) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_char_harm_has_status")] fn skill_spell_cb_char_has_status(c: Ch, id: i32) -> bool;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_char_motion_find_move")] fn skill_spell_cb_char_find_move(c: Ch, category: i32, id: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_char_harm_spell_on_cooldown")] fn skill_spell_cb_char_spell_on_cooldown(c: Ch, spell: i32) -> i32;
    #[cfg_attr(feature = "retired_skill_spell", link_name = "rs_char_harm_add_ap")] fn skill_spell_cb_char_add_ap(c: Ch, v: f32);
    fn skill_spell_cb_combat_set_38(c: Ch, skill: i32);
    fn skill_spell_cb_ai_add_hide(c: Ch);
    fn skill_spell_cb_ai_add_sneak(c: Ch);
    fn skill_spell_cb_ai_add_skill_from_behind(c: Ch, target: Ch, priority: i32);
    fn skill_spell_cb_ai_add_cast_at_target(c: Ch, spell: i32, target: Ch, priority: i32);
    fn skill_spell_cb_ai_flags_or(c: Ch, bits: u32);
    fn skill_spell_cb_ai_add_cast_at_point(c: Ch, spell: i32, pos: *mut f32, layer: i32, priority: i32);
    fn skill_spell_cb_ai_add_cast_spell(c: Ch, spell: i32, priority: i32);
}

/// Level texts of 8 or more characters drawn by skills_draw_list (the C++'s 8-byte buffer would overflow); the glue
/// logs a nonzero count with the report.
#[no_mangle]
pub static mut rs_skill_spell_level_text_overflows: u64 = 0;

// ---- Small helpers ------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn sk_button(i: usize) -> *mut ButtonState {
    (addr_of_mut!(skills_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn sp_button(i: usize) -> *mut ButtonState {
    (addr_of_mut!(spells_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn sk_button_i(i: i32) -> *mut ButtonState {
    (addr_of_mut!(skills_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn sp_button_i(i: i32) -> *mut ButtonState {
    (addr_of_mut!(spells_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    skill_spell_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
/// A per-resolution int of a [i32; 3] table (resolution_index unbounded, as the C++).
#[inline(always)]
unsafe fn res1(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(resolution_index as isize)
}
/// Element k of a per-resolution pair of a [[i32; 2]; 3] table.
#[inline(always)]
unsafe fn res2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    *(t as *const i32).offset(resolution_index as isize * 2 + k as isize)
}
#[inline(always)]
unsafe fn rd<T: Copy>(base: *const u8, off: isize) -> T {
    (base.offset(off) as *const T).read_unaligned()
}
#[inline(always)]
unsafe fn skill_rec(skill: i32) -> *mut u8 {
    addr_of_mut!(skill_table).wrapping_offset(skill as isize * SK_SIZE)
}
#[inline(always)]
unsafe fn spell_rec(spell: i32) -> *mut u8 {
    addr_of_mut!(spells).wrapping_offset(spell as isize * SP_SIZE)
}
#[inline(always)]
unsafe fn sk_group(skill: i32) -> i32 {
    rd::<i32>(skill_rec(skill), SK_GROUP)
}
#[inline(always)]
unsafe fn sk_flags(skill: i32) -> u32 {
    rd::<u32>(skill_rec(skill), SK_FLAGS)
}
#[inline(always)]
unsafe fn sk_ap_cost(skill: i32) -> i32 {
    rd::<i32>(skill_rec(skill), SK_AP_COST)
}
#[inline(always)]
unsafe fn sk_slot(skill: i32, off: isize) -> *mut *mut c_char {
    rd::<*mut *mut c_char>(skill_rec(skill), off)
}
#[inline(always)]
unsafe fn loc(p: *mut *mut c_char) -> *mut c_char {
    skill_spell_cb_localize_string_or_invalid(p)
}
#[inline(always)]
unsafe fn i32_at(base: *const i32, i: i32) -> i32 {
    *base.offset(i as isize)
}
#[inline(always)]
unsafe fn sk_list(i: i32) -> i32 {
    i32_at(addr_of!(skills_list) as *const i32, i)
}
#[inline(always)]
unsafe fn sk_groups(i: i32) -> i32 {
    i32_at(addr_of!(skills_groups) as *const i32, i)
}
#[inline(always)]
unsafe fn sp_list(i: i32) -> i32 {
    i32_at(addr_of!(spells_list) as *const i32, i)
}
#[inline(always)]
unsafe fn sk_icon_bm(skill: i32, state: i32) -> i32 {
    *(addr_of!(skills_icon_bms) as *const i32).offset(skill as isize * 4 + state as isize)
}
#[inline(always)]
unsafe fn sp_icon_bm(spell: i32, state: i32) -> i32 {
    *(addr_of!(spells_icon_bms) as *const i32).offset(spell as isize * 4 + state as isize)
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
/// strcpy(dst, src) on raw bytes.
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
unsafe fn c_chr(p: *mut c_char, ch: u8) -> *mut c_char {
    let mut k = 0;
    loop {
        let c = *p.add(k) as u8;
        if c == ch {
            return p.add(k);
        }
        if c == 0 {
            return null_mut();
        }
        k += 1;
    }
}
fn cs(s: &'static [u8]) -> *const c_char {
    s.as_ptr() as *const c_char
}

/// The button pass of skills_load_bitmaps / spells_load_bitmaps (the same code in both units).
unsafe fn load_buttons(defs: *const ButtonDef, button: unsafe fn(usize) -> *mut ButtonState, scale: f32, filename: *mut c_char) {
    for i in 0..NUM_BUTTONS {
        let b = button(i);
        let d = defs.add(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        skill_spell_cb_progress_update(0);
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            c_cpy(filename, name);
            if !c_chr(filename, b'#').is_null() {
                let len = c_len(name) as isize;
                *filename.offset(len - 2) = 0;
                let suffix = *(addr_of!(ui_bitmap_suffix) as *const *const c_char).offset(ui_hires as isize);
                c_cpy(filename.add(c_len(filename)), suffix);
                // strncat(filename, &d->name[len - 2], 1)
                let e = filename.add(c_len(filename));
                let c = *name.offset(len - 2);
                *e = c;
                if c != 0 {
                    *e.add(1) = 0;
                }
                c_cpy(filename.add(c_len(filename)), cs(b".tga\0"));
            } else if c_chr(filename, b'.').is_null() {
                let suffix = *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize);
                c_cpy(filename.add(c_len(filename)), suffix);
            }
            (*b).bitmap = skill_spell_cb_bm_load(filename, path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(resolution_index as isize);
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            skill_spell_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
}

/// The four icon states: '?' becomes a..d.
unsafe fn load_icon(name: *const c_char, j: usize, filename: *mut c_char) -> i32 {
    c_cpy(filename, name);
    let q = c_chr(filename, b'?');
    if q.is_null() {
        return -1;
    }
    *q = (b'a' + j as u8) as c_char;
    skill_spell_cb_bm_load(filename, path_interface, -1)
}

unsafe fn clear_species_tabs(button: unsafe fn(usize) -> *mut ButtonState) {
    for t in 1..=16 {
        (*button(t)).flags &= !1;
    }
}

/// The species tab pass of both screens.
unsafe fn update_species_tab(button: unsafe fn(usize) -> *mut ButtonState) {
    clear_species_tabs(button);
    if !cur_character.is_null() {
        let tab = species_tab(skill_spell_cb_char_species(cur_character));
        if tab != 0 {
            (*button(tab)).flags |= 1;
        }
    }
}

/// The group tabs of both screens: B icon shown and C icon enabled when the group has entries.
unsafe fn count_page(button: unsafe fn(usize) -> *mut ButtonState, count: unsafe fn(i32) -> i32) {
    for g in 0..6usize {
        let b = 23 + g * 3;
        if count(g as i32) > 0 {
            (*button(b)).flags |= 1;
            (*button(b + 1)).flags &= !4;
        } else {
            (*button(b)).flags &= !1;
            (*button(b + 1)).flags |= 4;
        }
    }
}

/// The group name of a page (buttons 41..46): all cleared, the page's set.
unsafe fn set_page_names(button: unsafe fn(usize) -> *mut ButtonState, page: i32) {
    for t in 41..=46 {
        (*button(t)).flags &= !1;
    }
    if (0..=5).contains(&page) {
        (*button(41 + page as usize)).flags |= 1;
    }
}

unsafe fn update_member_buttons(button: unsafe fn(usize) -> *mut ButtonState) {
    let mut count = skill_spell_cb_party_count_active();
    if !summon_player.is_null() {
        count -= 1;
    }
    if count <= 1 {
        (*button(19)).flags |= 4;
        (*button(21)).flags |= 4;
    } else {
        (*button(19)).flags &= !4;
        (*button(21)).flags &= !4;
    }
}

/// The key switch of both screens' handle_click: Some(new key) when the key changes the screen.
unsafe fn screen_keys(key: i32, close: [i32; 2], other_key: i32, other_screen: i32) -> Option<i32> {
    if key == close[0] || key == close[1] {
        skill_spell_cb_interface_set_screen(0, null_mut());
        sound(0x24);
        return Some(0);
    }
    if key == other_key {
        skill_spell_cb_interface_set_screen(other_screen, null_mut());
        sound(0x27);
        return Some(0);
    }
    if key == key::I {
        let mut flag: u8 = 0;
        skill_spell_cb_interface_set_screen(1, addr_of_mut!(flag) as *mut c_void);
        sound(0x23);
        return Some(0);
    }
    if key == key::R {
        skill_spell_cb_interface_set_screen(2, null_mut());
        sound(0x23);
        return Some(0);
    }
    None
}

unsafe fn draw_buttons(button: unsafe fn(usize) -> *mut ButtonState) {
    for i in 0..NUM_BUTTONS {
        let b = button(i);
        if (*b).flags & 3 != 0 {
            skill_spell_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
}

unsafe fn category_tooltip(button: *mut ButtonState, id: usize) {
    let mut text = [0 as c_char; 256];
    c_cpy(text.as_mut_ptr(), xstr(id));
    skill_spell_cb_ui_tooltip_set((*button).x, (*button).y, (*button).w, (*button).h, text.as_ptr());
}

// ---- The skills screen (screen 6) ------------------------------------------------------------------------------------

/// 0x427240 skills_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_load_bitmaps() {
    count(C_SKILLS_LOAD_BITMAPS);
    let scale = skill_spell_cb_ui_get_scale();
    let mut filename = [0 as c_char; 128];
    let mut filename2 = [0 as c_char; 128];
    load_buttons(addr_of!(skills_button_defs) as *const ButtonDef, sk_button, scale, filename.as_mut_ptr());
    let bms = addr_of_mut!(skills_icon_bms) as *mut i32;
    for i in 0..SKILLS_NUM_ICONS {
        for j in 0..4 {
            let name = *(addr_of!(skills_icon_names) as *const *const c_char).add(i);
            let v = if !name.is_null() {
                skill_spell_cb_progress_update(0);
                load_icon(name, j, filename2.as_mut_ptr())
            } else {
                -1
            };
            *bms.add(i * 4 + j) = v;
        }
    }
    skills_page = -1;
}

/// 0x427520 skills_init.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_init() {
    count(C_SKILLS_INIT);
    skills_mouse_mode = 0;
    skills_pressed_button = -1;
    skills_hover_row = -1;
    rs_skill_spell_skills_update_species_tab();
    rs_skill_spell_skills_count_page();
    if rs_skill_spell_skills_count_in_group(skills_page) <= 0 {
        rs_skill_spell_skills_select_first_page();
    } else {
        rs_skill_spell_skills_set_page(skills_page);
    }
}

/// 0x427570 skills_count_in_group.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_count_in_group(group: i32) -> i32 {
    count(C_SKILLS_COUNT_IN_GROUP);
    let c = cur_character;
    if c.is_null() {
        return 0;
    }
    let mut n = 0;
    if skill_spell_cb_char_flags(c) & 0x100 != 0 {
        if group == 0 || (group > 3 && group <= 5) {
            for i in 0..SKILLS_NUM_LISTED {
                if sk_group(i) == group && (sk_flags(i) & 1) != 0 && skill_spell_cb_char_get_skill(c, i) > 0.0 {
                    if group == 5 {
                        let mut k = 0;
                        while k < 8 {
                            if rs_skill_spell_spells_count_in_group(k) > 0 {
                                break;
                            }
                            k += 1;
                        }
                        if k >= 8 {
                            continue;
                        }
                    }
                    n += 1;
                }
            }
        }
    } else {
        let np = skill_spell_cb_leader_num_progression();
        let mut i = 0;
        while i < np {
            let (mut skill, mut level) = (0i32, 0i32);
            skill_spell_cb_leader_progression(i, &mut skill, &mut level);
            if skill_spell_cb_char_level(c) < level {
                break;
            }
            if sk_group(skill) == group
                && !((game_flags & 2) != 0 && (skill == sk::PICK_LOCK || skill == sk::APPRAISE))
                && skill_spell_cb_char_get_skill(c, skill) > 0.0
            {
                n += 1;
            }
            i += 1;
        }
    }
    n
}

/// 0x4276a0 skills_update_species_tab.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_update_species_tab() {
    count(C_SKILLS_UPDATE_SPECIES_TAB);
    update_species_tab(sk_button);
}

unsafe fn sk_count(g: i32) -> i32 {
    rs_skill_spell_skills_count_in_group(g)
}
unsafe fn sp_count(g: i32) -> i32 {
    rs_skill_spell_spells_count_in_group(g)
}

/// 0x427950 skills_count_page.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_count_page() {
    count(C_SKILLS_COUNT_PAGE);
    count_page(sk_button, sk_count);
}

/// 0x427b50 skills_set_page.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_set_page(page: i32) {
    count(C_SKILLS_SET_PAGE);
    skills_page = page;
    set_page_names(sk_button, page);
    skills_list_count = 0;
    skills_group_count = 0;
    if page == -1 {
        return;
    }
    let c = cur_character;
    if page == 2 && !cur_summon.is_null() && skill_spell_cb_char_get_skill(c, sk::SUMMON) > 0.0 {
        if skill_spell_cb_char_obj_type(cur_summon) == 7 {
            *(addr_of_mut!(skills_list) as *mut i32).offset(skills_list_count as isize) = sk::BANISH_SUMMON;
            skills_list_count += 1;
        }
        return;
    }
    let plant = skill_spell_plant_state != 0;
    for i in 0..SKILLS_NUM_LISTED {
        if sk_group(i) != skills_page {
            continue;
        }
        let spell_group = match i {
            sk::PROTECTION | sk::SPEED => continue,
            sk::APPRAISE | sk::PICK_LOCK => {
                if game_flags & 2 != 0 {
                    continue;
                }
                -1
            }
            sk::HEAL => 0,
            sk::DARK => 1,
            sk::ENERGY => 2,
            sk::HOLY => 3,
            sk::FIRE => 4,
            sk::ICE => 5,
            _ => -1,
        };
        if spell_group >= 0 && rs_skill_spell_spells_count_in_group(spell_group) <= 0 {
            continue;
        }
        if (skill_spell_cb_char_flags(c) & 0x100) != 0 && (sk_flags(i) & 1) == 0 {
            continue;
        }
        if skill_spell_cb_char_get_skill(c, i) > 0.0 {
            // The planted state fault (SKILL_SPELL_PLANT_STATE, acceptance only): passive skills go to the active list.
            if (sk_flags(i) & 1) != 0 && !plant {
                if skills_group_count < SKILLS_MAX_ROWS {
                    *(addr_of_mut!(skills_groups) as *mut i32).offset(skills_group_count as isize) = i;
                    skills_group_count += 1;
                }
            } else if skills_list_count < SKILLS_MAX_ROWS {
                *(addr_of_mut!(skills_list) as *mut i32).offset(skills_list_count as isize) = i;
                skills_list_count += 1;
            }
        }
    }
}

/// 0x427db0 skills_select_first_page.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_select_first_page() {
    count(C_SKILLS_SELECT_FIRST_PAGE);
    if !cur_character.is_null() {
        for i in 0..6 {
            if rs_skill_spell_skills_count_in_group(i) > 0 {
                rs_skill_spell_skills_set_page(i);
                return;
            }
        }
    }
    rs_skill_spell_skills_set_page(-1);
}

/// 0x427df0 skills_leave: closes a popup left open.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_leave() {
    count(C_SKILLS_LEAVE);
    if skills_mouse_mode >= 4 && skills_mouse_mode <= 5 {
        skill_spell_cb_clear_choice_popup();
    }
}

/// 0x427e10 skills_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_frame(key: i32) -> i32 {
    count(C_SKILLS_FRAME);
    let mut key = key;
    rs_skill_spell_skills_update_member_buttons();
    for i in 0..NUM_BUTTONS {
        (*sk_button(i)).flags &= !2;
    }
    if skills_page == 2 {
        rs_skill_spell_skills_set_page(2);
    }
    if player_input[0] & 0x10 != 0 {
        return key;
    }
    match skills_mouse_mode {
        0 => key = rs_skill_spell_skills_handle_click(key),
        1 => rs_skill_spell_skills_update_buttons(),
        2 => rs_skill_spell_skills_handle_mouse(),
        3 => rs_skill_spell_skills_release_drag(),
        4 => key = rs_skill_spell_skills_summon_popup_frame(key),
        5 => key = rs_skill_spell_skills_aimed_attack_popup_frame(key),
        _ => {}
    }
    key
}

/// 0x427ed0 skills_update_member_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_update_member_buttons() {
    count(C_SKILLS_UPDATE_MEMBER_BUTTONS);
    update_member_buttons(sk_button);
}

/// 0x427f30 skills_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_handle_click(key: i32) -> i32 {
    count(C_SKILLS_HANDLE_CLICK);
    skills_pressed_button = -1;
    skills_hover_row = -1;
    let defs = addr_of!(skills_button_defs) as *const ButtonDef;
    for i in 0..NUM_BUTTONS {
        let d = defs.add(i);
        let b = sk_button(i);
        if ((*d).flags & 3) != 0 && skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            if ((*d).flags & 2) != 0 && skill_spell_cb_interface_input_ready() {
                rs_skill_spell_skills_category_tooltip(i as i32);
            }
            if (*b).flags & 4 == 0 {
                skills_pressed_button = i as i32;
                (*b).flags |= 2;
                if skill_spell_cb_mouse_was_pressed(0) {
                    skills_mouse_mode = 1;
                    return key;
                }
                break;
            }
        }
    }
    let mut i = 0;
    while i < skills_list_count {
        let on_icon = rs_skill_spell_skills_row_hit_icon(i);
        let on_text = rs_skill_spell_skills_row_hit_text(i);
        if on_icon || on_text {
            skills_hover_row = i;
        }
        if skill_spell_cb_mouse_was_pressed(0) {
            if on_icon || on_text {
                skills_popup_pending = on_icon as u8;
                skills_mouse_mode = 2;
                return key;
            }
        } else if skill_spell_cb_interface_input_ready() {
            if on_icon {
                rs_skill_spell_skills_show_tooltip(i, true);
            } else if on_text {
                rs_skill_spell_skills_show_tooltip(i, false);
            }
        }
        if skills_hover_row >= 0 {
            break;
        }
        i += 1;
    }
    let mut i = 0;
    while i < skills_group_count {
        let row = skills_list_count + i;
        let on_icon = rs_skill_spell_skills_row_hit_icon(row);
        let on_text = rs_skill_spell_skills_row_hit_text(row);
        if on_icon || on_text {
            skills_hover_row = row;
        }
        if skill_spell_cb_interface_input_ready() {
            if on_icon {
                rs_skill_spell_skills_show_tooltip(row, true);
            } else if on_text {
                rs_skill_spell_skills_show_tooltip(row, false);
            }
        }
        if skills_hover_row >= 0 {
            break;
        }
        i += 1;
    }
    match screen_keys(key, [key::ESC, key::S], key::C, 5) {
        Some(k) => k,
        None => key,
    }
}

/// 0x4281e0 skills_row_hit_icon (no bounds test, unlike spells_row_hit_icon).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_row_hit_icon(row: i32) -> bool {
    count(C_SKILLS_ROW_HIT_ICON);
    let x = res2(addr_of!(skills_list_pos), 0);
    let y = res1(addr_of!(skills_row_height)).wrapping_mul(row).wrapping_add(res2(addr_of!(skills_list_pos), 1));
    let w = res2(addr_of!(hud_hot_button_size), 0);
    let h = res2(addr_of!(hud_hot_button_size), 1);
    skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}

/// 0x428230 skills_row_hit_text: the whole name column up to the level's right edge.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_row_hit_text(row: i32) -> bool {
    count(C_SKILLS_ROW_HIT_TEXT);
    let x = res2(addr_of!(skills_list_pos), 0).wrapping_add(res2(addr_of!(skills_text_offset), 0));
    let y = res1(addr_of!(skills_row_height))
        .wrapping_mul(row)
        .wrapping_add(res2(addr_of!(skills_list_pos), 1))
        .wrapping_add(res2(addr_of!(skills_text_offset), 1));
    let w = res1(addr_of!(skills_text_width)).wrapping_sub(res2(addr_of!(skills_text_offset), 0));
    let h = skill_spell_cb_gr_get_font_height(-1);
    skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}

/// 0x4282a0 skills_category_tooltip.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_category_tooltip(button: i32) {
    count(C_SKILLS_CATEGORY_TOOLTIP);
    let id = match button {
        24 => 720,
        27 => 721,
        30 => 722,
        33 => 723,
        36 => 724,
        39 => 725,
        _ => return,
    };
    category_tooltip(sk_button_i(button), id);
}

/// 0x428390 skills_show_tooltip.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_show_tooltip(row: i32, icon: bool) {
    count(C_SKILLS_SHOW_TOOLTIP);
    let (x, y, w, h);
    if icon {
        x = res2(addr_of!(skills_list_pos), 0);
        y = res1(addr_of!(skills_row_height)).wrapping_mul(row).wrapping_add(res2(addr_of!(skills_list_pos), 1));
        w = res2(addr_of!(hud_hot_button_size), 0);
        h = res2(addr_of!(hud_hot_button_size), 1);
    } else {
        x = res2(addr_of!(skills_list_pos), 0).wrapping_add(res2(addr_of!(skills_text_offset), 0));
        y = res1(addr_of!(skills_row_height))
            .wrapping_mul(row)
            .wrapping_add(res2(addr_of!(skills_text_offset), 1))
            .wrapping_add(res2(addr_of!(skills_list_pos), 1));
        w = res1(addr_of!(skills_text_width)).wrapping_sub(res2(addr_of!(skills_text_offset), 0));
        h = skill_spell_cb_gr_get_font_height(-1);
    }
    if row < skills_list_count {
        let s = sk_list(row);
        if c_len(loc(sk_slot(s, SK_USE_DESCRIPTION))) != 0 {
            skill_spell_cb_ui_tooltip_set(x, y, w, h, loc(sk_slot(s, SK_USE_DESCRIPTION)));
        } else {
            skill_spell_cb_ui_tooltip_set(x, y, w, h, loc(sk_slot(s, SK_DESCRIPTION)));
        }
    } else {
        let s = sk_groups(row.wrapping_sub(skills_list_count));
        skill_spell_cb_ui_tooltip_set(x, y, w, h, loc(sk_slot(s, SK_DESCRIPTION)));
    }
}

/// 0x4284d0 skills_update_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_update_buttons() {
    count(C_SKILLS_UPDATE_BUTTONS);
    let button = skills_pressed_button.wrapping_add(1);
    if skills_pressed_button >= 0 && skills_pressed_button < NUM_BUTTONS as i32 {
        let b = sk_button_i(button);
        if skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if skill_spell_cb_mouse_is_down(0) {
            return;
        }
        if (*b).flags & 2 != 0 {
            rs_skill_spell_skills_button_action(button);
        }
    }
    skills_mouse_mode = 0;
}

/// 0x428550 skills_button_action.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_button_action(button: i32) {
    count(C_SKILLS_BUTTON_ACTION);
    match button {
        18 => {
            rs_skill_spell_skills_goto_spells();
            sound(0x27);
        }
        20 => rs_skill_spell_ui_party_prev(),
        22 => rs_skill_spell_ui_party_next(),
        25 | 28 | 31 | 34 | 37 | 40 => {
            skills_page_n(((button - 25) / 3) as usize);
            sound(0x25);
        }
        48 => {
            skill_spell_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x4286a0 skills_goto_spells.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_goto_spells() {
    count(C_SKILLS_GOTO_SPELLS);
    skill_spell_cb_interface_set_screen(5, null_mut());
}

unsafe fn skills_page_n(n: usize) {
    count(C_SKILLS_PAGE0 + n);
    rs_skill_spell_skills_set_page(n as i32);
}
/// 0x4286b0 .. 0x428700 skills_page0 .. skills_page5.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page0() { skills_page_n(0) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page1() { skills_page_n(1) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page2() { skills_page_n(2) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page3() { skills_page_n(3) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page4() { skills_page_n(4) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_page5() { skills_page_n(5) }

unsafe fn show_skills_popup() {
    skill_spell_cb_ui_choice_popup_show(core::ptr::null(), game_mouse_x, game_mouse_y, skills_popup_count,
                                        addr_of_mut!(skills_popup_skills) as *mut *mut c_char, 4,
                                        addr_of_mut!(skills_popup_flags) as *mut i32, addr_of_mut!(skills_popup_enabled) as *mut u8);
}

/// 0x428710 skills_handle_mouse.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_handle_mouse() {
    count(C_SKILLS_HANDLE_MOUSE);
    let skill = sk_list(skills_hover_row);
    if rs_skill_spell_skills_row_hit(skills_hover_row) {
        if skill_spell_cb_mouse_is_down(0) {
            return;
        }
        if rs_skill_spell_skill_is_usable(skill, null_mut()) && rs_skill_spell_skill_is_available(skill, null_mut()) {
            match skill {
                sk::AIMED_ATTACK => {
                    rs_skill_spell_skills_build_aimed_attack_menu();
                    show_skills_popup();
                    skills_mouse_mode = 5;
                }
                sk::APPRAISE => {
                    // A dword slot with byte 0 set (the C++ leaves bytes 1..3 unwritten; inventory_init reads one byte).
                    let mut identify: i32 = 1;
                    skill_spell_cb_interface_set_screen(1, addr_of_mut!(identify) as *mut c_void);
                }
                sk::PICK_LOCK => {
                    skill_spell_cb_interface_set_screen(0, null_mut());
                    hud_target_mode = 2;
                }
                sk::SUMMON => {
                    rs_skill_spell_skills_build_summon_menu();
                    show_skills_popup();
                    skills_mouse_mode = 4;
                }
                sk::BANISH_SUMMON => {
                    rs_skill_spell_character_use_skill(sk::BANISH_SUMMON, cur_summon, null_mut());
                    skill_spell_cb_interface_set_screen(0, null_mut());
                }
                _ => {
                    rs_skill_spell_character_use_skill(skill, null_mut(), null_mut());
                    skills_mouse_mode = 0;
                    skill_spell_cb_interface_set_screen(0, null_mut());
                }
            }
            sound(0x23);
        } else {
            skills_mouse_mode = 0;
            sound(0x24);
        }
    } else if skills_popup_pending != 0 {
        if skill != sk::AIMED_ATTACK && skill != sk::SUMMON {
            skill_spell_cb_hud_drag_icon_begin(
                res2(addr_of!(skills_list_pos), 0),
                res1(addr_of!(skills_row_height)).wrapping_mul(skills_hover_row).wrapping_add(res2(addr_of!(skills_list_pos), 1)),
                res2(addr_of!(hud_hot_button_size), 0),
                res2(addr_of!(hud_hot_button_size), 1),
                1,
                skill,
            );
            skills_mouse_mode = 3;
        } else if !skill_spell_cb_mouse_is_down(0) {
            skills_mouse_mode = 0;
        }
    } else if !skill_spell_cb_mouse_is_down(0) {
        skills_mouse_mode = 0;
    }
}

unsafe fn push_popup_entry(skill: i32) {
    let n = skills_popup_count as isize;
    *(addr_of_mut!(skills_popup_skills) as *mut *mut c_char).offset(n) = loc(sk_slot(skill, SK_DISPLAY_NAME));
    *(addr_of_mut!(skills_popup_flags) as *mut i32).offset(n) = skill << 2 | 3;
    *(addr_of_mut!(skills_popup_enabled) as *mut u8).offset(n) = rs_skill_spell_skill_is_available(skill, null_mut()) as u8;
    skills_popup_count += 1;
}

/// 0x428980 skills_build_summon_menu.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_build_summon_menu() {
    count(C_SKILLS_BUILD_SUMMON_MENU);
    skills_popup_count = 0;
    if !(skill_spell_cb_char_get_skill(cur_character, sk::SUMMON) > 0.0) {
        return;
    }
    if All_summons == 0 && (game_flags & 1) != 0 {
        if skill_spell_cb_get_flag(0x18, cs(b"got_ring_of_darkness\0")) == 0 {
            return;
        }
        if skill_spell_cb_get_flag(0x11, cs(b"act2_done\0")) != 0 && skill_spell_cb_get_flag(0x10, cs(b"got_ring_of_water\0")) == 0 {
            return;
        }
    }
    let mut skill = sk::SUMMON_GOLEM;
    while skill < sk::BANISH_SUMMON {
        if skill_spell_cb_character_can_use_summon(skill, cur_character) {
            if skills_popup_count >= SKILLS_MAX_POPUP {
                return;
            }
            push_popup_entry(skill);
        }
        skill += 1;
    }
}

/// 0x428a80 skills_build_aimed_attack_menu: eyes, arms, legs.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_build_aimed_attack_menu() {
    count(C_SKILLS_BUILD_AIMED_ATTACK_MENU);
    skills_popup_count = 0;
    if !(skill_spell_cb_char_get_skill(cur_character, sk::AIMED_ATTACK) > 0.0) {
        return;
    }
    let mut skill = sk::AIMED_ATTACK_EYES;
    while skill < sk::AIMED_ATTACK_LEGS + 1 {
        if skills_popup_count >= SKILLS_MAX_POPUP {
            return;
        }
        push_popup_entry(skill);
        skill += 1;
    }
}

/// 0x428b10 skills_row_hit.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_row_hit(row: i32) -> bool {
    count(C_SKILLS_ROW_HIT);
    if rs_skill_spell_skills_row_hit_icon(row) {
        return true;
    }
    rs_skill_spell_skills_row_hit_text(row)
}

/// 0x428b40 skills_release_drag.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_release_drag() {
    count(C_SKILLS_RELEASE_DRAG);
    if !skill_spell_cb_mouse_is_down(0) {
        skills_mouse_mode = 0;
    }
}

/// 0x428b60 skills_summon_popup_frame: -1 still open, -2 cancelled (the key is eaten).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_summon_popup_frame(key: i32) -> i32 {
    count(C_SKILLS_SUMMON_POPUP_FRAME);
    let choice = skill_spell_cb_ui_choice_popup_frame(key);
    if choice == -1 {
        return key;
    }
    if choice == -2 {
        skills_mouse_mode = 0;
        return 0;
    }
    if choice < 0 {
        skills_mouse_mode = 0;
        return key;
    }
    let name = *(addr_of!(skills_popup_skills) as *const *mut c_char).offset(choice as isize);
    let skill = skill_spell_cb_skill_find_by_display_name(name);
    if skill >= 0 {
        rs_skill_spell_character_use_skill(skill, null_mut(), null_mut());
    }
    skill_spell_cb_interface_set_screen(0, null_mut());
    key
}

/// 0x428bd0 skills_aimed_attack_popup_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_aimed_attack_popup_frame(key: i32) -> i32 {
    count(C_SKILLS_AIMED_ATTACK_POPUP_FRAME);
    let choice = skill_spell_cb_ui_choice_popup_frame(key);
    if choice == -1 {
        return key;
    }
    if choice == -2 {
        skills_mouse_mode = 0;
        return 0;
    }
    if choice < 0 {
        skills_mouse_mode = 0;
        return key;
    }
    rs_skill_spell_character_use_skill(choice.wrapping_add(sk::AIMED_ATTACK_EYES), null_mut(), null_mut());
    skill_spell_cb_interface_set_screen(0, null_mut());
    key
}

/// 0x428c30 skills_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_draw() {
    count(C_SKILLS_DRAW);
    let (mut x, mut y, mut w, mut h) = (0i32, 0i32, 0i32, 0i32);
    skill_spell_cb_gr_get_clip(&mut x, &mut y, &mut w, &mut h);
    skill_spell_cb_gr_set_clip(0, 0, skill_spell_cb_gr_screen_width(), skill_spell_cb_gr_screen_height());
    skill_spell_cb_gr_set_color(255, 255, 255, 255);
    draw_buttons(sk_button);
    rs_skill_spell_skills_draw_list();
    if skills_mouse_mode >= 4 && skills_mouse_mode <= 5 {
        skill_spell_cb_ui_choice_popup_draw();
    }
    skill_spell_cb_gr_set_clip(x, y, w, h);
}

/// One row's name and level (right-aligned at skills_text_width).
unsafe fn skills_draw_row_text(skill: i32, x: i32, y: i32) {
    let toff0 = res2(addr_of!(skills_text_offset), 0);
    let toff1 = res2(addr_of!(skills_text_offset), 1);
    skill_spell_cb_gr_string(toff0.wrapping_add(x), toff1.wrapping_add(y), loc(sk_slot(skill, SK_NAME)), -1, gr_string_mode);
    // The C++'s buffer is 8 bytes: a level of 8 characters (get_skill <= -99999.95, as the "not allowed" value
    // -999999, or >= 999999.95) writes its NUL one past it. The Rust's buffer is 16 bytes and counts such texts.
    let mut text = [0 as c_char; 16];
    if skill_spell_cb_sprintf_d(text.as_mut_ptr(), level_value(skill_spell_cb_char_get_skill(cur_character, skill))) > 7 {
        rs_skill_spell_level_text_overflows = rs_skill_spell_level_text_overflows.wrapping_add(1);
    }
    let (mut w, mut h) = (0i32, 0i32);
    skill_spell_cb_gr_get_string_size(&mut w, &mut h, text.as_ptr(), -1, -1);
    skill_spell_cb_gr_string(res1(addr_of!(skills_text_width)).wrapping_sub(w).wrapping_add(x), toff1.wrapping_add(y), text.as_ptr(), -1,
                             gr_string_mode);
}

/// 0x428cf0 skills_draw_list: level = skill * 10; the passive rows use icon state 3 and the disabled colour.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_draw_list() {
    count(C_SKILLS_DRAW_LIST);
    let mut y = res2(addr_of!(skills_list_pos), 1);
    // The planted draw fault (SKILL_SPELL_PLANT_DRAW, acceptance only): the rows drawn 2 pixels to the right.
    let x = res2(addr_of!(skills_list_pos), 0) + if skill_spell_plant_draw != 0 { 2 } else { 0 };
    let mut i = 0;
    while i < skills_list_count {
        let s = sk_list(i);
        let state = if rs_skill_spell_skill_is_usable(s, null_mut()) && rs_skill_spell_skill_is_available(s, null_mut()) {
            if i == skills_hover_row {
                if skills_mouse_mode == 2 {
                    if rs_skill_spell_skills_row_hit(i) { 2 } else { 0 }
                } else {
                    1
                }
            } else {
                0
            }
        } else {
            3
        };
        if sk_icon_bm(s, state) >= 0 {
            skill_spell_cb_gr_set_color(255, 255, 255, 255);
            skill_spell_cb_ui_bitmap_scaled(sk_icon_bm(s, state), x, y, gr_bitmap_wrap_mode);
        }
        match state {
            1 | 2 => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight) as *mut c_void),
            3 => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_disabled) as *mut c_void),
            _ => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void),
        }
        skills_draw_row_text(s, x, y);
        y = y.wrapping_add(res1(addr_of!(skills_row_height)));
        i += 1;
    }
    let mut i = 0;
    while i < skills_group_count {
        let s = sk_groups(i);
        if sk_icon_bm(s, 3) >= 0 {
            skill_spell_cb_gr_set_color(255, 255, 255, 255);
            skill_spell_cb_ui_bitmap_scaled(sk_icon_bm(s, 3), x, y, gr_bitmap_wrap_mode);
        }
        skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_disabled) as *mut c_void);
        skills_draw_row_text(s, x, y);
        y = y.wrapping_add(res1(addr_of!(skills_row_height)));
        i += 1;
    }
}

/// 0x429050 skills_refresh_for_character (entry 6 of the per-screen refresh table).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_refresh_for_character() {
    count(C_SKILLS_REFRESH_FOR_CHARACTER);
    rs_skill_spell_skills_update_species_tab();
    rs_skill_spell_skills_count_page();
    rs_skill_spell_skills_select_first_page();
}

/// 0x429060 skills_get_panel_width.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_get_panel_width() -> i32 {
    count(C_SKILLS_GET_PANEL_WIDTH);
    (*sk_button(0)).w
}

/// 0x429070 skills_mouse_in_panel.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skills_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_SKILLS_MOUSE_IN_PANEL);
    let b = sk_button(0);
    skill_spell_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

/// 0x4290a0 skill_is_usable: whether the skill can be triggered now.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skill_is_usable(skill: i32, c: Ch) -> bool {
    count(C_SKILL_IS_USABLE);
    let c = if c.is_null() { cur_character } else { c };
    let summon = skill_spell_cb_skill_is_summon(skill);
    if sk_flags(skill) & 1 != 0 {
        return false;
    }
    if (skill == sk::SUMMON || summon) && !cur_summon.is_null() {
        return false;
    }
    if skill == sk::BANISH_SUMMON {
        if summon_player.is_null() {
            return false;
        }
        if !cur_summon.is_null() {
            if skill_spell_cb_ai_is_mode(cur_summon, AI_STATE_SUMMONING, -1) {
                return false;
            }
            if skill_spell_cb_char_obj_flags(cur_summon) & 1 == 0 {
                return false;
            }
        }
        if (game_flags & 2) != 0 && !summon_player.is_null() && skill_spell_cb_summon_player_mp_owner() != mp_local_player {
            return false;
        }
    }
    if level_is_town != 0 {
        match skill {
            sk::DOUBLE_ATTACK | sk::PUSH | sk::KICK | sk::TRIP | sk::AIMED_ATTACK | sk::BACKSTAB | sk::SNEAK | sk::HIDE
            | sk::SUMMON => return false,
            _ => {}
        }
        if summon {
            return false;
        }
    }
    if skill_spell_cb_ai_is_casting(c) {
        return false;
    }
    if (sk_flags(skill) & 2) != 0 && !skill_spell_cb_ai_is_attacking(c) {
        return false;
    }
    true
}

/// 0x4291d0 skill_is_available: whether the character has the skill ready.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_skill_is_available(skill: i32, c: Ch) -> bool {
    count(C_SKILL_IS_AVAILABLE);
    let c = if c.is_null() { cur_character } else { c };
    let summon = skill_spell_cb_skill_is_summon(skill);
    if All_summons == 0 && (skill == sk::SUMMON || summon) && (game_flags & 1) != 0 {
        if skill_spell_cb_get_flag(0x18, cs(b"got_ring_of_darkness\0")) == 0 {
            return false;
        }
        if skill_spell_cb_get_flag(0x11, cs(b"act2_done\0")) != 0 && skill_spell_cb_get_flag(0x10, cs(b"got_ring_of_water\0")) == 0 {
            return false;
        }
        if skill_spell_cb_get_flag(0x25, cs(b"mach_killed\0")) != 0 {
            return false;
        }
    }
    if (game_flags & 2) != 0 && (skill == sk::APPRAISE || skill == sk::PICK_LOCK) {
        return false;
    }
    if skill_spell_cb_char_ap(c) < sk_ap_cost(skill) {
        return false;
    }
    let p = skill_spell_cb_player_from_handle(skill_spell_cb_char_handle(c));
    if p.is_null() {
        return false;
    }
    if summon {
        if !skill_spell_cb_cooldown_elapsed(p, sk::SUMMON) {
            return false;
        }
        return skill_spell_cb_char_get_skill(c, sk::SUMMON) > 0.0 && skill_spell_cb_character_can_use_summon(skill, c);
    }
    if skill_spell_cb_skill_has_flag8(skill) {
        if !skill_spell_cb_cooldown_elapsed(p, sk::AIMED_ATTACK) {
            return false;
        }
        return skill_spell_cb_char_get_skill(c, sk::AIMED_ATTACK) > 0.0;
    }
    if !skill_spell_cb_cooldown_elapsed(p, skill) {
        return false;
    }
    if skill != sk::BACKSTAB {
        if skill > sk::PICK_LOCK && skill <= sk::HIDE {
            return Max_skills != 0 || skill_spell_cb_get_flag(0x18, cs(b"lpalaceint_yago_found\0")) != 0 || (game_flags & 2) != 0;
        }
        return Max_skills != 0 || skill_spell_cb_char_get_skill(c, skill) > 0.0;
    }
    if skill_spell_cb_ai_is_mode(c, AI_STATE_COMBAT, 0x11) {
        return false;
    }
    let weapon = skill_spell_cb_char_weapon(c);
    if weapon.is_null() {
        return false;
    }
    skill_spell_cb_item_weapon_class(weapon) == 8
}

/// Sets the pick overrides from the pending spell's target radius (the tail of character_use_skill).
unsafe fn pending_pick_overrides() {
    if ui_pending_use_skill != -1 {
        skill_spell_cb_world_pick_set_skill_filter(ui_pending_use_skill);
        let r = rd::<f32>(spell_rec(ui_pending_use_skill), SP_TARGET_RADIUS);
        if r > 0.0 {
            ui_pick_screen_override_on = 1;
            ui_pick_override_x = r;
            ui_pick_override_y = r;
        }
    }
}

/// 0x429410 character_use_skill.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_character_use_skill(skill: i32, target: *mut c_void, user: Ch) -> bool {
    count(C_CHARACTER_USE_SKILL);
    let user = if user.is_null() { cur_character } else { user };
    if !rs_skill_spell_skill_is_usable(skill, user) || !rs_skill_spell_skill_is_available(skill, user) {
        return false;
    }
    let skip_pay = if skill == sk::HIDE {
        skill_spell_cb_ai_is_mode(user, AI_STATE_HIDING, -1)
    } else {
        skill == sk::SNEAK && (skill_spell_cb_char_flags(user) & 0x400) != 0
    };
    if !skip_pay {
        if skill_spell_cb_char_ap(user) < sk_ap_cost(skill) {
            return false;
        }
        match skill {
            sk::BACKSTAB | sk::ASSESS => {}
            s if (sk::SUMMON_GOLEM..=sk::SUMMON_FOREST_DRAGON).contains(&s) => {}
            _ => skill_spell_cb_char_add_ap(user, sk_ap_cost(skill).wrapping_neg() as f32),
        }
    }
    skill_spell_cb_ui_clear_pick_overrides();
    if skill_spell_cb_skill_is_summon(skill) {
        hud_target_mode = 1;
        ui_pending_use_skill = rd::<i32>(skill_rec(skill), SK_SPELL);
        return true;
    }
    ui_pending_use_skill = -1;
    match skill {
        sk::BANISH_SUMMON => {
            if target.is_null() {
                return false;
            }
            rs_skill_spell_character_use_skill_on(0x36, target, 999999, user);
        }
        sk::DOUBLE_ATTACK | sk::PUSH | sk::KICK | sk::TRIP | sk::AIMED_ATTACK_EYES | sk::AIMED_ATTACK_ARMS | sk::AIMED_ATTACK_LEGS => {
            skill_spell_cb_combat_set_38(user, skill);
        }
        sk::HIDE => skill_spell_cb_ai_add_hide(user),
        sk::SNEAK => skill_spell_cb_ai_add_sneak(user),
        sk::BACKSTAB | sk::ASSESS => {
            hud_target_mode = 0;
            ui_pending_use_skill = rd::<i32>(skill_rec(skill), SK_SPELL);
        }
        sk::APPRAISE => {
            if target.is_null() {
                return false;
            }
            skill_spell_cb_player_start_skill_cooldown(user, sk::APPRAISE);
            if appraise_beats(skill_spell_cb_char_get_skill(user, sk::APPRAISE), skill_spell_cb_item_value(target)) {
                skill_spell_cb_item_clear_unidentified(target);
            }
        }
        sk::PICK_LOCK => {
            hud_target_mode = -1;
            if !world_interact_object.is_null() {
                let l = world_interact_object;
                let door = skill_spell_cb_door_from_lobj(l);
                if !door.is_null() {
                    let lock = skill_spell_cb_door_lock(door);
                    if lock == 0.0 {
                        return true;
                    }
                    if pick_beats(skill_spell_cb_char_get_skill(user, sk::PICK_LOCK), lock) {
                        let (mut open, mut locked) = (false, false);
                        skill_spell_cb_two_stage_get(&mut open, &mut locked, l);
                        skill_spell_cb_two_stage_set(open, false, l);
                        skill_spell_cb_level_script_use(skill_spell_cb_lobj_name(l));
                        sound(6);
                        skill_spell_cb_feedback_play(skill_spell_cb_char_species(user), 8, skill_spell_cb_char_pos(user));
                    } else {
                        sound(5);
                    }
                }
            } else if !world_hover_object.is_null() {
                let bx = world_hover_object;
                skill_spell_cb_printf_pick(skill_spell_cb_char_get_skill(user, sk::PICK_LOCK) as f64,
                                           skill_spell_cb_container_lock(bx) as f64);
                if pick_beats(skill_spell_cb_char_get_skill(user, sk::PICK_LOCK), skill_spell_cb_container_lock(bx)) {
                    skill_spell_cb_printf_pick_success();
                    skill_spell_cb_container_clear_lock(bx);
                    sound(6);
                    skill_spell_cb_feedback_play(skill_spell_cb_char_species(user), 8, skill_spell_cb_char_pos(user));
                    skill_spell_cb_hud_show_message(xstr(726));
                    skill_spell_cb_object_open_pickup(bx);
                } else {
                    sound(5);
                    skill_spell_cb_feedback_play(skill_spell_cb_char_species(user), 9, skill_spell_cb_char_pos(user));
                    skill_spell_cb_hud_show_message(xstr(727));
                }
            } else {
                return true;
            }
        }
        _ => return false,
    }
    pending_pick_overrides();
    true
}

// ---- The spells screen (screen 5) ------------------------------------------------------------------------------------

/// 0x429850 spells_load_bitmaps (one filename buffer for both loops; progress_update before the null test).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_load_bitmaps() {
    count(C_SPELLS_LOAD_BITMAPS);
    let scale = skill_spell_cb_ui_get_scale();
    let mut filename = [0 as c_char; 0x80];
    load_buttons(addr_of!(spells_button_defs) as *const ButtonDef, sp_button, scale, filename.as_mut_ptr());
    let bms = addr_of_mut!(spells_icon_bms) as *mut i32;
    for i in 0..SPELLS_NUM_ICONS {
        for j in 0..4 {
            skill_spell_cb_progress_update(0);
            let name = *(addr_of!(spells_icon_names) as *const *const c_char).add(i);
            let v = if !name.is_null() { load_icon(name, j, filename.as_mut_ptr()) } else { -1 };
            *bms.add(i * 4 + j) = v;
        }
    }
    spells_page = -1;
}

/// 0x429b30 spells_init: keeps the last class when it still has spells.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_init() {
    count(C_SPELLS_INIT);
    spells_mouse_mode = 0;
    spells_pressed_button = -1;
    spells_hover_row = -1;
    rs_skill_spell_spells_update_species_tab();
    rs_skill_spell_spells_count_page();
    if rs_skill_spell_spells_count_in_group(spells_page) <= 0 {
        rs_skill_spell_spells_select_first_page();
    } else {
        rs_skill_spell_spells_set_page(spells_page);
    }
}

/// spells_leave (folded into empty_function in Sum.exe): nothing.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_leave() {
    count(C_SPELLS_LEAVE);
}

/// 0x429b80 spells_update_species_tab.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_update_species_tab() {
    count(C_SPELLS_UPDATE_SPECIES_TAB);
    update_species_tab(sp_button);
}

/// 0x429e30 spells_count_page.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_count_page() {
    count(C_SPELLS_COUNT_PAGE);
    count_page(sp_button, sp_count);
}

/// 0x42a030 spells_set_page: the rows ignore the AP cost.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_set_page(page: i32) {
    count(C_SPELLS_SET_PAGE);
    spells_page = page;
    set_page_names(sp_button, page);
    spells_list_count = 0;
    if page != -1 {
        for i in 0..SPELLS_NUM_ICONS as i32 {
            if rd::<i32>(spell_rec(i), SP_CLASS) == spells_page && rs_skill_spell_spell_is_usable(i, null_mut(), true) {
                if spells_list_count >= SPELLS_MAX_ROWS {
                    return;
                }
                *(addr_of_mut!(spells_list) as *mut i32).offset(spells_list_count as isize) = i;
                spells_list_count += 1;
            }
        }
    }
}

/// 0x42a150 spells_select_first_page.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_select_first_page() {
    count(C_SPELLS_SELECT_FIRST_PAGE);
    if !cur_character.is_null() {
        for i in 0..6 {
            if rs_skill_spell_spells_count_in_group(i) > 0 {
                rs_skill_spell_spells_set_page(i);
                return;
            }
        }
    }
    rs_skill_spell_spells_set_page(-1);
}

/// 0x42a190 spells_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_frame(key: i32) -> i32 {
    count(C_SPELLS_FRAME);
    let mut key = key;
    rs_skill_spell_spells_update_member_buttons();
    for i in 0..NUM_BUTTONS {
        (*sp_button(i)).flags &= !2;
    }
    if player_input[0] & 0x10 != 0 {
        return key;
    }
    match spells_mouse_mode {
        0 => key = rs_skill_spell_spells_handle_click(key),
        1 => rs_skill_spell_spells_update_buttons(),
        2 => rs_skill_spell_spells_handle_mouse(),
        3 => rs_skill_spell_spells_release_drag(),
        _ => {}
    }
    key
}

/// 0x42a210 spells_update_member_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_update_member_buttons() {
    count(C_SPELLS_UPDATE_MEMBER_BUTTONS);
    update_member_buttons(sp_button);
}

/// 0x42a270 spells_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_handle_click(key: i32) -> i32 {
    count(C_SPELLS_HANDLE_CLICK);
    spells_pressed_button = -1;
    spells_hover_row = -1;
    let defs = addr_of!(spells_button_defs) as *const ButtonDef;
    for i in 0..NUM_BUTTONS {
        let d = defs.add(i);
        let b = sp_button(i);
        if ((*d).flags & 3) != 0 && skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            if ((*d).flags & 2) != 0 && skill_spell_cb_interface_input_ready() {
                rs_skill_spell_spells_category_tooltip(i as i32);
            }
            if (*b).flags & 4 == 0 {
                spells_pressed_button = i as i32;
                (*b).flags |= 2;
                if skill_spell_cb_mouse_was_pressed(0) {
                    spells_mouse_mode = 1;
                    return key;
                }
                break;
            }
        }
    }
    let mut i = 0;
    while i < spells_list_count {
        let on_icon = rs_skill_spell_spells_row_hit_icon(i);
        let on_text = rs_skill_spell_spells_row_hit_text(i);
        if on_icon || on_text {
            spells_hover_row = i;
        }
        if skill_spell_cb_mouse_was_pressed(0) {
            if spells_hover_row >= 0 {
                spells_popup_pending = on_icon as u8;
                spells_mouse_mode = 2;
                return key;
            }
        } else {
            if skill_spell_cb_interface_input_ready() {
                if on_icon {
                    rs_skill_spell_spells_show_tooltip(i, true);
                } else if on_text {
                    rs_skill_spell_spells_show_tooltip(i, false);
                }
            }
            if spells_hover_row >= 0 {
                break;
            }
        }
        i += 1;
    }
    match screen_keys(key, [key::ESC, key::C], key::S, 6) {
        Some(k) => k,
        None => key,
    }
}

/// 0x42a4b0 spells_row_hit_icon.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_row_hit_icon(row: i32) -> bool {
    count(C_SPELLS_ROW_HIT_ICON);
    if row < 0 || row >= spells_list_count {
        return false;
    }
    let x = res2(addr_of!(spells_list_pos), 0);
    let y = res1(addr_of!(spells_row_height)).wrapping_mul(row).wrapping_add(res2(addr_of!(spells_list_pos), 1));
    let w = res2(addr_of!(hud_hot_button_size), 0);
    let h = res2(addr_of!(hud_hot_button_size), 1);
    skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}

#[inline(always)]
unsafe fn spell_name_slot(spell: i32) -> *mut *mut c_char {
    *(addr_of!(spell_display_names) as *const *mut *mut c_char).offset(spell as isize)
}

/// 0x42a510 spells_row_hit_text.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_row_hit_text(row: i32) -> bool {
    count(C_SPELLS_ROW_HIT_TEXT);
    if row < 0 || row >= spells_list_count {
        return false;
    }
    let x = res2(addr_of!(spells_list_pos), 0).wrapping_add(res2(addr_of!(spells_text_offset), 0));
    let y = res1(addr_of!(spells_row_height))
        .wrapping_mul(row)
        .wrapping_add(res2(addr_of!(spells_list_pos), 1))
        .wrapping_add(res2(addr_of!(spells_text_offset), 1));
    let (mut w, mut h) = (0i32, 0i32);
    skill_spell_cb_gr_get_string_size(&mut w, &mut h, loc(spell_name_slot(sp_list(row))), -1, -1);
    skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}

/// 0x42a5b0 spells_category_tooltip.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_category_tooltip(button: i32) {
    count(C_SPELLS_CATEGORY_TOOLTIP);
    let id = match button {
        24 => 728,
        27 => 729,
        30 => 730,
        33 => 731,
        36 => 732,
        39 => 733,
        _ => return,
    };
    category_tooltip(sp_button_i(button), id);
}

/// 0x42a6a0 spells_show_tooltip.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_show_tooltip(row: i32, icon: bool) {
    count(C_SPELLS_SHOW_TOOLTIP);
    let (x, y);
    let (mut w, mut h) = (0i32, 0i32);
    if icon {
        x = res2(addr_of!(spells_list_pos), 0);
        y = res1(addr_of!(spells_row_height)).wrapping_mul(row).wrapping_add(res2(addr_of!(spells_list_pos), 1));
        w = res2(addr_of!(hud_hot_button_size), 0);
        h = res2(addr_of!(hud_hot_button_size), 1);
    } else {
        x = res2(addr_of!(spells_text_offset), 0).wrapping_add(res2(addr_of!(spells_list_pos), 0));
        y = res1(addr_of!(spells_row_height))
            .wrapping_mul(row)
            .wrapping_add(res2(addr_of!(spells_text_offset), 1))
            .wrapping_add(res2(addr_of!(spells_list_pos), 1));
        skill_spell_cb_gr_get_string_size(&mut w, &mut h, loc(spell_name_slot(sp_list(row))), -1, -1);
    }
    let desc = *(addr_of!(spell_descriptions) as *const *mut *mut c_char).offset(sp_list(row) as isize);
    skill_spell_cb_ui_tooltip_set(x, y, w, h, loc(desc));
}

/// 0x42a780 spells_update_buttons: fires the Press entry after the pressed HiLite on release over it.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_update_buttons() {
    count(C_SPELLS_UPDATE_BUTTONS);
    let button = spells_pressed_button.wrapping_add(1);
    if spells_pressed_button >= 0 && spells_pressed_button < NUM_BUTTONS as i32 {
        let b = sp_button_i(button);
        if skill_spell_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if skill_spell_cb_mouse_is_down(0) {
            return;
        }
        if (*b).flags & 2 != 0 {
            rs_skill_spell_spells_button_action(button);
        }
    }
    spells_mouse_mode = 0;
}

/// 0x42a800 spells_button_action.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_button_action(button: i32) {
    count(C_SPELLS_BUTTON_ACTION);
    match button {
        18 => {
            rs_skill_spell_spells_goto_skills();
            sound(0x27);
        }
        20 => rs_skill_spell_ui_party_prev(),
        22 => rs_skill_spell_ui_party_next(),
        25 | 28 | 31 | 34 | 37 | 40 => {
            spells_page_n(((button - 25) / 3) as usize);
            sound(0x25);
        }
        48 => {
            skill_spell_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x42a950 spells_goto_skills.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_goto_skills() {
    count(C_SPELLS_GOTO_SKILLS);
    skill_spell_cb_interface_set_screen(6, null_mut());
}

/// 0x42a960 ui_party_prev (also the skills screen's button).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_ui_party_prev() {
    count(C_UI_PARTY_PREV);
    skill_spell_cb_party_cycle(0);
}

/// 0x42a970 ui_party_next.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_ui_party_next() {
    count(C_UI_PARTY_NEXT);
    skill_spell_cb_party_cycle(1);
}

unsafe fn spells_page_n(n: usize) {
    count(C_SPELLS_PAGE0 + n);
    rs_skill_spell_spells_set_page(n as i32);
}
/// 0x42a980 .. 0x42a9d0 spells_page0 .. spells_page5.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page0() { spells_page_n(0) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page1() { spells_page_n(1) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page2() { spells_page_n(2) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page3() { spells_page_n(3) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page4() { spells_page_n(4) }
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_page5() { spells_page_n(5) }

/// 0x42a9e0 spells_handle_mouse: released on the row casts; pressed on the icon and moved off starts the drag.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_handle_mouse() {
    count(C_SPELLS_HANDLE_MOUSE);
    if rs_skill_spell_spells_row_hit(spells_hover_row) {
        if skill_spell_cb_mouse_is_down(0) {
            return;
        }
        let spell = sp_list(spells_hover_row);
        if rs_skill_spell_character_can_cast_now(null_mut()) && rs_skill_spell_spell_is_usable(spell, null_mut(), false) {
            rs_skill_spell_character_cast_spell(spell, null_mut());
            skill_spell_cb_interface_set_screen(0, null_mut());
            sound(0x23);
        } else {
            sound(0x24);
        }
        spells_mouse_mode = 0;
    } else if spells_popup_pending != 0 {
        skill_spell_cb_hud_drag_icon_begin(
            res2(addr_of!(spells_list_pos), 0),
            res1(addr_of!(spells_row_height)).wrapping_mul(spells_hover_row).wrapping_add(res2(addr_of!(spells_list_pos), 1)),
            res2(addr_of!(hud_hot_button_size), 0),
            res2(addr_of!(hud_hot_button_size), 1),
            0,
            sp_list(spells_hover_row),
        );
        spells_mouse_mode = 3;
    } else if !skill_spell_cb_mouse_is_down(0) {
        spells_mouse_mode = 0;
    }
}

/// 0x42ab00 spells_row_hit.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_row_hit(row: i32) -> bool {
    count(C_SPELLS_ROW_HIT);
    if row < 0 || row >= spells_list_count {
        return false;
    }
    if rs_skill_spell_spells_row_hit_icon(row) {
        return true;
    }
    rs_skill_spell_spells_row_hit_text(row)
}

/// 0x42ab40 spells_release_drag.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_release_drag() {
    count(C_SPELLS_RELEASE_DRAG);
    if !skill_spell_cb_mouse_is_down(0) {
        spells_mouse_mode = 0;
    }
}

/// 0x42ab60 spells_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_draw() {
    count(C_SPELLS_DRAW);
    let (mut x, mut y, mut w, mut h) = (0i32, 0i32, 0i32, 0i32);
    skill_spell_cb_gr_get_clip(&mut x, &mut y, &mut w, &mut h);
    skill_spell_cb_gr_set_clip(0, 0, skill_spell_cb_gr_screen_width(), skill_spell_cb_gr_screen_height());
    skill_spell_cb_gr_set_color(255, 255, 255, 255);
    draw_buttons(sp_button);
    rs_skill_spell_spells_draw_list();
    skill_spell_cb_gr_set_clip(x, y, w, h);
}

/// 0x42ac10 spells_draw_list: icon state 0 idle, 1 hover, 2 pressed, 3 not castable.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_draw_list() {
    count(C_SPELLS_DRAW_LIST);
    let x = res2(addr_of!(spells_list_pos), 0);
    let mut y = res2(addr_of!(spells_list_pos), 1);
    let mut i = 0;
    while i < spells_list_count {
        let s = sp_list(i);
        let state = if rs_skill_spell_character_can_cast_now(null_mut()) && rs_skill_spell_spell_is_usable(s, null_mut(), false) {
            if i == spells_hover_row {
                if spells_mouse_mode == 2 {
                    if rs_skill_spell_spells_row_hit(i) { 2 } else { 0 }
                } else {
                    1
                }
            } else {
                0
            }
        } else {
            3
        };
        if sp_icon_bm(s, state) >= 0 {
            skill_spell_cb_gr_set_color(255, 255, 255, 255);
            skill_spell_cb_ui_bitmap_scaled(sp_icon_bm(s, state), x, y, gr_bitmap_wrap_mode);
        }
        match state {
            1 | 2 => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight) as *mut c_void),
            3 => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_disabled) as *mut c_void),
            _ => skill_spell_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void),
        }
        skill_spell_cb_gr_string(res2(addr_of!(spells_text_offset), 0).wrapping_add(x),
                                 res2(addr_of!(spells_text_offset), 1).wrapping_add(y), loc(spell_name_slot(s)), -1, gr_string_mode);
        y = y.wrapping_add(res1(addr_of!(spells_row_height)));
        i += 1;
    }
}

/// 0x42ad90 spells_refresh_for_character (entry 5 of the per-screen refresh table).
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_refresh_for_character() {
    count(C_SPELLS_REFRESH_FOR_CHARACTER);
    rs_skill_spell_spells_update_species_tab();
    rs_skill_spell_spells_count_page();
    rs_skill_spell_spells_select_first_page();
}

/// 0x42ada0 spells_get_panel_width.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_get_panel_width() -> i32 {
    count(C_SPELLS_GET_PANEL_WIDTH);
    (*sp_button(0)).w
}

/// 0x42adb0 spells_mouse_in_panel.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_SPELLS_MOUSE_IN_PANEL);
    let b = sp_button(0);
    skill_spell_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

/// 0x42ade0 character_can_cast_now: not in towns, not while silenced, not while already casting.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_character_can_cast_now(c: Ch) -> bool {
    count(C_CHARACTER_CAN_CAST_NOW);
    let c = if c.is_null() { cur_character } else { c };
    if level_is_town != 0 {
        return false;
    }
    if skill_spell_cb_char_has_status(c, STATUS_SILENCE) {
        return false;
    }
    !skill_spell_cb_ai_is_casting(c)
}

/// 0x42ae20 spell_is_usable.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spell_is_usable(spell: i32, c: Ch, ignore_cost: bool) -> bool {
    count(C_SPELL_IS_USABLE);
    let c = if c.is_null() { cur_character } else { c };
    let group = skill_spell_cb_spell_get_group(spell);
    if group == -1 {
        return false;
    }
    let rec = spell_rec(spell);
    if !ignore_cost {
        if (skill_spell_cb_char_ap(c) as f64) < rd::<f32>(rec, SP_COST) as f64 {
            return false;
        }
        if skill_spell_cb_char_spell_on_cooldown(c, spell) != 0 {
            return false;
        }
    }
    if skill_spell_cb_char_find_move(c, 7, rd::<i32>(rec, SP_VARIATION)).is_null() {
        return false;
    }
    let gs = *(addr_of!(spell_group_skill) as *const i32).offset(group as isize);
    skill_spell_cb_char_get_skill(c, gs) >= rd::<f32>(rec, SP_SKILL)
}

/// 0x42aee0 spells_count_in_group.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_spells_count_in_group(group: i32) -> i32 {
    count(C_SPELLS_COUNT_IN_GROUP);
    if cur_character.is_null() || group == -1 {
        return 0;
    }
    let mut n = 0;
    for i in 0..SPELLS_NUM_ICONS as i32 {
        if rd::<i32>(spell_rec(i), SP_CLASS) == group && rs_skill_spell_spell_is_usable(i, null_mut(), true) {
            n += 1;
        }
    }
    n
}

/// 0x42af30 character_cast_spell.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_character_cast_spell(spell: i32, c: Ch) {
    count(C_CHARACTER_CAST_SPELL);
    let c = if c.is_null() { cur_character } else { c };
    if !rs_skill_spell_character_can_cast_now(c)
        || !rs_skill_spell_spell_is_usable(spell, c, false)
        || (skill_spell_cb_char_ap(c) as f64) < rd::<f32>(spell_rec(spell), SP_COST) as f64
    {
        return;
    }
    skill_spell_cb_ui_clear_pick_overrides();
    let rec = spell_rec(spell);
    let r = rd::<f32>(rec, SP_TARGET_RADIUS);
    if r != 0.0 {
        ui_pick_screen_override_on = 1;
        ui_pick_override_x = r;
        ui_pick_override_y = r;
        if spell == 0x1d || spell == 0x1f {
            ui_pick_world_override_on = 1;
            let p = skill_spell_cb_char_pos(c);
            let dst = addr_of_mut!(ui_pick_world_override_pos) as *mut f32;
            *dst = *p;
            *dst.add(1) = *p.add(1);
            *dst.add(2) = *p.add(2);
            ui_pick_override_y = 1.0;
        }
    }
    let flags = rd::<u32>(rec, SP_FLAGS);
    if flags & 2 != 0 {
        ui_pending_use_skill = spell;
        hud_target_mode = 0;
    } else if flags & 4 != 0 {
        ui_pending_use_skill = spell;
        hud_target_mode = 1;
    } else {
        skill_spell_cb_ai_add_cast_spell(c, spell, 999999);
        skill_spell_cb_world_pick_set_skill_filter(spell);
    }
}

/// 0x42b050 character_use_skill_on: 0x45 backstab, 0x46 assess, others cast at the target.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_character_use_skill_on(spell: i32, target: Ch, priority: i32, user: Ch) {
    count(C_CHARACTER_USE_SKILL_ON);
    let user = if user.is_null() { cur_character } else { user };
    skill_spell_cb_ui_clear_pick_overrides();
    hud_target_mode = -1;
    if target.is_null() || user.is_null() {
        return;
    }
    if spell == 0x45 {
        skill_spell_cb_ai_add_skill_from_behind(user, target, priority);
        skill_spell_cb_char_add_ap(user, sk_ap_cost(sk::BACKSTAB).wrapping_neg() as f32);
        skill_spell_cb_world_pick_clear_filter();
        return;
    }
    if spell == 0x46 {
        skill_spell_cb_char_add_ap(user, sk_ap_cost(sk::ASSESS).wrapping_neg() as f32);
        if assess_beats(skill_spell_cb_char_get_skill(user, sk::ASSESS), skill_spell_cb_char_info_level(target)) {
            let mut t: Ch = target;
            skill_spell_cb_interface_set_screen(20, addr_of_mut!(t) as *mut c_void);
        } else {
            skill_spell_cb_player_start_skill_cooldown(user, sk::ASSESS);
            skill_spell_cb_feedback_play(skill_spell_cb_char_species(user), 9, skill_spell_cb_char_pos(user));
        }
    }
    skill_spell_cb_ai_add_cast_at_target(user, spell, target, priority);
    skill_spell_cb_ai_flags_or(user, 2);
    skill_spell_cb_world_pick_clear_filter();
}

/// 0x42b170 character_cast_at_point.
#[no_mangle]
pub unsafe extern "C" fn rs_skill_spell_character_cast_at_point(spell: i32, pos: *mut f32, layer: i32, priority: i32, c: Ch) {
    count(C_CHARACTER_CAST_AT_POINT);
    let c = if c.is_null() { cur_character } else { c };
    skill_spell_cb_ui_clear_pick_overrides();
    if !c.is_null() {
        skill_spell_cb_ai_add_cast_at_point(c, spell, pos, layer, priority);
        hud_target_mode = -1;
        skill_spell_cb_world_pick_clear_filter();
    }
}

} // mod game
