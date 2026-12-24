//! Round 8 of the parallel Rust port, module inventory (2026-12-17; src/rust/notes/inventory.md): the inventory
//! screen (screen 1, game/new_inventory.cpp, Sum.exe 0x414dc0-0x418572: 70 functions) and the item info popup
//! (game/unnamed_item_info_popup_0x418580.cpp, 0x4185a0-0x419166: 23 functions), as the 64-bit player build
//! (`--config experimental --compiler clang --arch x64`) compiles them: the FIXED_BUILD branch K4
//! (InventoryCategoryButtons) in inventory_category_first_index, the ui_shift wrappers through the glue. Not original
//! code.
//!
//! The data stays C++'s: the two units' tables and .bss (button tables and records, scroll state, the popup's state),
//! read and written here by their plain names, and the game's records at the 64-bit offsets asserted in
//! include/engine/rust/inventory_rust.h (Character, char_info, ItemType, item_info, party_inventory_entry, Player,
//! spell_info, gr__Screen, gr_light_desc). Every call into other C++ goes through the glue's extern "C" shims
//! (inventory_cb_*, modern/rust_inventory.cpp), member functions and the timers included. Exports:
//! rs_inventory_<name>. The Rust functions call each other directly (not through the public names).
//!
//! Float semantics (-ffp-eval-method=double; the x64 objects read with llvm-objdump, 2026-12-17):
//! - the scaled bitmap size `(int)(b->w * scale + 0.5f)`: int and float to double, multiply and add in double,
//!   cvttsd2si; the scroll bar bitmap size the same without the 0.5;
//! - update_scrollbar: every `(float)` cast rounds to f32, then the divide, multiply and add of 0.5 are in double;
//! - drag_scrollbar: only `offset` goes through f32; the track height and the count go to double directly.
//! The sound volume 1.0f and the light constants are passed as they are.
//!
//! Index notes: the C++'s unbounded indexes are kept as raw pointer arithmetic (no checked index, no panic):
//! resolution_index, ui_hires, the button index of the hot spots, inventory_item_actions[choice], the action string
//! table, the equipment slot, the spell number.

use crate::glue::cvtt;
use core::ffi::{c_char, c_void};

pub const C_INV_CAMERAS_PARSE_TABLE: usize = 0;
pub const C_LOAD_BITMAPS: usize = 1;
pub const C_INIT: usize = 2;
pub const C_PAGE_IN_EQUIPPED: usize = 3;
pub const C_UPDATE_SPECIES_TAB: usize = 4;
pub const C_UPDATE_CATEGORY_BUTTONS: usize = 5;
pub const C_CATEGORY_FIRST_INDEX: usize = 6;
pub const C_UPDATE_SCROLLBAR: usize = 7;
pub const C_UPDATE_TRADE_BUTTONS: usize = 8;
pub const C_UPDATE_EQUIP_SLOTS: usize = 9;
pub const C_COUNT_ROWS: usize = 10;
pub const C_LEAVE: usize = 11;
pub const C_MOUSE_IN_PANEL: usize = 12;
pub const C_FRAME: usize = 13;
pub const C_HANDLE_CLICK: usize = 14;
pub const C_GET_LIST_ITEM: usize = 15;
pub const C_EQUIP_INDEX_FOR_BUTTON: usize = 16;
pub const C_UPDATE_ITEM_BUTTONS: usize = 17;
pub const C_CAN_IDENTIFY: usize = 18;
pub const C_HOVER_TOOLTIPS: usize = 19;
pub const C_SHOW_ITEM_INFO: usize = 20;
pub const C_PAGE_UP: usize = 21;
pub const C_PAGE_DOWN: usize = 22;
pub const C_BUTTON_ACTION: usize = 23;
pub const C_GOTO_OTHER_SCREEN: usize = 24;
pub const C_GOTO_STATUS: usize = 25;
pub const C_PREV_MEMBER: usize = 26;
pub const C_NEXT_MEMBER: usize = 27;
pub const C_SCROLL_UP: usize = 28;
pub const C_SCROLL_DOWN: usize = 29;
pub const C_GOTO_CATEGORY0: usize = 30; // .. 34
pub const C_INTERFACE_CLOSE_SCREEN: usize = 35;
pub const C_UPDATE_BUTTONS: usize = 36;
pub const C_DRAG_SCROLLBAR: usize = 37;
pub const C_POPUP_RESULT: usize = 38;
pub const C_USE_SELECTED_ITEM: usize = 39;
pub const C_USE_LIST_ITEM_BEGIN: usize = 40;
pub const C_USE_EQUIPPED_ITEM_BEGIN: usize = 41;
pub const C_IDENTIFY_ITEM: usize = 42;
pub const C_CONFIRM_DESTROY: usize = 43;
pub const C_CONFIRM_DESTROY_CB: usize = 44;
pub const C_DESTROY_SELECTED_ITEM: usize = 45;
pub const C_DRAG_TO_EQUIP: usize = 46;
pub const C_EQUIP_ITEM: usize = 47;
pub const C_DRAG_FROM_EQUIP: usize = 48;
pub const C_UNEQUIP_ITEM: usize = 49;
pub const C_SWAP_RINGS: usize = 50;
pub const C_DRAW: usize = 51;
pub const C_DRAW_LIST_ROWS: usize = 52;
pub const C_SET_ROW_COLOR: usize = 53;
pub const C_DRAW_SCROLLBAR: usize = 54;
pub const C_DRAW_ITEM_MODEL: usize = 55;
pub const C_UI_RENDER_ITEM_MESH: usize = 56;
pub const C_ITEM_VIEW_OFFSET: usize = 57;
pub const C_MODEL_VIEW_BEGIN: usize = 58;
pub const C_MODEL_VIEW_END: usize = 59;
pub const C_DRAW_CHARACTER: usize = 60;
pub const C_RENDER_CHARACTER: usize = 61;
pub const C_DRAW_DRAG_ITEM: usize = 62;
pub const C_DRAW_ITEM_PREVIEW: usize = 63;
pub const C_PREVIEW_VIEW_BEGIN: usize = 64;
pub const C_DRAW_EQUIPPED_HOVER: usize = 65;
pub const C_REFRESH_FOR_CHARACTER: usize = 66;
pub const C_WORLD_USE_ITEM_ON_OBJECT: usize = 67;
pub const C_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT: usize = 68;
pub const C_WORLD_USE_ITEM_AT_POINT: usize = 69;
pub const C_IP_LOAD_BITMAPS: usize = 70;
pub const C_IP_OPEN_ITEM: usize = 71;
pub const C_IP_SETUP: usize = 72;
pub const C_IP_UPDATE_SCROLLBAR: usize = 73;
pub const C_IP_OPEN_TYPE: usize = 74;
pub const C_IP_FRAME: usize = 75;
pub const C_IP_HANDLE_CLICK: usize = 76;
pub const C_IP_PAGE_UP: usize = 77;
pub const C_IP_PAGE_DOWN: usize = 78;
pub const C_IP_CLOSE: usize = 79;
pub const C_IP_BUTTON_ACTION: usize = 80;
pub const C_IP_SCROLL_UP: usize = 81;
pub const C_IP_SCROLL_DOWN: usize = 82;
pub const C_IP_UPDATE_BUTTONS: usize = 83;
pub const C_IP_DRAG_SCROLLBAR: usize = 84;
pub const C_IP_RENDER: usize = 85;
pub const C_IP_DRAW_TITLE: usize = 86;
pub const C_IP_DRAW_TEXT: usize = 87;
pub const C_IP_DRAW_SCROLLBAR: usize = 88;
pub const C_IP_DRAW_MODEL: usize = 89;
pub const C_IP_VIEW_BEGIN: usize = 90;
pub const C_IP_VIEW_END: usize = 91;
pub const C_IP_IS_ACTIVE: usize = 92;
pub const C_COUNT: usize = 93;
rs_counters!(rs_inventory_counters, InventoryCounters, C_COUNT);

pub const INVENTORY_NUM_BUTTONS: usize = 45;
pub const POPUP_NUM_BUTTONS: usize = 7;
const INVENTORY_PAGE_SLOT: i32 = 0x12; // ITEM_PAGE_SLOT_POPUP
const ITEM_PAGE_SLOT_POPUP: i32 = 0x12;
const SKILL_IDENTIFY: i32 = 0x14;
pub const NUM_VIEW_OFFSETS: usize = 35;
const POPUP_SOURCE_TYPE: i32 = 1;
const POPUP_SOURCE_ITEM: i32 = 2;

// The keys (vsdk/os/key.h).
const KEY_ESC: i32 = 0x01;
const KEY_Q: i32 = 0x10;
const KEY_R: i32 = 0x13;
const KEY_I: i32 = 0x17;
const KEY_B: i32 = 0x30;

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

/// inventory_view_offset (new_inventory.cpp): 0x58 bytes.
#[repr(C)]
pub struct ViewOffset {
    pub name: [c_char; 0x40],
    pub offset: [[i32; 2]; 3],
}
const _: () = assert!(core::mem::size_of::<ViewOffset>() == 0x58);

/// item_info (engine/objects/items.h), 64-bit: 0x18 bytes, the type at +8.
#[repr(C)]
pub struct ItemInfo {
    pub link: *mut c_void,
    pub type_: *mut ItemType,
    pub charges: i32,
    pub _pad: i32,
}
const _: () = assert!(core::mem::size_of::<ItemInfo>() == 0x18 && core::mem::offset_of!(ItemInfo, type_) == 8);

/// ItemType, 64-bit: 0x148 bytes (only the fields the units read are named).
#[repr(C)]
pub struct ItemType {
    pub name: *const c_char, // +0x00
    pub kind: i32,           // +0x08
    pub _p0c: [u8; 0xc],     // +0x0c
    pub mesh: *mut c_void,   // +0x18
    pub _p20: [u8; 0xc],     // +0x20
    pub slot: i32,           // +0x2c
    pub _p30: [u8; 0x60],    // +0x30
    pub charge_effect: *mut ChargeEffect, // +0x90
    pub _p98: [u8; 0xb0],    // +0x98
}
const _: () = assert!(core::mem::size_of::<ItemType>() == 0x148);
const _: () = assert!(core::mem::offset_of!(ItemType, mesh) == 0x18 && core::mem::offset_of!(ItemType, slot) == 0x2c);
const _: () = assert!(core::mem::offset_of!(ItemType, charge_effect) == 0x90);

/// item_charge_effect: 0x18 bytes.
#[repr(C)]
pub struct ChargeEffect {
    pub spell: i32,
    pub max_charges: i32,
    pub _unk08: i32,
    pub _unk0c: i32,
    pub self_only: u8,
    pub _pad: [u8; 3],
    pub disposable: f32,
}
const _: () = assert!(core::mem::size_of::<ChargeEffect>() == 0x18 && core::mem::offset_of!(ChargeEffect, self_only) == 0x10);

/// party_inventory_entry, 64-bit: 0x10 bytes.
#[repr(C)]
pub struct Entry {
    pub count: i32,
    pub item: *mut ItemInfo,
}
const _: () = assert!(core::mem::size_of::<Entry>() == 0x10 && core::mem::offset_of!(Entry, item) == 8);

// Offsets of the 64-bit records (asserted in inventory_rust.h).
pub const CH_TYPE: usize = 0x18;
pub const CH_POS: usize = 0x1c;
pub const CH_HANDLE: usize = 0x90;
pub const CH_INSTANCE: usize = 0x328;
pub const CH_LIVE_NEXT: usize = 0x330;
pub const CH_FLAGS: usize = 0x340;
pub const CH_INFO: usize = 0x788;
pub const CH_PROP_TAG: usize = 0x790;
pub const CH_DEFAULT_PROP_TAG: usize = 0x794;
pub const CH_EQUIPMENT: usize = 0x7c8;
pub const CI_NAME: usize = 0;
pub const CI_SPECIES: usize = 0x20;
pub const CI_UNK168: usize = 0x200;
pub const CI_FLAGS: usize = 0x300;
pub const PL_NEXT: usize = 0;
pub const PL_HANDLE: usize = 0x14;
pub const PL_SKILL_COOLDOWN: usize = 0x40;
pub const GAMETIMER_SIZE: usize = 4;
pub const SPELL_SIZE: usize = 0xa8;
pub const SP_FLAGS: usize = 0x9c;
pub const SP_TARGET_RADIUS: usize = 0xa4;
pub const GR_OFFSET_X: usize = 0x2c;
pub const GR_OFFSET_Y: usize = 0x30;
pub const LIGHT_SIZE: usize = 0x28;
pub const LD_APPEARANCE: usize = 0x10;
pub const LD_F14: usize = 0x18;
pub const LD_MODEL_PREFIX: usize = 0x20;

/// The scaled size of a bitmap: `(int)(w * scale + 0.5f)` (int and float to double, cvttsd2si).
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}
/// `(int)(w * scale)`.
#[inline(always)]
pub fn scaled_trunc(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64)
}
/// update_scrollbar's thumb: `(int)((float)a / (float)n * (float)th + 0.5f)`.
#[inline(always)]
pub fn thumb(a: i32, n: i32, th: i32) -> i32 {
    cvtt((a as f32) as f64 / (n as f32) as f64 * (th as f32) as f64 + 0.5)
}
/// drag_scrollbar's position: `(int)((float)offset / th * n + 0.5f)`.
#[inline(always)]
pub fn drag_pos(offset: i32, th: i32, n: i32) -> i32 {
    cvtt((offset as f32) as f64 / th as f64 * n as f64 + 0.5)
}
/// inventory_equip_index_for_button: the paper-doll hot spot (18-27) to the equipment index, -1.
#[inline(always)]
pub fn equip_index_for_button(button: i32) -> i32 {
    match button {
        18 | 27 => 7,
        19 => 8,
        20 => 4,
        21 => 1,
        22 => 2,
        23 => 0,
        24 => 5,
        25 => 6,
        26 => 3,
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_float_forms() {
        // The f32 casts matter: a count above 2^24 loses bits as float.
        assert_eq!(thumb(1, 3, 183), cvtt(1.0f64 / 3.0 * 183.0 + 0.5));
        assert_eq!(drag_pos(50, 183, 40), cvtt(50.0f64 / 183.0 * 40.0 + 0.5));
        assert_eq!(scaled_size(100, 1.6), 160);
        assert_eq!(scaled_trunc(15, 1.6), 24);
        assert_eq!(thumb(16777217, 16777219, 1), 1);
    }
    #[test]
    fn inventory_hot_spots() {
        assert_eq!(equip_index_for_button(27), 7);
        assert_eq!(equip_index_for_button(17), -1);
        assert_eq!(equip_index_for_button(26), 3);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ptr::{addr_of, addr_of_mut};

type Ch = *mut u8; // Character (offsets above)
type Pl = *mut u8; // Player

extern "C" {
    // ---- new_inventory.cpp's data
    static inventory_hvyarmr_size: [[i32; 2]; 3];
    static inventory_model_view_offset: [[[i32; 2]; 9]; 3];
    static inventory_heavy_armor_offset: [[i32; 2]; 3];
    static inventory_view_offsets: [ViewOffset; NUM_VIEW_OFFSETS];
    static inventory_list_pos: [[i32; 2]; 3];
    static inventory_list_width: [i32; 3];
    static inventory_page_size: [i32; 3];
    static inventory_scrollbar_track: [[i32; 2]; 3];
    static inventory_scrollbar_track_h: [i32; 3];
    static inventory_gold_pos: [[i32; 2]; 3];
    static mut inventory_button_defs: [ButtonDef; INVENTORY_NUM_BUTTONS];
    static inventory_scrollbar_names: [*const c_char; 2];
    static mut inventory_scroll_pos: i32;
    static mut inventory_pressed_button: i32;
    static mut inventory_scrollbar_w: i32;
    static mut inventory_scrollbar_h: i32;
    static mut inventory_cameras: u8; // new_icam_table: only its address is passed
    static mut inventory_item_actions: [i32; 5];
    static mut inventory_drag_start_mouse_y: i32;
    static mut inventory_row_count: i32;
    static mut inventory_selection_is_list_row: bool;
    static mut inventory_saved_view_x: i32;
    static mut inventory_saved_view_y: i32;
    static mut inventory_action_menu_strings: [*mut c_char; 5];
    static mut inventory_mouse_mode: i32;
    static mut inventory_item_action_count: i32;
    static mut inventory_scrollbar_bm: i32;
    static mut inventory_scrollbar_bm_w: i32;
    static mut inventory_scrollbar_bm_h: i32;
    static mut inventory_selected_row: i32;
    static mut inventory_repeat_timer: u32; // RealtimeTimer (4 bytes): through the shims only
    static mut inventory_drag_start_thumb_y: i32;
    static mut inventory_item_action_enabled: [bool; 5];
    static mut inventory_scrollbar_visible: bool;
    static mut inventory_paused_game: i32;
    static mut inventory_scrollbar_x: i32;
    static mut inventory_scrollbar_y: i32;
    static mut inventory_open_mode: bool;
    static mut inventory_buttons: [ButtonState; INVENTORY_NUM_BUTTONS];
    // inventory_str_ref holds the reference (the address of a localize_strings slot): one pointer each.
    static inventory_action_strings: [*mut *mut c_char; 5];

    // ---- the popup's data
    static item_info_popup_title_pos: [[i32; 2]; 3];
    static item_info_popup_text_pos: [[i32; 2]; 3];
    static item_info_popup_text_width: [i32; 3];
    static item_info_popup_page_size: [i32; 3];
    static item_info_popup_scrollbar_track: [[i32; 2]; 3];
    static item_info_popup_scrollbar_track_h: [i32; 3];
    static item_info_popup_model_offset: [[i32; 2]; 3];
    static mut item_info_popup_button_defs: [ButtonDef; POPUP_NUM_BUTTONS];
    static item_info_popup_scrollbar_names: [*const c_char; 2];
    static mut item_info_popup_buttons: [ButtonState; POPUP_NUM_BUTTONS];
    static mut item_info_popup_visible: bool;
    static mut item_info_popup_drag_start_thumb: i32;
    static mut item_info_popup_line_count: i32;
    static mut item_info_popup_scrollbar_x: i32;
    static mut item_info_popup_scrollbar_y: i32;
    static mut item_info_popup_drag_start_y: i32;
    static mut item_info_popup_mouse_mode: i32;
    static mut item_info_popup_item: *mut ItemInfo;
    static mut item_info_popup_source: i32;
    static mut item_info_popup_text: *mut c_char;
    static mut item_info_popup_pressed_button: i32;
    static mut item_info_popup_repeat_timer: u32;
    static mut item_info_popup_saved_view_x: i32;
    static mut item_info_popup_saved_view_y: i32;
    static mut item_info_popup_scrollbar_bm_w: i32;
    static mut item_info_popup_scrollbar_bm_h: i32;
    static mut item_info_popup_scrollbar_bm: i32;
    static mut item_info_popup_scrollbar_w: i32;
    static mut item_info_popup_scrollbar_h: i32;
    static mut item_info_popup_scrollbar_visible: bool;
    static mut item_info_popup_scroll_pos: i32;
    static mut buysell_cameras: u8;

    // ---- other units' data
    static mut game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static cur_level_index: i32;
    static mut status_character: Ch;
    static mut cur_character: Ch;
    static mut living_list: u8; // the list's sentinel Character: only its address
    static mut party_list: u8;  // the sentinel Player
    static mut summon_player: *mut c_void;
    static equip_page_slots: [i32; 9];
    static mut item_types: [ItemType; 0];
    static num_item_types: i32;
    static mut party_inventory: [Entry; 0];
    static mut party_inventory_count: i32;
    static mut party_gold: i32;
    static mut spells: [u8; 0];
    static mut gr_screen: u8;
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    static reported_frametime: f32;
    static mut ui_pick_screen_override_on: bool;
    static mut ui_pick_world_override_on: bool;
    static mut ui_pick_override_x: f32;
    static mut ui_pick_override_y: f32;
    static mut ui_pick_world_override_pos: [f32; 3];
    static mut ui_pending_use_skill: i32;
    static mut ui_using_list_item: bool;
    static mut ui_using_list_item_entry: *mut Entry;
    static mut ui_using_equipped_item: bool;
    static mut ui_using_equipped_slot: i32;
    static mut hud_target_mode: i32;
    static mut ui_color_gold: u8; // Color: only addresses are passed
    static mut ui_color_highlight: u8;
    static mut ui_color_blue: u8;
    static mut ui_color_red: u8;
    static mut ui_color_text: u8;
    static mut ui_color_text_box_bg: u8;

    // ---- the glue's shims (modern/rust_inventory.cpp)
    static inventory_cb_ptr_confirm_destroy_cb: extern "C" fn(i32);
    // The planted faults of the acceptance runs: 0 in every normal build (the glue's INVENTORY_PLANT_* defines).
    static inventory_plant_flags: i32;
    fn inventory_cb_new_icam_load(table: *mut c_void, name: *const c_char);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_new_icam_get")] fn inventory_cb_new_icam_get(table: *mut c_void, name: *const c_char, orient: *mut f32, pos: *mut f32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_get_scale")] fn inventory_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_gadget_progress_update")] fn inventory_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_bitmaps_load")] fn inventory_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_bitmaps_get_dimensions")] fn inventory_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_level_load_game_is_paused")] fn inventory_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_level_load_game_pause")] fn inventory_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_level_load_game_unpause")] fn inventory_cb_game_unpause();
    fn inventory_cb_ui_screen_stop_player();
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_statscreen_refresh_anim")] fn inventory_cb_statscreen_refresh_anim(c: Ch);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_interface_set_screen")] fn inventory_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_shops_find_player_slot")] fn inventory_cb_item_paging_find_player_slot(c: Ch, s1: *mut i32, s2: *mut i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_shops_item_page_in")] fn inventory_cb_item_page_in(type_: i32, slot: i32, unused: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_shops_item_page_out_all")] fn inventory_cb_item_page_out_all(slot: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_party_inventory_find_first_in_category")] fn inventory_cb_party_inventory_find_first_in_category(cat: i32, list: *mut Entry, count: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_is_identified")] fn inventory_cb_item_is_identified(item: *mut ItemInfo) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_type_is_identified")] fn inventory_cb_item_type_is_identified(t: *mut ItemType) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_party_count_active")] fn inventory_cb_party_count_active() -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_shops_set_shopkeeper_from_char")] fn inventory_cb_shop_set_shopkeeper_from_char(c: *mut c_void);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_message_box_is_active")] fn inventory_cb_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_point_in_rect")] fn inventory_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_interface_input_ready")] fn inventory_cb_interface_input_ready() -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_input_os_mouse_was_double_clicked")] fn inventory_cb_mouse_was_double_clicked(b: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_input_os_mouse_was_pressed")] fn inventory_cb_mouse_was_pressed(b: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_input_os_mouse_is_down")] fn inventory_cb_mouse_is_down(b: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_input_os_mouse_get_delta")] fn inventory_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_game_sound_game_play_sound")] fn inventory_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_localize_string_or_invalid")] fn inventory_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_choice_popup_show")] fn inventory_cb_ui_choice_popup_show(title: *const c_char, x: i32, y: i32, num: i32, items: *mut *mut c_char, a: i32,
                                         b: i32, c: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_choice_popup_frame")] fn inventory_cb_ui_choice_popup_frame(key: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_choice_popup_draw")] fn inventory_cb_ui_choice_popup_draw();
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_mem_time_rt_invalidate")] fn inventory_cb_timer_invalidate(t: *mut u32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_mem_time_rt_SetTimeout")] fn inventory_cb_timer_set_timeout(t: *mut u32, ms: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_mem_time_rt_valid")] fn inventory_cb_timer_valid(t: *mut u32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_mem_time_rt_elapsed")] fn inventory_cb_timer_elapsed(t: *mut u32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_mem_time_gt_elapsed")] fn inventory_cb_gametimer_elapsed(t: *mut u8) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_gr2d_get_font_height")] fn inventory_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_shops_has_owner_character")] fn inventory_cb_ui_has_owner_character() -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_has_magic_info")] fn inventory_cb_item_has_magic_info(item: *mut ItemInfo) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_can_destroy")] fn inventory_cb_item_can_destroy(item: *mut ItemInfo) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_skill_spell_skill_is_available")] fn inventory_cb_skill_is_available(skill: i32, c: Ch) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_living_from_handle")] fn inventory_cb_living_from_handle(handle: i32) -> Ch;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_get_display_name")] fn inventory_cb_item_get_display_name(buf: *mut c_char, t: *mut ItemType);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_tooltip_set")] fn inventory_cb_ui_tooltip_set(x: i32, y: i32, w: i32, h: i32, text: *const c_char);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_statscreen_show_prev_member")] fn inventory_cb_statscreen_show_prev_member(skip: bool);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_statscreen_show_next_member")] fn inventory_cb_statscreen_show_next_member(skip: bool);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_use_inventory_item")] fn inventory_cb_character_use_inventory_item(c: Ch, e: *mut Entry, handle: i32, point: *mut c_void, arg: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_use_equipped_item")] fn inventory_cb_character_use_equipped_item(c: Ch, slot: i32, handle: i32, point: *mut c_void, arg: i32) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_clear_pick_overrides")] fn inventory_cb_ui_clear_pick_overrides();
    fn inventory_cb_add_cast_spell(c: Ch, spell: i32, priority: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_world_pick_set_skill_filter")] fn inventory_cb_world_pick_set_skill_filter(skill: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_world_pick_clear_filter")] fn inventory_cb_world_pick_clear_filter();
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_char_harm_get_skill")] fn inventory_cb_get_skill(c: Ch, skill: i32) -> f32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_skill_spell_character_use_skill")] fn inventory_cb_character_use_skill(skill: i32, target: *mut c_void, user: Ch) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_message_box_show")] fn inventory_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, n: i32,
                                        buttons: *mut *mut c_char, cb: Option<extern "C" fn(i32)>, flags: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_party_inventory_remove")] fn inventory_cb_party_inventory_remove(slot: i32, free_item: bool, sort: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_meets_item_requirements")] fn inventory_cb_character_meets_item_requirements(c: Ch, t: *mut ItemType) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_items_same_type")] fn inventory_cb_items_same_type(a: *mut ItemInfo, b: *mut ItemInfo) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_equip_item")] fn inventory_cb_character_equip_item(o1: *mut *mut ItemInfo, o2: *mut *mut ItemInfo, c: Ch, slot: i32, item: *mut ItemInfo);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_create_by_name")] fn inventory_cb_item_create_by_name(name: *const c_char) -> *mut ItemInfo;
    fn inventory_cb_mp_send_equip_item(c: Ch, slot: i32, type_: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_party_inventory_add_item")] fn inventory_cb_party_inventory_add_item(item: *mut ItemInfo, count: i32, sort: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_unequip_slot")] fn inventory_cb_character_unequip_slot(c: Ch, slot: i32, update_model: bool) -> *mut ItemInfo;
    fn inventory_cb_mp_send_unequip_item(c: Ch, slot: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_free")] fn inventory_cb_item_free(item: *mut ItemInfo);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_gr2d_set_color")] fn inventory_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_gr2d_set_color_ptr")] fn inventory_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_bitmap_scaled")] fn inventory_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    fn inventory_cb_sprintf_d(out: *mut c_char, v: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn inventory_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_gr2d_get_string_size")] fn inventory_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_type_shop_category")] fn inventory_cb_item_type_shop_category(t: i32) -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_can_equip_item")] fn inventory_cb_character_can_equip_item(c: Ch, item: *mut ItemInfo) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_3d_begin")] fn inventory_cb_ui_3d_begin(pos: *mut f32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ui_core_ui_3d_end")] fn inventory_cb_ui_3d_end();
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_matrix_make_identity")] fn inventory_cb_matrix_make_identity(m: *mut f32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_gr3d_setup_3d")] fn inventory_cb_gr_setup_3d(orient: *mut f32, pos: *mut f32, fov: f32, zbuffer: bool, a5: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ca_mesh_set_mesh")] fn inventory_cb_ca_render_set_mesh(mesh: *mut c_void);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ca_mesh_render_mesh")] fn inventory_cb_ca_render_mesh(pos: *mut f32, orient: *mut f32, light: *mut u8);
    fn inventory_cb_light_construct(light: *mut u8);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ci_process")] fn inventory_cb_instance_process(inst: *mut c_void, frametime: f32, culled: bool, lod: i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_character_wearing_servant_disguise")] fn inventory_cb_character_wearing_servant_disguise(c: Ch) -> bool;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ci_get_bone_world_transform")] fn inventory_cb_get_bone_world_transform(inst: *mut c_void, bone: i32, io: *mut f32, ip: *mut f32, oo: *mut f32,
                                             op: *mut f32);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_characterinfo_charinfo_get_multi_appearance")] fn inventory_cb_charinfo_get_multi_appearance(info: *mut u8) -> *mut c_void;
    fn inventory_cb_hero_model_prefix(c: Ch) -> *const c_char;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_lights_ci_render")] fn inventory_cb_instance_render(inst: *mut c_void, pos: *mut f32, orient: *mut f32, light: *mut u8);
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_localize_item_name")] fn inventory_cb_localize_item_name(name: *const c_char) -> *mut c_char;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_ring_format_info")] fn inventory_cb_ring_format_info(item: *mut ItemInfo) -> *mut c_char;
    #[cfg_attr(feature = "retired_inventory", link_name = "rs_item_create")] fn inventory_cb_item_create(type_: i32) -> *mut ItemInfo;
    #[cfg_attr(feature = "retired_inventory", link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf")] fn inventory_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[cfg_attr(feature = "retired_inventory", link_name = "_Z18ui_gr_screen_widthv")] fn inventory_cb_gr_screen_width() -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "_Z19ui_gr_screen_heightv")] fn inventory_cb_gr_screen_height() -> i32;
    #[cfg_attr(feature = "retired_inventory", link_name = "_Z14ui_gr_get_clipPiS_S_S_")] fn inventory_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_inventory", link_name = "_ZN2gr11ui_set_clipEiiii")] fn inventory_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
}

// ---- Accessors ---------------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn ri() -> usize {
    resolution_index as isize as usize
}
#[inline(always)]
unsafe fn btn(i: i32) -> *mut ButtonState {
    (addr_of_mut!(inventory_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn def(i: i32) -> *mut ButtonDef {
    (addr_of_mut!(inventory_button_defs) as *mut ButtonDef).offset(i as isize)
}
#[inline(always)]
unsafe fn pbtn(i: i32) -> *mut ButtonState {
    (addr_of_mut!(item_info_popup_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn pdef(i: i32) -> *mut ButtonDef {
    (addr_of_mut!(item_info_popup_button_defs) as *mut ButtonDef).offset(i as isize)
}
// Tables indexed by resolution_index (unbounded, as the C++).
#[inline(always)]
unsafe fn t1(t: *const i32, r: usize) -> i32 {
    *t.add(r)
}
#[inline(always)]
unsafe fn t2(t: *const [i32; 2], r: usize, k: usize) -> i32 {
    (*t.add(r))[k]
}
#[inline(always)]
unsafe fn page_size() -> i32 {
    t1(addr_of!(inventory_page_size) as *const i32, ri())
}
#[inline(always)]
unsafe fn ch_i32(c: Ch, off: usize) -> i32 {
    *(c.add(off) as *const i32)
}
#[inline(always)]
unsafe fn ch_ptr(c: Ch, off: usize) -> *mut u8 {
    *(c.add(off) as *const *mut u8)
}
#[inline(always)]
unsafe fn ch_flags(c: Ch) -> u32 {
    *(c.add(CH_FLAGS) as *const u32)
}
#[inline(always)]
unsafe fn equip(c: Ch, i: i32) -> *mut ItemInfo {
    *(c.add(CH_EQUIPMENT) as *const *mut ItemInfo).offset(i as isize)
}
#[inline(always)]
unsafe fn info(c: Ch) -> *mut u8 {
    ch_ptr(c, CH_INFO)
}
#[inline(always)]
unsafe fn info_species(c: Ch) -> i32 {
    *(info(c).add(CI_SPECIES) as *const i32)
}
#[inline(always)]
unsafe fn info_unk168(c: Ch, k: usize) -> i32 {
    *(info(c).add(CI_UNK168) as *const i16).add(k) as i32
}
#[inline(always)]
unsafe fn pl_next(p: Pl) -> Pl {
    *(p.add(PL_NEXT) as *const Pl)
}
#[inline(always)]
unsafe fn pl_handle(p: Pl) -> i32 {
    *(p.add(PL_HANDLE) as *const i32)
}
#[inline(always)]
unsafe fn spell_flags(s: i32) -> u32 {
    *((addr_of_mut!(spells) as *mut u8).offset(s as isize * SPELL_SIZE as isize).add(SP_FLAGS) as *const u32)
}
#[inline(always)]
unsafe fn spell_radius(s: i32) -> f32 {
    *((addr_of_mut!(spells) as *mut u8).offset(s as isize * SPELL_SIZE as isize).add(SP_TARGET_RADIUS) as *const f32)
}
#[inline(always)]
unsafe fn gr_off_x() -> *mut i32 {
    (addr_of_mut!(gr_screen) as *mut u8).add(GR_OFFSET_X) as *mut i32
}
#[inline(always)]
unsafe fn gr_off_y() -> *mut i32 {
    (addr_of_mut!(gr_screen) as *mut u8).add(GR_OFFSET_Y) as *mut i32
}
/// `type - item_types` (exact division by the 64-bit size, as clang's pointer subtraction).
#[inline(always)]
unsafe fn type_index(t: *mut ItemType) -> i32 {
    ((t as isize - addr_of_mut!(item_types) as isize) / core::mem::size_of::<ItemType>() as isize) as i32
}
#[inline(always)]
unsafe fn entry_index(e: *mut Entry) -> i32 {
    ((e as isize - addr_of_mut!(party_inventory) as isize) / core::mem::size_of::<Entry>() as isize) as i32
}
#[inline(always)]
unsafe fn pinv(i: i32) -> *mut Entry {
    (addr_of_mut!(party_inventory) as *mut Entry).offset(i as isize)
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    inventory_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn c_cpy(d: *mut c_char, s: *const c_char) {
    let mut i = 0;
    loop {
        let c = *s.add(i);
        *d.add(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
}
unsafe fn c_cat(d: *mut c_char, s: *const c_char) {
    c_cpy(d.add(c_len(d)), s);
}
unsafe fn c_eq(a: *const c_char, b: *const c_char) -> bool {
    let mut i = 0;
    loop {
        let x = *a.add(i) as u8;
        let y = *b.add(i) as u8;
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// A gr_light_desc local (0x28 bytes, 8-aligned), constructed by the C++ constructor.
#[repr(C, align(8))]
struct Light([u8; LIGHT_SIZE]);
impl Light {
    unsafe fn new() -> Light {
        let mut l = Light([0; LIGHT_SIZE]);
        inventory_cb_light_construct(l.0.as_mut_ptr());
        l
    }
}

/// The shared button loader of the two units (each a copy in the C++): flags 0, bitmap -1, rectangle 0, a progress
/// step, then the bitmap, the position and the scaled size of a named entry; record 0 gets flag 1. Hot spot `hvy`
/// (the inventory's 27; -1 for the popup) takes its size from the table.
unsafe fn load_buttons(b0: *mut ButtonState, d0: *mut ButtonDef, n: i32, scale: f32, hvy: i32) {
    for i in 0..n {
        let b = b0.offset(i as isize);
        let d = d0.offset(i as isize);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        inventory_cb_progress_update(0);
        if c_len((*d).name.as_ptr()) != 0 {
            let mut filename = [0 as c_char; 128];
            c_cpy(filename.as_mut_ptr(), (*d).name.as_ptr());
            c_cat(filename.as_mut_ptr(), *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize));
            (*b).bitmap = inventory_cb_bm_load(filename.as_ptr(), path_interface, -1);
            (*b).x = t2(addr_of!((*d).pos) as *const [i32; 2], ri(), 0); // unbounded, as the C++
            (*b).y = t2(addr_of!((*d).pos) as *const [i32; 2], ri(), 1);
            if i == hvy {
                (*b).w = t2(addr_of!(inventory_hvyarmr_size) as *const [i32; 2], ri(), 0);
                (*b).h = t2(addr_of!(inventory_hvyarmr_size) as *const [i32; 2], ri(), 1);
            } else {
                inventory_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
                (*b).w = scaled_size((*b).w, scale);
                (*b).h = scaled_size((*b).h, scale);
            }
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
}

// ============================================================================================================= screen 1

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_inv_cameras_parse_table() {
    count(C_INV_CAMERAS_PARSE_TABLE);
    inventory_cb_new_icam_load(addr_of_mut!(inventory_cameras) as *mut c_void, b"inv_cameras.tbl\0".as_ptr() as *const c_char);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = inventory_cb_ui_get_scale();
    load_buttons(btn(0), def(0), INVENTORY_NUM_BUTTONS as i32, scale, 27);
    inventory_scrollbar_bm = inventory_cb_bm_load(*(addr_of!(inventory_scrollbar_names) as *const *const c_char)
                                                      .offset(ui_hires as isize), path_interface, -1);
    inventory_cb_bm_get_dimensions(inventory_scrollbar_bm, addr_of_mut!(inventory_scrollbar_bm_w),
                                   addr_of_mut!(inventory_scrollbar_bm_h));
    inventory_scrollbar_bm_w = scaled_trunc(inventory_scrollbar_bm_w, scale);
    inventory_scrollbar_bm_h = scaled_trunc(inventory_scrollbar_bm_h, scale);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_init(open_mode: bool) {
    count(C_INIT);
    inventory_paused_game = 6;
    if game_flags & 1 != 0 {
        if !inventory_cb_game_is_paused() {
            inventory_paused_game |= 1;
            inventory_cb_game_pause(0, 0);
        }
    } else {
        inventory_cb_ui_screen_stop_player();
    }
    inventory_scroll_pos = 0;
    inventory_pressed_button = -1;
    inventory_selected_row = -1;
    inventory_mouse_mode = 0;
    inventory_open_mode = open_mode;

    if !status_character.is_null() {
        inventory_cb_statscreen_refresh_anim(status_character);
    } else {
        let head = addr_of_mut!(living_list) as Ch;
        let mut c = ch_ptr(head, CH_LIVE_NEXT);
        while c != head {
            if ch_i32(c, CH_TYPE) == 7 && ch_flags(c) & 0x108 == 0 {
                inventory_cb_statscreen_refresh_anim(c);
                break;
            }
            c = ch_ptr(c, CH_LIVE_NEXT);
        }
        if c == head {
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
            return;
        }
    }
    rs_inventory_update_species_tab();
    rs_inventory_page_in_equipped();
    rs_inventory_update_trade_buttons();
    rs_inventory_update_equip_slots();
    rs_inventory_count_rows();
    rs_inventory_update_category_buttons();
    rs_inventory_update_scrollbar();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_page_in_equipped() {
    count(C_PAGE_IN_EQUIPPED);
    let c = status_character;
    if c.is_null() {
        return;
    }
    let mut slot1 = 0i32;
    let mut slot2 = 0i32;
    inventory_cb_item_paging_find_player_slot(c, &mut slot1, &mut slot2);
    if !equip(c, 5).is_null() {
        inventory_cb_item_page_in(type_index((*equip(c, 5)).type_), slot1, 0);
    }
    if !equip(c, 6).is_null() {
        inventory_cb_item_page_in(type_index((*equip(c, 6)).type_), slot2, 0);
    }
    for i in 0..9 {
        if i != 5 && i != 6 && !equip(c, i).is_null() {
            inventory_cb_item_page_in(type_index((*equip(c, i)).type_), equip_page_slots[i as usize], 0);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_species_tab() {
    count(C_UPDATE_SPECIES_TAB);
    for k in 1..5 {
        (*btn(k)).flags &= !1;
    }
    if !status_character.is_null() {
        match info_species(status_character) {
            0 => (*btn(1)).flags |= 1,
            1 => (*btn(2)).flags |= 1,
            2 => (*btn(3)).flags |= 1,
            3 => (*btn(4)).flags |= 1,
            _ => {}
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_category_buttons() {
    count(C_UPDATE_CATEGORY_BUTTONS);
    // The C++ switches on the loop index over all 45 records: the five category records in order.
    for k in 0..5 {
        let i = 28 + 3 * k;
        if rs_inventory_category_first_index(k) >= 0 {
            (*btn(i)).flags |= 1;
            (*btn(i + 1)).flags &= !4;
        } else {
            (*btn(i)).flags &= !1;
            (*btn(i + 1)).flags |= 4;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_category_first_index(category: i32) -> i32 {
    count(C_CATEGORY_FIRST_INDEX);
    if inventory_open_mode {
        let mut i: i32 = -1;
        while i < party_inventory_count - 1 {
            let n = inventory_cb_party_inventory_find_first_in_category(category, pinv(i + 1), party_inventory_count - i - 1);
            if n < 0 {
                break;
            }
            i += n + 1;
            if !inventory_cb_item_is_identified((*pinv(i)).item) {
                // FIXED_BUILD: K4 InventoryCategoryButtons: the row of this item in the unidentified-only list.
                let mut row = 0;
                for j in 0..i {
                    if !inventory_cb_item_is_identified((*pinv(j)).item) {
                        row += 1;
                    }
                }
                return row;
            }
        }
        return -1;
    }
    inventory_cb_party_inventory_find_first_in_category(category, pinv(0), party_inventory_count)
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_scrollbar() {
    count(C_UPDATE_SCROLLBAR);
    let r = ri();
    let page = page_size();
    if inventory_row_count <= page {
        inventory_scrollbar_visible = false;
        (*btn(13)).flags |= 4;
        (*btn(15)).flags |= 4;
        return;
    }
    (*btn(13)).flags &= !4;
    inventory_scrollbar_visible = true;
    (*btn(15)).flags &= !4;
    let track = addr_of!(inventory_scrollbar_track) as *const [i32; 2];
    let th = t1(addr_of!(inventory_scrollbar_track_h) as *const i32, r);
    if inventory_row_count <= 0 {
        inventory_scrollbar_x = t2(track, r, 0);
        inventory_scrollbar_y = t2(track, r, 1);
        inventory_scrollbar_w = inventory_scrollbar_bm_w;
        inventory_scrollbar_h = th;
    } else {
        inventory_scrollbar_x = t2(track, r, 0);
        inventory_scrollbar_y = thumb(inventory_scroll_pos, inventory_row_count, th).wrapping_add(t2(track, r, 1));
        inventory_scrollbar_w = inventory_scrollbar_bm_w;
        inventory_scrollbar_h = thumb(page, inventory_row_count, th);
        if inventory_plant_flags & 1 != 0 {
            inventory_scrollbar_y += 1; // planted state fault (INVENTORY_PLANT_STATE)
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_trade_buttons() {
    count(C_UPDATE_TRADE_BUTTONS);
    let mut n = inventory_cb_party_count_active();
    if !summon_player.is_null() {
        n -= 1;
    }
    if n > 1 && game_flags & 2 == 0 {
        (*btn(9)).flags &= !4;
        (*btn(11)).flags &= !4;
    } else {
        (*btn(9)).flags |= 4;
        (*btn(11)).flags |= 4;
    }
}

#[inline(always)]
unsafe fn en(i: i32, on: bool) {
    if on {
        (*btn(i)).flags &= !4;
    } else {
        (*btn(i)).flags |= 4;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_equip_slots() {
    count(C_UPDATE_EQUIP_SLOTS);
    let c = status_character;
    if c.is_null() {
        for &k in &[23, 21, 22, 26, 20, 24, 25, 18, 19, 27] {
            (*btn(k)).flags |= 4;
        }
        (*btn(17)).flags &= !1;
        return;
    }
    en(23, !equip(c, 0).is_null());
    en(21, !equip(c, 1).is_null());
    en(22, !equip(c, 2).is_null());
    en(26, !equip(c, 3).is_null());
    en(20, !equip(c, 4).is_null());
    en(24, !equip(c, 5).is_null());
    en(25, !equip(c, 6).is_null());
    if !equip(c, 7).is_null() {
        if (*(*equip(c, 7)).type_).slot == 8 {
            (*btn(18)).flags |= 4;
            (*btn(19)).flags |= 4;
            (*btn(27)).flags &= !4;
            (*btn(17)).flags |= 1;
            return;
        }
        (*btn(18)).flags &= !4;
        (*btn(27)).flags |= 4;
        (*btn(17)).flags &= !1;
        en(19, !equip(c, 8).is_null());
    } else {
        (*btn(18)).flags |= 4;
        (*btn(27)).flags |= 4;
        (*btn(17)).flags &= !1;
        en(19, !equip(c, 8).is_null());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_count_rows() {
    count(C_COUNT_ROWS);
    if inventory_open_mode {
        inventory_row_count = 0;
        for i in 0..party_inventory_count {
            if !inventory_cb_item_is_identified((*pinv(i)).item) {
                inventory_row_count += 1;
            }
        }
    } else {
        inventory_row_count = party_inventory_count;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_leave() {
    count(C_LEAVE);
    if inventory_paused_game & 1 != 0 {
        inventory_cb_game_unpause();
    }
    if inventory_paused_game & 2 != 0 {
        inventory_cb_statscreen_refresh_anim(core::ptr::null_mut());
    }
    if inventory_paused_game & 4 != 0 {
        inventory_cb_shop_set_shopkeeper_from_char(core::ptr::null_mut());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_frame(key: i32) -> i32 {
    count(C_FRAME);
    let mut key = key;
    for i in 0..INVENTORY_NUM_BUTTONS as i32 {
        (*btn(i)).flags &= !2;
    }
    if inventory_cb_ui_message_box_is_active() {
        return key;
    }
    if rs_inventory_item_info_popup_is_active() {
        return rs_inventory_item_info_popup_frame(key);
    }
    match inventory_mouse_mode {
        0 => key = rs_inventory_handle_click(key),
        1 => rs_inventory_update_buttons(),
        2 => rs_inventory_drag_scrollbar(),
        3 => key = rs_inventory_popup_result(key),
        4 => rs_inventory_drag_to_equip(),
        5 => rs_inventory_drag_from_equip(),
        _ => {}
    }
    key
}

/// The action popup of a selected item (shared by the two branches of handle_click).
unsafe fn open_action_popup(item: *mut ItemInfo) {
    rs_inventory_update_item_buttons(item, inventory_selection_is_list_row);
    let mut j = 0;
    while j < inventory_item_action_count {
        let a = *(addr_of!(inventory_item_actions) as *const i32).offset(j as isize);
        let slot = *(addr_of!(inventory_action_strings) as *const *mut *mut c_char).offset(a as isize);
        *(addr_of_mut!(inventory_action_menu_strings) as *mut *mut c_char).offset(j as isize) =
            inventory_cb_localize_string_or_invalid(slot);
        j += 1;
    }
    inventory_cb_ui_choice_popup_show(core::ptr::null(), game_mouse_x, game_mouse_y, inventory_item_action_count,
                                      addr_of_mut!(inventory_action_menu_strings) as *mut *mut c_char, 0, 0,
                                      addr_of_mut!(inventory_item_action_enabled) as usize as i32);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    inventory_pressed_button = -1;
    inventory_selected_row = -1;

    for i in 0..INVENTORY_NUM_BUTTONS as i32 {
        let d = def(i);
        let b = btn(i);
        if (*d).flags & 0xf != 0 && inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            if (*d).flags & 8 != 0 && inventory_cb_interface_input_ready() {
                rs_inventory_hover_tooltips(i);
            }
            if (*b).flags & 4 == 0 && (!inventory_open_mode || (*d).flags & 0x10 == 0) {
                (*b).flags |= 2;
                inventory_pressed_button = i;
                if (*d).flags & 1 != 0 {
                    let slot = rs_inventory_equip_index_for_button(i);
                    if inventory_cb_mouse_was_double_clicked(0) {
                        if slot != -1 {
                            if !inventory_cb_item_is_identified(equip(status_character, slot)) {
                                sound(0x24);
                                return key;
                            }
                            inventory_selection_is_list_row = false;
                            rs_inventory_show_item_info();
                            sound(0x23);
                            return key;
                        }
                    } else if inventory_cb_mouse_was_pressed(0) {
                        if slot != -1 && slot != 5 {
                            let item = equip(status_character, slot);
                            inventory_mouse_mode = 5;
                            inventory_cb_item_page_in(type_index((*item).type_), INVENTORY_PAGE_SLOT, 0);
                            return key;
                        }
                    } else if inventory_cb_mouse_was_pressed(1) {
                        inventory_mouse_mode = 3;
                        let item = equip(status_character, slot);
                        if item.is_null() {
                            return key;
                        }
                        inventory_selection_is_list_row = false;
                        open_action_popup(item);
                        return key;
                    }
                } else if (*d).flags & 2 != 0 {
                    if inventory_cb_mouse_was_pressed(0) {
                        inventory_mouse_mode = 1;
                        inventory_cb_timer_invalidate(addr_of_mut!(inventory_repeat_timer));
                        return key;
                    }
                } else if (*d).flags & 4 != 0 {
                    if inventory_cb_mouse_was_pressed(0) {
                        inventory_mouse_mode = 1;
                        rs_inventory_button_action(inventory_pressed_button + 1);
                        inventory_cb_timer_set_timeout(addr_of_mut!(inventory_repeat_timer), 500);
                        return key;
                    }
                }
                break;
            }
        }
    }

    if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, inventory_scrollbar_x, inventory_scrollbar_y,
                                  inventory_scrollbar_w, inventory_scrollbar_h)
        && inventory_cb_mouse_was_pressed(0)
    {
        inventory_drag_start_thumb_y = inventory_scrollbar_y;
        inventory_mouse_mode = 2;
        inventory_drag_start_mouse_y = game_mouse_y;
        return key;
    }

    let r = ri();
    let mut rows = inventory_row_count;
    if rows >= page_size() {
        rows = page_size();
    }
    let fh = inventory_cb_gr_get_font_height(-1);
    let lp = addr_of!(inventory_list_pos) as *const [i32; 2];
    let lw = t1(addr_of!(inventory_list_width) as *const i32, r);
    if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, t2(lp, r, 0), t2(lp, r, 1), lw, fh.wrapping_mul(rows)) {
        let mut i = 0;
        while i < rows {
            let r = ri();
            if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, t2(lp, r, 0), t2(lp, r, 1).wrapping_add(i.wrapping_mul(fh)),
                                          t1(addr_of!(inventory_list_width) as *const i32, r), fh) {
                inventory_selected_row = i;
                if inventory_cb_mouse_was_double_clicked(0) {
                    let entry = rs_inventory_get_list_item(inventory_scroll_pos + i);
                    if !inventory_cb_item_type_is_identified((*(*entry).item).type_) {
                        sound(0x24);
                        return key;
                    }
                    inventory_selection_is_list_row = true;
                    rs_inventory_show_item_info();
                    sound(0x23);
                    return key;
                }
                if inventory_cb_mouse_was_pressed(0) {
                    let entry = rs_inventory_get_list_item(inventory_scroll_pos + i);
                    if inventory_cb_item_type_is_identified((*(*entry).item).type_) && (*(*(*entry).item).type_).slot != -1 {
                        inventory_mouse_mode = 4;
                        inventory_cb_item_page_in(type_index((*(*entry).item).type_), INVENTORY_PAGE_SLOT, 0);
                    }
                    return key;
                }
                if inventory_cb_mouse_was_pressed(1) {
                    inventory_mouse_mode = 3;
                    inventory_selection_is_list_row = true;
                    let entry = rs_inventory_get_list_item(inventory_scroll_pos + i);
                    open_action_popup((*entry).item);
                    return key;
                }
                break;
            }
            i += 1;
        }
    }

    match key {
        KEY_ESC | KEY_I => {
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
            sound(0x24);
            return 0;
        }
        KEY_Q => {
            if game_flags & 1 != 0 {
                inventory_paused_game &= !6;
                inventory_cb_interface_set_screen(10, core::ptr::null_mut());
                sound(0x27);
                return 0;
            }
        }
        KEY_R => {
            inventory_paused_game &= !6;
            inventory_cb_interface_set_screen(2, core::ptr::null_mut());
            sound(0x27);
            return 0;
        }
        KEY_B => {
            if inventory_cb_ui_has_owner_character() {
                inventory_paused_game &= !6;
                inventory_cb_interface_set_screen(7, core::ptr::null_mut());
                sound(0x27);
                return 0;
            }
        }
        _ => {}
    }

    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    inventory_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_inventory_page_up();
    } else if dz < 0 {
        rs_inventory_page_down();
    }
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_get_list_item(row: i32) -> *mut Entry {
    count(C_GET_LIST_ITEM);
    let mut row = row;
    if inventory_open_mode {
        for i in 0..party_inventory_count {
            let e = pinv(i);
            if !inventory_cb_item_is_identified((*e).item) {
                if row == 0 {
                    return e;
                }
                row -= 1;
            }
        }
        return core::ptr::null_mut();
    }
    if row < 0 || row >= party_inventory_count {
        return core::ptr::null_mut();
    }
    pinv(row)
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_equip_index_for_button(button: i32) -> i32 {
    count(C_EQUIP_INDEX_FOR_BUTTON);
    equip_index_for_button(button)
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_item_buttons(item: *mut ItemInfo, from_list: bool) {
    count(C_UPDATE_ITEM_BUTTONS);
    let acts = addr_of_mut!(inventory_item_actions) as *mut i32;
    let en = addr_of_mut!(inventory_item_action_enabled) as *mut bool;
    inventory_item_action_count = 0;
    if inventory_cb_item_is_identified(item) {
        *acts.offset(inventory_item_action_count as isize) = 0;
        *en.offset(inventory_item_action_count as isize) = true;
    } else {
        *acts.offset(inventory_item_action_count as isize) = 1;
        *en.offset(inventory_item_action_count as isize) = rs_inventory_can_identify();
    }
    inventory_item_action_count += 1;
    if !inventory_open_mode && inventory_cb_item_has_magic_info(item) {
        *acts.offset(inventory_item_action_count as isize) = 2;
        *en.offset(inventory_item_action_count as isize) = true;
        inventory_item_action_count += 1;
    }
    if !inventory_open_mode && from_list && inventory_cb_item_can_destroy(item) {
        *acts.offset(inventory_item_action_count as isize) = 3;
        *en.offset(inventory_item_action_count as isize) = true;
        inventory_item_action_count += 1;
    }
    *acts.offset(inventory_item_action_count as isize) = 4;
    *en.offset(inventory_item_action_count as isize) = true;
    inventory_item_action_count += 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_can_identify() -> bool {
    count(C_CAN_IDENTIFY);
    let mask: u32 = if cur_level_index == 4 { 0x82 } else { 0x8a };
    if inventory_open_mode {
        if !status_character.is_null() && ch_flags(status_character) & mask == 0 {
            return inventory_cb_skill_is_available(SKILL_IDENTIFY, status_character);
        }
        return false;
    }
    let head = addr_of_mut!(party_list) as Pl;
    let mut p = pl_next(head);
    while p != head {
        let c = inventory_cb_living_from_handle(pl_handle(p));
        if !c.is_null() && ch_flags(c) & mask == 0 && inventory_cb_skill_is_available(SKILL_IDENTIFY, c) {
            return true;
        }
        p = pl_next(p);
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_hover_tooltips(button: i32) {
    count(C_HOVER_TOOLTIPS);
    let mut text = [0 as c_char; 256];
    let sc = status_character;
    let name = |slot: i32, text: &mut [c_char; 256]| {
        if !equip(sc, slot).is_null() {
            inventory_cb_item_get_display_name(text.as_mut_ptr(), (*equip(sc, slot)).type_);
        }
    };
    match button {
        18 => {
            if !equip(sc, 7).is_null() && (*(*equip(sc, 7)).type_).slot == 6 {
                inventory_cb_item_get_display_name(text.as_mut_ptr(), (*equip(sc, 7)).type_);
            }
        }
        19 => name(8, &mut text),
        20 => name(4, &mut text),
        21 => name(1, &mut text),
        22 => name(2, &mut text),
        23 => name(0, &mut text),
        24 => name(5, &mut text),
        25 => name(6, &mut text),
        26 => name(3, &mut text),
        27 => {
            if !equip(sc, 7).is_null() && (*(*equip(sc, 7)).type_).slot == 8 {
                inventory_cb_item_get_display_name(text.as_mut_ptr(), (*equip(sc, 7)).type_);
            }
        }
        29 => c_cpy(text.as_mut_ptr(), xstr(640)),
        32 => c_cpy(text.as_mut_ptr(), xstr(641)),
        35 => c_cpy(text.as_mut_ptr(), xstr(642)),
        38 => c_cpy(text.as_mut_ptr(), xstr(643)),
        41 => c_cpy(text.as_mut_ptr(), xstr(644)),
        _ => {}
    }
    if text[0] != 0 {
        let b = btn(button);
        inventory_cb_ui_tooltip_set((*b).x, (*b).y, (*b).w, (*b).h, text.as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_show_item_info() {
    count(C_SHOW_ITEM_INFO);
    let item;
    if inventory_selection_is_list_row {
        let row = inventory_scroll_pos + inventory_selected_row;
        let entry = rs_inventory_get_list_item(row);
        if entry.is_null() {
            return;
        }
        item = (*entry).item;
    } else {
        let slot = rs_inventory_equip_index_for_button(inventory_pressed_button);
        if slot == -1 {
            return;
        }
        item = equip(status_character, slot);
    }
    if !item.is_null() {
        rs_inventory_item_info_popup_open_item(item);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_page_up() {
    count(C_PAGE_UP);
    if inventory_scroll_pos > 0 {
        inventory_scroll_pos = inventory_scroll_pos.wrapping_sub(page_size());
        inventory_scroll_pos &= ((inventory_scroll_pos <= 0) as i32).wrapping_sub(1);
        rs_inventory_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_page_down() {
    count(C_PAGE_DOWN);
    let mut pos = inventory_scroll_pos;
    let page = page_size();
    let mut limit = inventory_row_count.wrapping_sub(page);
    if pos < limit {
        pos = pos.wrapping_add(page);
        if pos < limit {
            limit = pos;
        }
        inventory_scroll_pos = limit;
        rs_inventory_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_button_action(id: i32) {
    count(C_BUTTON_ACTION);
    match id {
        6 => {
            rs_inventory_goto_other_screen();
            sound(0x27);
        }
        8 => {
            rs_inventory_goto_status();
            sound(0x27);
        }
        10 => {
            rs_inventory_prev_member();
            sound(0x28);
        }
        12 => {
            rs_inventory_next_member();
            sound(0x28);
        }
        14 => {
            rs_inventory_scroll_up();
            sound(0x25);
        }
        16 => {
            rs_inventory_scroll_down();
            sound(0x25);
        }
        30 => {
            rs_inventory_goto_category0();
            sound(0x25);
        }
        33 => {
            rs_inventory_goto_category1();
            sound(0x25);
        }
        36 => {
            rs_inventory_goto_category2();
            sound(0x25);
        }
        39 => {
            rs_inventory_goto_category3();
            sound(0x25);
        }
        42 => {
            rs_inventory_goto_category4();
            sound(0x25);
        }
        44 => {
            rs_inventory_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_other_screen() {
    count(C_GOTO_OTHER_SCREEN);
    inventory_paused_game &= !6;
    if game_flags & 1 != 0 {
        if inventory_cb_ui_has_owner_character() {
            inventory_cb_interface_set_screen(7, core::ptr::null_mut());
        } else {
            inventory_cb_interface_set_screen(10, core::ptr::null_mut());
        }
    } else if inventory_cb_ui_has_owner_character() {
        inventory_cb_interface_set_screen(7, core::ptr::null_mut());
    } else {
        inventory_cb_interface_set_screen(2, core::ptr::null_mut());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_status() {
    count(C_GOTO_STATUS);
    inventory_paused_game &= !6;
    inventory_cb_interface_set_screen(2, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_prev_member() {
    count(C_PREV_MEMBER);
    inventory_cb_statscreen_show_prev_member(true);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_next_member() {
    count(C_NEXT_MEMBER);
    inventory_cb_statscreen_show_next_member(true);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_scroll_up() {
    count(C_SCROLL_UP);
    if inventory_scroll_pos > 0 {
        inventory_scroll_pos -= 1;
        rs_inventory_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_scroll_down() {
    count(C_SCROLL_DOWN);
    if inventory_scroll_pos < inventory_row_count.wrapping_sub(page_size()) {
        inventory_scroll_pos += 1;
        rs_inventory_update_scrollbar();
    }
}

unsafe fn goto_category(k: i32) {
    count(C_GOTO_CATEGORY0 + k as usize);
    let first = rs_inventory_category_first_index(k);
    let pos = core::cmp::min(first, inventory_row_count.wrapping_sub(page_size()));
    inventory_scroll_pos = core::cmp::max(pos, 0);
    rs_inventory_update_scrollbar();
}
#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_category0() {
    goto_category(0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_category1() {
    goto_category(1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_category2() {
    goto_category(2);
}
#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_category3() {
    goto_category(3);
}
#[no_mangle]
pub unsafe extern "C" fn rs_inventory_goto_category4() {
    goto_category(4);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_interface_close_screen() {
    count(C_INTERFACE_CLOSE_SCREEN);
    inventory_cb_interface_set_screen(0, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let id = inventory_pressed_button + 1;
    if inventory_pressed_button >= 0 && inventory_pressed_button < INVENTORY_NUM_BUTTONS as i32 {
        let b = btn(id);
        if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !inventory_cb_mouse_is_down(0) {
            if (*b).flags & 2 != 0 && !inventory_cb_timer_valid(addr_of_mut!(inventory_repeat_timer)) {
                rs_inventory_button_action(id);
            }
        } else {
            if inventory_cb_timer_valid(addr_of_mut!(inventory_repeat_timer))
                && inventory_cb_timer_elapsed(addr_of_mut!(inventory_repeat_timer))
                && (*b).flags & 2 != 0
            {
                rs_inventory_button_action(id);
                inventory_cb_timer_set_timeout(addr_of_mut!(inventory_repeat_timer), 100);
            }
            return;
        }
    }
    inventory_mouse_mode = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_drag_scrollbar() {
    count(C_DRAG_SCROLLBAR);
    let r = ri();
    let track = addr_of!(inventory_scrollbar_track) as *const [i32; 2];
    let offset = inventory_drag_start_thumb_y
        .wrapping_add(game_mouse_y.wrapping_sub(t2(track, r, 1)).wrapping_sub(inventory_drag_start_mouse_y));
    let mut pos = drag_pos(offset, t1(addr_of!(inventory_scrollbar_track_h) as *const i32, r), inventory_row_count);
    pos = core::cmp::max(pos, 0);
    let mut last = inventory_row_count.wrapping_sub(page_size());
    if pos < last {
        last = pos;
    }
    inventory_scroll_pos = last;
    rs_inventory_update_scrollbar();
    if !inventory_cb_mouse_is_down(0) {
        inventory_mouse_mode = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_popup_result(key: i32) -> i32 {
    count(C_POPUP_RESULT);
    let choice = inventory_cb_ui_choice_popup_frame(key);
    if choice == -1 {
        return key;
    }
    if choice == -2 {
        inventory_mouse_mode = 0;
        return 0;
    }
    if choice < 0 {
        inventory_mouse_mode = 0;
        return key;
    }
    match *(addr_of!(inventory_item_actions) as *const i32).offset(choice as isize) {
        0 => {
            rs_inventory_show_item_info();
            inventory_mouse_mode = 0;
        }
        1 => {
            rs_inventory_identify_item();
            inventory_mouse_mode = 0;
        }
        2 => {
            rs_inventory_use_selected_item();
            inventory_mouse_mode = 0;
        }
        3 => rs_inventory_confirm_destroy(),
        _ => inventory_mouse_mode = 0,
    }
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_use_selected_item() {
    count(C_USE_SELECTED_ITEM);
    if inventory_selection_is_list_row {
        let row = inventory_selected_row + inventory_scroll_pos;
        let entry = rs_inventory_get_list_item(row);
        if entry.is_null() {
            return;
        }
        let charge = (*(*(*entry).item).type_).charge_effect;
        let sc = status_character;
        if (*charge).self_only != 0 {
            if inventory_cb_character_use_inventory_item(sc, entry, ch_i32(sc, CH_HANDLE), core::ptr::null_mut(), -1) {
                inventory_cb_interface_set_screen(0, core::ptr::null_mut());
            }
            return;
        }
        let flags = spell_flags((*charge).spell);
        if flags & 4 != 0 || flags & 2 != 0 {
            rs_inventory_use_list_item_begin(entry);
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
        } else if inventory_cb_character_use_inventory_item(status_character, entry, ch_i32(status_character, CH_HANDLE),
                                                             core::ptr::null_mut(), -1) {
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
        }
        return;
    }
    let slot = match inventory_pressed_button {
        18 | 27 => 7,
        19 => 8,
        20 => 4,
        21 => 1,
        22 => 2,
        23 => 0,
        24 => 5,
        25 => 6,
        26 => 3,
        _ => return,
    };
    let c = status_character;
    let charge = (*(*equip(c, slot)).type_).charge_effect;
    if (*charge).self_only != 0 {
        if inventory_cb_character_use_equipped_item(c, slot, ch_i32(c, CH_HANDLE), core::ptr::null_mut(), -1) {
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
        }
    } else {
        let flags = spell_flags((*charge).spell);
        if flags & 4 != 0 || flags & 2 != 0 {
            rs_inventory_use_equipped_item_begin(slot);
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
        } else if inventory_cb_character_use_equipped_item(c, slot, ch_i32(c, CH_HANDLE), core::ptr::null_mut(), -1) {
            inventory_cb_interface_set_screen(0, core::ptr::null_mut());
        }
    }
}

/// The pick overrides of the two "use ... begin" functions, after ui_clear_pick_overrides (the C++ reads the charge
/// effect's spell after that call, into a local).
unsafe fn use_begin_overrides(spell: i32) {
    if spell_radius(spell) != 0.0 {
        ui_pick_screen_override_on = true;
        ui_pick_override_x = spell_radius(spell);
        ui_pick_override_y = spell_radius(spell);
        if spell == 0x1d {
            ui_pick_world_override_on = true;
            ui_pick_world_override_pos = *(cur_character.add(CH_POS) as *const [f32; 3]);
            ui_pick_override_y = 1.0;
        }
    }
}
unsafe fn use_begin_cast(spell: i32) {
    if spell_flags(spell) & 2 != 0 {
        ui_pending_use_skill = spell;
        hud_target_mode = 0;
        return;
    }
    if spell_flags(spell) & 4 != 0 {
        ui_pending_use_skill = spell;
        hud_target_mode = 1;
        return;
    }
    inventory_cb_add_cast_spell(cur_character, spell, 999999);
    inventory_cb_world_pick_set_skill_filter(spell);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_use_list_item_begin(entry: *mut Entry) {
    count(C_USE_LIST_ITEM_BEGIN);
    let t = (*(*entry).item).type_;
    if (*t).charge_effect.is_null() {
        return;
    }
    inventory_cb_ui_clear_pick_overrides();
    let spell = (*(*(*(*entry).item).type_).charge_effect).spell;
    use_begin_overrides(spell);
    ui_using_list_item = true;
    ui_using_list_item_entry = entry;
    use_begin_cast(spell);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_use_equipped_item_begin(slot: i32) {
    count(C_USE_EQUIPPED_ITEM_BEGIN);
    let item = equip(status_character, slot);
    if (*(*item).type_).charge_effect.is_null() {
        return;
    }
    inventory_cb_ui_clear_pick_overrides();
    let spell = (*(*(*item).type_).charge_effect).spell;
    use_begin_overrides(spell);
    ui_using_equipped_item = true;
    ui_using_equipped_slot = slot;
    use_begin_cast(spell);
}

/// After a removal: count the rows, clamp the scroll position into [0, rows - page] (the C++'s `&= (pos <= 0) - 1`
/// after the min), the category icons and the scroll bar.
unsafe fn after_list_change() {
    rs_inventory_count_rows();
    let mut pos = core::cmp::min(inventory_scroll_pos, inventory_row_count.wrapping_sub(page_size()));
    pos &= ((pos <= 0) as i32).wrapping_sub(1);
    inventory_scroll_pos = pos;
    rs_inventory_update_category_buttons();
    rs_inventory_update_scrollbar();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_identify_item() {
    count(C_IDENTIFY_ITEM);
    let mut best: Ch = core::ptr::null_mut();
    let mut best_skill: f32 = 0.0;
    if !inventory_selection_is_list_row {
        return;
    }
    let row = inventory_scroll_pos + inventory_selected_row;
    let entry = rs_inventory_get_list_item(row);
    if entry.is_null() {
        return;
    }
    let head = addr_of_mut!(party_list) as Pl;
    let mut p = pl_next(head);
    while p != head {
        let c = inventory_cb_living_from_handle(pl_handle(p));
        if !c.is_null() && ch_flags(c) & 0x88 == 0 {
            let skill = inventory_cb_get_skill(c, SKILL_IDENTIFY);
            if skill > best_skill
                && inventory_cb_gametimer_elapsed(p.add(PL_SKILL_COOLDOWN + GAMETIMER_SIZE * SKILL_IDENTIFY as usize))
            {
                best = c;
                best_skill = skill;
            }
        }
        p = pl_next(p);
    }
    if best.is_null() {
        return;
    }
    if !inventory_cb_character_use_skill(SKILL_IDENTIFY, (*entry).item as *mut c_void, best) {
        return;
    }
    if inventory_cb_item_is_identified((*entry).item) {
        rs_inventory_item_info_popup_open_item((*entry).item);
        if inventory_open_mode {
            after_list_change();
        }
    } else {
        let mut buttons: [*mut c_char; 1] = [xstr(213)];
        inventory_cb_ui_message_box_show(xstr(697), xstr(698), -1, -1, 1, buttons.as_mut_ptr(), None, 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_confirm_destroy() {
    count(C_CONFIRM_DESTROY);
    let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)];
    inventory_cb_ui_message_box_show(xstr(645), xstr(699), -1, -1, 2, buttons.as_mut_ptr(),
                                     Some(inventory_cb_ptr_confirm_destroy_cb), 0);
    inventory_mouse_mode = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_confirm_destroy_cb(button: i32) {
    count(C_CONFIRM_DESTROY_CB);
    if button == 0 {
        rs_inventory_destroy_selected_item();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_destroy_selected_item() {
    count(C_DESTROY_SELECTED_ITEM);
    if !inventory_selection_is_list_row {
        return;
    }
    let index = inventory_scroll_pos + inventory_selected_row;
    let entry = rs_inventory_get_list_item(index);
    if entry.is_null() {
        return;
    }
    if !inventory_cb_item_can_destroy((*entry).item) {
        return;
    }
    if !inventory_cb_item_can_destroy((*entry).item) {
        return;
    }
    if (*entry).count <= 1 {
        inventory_cb_party_inventory_remove(index, true, 1);
        after_list_change();
    } else {
        (*entry).count -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_drag_to_equip() {
    count(C_DRAG_TO_EQUIP);
    let mut buttons: [i32; 2] = [-1, -1];
    let mut slots: [i32; 2] = [-1, -1];
    let mut n: i32 = 0;
    let entry = rs_inventory_get_list_item(inventory_scroll_pos + inventory_selected_row);
    let mut ok = true;
    let sc = status_character;
    if !inventory_cb_character_meets_item_requirements(sc, (*(*entry).item).type_) {
        ok = false;
    } else if (*(*(*entry).item).type_).slot == 5 && !equip(status_character, 5).is_null()
        && (*(*equip(status_character, 5)).type_).slot == 9
    {
        ok = false;
    }
    let mut i: i32 = 0;
    if ok {
        let sc = status_character;
        let heavy = |sc: Ch| !equip(sc, 7).is_null() && (*(*equip(sc, 7)).type_).slot == 8;
        match (*(*(*entry).item).type_).slot {
            0 => {
                slots[0] = 0;
                buttons[0] = 23;
                n = 1;
            }
            1 => {
                n = 2;
                slots[0] = 1;
                buttons[0] = 21;
                slots[1] = 2;
                buttons[1] = 22;
            }
            2 => {
                slots[0] = 3;
                buttons[0] = 26;
                n = 1;
            }
            3 => {
                slots[0] = 4;
                buttons[0] = 20;
                n = 1;
            }
            4 | 9 => {
                slots[0] = 5;
                buttons[0] = 24;
                n = 1;
            }
            5 => {
                slots[0] = 6;
                buttons[0] = 25;
                n = 1;
            }
            6 | 8 => {
                slots[0] = 7;
                buttons[0] = if heavy(sc) { 27 } else { 18 };
                n = 1;
            }
            7 => {
                slots[0] = 8;
                buttons[0] = if heavy(sc) { 27 } else { 19 };
                n = 1;
            }
            _ => {
                inventory_mouse_mode = 0;
                n = 0;
            }
        }
        i = 0;
        while i < n {
            let b = btn(buttons[i as usize]);
            if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
                (*b).flags |= 2;
                break;
            }
            i += 1;
        }
    }
    if !inventory_cb_mouse_is_down(0) {
        inventory_mouse_mode = 0;
        inventory_cb_item_page_out_all(INVENTORY_PAGE_SLOT);
        if i < n {
            rs_inventory_equip_item(slots[i as usize], entry);
            sound(0x28);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_equip_item(slot: i32, entry: *mut Entry) {
    count(C_EQUIP_ITEM);
    let mut old1: *mut ItemInfo = core::ptr::null_mut();
    let mut old2: *mut ItemInfo = core::ptr::null_mut();
    if slot == -1 {
        return;
    }
    if inventory_cb_items_same_type(equip(status_character, slot), (*entry).item) != 0 {
        return;
    }
    let mut remove = false;
    if (*entry).count > 1 {
        let item = inventory_cb_item_create_by_name((*(*(*entry).item).type_).name);
        inventory_cb_character_equip_item(&mut old1, &mut old2, status_character, slot, item);
        rs_inventory_page_in_equipped();
        (*entry).count -= 1;
    } else {
        inventory_cb_character_equip_item(&mut old1, &mut old2, status_character, slot, (*entry).item);
        rs_inventory_page_in_equipped();
        remove = true;
    }
    if game_flags & 2 != 0 {
        inventory_cb_mp_send_equip_item(status_character, slot, type_index((*(*entry).item).type_));
    }
    if (*(*(*entry).item).type_).kind == 0 {
        let c = status_character;
        inventory_cb_statscreen_refresh_anim(core::ptr::null_mut());
        inventory_cb_statscreen_refresh_anim(c);
    }
    if remove {
        inventory_cb_party_inventory_remove(entry_index(entry), false, 1);
    }
    let sc = status_character;
    if ch_i32(sc, CH_PROP_TAG) != 0 {
        *(sc.add(CH_PROP_TAG) as *mut i32) = ch_i32(sc, CH_DEFAULT_PROP_TAG);
    }
    if !old1.is_null() {
        inventory_cb_party_inventory_add_item(old1, 1, 1);
    }
    if !old2.is_null() {
        inventory_cb_party_inventory_add_item(old2, 1, 1);
    }
    rs_inventory_update_equip_slots();
    after_list_change();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_drag_from_equip() {
    count(C_DRAG_FROM_EQUIP);
    let b = btn(inventory_pressed_button);
    (*b).flags |= 2;
    if inventory_pressed_button >= 21 && inventory_pressed_button <= 22 {
        let other = if inventory_pressed_button == 21 { btn(22) } else { btn(21) };
        if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*other).x, (*other).y, (*other).w, (*other).h) {
            (*other).flags |= 2;
            if !inventory_cb_mouse_is_down(0) {
                inventory_mouse_mode = 0;
                rs_inventory_swap_rings();
                sound(0x28);
            }
            return;
        }
    }
    if !inventory_cb_mouse_is_down(0) {
        inventory_mouse_mode = 0;
        if !inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            let slot = rs_inventory_equip_index_for_button(inventory_pressed_button);
            if slot != -1 {
                rs_inventory_unequip_item(slot);
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_unequip_item(slot: i32) {
    count(C_UNEQUIP_ITEM);
    let item = inventory_cb_character_unequip_slot(status_character, slot, true);
    inventory_cb_party_inventory_add_item(item, 1, 1);
    rs_inventory_update_equip_slots();
    rs_inventory_count_rows();
    rs_inventory_update_category_buttons();
    rs_inventory_update_scrollbar();
    if game_flags & 2 != 0 {
        inventory_cb_mp_send_unequip_item(status_character, slot);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_swap_rings() {
    count(C_SWAP_RINGS);
    let mut old1: *mut ItemInfo = core::ptr::null_mut();
    let mut old2: *mut ItemInfo = core::ptr::null_mut();
    let ring1 = inventory_cb_character_unequip_slot(status_character, 1, true);
    let ring2 = inventory_cb_character_unequip_slot(status_character, 2, true);
    if !ring2.is_null() {
        inventory_cb_character_equip_item(&mut old1, &mut old2, status_character, 1, ring2);
        if !old1.is_null() {
            inventory_cb_item_free(old1);
        }
        if !old2.is_null() {
            inventory_cb_item_free(old2);
        }
    }
    if !ring1.is_null() {
        inventory_cb_character_equip_item(&mut old1, &mut old2, status_character, 2, ring1);
        if !old1.is_null() {
            inventory_cb_item_free(old1);
        }
        if !old2.is_null() {
            inventory_cb_item_free(old2);
        }
    }
    if !ring1.is_null() || !ring2.is_null() {
        rs_inventory_update_equip_slots();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw() {
    count(C_DRAW);
    let mut gold = [0 as c_char; 16];
    inventory_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..INVENTORY_NUM_BUTTONS as i32 {
        let b = btn(i);
        if (*b).flags & 3 != 0 {
            inventory_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_inventory_draw_list_rows();
    rs_inventory_draw_scrollbar();
    inventory_cb_sprintf_d(gold.as_mut_ptr(), party_gold);
    inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_gold) as *mut c_void);
    let gp = addr_of!(inventory_gold_pos) as *const [i32; 2];
    inventory_cb_gr_string(t2(gp, ri(), 0), t2(gp, ri(), 1), gold.as_ptr(), -1, gr_string_mode);
    rs_inventory_draw_item_model();
    rs_inventory_draw_character();
    match inventory_mouse_mode {
        3 => inventory_cb_ui_choice_popup_draw(),
        4 => rs_inventory_draw_drag_item(),
        5 => rs_inventory_draw_equipped_hover(),
        _ => {}
    }
    if rs_inventory_item_info_popup_is_active() {
        rs_inventory_item_info_popup_render();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_list_rows() {
    count(C_DRAW_LIST_ROWS);
    if inventory_row_count <= 0 {
        return;
    }
    let lp = addr_of!(inventory_list_pos) as *const [i32; 2];
    let x = t2(lp, ri(), 0);
    let mut y = t2(lp, ri(), 1);
    let rows = if inventory_row_count < page_size() { inventory_row_count } else { page_size() };
    let fh = inventory_cb_gr_get_font_height(-1);
    for i in 0..rows {
        let entry = rs_inventory_get_list_item(inventory_scroll_pos + i);
        let mut buf = [0 as c_char; 64];
        let (mut w, mut h) = (0i32, 0i32);
        rs_inventory_set_row_color(i);
        inventory_cb_item_get_display_name(buf.as_mut_ptr(), (*(*entry).item).type_);
        inventory_cb_gr_string(x, y, buf.as_ptr(), -1, gr_string_mode);
        inventory_cb_sprintf_d(buf.as_mut_ptr(), (*entry).count);
        inventory_cb_gr_get_string_size(&mut w, &mut h, buf.as_ptr(), -1, -1);
        let px = if inventory_plant_flags & 2 != 0 { 1 } else { 0 }; // planted draw fault (INVENTORY_PLANT_DRAW)
        inventory_cb_gr_string(t1(addr_of!(inventory_list_width) as *const i32, ri()).wrapping_sub(w).wrapping_add(x) + px, y,
                               buf.as_ptr(), -1, gr_string_mode);
        y = y.wrapping_add(fh);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_set_row_color(row: i32) {
    count(C_SET_ROW_COLOR);
    let index = inventory_scroll_pos + row;
    if row == inventory_selected_row {
        inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight) as *mut c_void);
        return;
    }
    let entry = rs_inventory_get_list_item(index);
    if !inventory_cb_item_is_identified((*entry).item) {
        inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_blue) as *mut c_void);
        return;
    }
    match inventory_cb_item_type_shop_category(type_index((*(*entry).item).type_)) {
        0 | 1 | 3 => {
            if !inventory_cb_character_can_equip_item(status_character, (*entry).item) {
                inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_red) as *mut c_void);
                return;
            }
        }
        _ => {}
    }
    inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void);
}

/// The scroll bar tiles (both units): whole tiles, then one flush with the end.
unsafe fn draw_scrollbar_tiles(bm: i32, x: i32, y: i32, h: i32, bm_h: i32) {
    inventory_cb_gr_set_color(255, 255, 255, 255);
    let n = h / bm_h;
    for i in 0..n {
        inventory_cb_ui_bitmap_scaled(bm, x, y.wrapping_add(bm_h.wrapping_mul(i)), gr_bitmap_wrap_mode);
    }
    inventory_cb_ui_bitmap_scaled(bm, x, y.wrapping_sub(bm_h).wrapping_add(h), gr_bitmap_wrap_mode);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_scrollbar() {
    count(C_DRAW_SCROLLBAR);
    if !inventory_scrollbar_visible {
        return;
    }
    draw_scrollbar_tiles(inventory_scrollbar_bm, inventory_scrollbar_x, inventory_scrollbar_y, inventory_scrollbar_h,
                         inventory_scrollbar_bm_h);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_item_model() {
    count(C_DRAW_ITEM_MODEL);
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    for i in 0..9 {
        if !equip(status_character, i).is_null() {
            let t = (*equip(status_character, i)).type_;
            let mesh = (*t).mesh;
            if !mesh.is_null() {
                inventory_cb_new_icam_get(addr_of_mut!(inventory_cameras) as *mut c_void, (*t).name, orient.as_mut_ptr(),
                                          pos.as_mut_ptr());
                rs_inventory_model_view_begin(i);
                rs_inventory_item_view_offset((*equip(status_character, i)).type_);
                inventory_cb_ui_3d_begin(pos.as_mut_ptr());
                rs_inventory_ui_render_item_mesh(mesh, pos.as_mut_ptr(), orient.as_mut_ptr());
                inventory_cb_ui_3d_end();
                rs_inventory_model_view_end();
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_ui_render_item_mesh(mesh: *mut c_void, pos: *mut f32, orient: *mut f32) {
    count(C_UI_RENDER_ITEM_MESH);
    let mut view_pos = [0.0f32, 0.0, -3.0];
    let mut light = Light::new();
    let mut view_orient = [0f32; 9];
    inventory_cb_matrix_make_identity(view_orient.as_mut_ptr());
    inventory_cb_gr_setup_3d(view_orient.as_mut_ptr(), view_pos.as_mut_ptr(), 60.0, true, 1);
    inventory_cb_ca_render_set_mesh(mesh);
    *(light.0.as_mut_ptr().add(LD_F14) as *mut f32) = 0.15;
    inventory_cb_ca_render_mesh(pos, orient, light.0.as_mut_ptr());
    inventory_cb_ca_render_set_mesh(core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_view_offset(t: *mut ItemType) {
    count(C_ITEM_VIEW_OFFSET);
    let r = ri();
    let vo = addr_of!(inventory_view_offsets) as *const ViewOffset;
    for i in 0..NUM_VIEW_OFFSETS {
        let e = vo.add(i);
        if c_eq((*e).name.as_ptr(), (*t).name) {
            *gr_off_x() = (*gr_off_x()).wrapping_add(t2(addr_of!((*e).offset) as *const [i32; 2], r, 0));
            *gr_off_y() = (*gr_off_y()).wrapping_add(t2(addr_of!((*e).offset) as *const [i32; 2], r, 1));
            break;
        }
    }
    if (*t).slot == 8 {
        let h = addr_of!(inventory_heavy_armor_offset) as *const [i32; 2];
        *gr_off_x() = (*gr_off_x()).wrapping_add(t2(h, r, 0));
        *gr_off_y() = (*gr_off_y()).wrapping_add(t2(h, r, 1));
    }
}

#[inline(always)]
unsafe fn model_offset(r: usize, slot: i32, k: usize) -> i32 {
    (*(addr_of!(inventory_model_view_offset) as *const [[i32; 2]; 9]).add(r)).as_ptr().offset(slot as isize).read()[k]
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_model_view_begin(slot: i32) {
    count(C_MODEL_VIEW_BEGIN);
    inventory_saved_view_x = *gr_off_x();
    inventory_saved_view_y = *gr_off_y();
    *gr_off_x() = inventory_saved_view_x.wrapping_add(model_offset(ri(), slot, 0));
    *gr_off_y() = inventory_saved_view_y.wrapping_add(model_offset(ri(), slot, 1));
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_model_view_end() {
    count(C_MODEL_VIEW_END);
    *gr_off_x() = inventory_saved_view_x;
    *gr_off_y() = inventory_saved_view_y;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_character() {
    count(C_DRAW_CHARACTER);
    let mut bone_pos = [0f32; 3];
    let mut cam_pos = [0f32; 3];
    let mut light = Light::new();
    let mut cam_orient = [0f32; 9];
    let mut bone_orient = [0f32; 9];
    if game_flags & 1 != 0 {
        inventory_cb_instance_process(ch_ptr(status_character, CH_INSTANCE) as *mut c_void, reported_frametime, false, 0);
    }
    inventory_cb_new_icam_get(addr_of_mut!(inventory_cameras) as *mut c_void,
                              *(info(status_character).add(CI_NAME) as *const *const c_char), cam_orient.as_mut_ptr(),
                              cam_pos.as_mut_ptr());
    inventory_cb_ui_3d_begin(cam_pos.as_mut_ptr());
    rs_inventory_render_character(status_character, cam_pos.as_mut_ptr(), cam_orient.as_mut_ptr());
    inventory_cb_ui_3d_end();

    if cur_level_index == 0x18 && inventory_cb_character_wearing_servant_disguise(status_character) {
        return;
    }
    if !equip(status_character, 5).is_null() {
        let bone = info_unk168(status_character, 0);
        if bone >= 0 {
            inventory_cb_get_bone_world_transform(ch_ptr(status_character, CH_INSTANCE) as *mut c_void, bone,
                                                  cam_orient.as_mut_ptr(), cam_pos.as_mut_ptr(), bone_orient.as_mut_ptr(),
                                                  bone_pos.as_mut_ptr());
            inventory_cb_ui_3d_begin(bone_pos.as_mut_ptr());
            inventory_cb_ca_render_set_mesh((*(*equip(status_character, 5)).type_).mesh);
            inventory_cb_ca_render_mesh(bone_pos.as_mut_ptr(), bone_orient.as_mut_ptr(), light.0.as_mut_ptr());
            inventory_cb_ca_render_set_mesh(core::ptr::null_mut());
            inventory_cb_ui_3d_end();
        }
    }
    if !equip(status_character, 6).is_null() {
        let bone = if info_unk168(status_character, 15) >= 0 {
            info_unk168(status_character, 15)
        } else {
            info_unk168(status_character, 1)
        };
        if bone >= 0 {
            inventory_cb_get_bone_world_transform(ch_ptr(status_character, CH_INSTANCE) as *mut c_void, bone,
                                                  cam_orient.as_mut_ptr(), cam_pos.as_mut_ptr(), bone_orient.as_mut_ptr(),
                                                  bone_pos.as_mut_ptr());
            inventory_cb_ui_3d_begin(bone_pos.as_mut_ptr());
            inventory_cb_ca_render_set_mesh((*(*equip(status_character, 6)).type_).mesh);
            inventory_cb_ca_render_mesh(bone_pos.as_mut_ptr(), bone_orient.as_mut_ptr(), light.0.as_mut_ptr());
            inventory_cb_ca_render_set_mesh(core::ptr::null_mut());
            inventory_cb_ui_3d_end();
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_render_character(c: Ch, pos: *mut f32, orient: *mut f32) {
    count(C_RENDER_CHARACTER);
    let inst = ch_ptr(c, CH_INSTANCE) as *mut c_void;
    let mut light = Light::new();
    let mut view_pos = [0.0f32, 0.0, -3.0];
    let mut view_orient = [0f32; 9];
    inventory_cb_matrix_make_identity(view_orient.as_mut_ptr());
    inventory_cb_gr_setup_3d(view_orient.as_mut_ptr(), view_pos.as_mut_ptr(), 60.0, true, 1);
    if *(info(status_character).add(CI_FLAGS) as *const u32) & 0x10000 != 0 {
        *(light.0.as_mut_ptr().add(LD_APPEARANCE) as *mut *mut c_void) =
            inventory_cb_charinfo_get_multi_appearance(info(status_character));
    }
    *(light.0.as_mut_ptr().add(LD_F14) as *mut f32) = 0.1;
    *(light.0.as_mut_ptr().add(LD_MODEL_PREFIX) as *mut *const c_char) = inventory_cb_hero_model_prefix(c);
    inventory_cb_instance_render(inst, pos, orient, light.0.as_mut_ptr());
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_drag_item() {
    count(C_DRAW_DRAG_ITEM);
    let entry = rs_inventory_get_list_item(inventory_scroll_pos + inventory_selected_row);
    if entry.is_null() || (*(*(*entry).item).type_).mesh.is_null() {
        return;
    }
    let lp = addr_of!(inventory_list_pos) as *const [i32; 2];
    let x = t2(lp, ri(), 0);
    let y = inventory_cb_gr_get_font_height(-1).wrapping_mul(inventory_selected_row).wrapping_add(t2(lp, ri(), 1));
    let (mut w, mut h) = (0i32, 0i32);
    inventory_cb_gr_get_string_size(&mut w, &mut h, inventory_cb_localize_item_name((*(*(*entry).item).type_).name), -1, -1);
    if !inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h) {
        rs_inventory_draw_item_preview((*entry).item);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_item_preview(item: *mut ItemInfo) {
    count(C_DRAW_ITEM_PREVIEW);
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    inventory_cb_new_icam_get(addr_of_mut!(inventory_cameras) as *mut c_void, (*(*item).type_).name, orient.as_mut_ptr(),
                              pos.as_mut_ptr());
    rs_inventory_preview_view_begin((*(*item).type_).slot);
    rs_inventory_item_view_offset((*item).type_);
    inventory_cb_ui_3d_begin(pos.as_mut_ptr());
    rs_inventory_ui_render_item_mesh((*(*item).type_).mesh, pos.as_mut_ptr(), orient.as_mut_ptr());
    inventory_cb_ui_3d_end();
    rs_inventory_model_view_end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_preview_view_begin(item_slot: i32) {
    count(C_PREVIEW_VIEW_BEGIN);
    inventory_saved_view_x = *gr_off_x();
    inventory_saved_view_y = *gr_off_y();
    let (b, index) = match item_slot {
        0 => (23, 0),
        1 => (21, 1),
        2 => (26, 3),
        3 => (20, 4),
        4 | 9 => (24, 5),
        5 => (25, 6),
        6 => (18, 7),
        7 => (19, 8),
        8 => (27, 7),
        _ => return,
    };
    let bs = btn(b);
    *gr_off_x() = (*gr_off_x()).wrapping_add((*bs).x.wrapping_neg().wrapping_sub((*bs).w / 2));
    *gr_off_y() = (*gr_off_y()).wrapping_add((*bs).y.wrapping_neg().wrapping_sub((*bs).h / 2));
    *gr_off_x() = (*gr_off_x()).wrapping_add(model_offset(ri(), index, 0).wrapping_add(game_mouse_x));
    *gr_off_y() = (*gr_off_y()).wrapping_add(model_offset(ri(), index, 1).wrapping_add(game_mouse_y));
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_draw_equipped_hover() {
    count(C_DRAW_EQUIPPED_HOVER);
    let slot = rs_inventory_equip_index_for_button(inventory_pressed_button);
    if slot == -1 {
        return;
    }
    let item = equip(status_character, slot);
    if item.is_null() || (*(*item).type_).mesh.is_null() {
        return;
    }
    let b = btn(inventory_pressed_button);
    if !inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
        rs_inventory_draw_item_preview(item);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_refresh_for_character() {
    count(C_REFRESH_FOR_CHARACTER);
    rs_inventory_update_species_tab();
    rs_inventory_page_in_equipped();
    rs_inventory_update_equip_slots();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_world_use_item_on_object(entry: *mut Entry, obj: Ch) {
    count(C_WORLD_USE_ITEM_ON_OBJECT);
    inventory_cb_ui_clear_pick_overrides();
    hud_target_mode = -1;
    inventory_cb_character_use_inventory_item(cur_character, entry, ch_i32(obj, CH_HANDLE), core::ptr::null_mut(), -1);
    inventory_cb_world_pick_clear_filter();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_world_use_equipped_item_on_object(slot: i32, obj: Ch) {
    count(C_WORLD_USE_EQUIPPED_ITEM_ON_OBJECT);
    inventory_cb_ui_clear_pick_overrides();
    hud_target_mode = -1;
    inventory_cb_character_use_equipped_item(cur_character, slot, ch_i32(obj, CH_HANDLE), core::ptr::null_mut(), -1);
    inventory_cb_world_pick_clear_filter();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_world_use_item_at_point(entry: *mut Entry, point: *mut c_void, arg: i32) {
    count(C_WORLD_USE_ITEM_AT_POINT);
    inventory_cb_ui_clear_pick_overrides();
    hud_target_mode = -1;
    inventory_cb_character_use_inventory_item(cur_character, entry, -1, point, arg);
    inventory_cb_world_pick_clear_filter();
}

// ============================================================================================================= the popup

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_load_bitmaps() {
    count(C_IP_LOAD_BITMAPS);
    let scale = inventory_cb_ui_get_scale();
    load_buttons(pbtn(0), pdef(0), POPUP_NUM_BUTTONS as i32, scale, -1);
    inventory_cb_progress_update(0);
    item_info_popup_scrollbar_bm = inventory_cb_bm_load(*(addr_of!(item_info_popup_scrollbar_names) as *const *const c_char)
                                                            .offset(ui_hires as isize), path_interface, -1);
    inventory_cb_bm_get_dimensions(item_info_popup_scrollbar_bm, addr_of_mut!(item_info_popup_scrollbar_bm_w),
                                   addr_of_mut!(item_info_popup_scrollbar_bm_h));
    item_info_popup_scrollbar_bm_w = scaled_trunc(item_info_popup_scrollbar_bm_w, scale);
    item_info_popup_scrollbar_bm_h = scaled_trunc(item_info_popup_scrollbar_bm_h, scale);
    item_info_popup_visible = false;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_open_item(item: *mut ItemInfo) {
    count(C_IP_OPEN_ITEM);
    if item.is_null() {
        return;
    }
    item_info_popup_item = item;
    inventory_cb_item_page_in(type_index((*item).type_), ITEM_PAGE_SLOT_POPUP, 0);
    item_info_popup_source = POPUP_SOURCE_ITEM;
    rs_inventory_item_info_popup_setup();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_setup() {
    count(C_IP_SETUP);
    item_info_popup_mouse_mode = 0;
    item_info_popup_pressed_button = -1;
    item_info_popup_text = inventory_cb_ring_format_info(item_info_popup_item);
    item_info_popup_line_count = 0;
    let len = c_len(item_info_popup_text) as i32;
    for i in 0..len {
        if *item_info_popup_text.offset(i as isize) == b'\n' as c_char {
            item_info_popup_line_count += 1;
        }
    }
    item_info_popup_scroll_pos = 0;
    rs_inventory_item_info_popup_update_scrollbar();
    item_info_popup_visible = true;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_update_scrollbar() {
    count(C_IP_UPDATE_SCROLLBAR);
    let r = ri();
    let page = t1(addr_of!(item_info_popup_page_size) as *const i32, r);
    if item_info_popup_line_count <= page {
        item_info_popup_scrollbar_visible = false;
        (*pbtn(1)).flags |= 4;
        (*pbtn(3)).flags |= 4;
        return;
    }
    (*pbtn(1)).flags &= !4;
    item_info_popup_scrollbar_visible = true;
    (*pbtn(3)).flags &= !4;
    let track = addr_of!(item_info_popup_scrollbar_track) as *const [i32; 2];
    let th = t1(addr_of!(item_info_popup_scrollbar_track_h) as *const i32, r);
    if item_info_popup_line_count <= 0 {
        item_info_popup_scrollbar_x = t2(track, r, 0);
        item_info_popup_scrollbar_y = t2(track, r, 1);
        item_info_popup_scrollbar_w = item_info_popup_scrollbar_bm_w;
        item_info_popup_scrollbar_h = th;
    } else {
        item_info_popup_scrollbar_x = t2(track, r, 0);
        item_info_popup_scrollbar_y = thumb(item_info_popup_scroll_pos, item_info_popup_line_count, th).wrapping_add(t2(track, r, 1));
        item_info_popup_scrollbar_w = item_info_popup_scrollbar_bm_w;
        item_info_popup_scrollbar_h = thumb(page, item_info_popup_line_count, th);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_open_type(t: i32) {
    count(C_IP_OPEN_TYPE);
    if t < 0 || t >= num_item_types {
        return;
    }
    item_info_popup_item = inventory_cb_item_create(t);
    if item_info_popup_item.is_null() {
        return;
    }
    item_info_popup_source = POPUP_SOURCE_TYPE;
    rs_inventory_item_info_popup_setup();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_frame(key: i32) -> i32 {
    count(C_IP_FRAME);
    let mut key = key;
    if !item_info_popup_visible {
        return key;
    }
    for i in 0..POPUP_NUM_BUTTONS as i32 {
        (*pbtn(i)).flags &= !2;
    }
    match item_info_popup_mouse_mode {
        0 => key = rs_inventory_item_info_popup_handle_click(key),
        1 => rs_inventory_item_info_popup_update_buttons(),
        2 => rs_inventory_item_info_popup_drag_scrollbar(),
        _ => {}
    }
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_handle_click(key: i32) -> i32 {
    count(C_IP_HANDLE_CLICK);
    item_info_popup_pressed_button = -1;
    for i in 0..POPUP_NUM_BUTTONS as i32 {
        let b = pbtn(i);
        let d = pdef(i);
        if (*b).flags & 4 == 0 && (*d).flags & 6 != 0
            && inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h)
        {
            (*b).flags |= 2;
            item_info_popup_pressed_button = i;
            if (*d).flags & 2 != 0 {
                if inventory_cb_mouse_was_pressed(0) {
                    item_info_popup_mouse_mode = 1;
                    inventory_cb_timer_invalidate(addr_of_mut!(item_info_popup_repeat_timer));
                    return key;
                }
            } else if (*d).flags & 4 != 0 {
                if inventory_cb_mouse_was_pressed(0) {
                    item_info_popup_mouse_mode = 1;
                    rs_inventory_item_info_popup_button_action(item_info_popup_pressed_button + 1);
                    inventory_cb_timer_set_timeout(addr_of_mut!(item_info_popup_repeat_timer), 500);
                    return key;
                }
            }
            break;
        }
    }
    if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, item_info_popup_scrollbar_x, item_info_popup_scrollbar_y,
                                  item_info_popup_scrollbar_w, item_info_popup_scrollbar_h)
        && inventory_cb_mouse_was_pressed(0)
    {
        item_info_popup_mouse_mode = 2;
        item_info_popup_drag_start_thumb = item_info_popup_scrollbar_y;
        item_info_popup_drag_start_y = game_mouse_y;
        return key;
    }
    if key == KEY_ESC {
        rs_inventory_item_info_popup_close();
        sound(0x24);
        return 0;
    }
    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    inventory_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_inventory_item_info_popup_page_up();
    } else if dz < 0 {
        rs_inventory_item_info_popup_page_down();
    }
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_page_up() {
    count(C_IP_PAGE_UP);
    if item_info_popup_scroll_pos > 0 {
        item_info_popup_scroll_pos =
            item_info_popup_scroll_pos.wrapping_sub(t1(addr_of!(item_info_popup_page_size) as *const i32, ri()));
        item_info_popup_scroll_pos &= ((item_info_popup_scroll_pos <= 0) as i32).wrapping_sub(1);
        rs_inventory_item_info_popup_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_page_down() {
    count(C_IP_PAGE_DOWN);
    let mut pos = item_info_popup_scroll_pos;
    let page = t1(addr_of!(item_info_popup_page_size) as *const i32, ri());
    let mut last = item_info_popup_line_count.wrapping_sub(page);
    if pos < last {
        pos = pos.wrapping_add(page);
        if pos < last {
            last = pos;
        }
        item_info_popup_scroll_pos = last;
        rs_inventory_item_info_popup_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_close() {
    count(C_IP_CLOSE);
    if item_info_popup_source & POPUP_SOURCE_TYPE != 0 {
        inventory_cb_item_free(item_info_popup_item);
    }
    if item_info_popup_source & POPUP_SOURCE_ITEM != 0 {
        inventory_cb_item_page_out_all(ITEM_PAGE_SLOT_POPUP);
    }
    item_info_popup_visible = false;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_button_action(id: i32) {
    count(C_IP_BUTTON_ACTION);
    match id {
        2 => {
            rs_inventory_item_info_popup_scroll_up();
            sound(0x25);
        }
        4 => {
            rs_inventory_item_info_popup_scroll_down();
            sound(0x25);
        }
        6 => {
            rs_inventory_item_info_popup_close();
            sound(0x24);
        }
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_scroll_up() {
    count(C_IP_SCROLL_UP);
    if item_info_popup_scroll_pos > 0 {
        item_info_popup_scroll_pos -= 1;
        rs_inventory_item_info_popup_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_scroll_down() {
    count(C_IP_SCROLL_DOWN);
    if item_info_popup_scroll_pos
        < item_info_popup_line_count.wrapping_sub(t1(addr_of!(item_info_popup_page_size) as *const i32, ri()))
    {
        item_info_popup_scroll_pos += 1;
        rs_inventory_item_info_popup_update_scrollbar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_update_buttons() {
    count(C_IP_UPDATE_BUTTONS);
    let id = item_info_popup_pressed_button + 1;
    if item_info_popup_pressed_button >= 0 && item_info_popup_pressed_button < POPUP_NUM_BUTTONS as i32 {
        let b = pbtn(id);
        if inventory_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !inventory_cb_mouse_is_down(0) {
            if (*b).flags & 2 != 0 && !inventory_cb_timer_valid(addr_of_mut!(item_info_popup_repeat_timer)) {
                rs_inventory_item_info_popup_button_action(id);
            }
        } else {
            if inventory_cb_timer_valid(addr_of_mut!(item_info_popup_repeat_timer))
                && inventory_cb_timer_elapsed(addr_of_mut!(item_info_popup_repeat_timer))
                && (*b).flags & 2 != 0
            {
                rs_inventory_item_info_popup_button_action(id);
                inventory_cb_timer_set_timeout(addr_of_mut!(item_info_popup_repeat_timer), 100);
            }
            return;
        }
    }
    item_info_popup_mouse_mode = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_drag_scrollbar() {
    count(C_IP_DRAG_SCROLLBAR);
    let r = ri();
    let track = addr_of!(item_info_popup_scrollbar_track) as *const [i32; 2];
    let offset = item_info_popup_drag_start_thumb
        .wrapping_add(game_mouse_y.wrapping_sub(t2(track, r, 1)).wrapping_sub(item_info_popup_drag_start_y));
    let mut pos = drag_pos(offset, t1(addr_of!(item_info_popup_scrollbar_track_h) as *const i32, r), item_info_popup_line_count);
    pos = core::cmp::max(pos, 0);
    let mut last = item_info_popup_line_count.wrapping_sub(t1(addr_of!(item_info_popup_page_size) as *const i32, r));
    if pos < last {
        last = pos;
    }
    item_info_popup_scroll_pos = last;
    rs_inventory_item_info_popup_update_scrollbar();
    if !inventory_cb_mouse_is_down(0) {
        item_info_popup_mouse_mode = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_render() {
    count(C_IP_RENDER);
    if !item_info_popup_visible {
        return;
    }
    inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text_box_bg) as *mut c_void);
    inventory_cb_gr_rect(0, 0, inventory_cb_gr_screen_width(), inventory_cb_gr_screen_height(), gr_rect_mode, 1.0);
    inventory_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..POPUP_NUM_BUTTONS as i32 {
        let b = pbtn(i);
        if (*b).flags & 3 != 0 {
            inventory_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_inventory_item_info_popup_draw_title();
    rs_inventory_item_info_popup_draw_text();
    rs_inventory_item_info_popup_draw_scrollbar();
    rs_inventory_item_info_popup_draw_model();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_draw_title() {
    count(C_IP_DRAW_TITLE);
    let mut name = [0 as c_char; 64];
    inventory_cb_item_get_display_name(name.as_mut_ptr(), (*item_info_popup_item).type_);
    inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void);
    let tp = addr_of!(item_info_popup_title_pos) as *const [i32; 2];
    inventory_cb_gr_string(t2(tp, ri(), 0), t2(tp, ri(), 1), name.as_ptr(), -1, gr_string_mode);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_draw_text() {
    count(C_IP_DRAW_TEXT);
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    let fh = inventory_cb_gr_get_font_height(-1);
    let h = inventory_cb_gr_get_font_height(-1).wrapping_mul(t1(addr_of!(item_info_popup_page_size) as *const i32, ri()));
    let y = item_info_popup_scroll_pos.wrapping_mul(fh).wrapping_neg();
    inventory_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let tp = addr_of!(item_info_popup_text_pos) as *const [i32; 2];
    inventory_cb_gr_set_clip(t2(tp, ri(), 0), t2(tp, ri(), 1), t1(addr_of!(item_info_popup_text_width) as *const i32, ri()), h);
    inventory_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void);
    inventory_cb_gr_string(0, y, item_info_popup_text, -1, gr_string_mode);
    inventory_cb_gr_set_clip(cx, cy, cw, ch);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_draw_scrollbar() {
    count(C_IP_DRAW_SCROLLBAR);
    if !item_info_popup_scrollbar_visible {
        return;
    }
    draw_scrollbar_tiles(item_info_popup_scrollbar_bm, item_info_popup_scrollbar_x, item_info_popup_scrollbar_y,
                         item_info_popup_scrollbar_h, item_info_popup_scrollbar_bm_h);
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_draw_model() {
    count(C_IP_DRAW_MODEL);
    let t = (*item_info_popup_item).type_;
    let mesh = (*t).mesh;
    if mesh.is_null() {
        return;
    }
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    inventory_cb_new_icam_get(addr_of_mut!(buysell_cameras) as *mut c_void, (*t).name, orient.as_mut_ptr(), pos.as_mut_ptr());
    rs_inventory_item_info_popup_view_begin();
    inventory_cb_ui_3d_begin(pos.as_mut_ptr());
    rs_inventory_ui_render_item_mesh(mesh, pos.as_mut_ptr(), orient.as_mut_ptr());
    inventory_cb_ui_3d_end();
    rs_inventory_item_info_popup_view_end();
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_view_begin() {
    count(C_IP_VIEW_BEGIN);
    item_info_popup_saved_view_x = *gr_off_x();
    item_info_popup_saved_view_y = *gr_off_y();
    let mo = addr_of!(item_info_popup_model_offset) as *const [i32; 2];
    *gr_off_x() = item_info_popup_saved_view_x.wrapping_add(t2(mo, ri(), 0));
    *gr_off_y() = item_info_popup_saved_view_y.wrapping_add(t2(mo, ri(), 1));
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_view_end() {
    count(C_IP_VIEW_END);
    *gr_off_x() = item_info_popup_saved_view_x;
    *gr_off_y() = item_info_popup_saved_view_y;
}

#[no_mangle]
pub unsafe extern "C" fn rs_inventory_item_info_popup_is_active() -> bool {
    count(C_IP_IS_ACTIVE);
    item_info_popup_visible
}

} // mod game
