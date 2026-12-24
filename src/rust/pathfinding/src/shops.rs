//! Round 8 of the parallel Rust port, module shops (2026-12-17; src/rust/notes/shops.md): the shop screen (screen 7,
//! game/new_buysell.cpp, Sum.exe 0x4048d0-0x4063a2: 42 functions) and item mesh paging (game/item_paging.cpp,
//! 0x46c7c0-0x46cc5f: 8 functions) in Rust. Not original code.
//!
//! The data stays C++'s: the shop's button table and records, the layout tables (namespace-scope `const` in the unit,
//! given external linkage under RUST_SHOPS), the list state, the repeat timer and the camera table of new_buysell.cpp;
//! item_page_slots and ip_general_mempool of item_paging.cpp; item_types, the party inventory and gold. They are read
//! and written here by their plain names. Every call into other C++ goes through the glue's extern "C" shims
//! (shops_cb_*, modern/rust_shops.cpp); the Character, Player, vim and gr_screen fields are read through shims too.
//! ItemType, item_info, shop_item, shopkeeper, party_inventory_entry, item_page_slot and Mempool are read through
//! `#[repr(C)]` mirrors or byte offsets whose numbers are static_asserts in engine/rust/shops_rust.h. Exports:
//! rs_shops_<name>.
//!
//! Float semantics (-ffp-eval-method=double; read in clang's x64 code of the unit, 2026-12-17):
//! - load_bitmaps: `(int)(w * scale + 0.5f)` is int and float to double, mulpd, addpd, cvttpd2dq; the scrollbar
//!   bitmap's `(int)(w * scale)` has no + 0.5 (cvtsi2sd, mulsd, cvttsd2si);
//! - update_scrollbar: `(float)a / (float)b * (float)h + 0.5f`: each int to float (an exact cast for these sizes),
//!   to double, divpd, mulpd, addpd, cvttsd2si;
//! - drag_scrollbar: `(float)offset / track_h * rows + 0.5f`: offset to float then double, the two ints straight to
//!   double, divsd, mulsd, addsd, cvttsd2si.
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic):
//! ui_bitmap_suffix_tga[ui_hires], buysell_scrollbar_names[ui_hires], every layout table [resolution_index],
//! item_types[entry->item_type], buysell_buttons[pressed + 1] in update_buttons (pressed is tested 0..39, so 40 is one
//! past the array, as in the original), localize_strings[n]; item_page_slots[slot] in item_page_out_all (never range
//! tested; the callers pass constants). The three NULL results of get_list_item that the C++ dereferences unguarded
//! (update_button_states, draw_item_list, the row click of handle_click) are dereferenced here too.

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_UPDATE_BUTTON_STATES: usize = 0;
pub const C_GET_LIST_ITEM: usize = 1;
pub const C_SHOP_FIND_ITEM_TYPE: usize = 2;
pub const C_BS_CAMERAS_PARSE_TABLE: usize = 3;
pub const C_LOAD_BITMAPS: usize = 4;
pub const C_INIT: usize = 5;
pub const C_SET_CATEGORY: usize = 6;
pub const C_UPDATE_CATEGORY_BUTTONS: usize = 7;
pub const C_CATEGORY_FIRST_INDEX: usize = 8;
pub const C_UPDATE_SCROLLBAR: usize = 9;
pub const C_COUNT_PARTY_ITEMS: usize = 10;
pub const C_LEAVE: usize = 11;
pub const C_FRAME: usize = 12;
pub const C_HANDLE_CLICK: usize = 13;
pub const C_CATEGORY_TOOLTIP: usize = 14;
pub const C_PAGE_UP: usize = 15;
pub const C_PAGE_DOWN: usize = 16;
pub const C_BUY_ITEM: usize = 17;
pub const C_SELL_ITEM: usize = 18;
pub const C_BUTTON_ACTION: usize = 19;
pub const C_GOTO_STATUS: usize = 20;
pub const C_GOTO_INVENTORY: usize = 21;
pub const C_SCROLL_UP: usize = 22;
pub const C_SCROLL_DOWN: usize = 23;
pub const C_GOTO_WEAPONS: usize = 24;
pub const C_GOTO_ARMOR: usize = 25;
pub const C_GOTO_MAGIC_ITEMS: usize = 26;
pub const C_GOTO_JEWELRY: usize = 27;
pub const C_GOTO_MISC: usize = 28;
pub const C_SHOW_ITEM_INFO: usize = 29;
pub const C_UPDATE_BUTTONS: usize = 30;
pub const C_DRAG_SCROLLBAR: usize = 31;
pub const C_DRAW: usize = 32;
pub const C_DRAW_ITEM_LIST: usize = 33;
pub const C_DRAW_SCROLLBAR: usize = 34;
pub const C_DRAW_ITEM_MODEL: usize = 35;
pub const C_MODEL_VIEW_BEGIN: usize = 36;
pub const C_MODEL_VIEW_END: usize = 37;
pub const C_RENDER_ITEM_MESH: usize = 38;
pub const C_SET_SHOPKEEPER_FROM_CHAR: usize = 39;
pub const C_HAS_OWNER_CHARACTER: usize = 40;
pub const C_RETURN_TRUE: usize = 41;
pub const C_ITEM_PAGE_IN_STUB: usize = 42;
pub const C_ITEM_PAGE_IN_MESH: usize = 43;
pub const C_ITEM_TYPE_PAGE_IN: usize = 44;
pub const C_ITEMS_RESET_PAGING: usize = 45;
pub const C_ITEM_PAGE_IN: usize = 46;
pub const C_ITEM_PAGE_OUT_ALL: usize = 47;
pub const C_ITEM_TYPE_IS_PAGED_IN: usize = 48;
pub const C_FIND_PLAYER_SLOT: usize = 49;
pub const C_COUNT: usize = 50;
rs_counters!(rs_shops_counters, ShopsCounters, C_COUNT);

pub const NUM_BUTTONS: usize = 40;
pub const PAGE_SLOT: i32 = 0x12; // the shop's 3D view (ITEM_PAGE_SLOT_POPUP)
pub const MAX_ITEM_PAGE_SLOTS: i32 = 19;
pub const NUM_IP_GENERAL_POOLS: i32 = 17;
pub const ITEM_PAGE_SLOT_TYPE: i32 = 17;
pub const ITEM_PAGE_SLOT_POPUP: i32 = 18;

/// The 64-bit ItemType (engine/objects/items.h): stride and the offsets read here (shops_rust.h asserts them).
pub const IT_SIZE: usize = 0x148;
pub const IT_NAME: usize = 0x0;
pub const IT_KIND: usize = 0x8;
pub const IT_MODEL: usize = 0x10;
pub const IT_MESH: usize = 0x18;
pub const IT_CHARGE_EFFECT: usize = 0x90;
pub const IT_DROP_TAG1: usize = 0xbc;
pub const IT_DROP_TAG2: usize = 0xc0;
/// clang's exact division by the stride 0x148 = 8 * 41 (sar 3, imul by the inverse of 41 mod 2^64).
pub const INV41: u64 = 0x8F9C_18F9_C18F_9C19;

/// gr_light_desc (vsdk/gr/gr.h), 64-bit: only its size and f14 are used here; the constructor runs in C++.
pub const LIGHT_SIZE: usize = 0x28;
pub const LIGHT_F14: usize = 0x18;

// The keys (vsdk/os/key.h).
pub const KEY_ESC: i32 = 0x01;
pub const KEY_Q: i32 = 0x10;
pub const KEY_R: i32 = 0x13;
pub const KEY_I: i32 = 0x17;
pub const KEY_B: i32 = 0x30;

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

/// shop_item (levelscripts/level_scripts.h): 8 bytes.
#[repr(C)]
pub struct ShopItem {
    pub item_type: i32,
    pub price: i32,
}
const _: () = assert!(core::mem::size_of::<ShopItem>() == 8);

/// shopkeeper, 64-bit: 0x28 bytes.
#[repr(C)]
pub struct Shopkeeper {
    pub name: *const c_char,
    pub num_sell: i32,
    pub sell: *mut ShopItem,
    pub num_buy: i32,
    pub buy: *mut ShopItem,
}
const _: () = assert!(core::mem::size_of::<Shopkeeper>() == 0x28);
const _: () = assert!(core::mem::offset_of!(Shopkeeper, sell) == 0x10 && core::mem::offset_of!(Shopkeeper, buy) == 0x20);

/// item_info, 64-bit: 0x18 bytes.
#[repr(C)]
pub struct ItemInfo {
    pub next: *mut ItemInfo,
    pub type_: *mut u8,
    pub charges: i32,
    pub unk0c: i32,
}
const _: () = assert!(core::mem::size_of::<ItemInfo>() == 0x18 && core::mem::offset_of!(ItemInfo, charges) == 0x10);

/// party_inventory_entry, 64-bit: 0x10 bytes.
#[repr(C)]
pub struct PartyInvEntry {
    pub count: i32,
    pub item: *mut ItemInfo,
}
const _: () = assert!(core::mem::size_of::<PartyInvEntry>() == 0x10 && core::mem::offset_of!(PartyInvEntry, item) == 8);

/// item_charge_effect: max_charges at +4.
#[repr(C)]
pub struct ChargeEffect {
    pub spell: i32,
    pub max_charges: i32,
}

/// Mempool (vsdk/os/memory.h), 64-bit: 0x20 bytes.
#[repr(C)]
pub struct Mempool {
    pub destination: *mut c_char,
    pub size: u32,
    pub offset: u32,
    pub name: [c_char; 0x10],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 0x20 && core::mem::offset_of!(Mempool, offset) == 0xc);

/// item_page_slot (engine/objects/item_paging.h), 64-bit: 0x18 bytes.
#[repr(C)]
pub struct PageSlot {
    pub type_: i32,
    pub vim_arg: i32,
    pub pool: *mut Mempool,
    pub paged: i32,
}
const _: () = assert!(core::mem::size_of::<PageSlot>() == 0x18 && core::mem::offset_of!(PageSlot, paged) == 0x10);

/// The scaled size of a bitmap: `(int)(w * scale + 0.5f)`, int and float to double, multiply and add in double,
/// truncated (cvttpd2dq: 0x80000000 out of range, as cvtt).
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}
/// The scrollbar bitmap's `(int)(w * scale)`: no + 0.5.
#[inline(always)]
pub fn scaled_trunc(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64)
}
/// update_scrollbar's `(int)((float)a / (float)b * (float)h + 0.5f)`.
#[inline(always)]
pub fn bar_frac(a: i32, b: i32, h: i32) -> i32 {
    cvtt((a as f32) as f64 / (b as f32) as f64 * (h as f32) as f64 + 0.5)
}
/// drag_scrollbar's `(int)((float)offset / track_h * rows + 0.5f)`.
#[inline(always)]
pub fn drag_pos(offset: i32, track_h: i32, rows: i32) -> i32 {
    cvtt((offset as f32) as f64 / track_h as f64 * rows as f64 + 0.5)
}
/// `p - item_types` for ItemType pointers, as clang computes it.
#[inline(always)]
pub fn item_type_index(p: usize, base: usize) -> i64 {
    (((p as i64).wrapping_sub(base as i64)) >> 3).wrapping_mul(INV41 as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_is_f64() {
        let mut found = 0;
        for &s in &[1.3333334f32, 0.7, 1.6, 2.0833333, 3.1, 0.9375] {
            for w in 0..2048 {
                if ((w as f32) * s + 0.5f32) as i32 != scaled_size(w, s) {
                    found += 1;
                }
            }
        }
        assert!(found > 0);
        assert_eq!(scaled_size(100, 2.5), 250);
        assert_eq!(scaled_trunc(3, 0.5), 1);
    }
    #[test]
    fn bars() {
        assert_eq!(bar_frac(0, 20, 278), 0);
        assert_eq!(bar_frac(16, 20, 278), 222);
        assert_eq!(drag_pos(139, 278, 20), 10);
        assert_eq!(drag_pos(-1000, 278, 20), -71);
    }
    #[test]
    fn type_index() {
        let base = 0x1000_0000usize;
        for i in 0..0x209 {
            assert_eq!(item_type_index(base + i * IT_SIZE, base), i as i64);
        }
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
    // new_buysell.cpp's data.
    static mut buysell_button_defs: [ButtonDef; NUM_BUTTONS];
    static mut buysell_buttons: [ButtonState; NUM_BUTTONS];
    static buysell_list_pos: [[i32; 2]; 3];
    static buysell_list_width: [i32; 3];
    static buysell_page_size: [i32; 3];
    static buysell_scrollbar_track: [[i32; 2]; 3];
    static buysell_scrollbar_track_h: [i32; 3];
    static buysell_model_view_offset: [[i32; 2]; 3];
    static buysell_gold_pos: [[i32; 2]; 3];
    static buysell_scrollbar_names: [*const c_char; 2];
    static mut buysell_scroll_pos: i32;
    static mut buysell_cameras: [u8; 0x3628];
    static mut buysell_scrollbar_x: i32;
    static mut buysell_scrollbar_y: i32;
    static mut buysell_scrollbar_w: i32;
    static mut buysell_scrollbar_h: i32;
    static mut buysell_hover_row: i32;
    static mut buysell_row_count: i32;
    static mut buysell_list_count: i32;
    static mut buysell_mouse_mode: i32;
    static mut buysell_drag_start_thumb: i32;
    static mut buysell_repeat_timer: i32; // RealtimeTimer: one int, its methods in C++
    static mut buysell_mode: i32;
    static mut buysell_saved_view_x: i32;
    static mut buysell_saved_view_y: i32;
    static mut buysell_scrollbar_bm_w: i32;
    static mut buysell_scrollbar_bm_h: i32;
    static mut buysell_selected_item: i32;
    static mut buysell_paused_game: i32;
    static mut buysell_list_entries: *mut ShopItem;
    static mut buysell_drag_start_y: i32;
    static mut buysell_shop: *mut Shopkeeper;
    static mut buysell_scrollbar_bm: i32;
    static mut buysell_scrollbar_visible: bool;
    static mut buysell_pressed_button: i32;
    // item_paging.cpp's data.
    static mut item_page_slots: [PageSlot; 19];
    static mut ip_general_mempool: [Mempool; 19];
    // Other units' data.
    static mut item_types: [u8; IT_SIZE * 0x209];
    static num_item_types: i32;
    static mut party_inventory: [PartyInvEntry; 521];
    static party_inventory_count: i32;
    static mut party_gold: i32;
    static game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static status_character: *mut c_void;
    static mut living_list: u8;  // Character sentinel: only its address is used
    static mut party_list: u8;   // Player sentinel: only its address is used
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static mut ui_color_gold: u8; // Color: only the address is passed
    static mut ui_color_highlight: u8;
    static mut ui_color_blue: u8;
    static mut ui_color_text: u8;
    static mut ui_color_red: u8;
    // The planted faults of the acceptance runs (0 normally; the glue defines them, SHOPS_PLANT_STATE / _DRAW).
    static shops_plant_state: i32;
    static shops_plant_draw: i32;

    // The glue's shims (modern/rust_shops.cpp).
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_get_scale")] fn shops_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_gadget_progress_update")] fn shops_cb_progress_update(flags: i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_bitmaps_load")] fn shops_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_bitmaps_get_dimensions")] fn shops_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    fn shops_cb_new_icam_load(table: *mut c_void, name: *const c_char);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_new_icam_get")] fn shops_cb_new_icam_get(table: *mut c_void, name: *const c_char, orient: *mut f32, pos: *mut f32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_level_load_game_is_paused")] fn shops_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_level_load_game_pause")] fn shops_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_level_load_game_unpause")] fn shops_cb_game_unpause();
    fn shops_cb_ui_screen_stop_player();
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_interface_set_screen")] fn shops_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_inventory_interface_close_screen")] fn shops_cb_interface_close_screen();
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_statscreen_refresh_anim")] fn shops_cb_statscreen_refresh_anim(c: *mut c_void);
    fn shops_cb_char_type(c: *mut c_void) -> i32;
    fn shops_cb_char_flags(c: *mut c_void) -> u32;
    fn shops_cb_char_live_next(c: *mut c_void) -> *mut c_void;
    fn shops_cb_char_name(c: *mut c_void) -> *const c_char;
    fn shops_cb_char_species(c: *mut c_void) -> i32;
    fn shops_cb_char_handle(c: *mut c_void) -> i32;
    fn shops_cb_player_next(p: *mut c_void) -> *mut c_void;
    fn shops_cb_player_handle(p: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ls_common_level_shopkeeper_find")] fn shops_cb_level_shopkeeper_find(name: *const c_char) -> *mut Shopkeeper;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_item_type_is_identified")] fn shops_cb_item_type_is_identified(t: *mut u8) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_item_type_is_stackable")] fn shops_cb_item_type_is_stackable(t: *mut u8) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_item_type_shop_category")] fn shops_cb_item_type_shop_category(t: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_shop_inventory_find_first_in_category")] fn shops_cb_shop_inventory_find_first_in_category(cat: i32, list: *mut ShopItem, count: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_party_inventory_find_type")] fn shops_cb_party_inventory_find_type(t: *mut u8) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_party_inventory_add_type")] fn shops_cb_party_inventory_add_type(t: i32, count: i32, charges: i32, sort: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_party_inventory_remove")] fn shops_cb_party_inventory_remove(slot: i32, free_item: bool, sort: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_message_box_is_active")] fn shops_cb_ui_message_box_is_active() -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_message_box_show")] fn shops_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                    buttons: *mut *mut c_char, callback: *mut c_void, flags: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_inventory_item_info_popup_is_active")] fn shops_cb_item_info_popup_is_active() -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_inventory_item_info_popup_frame")] fn shops_cb_item_info_popup_frame(key: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_inventory_item_info_popup_render")] fn shops_cb_item_info_popup_render();
    #[cfg_attr(feature = "retired_shops", link_name = "rs_inventory_item_info_popup_open_type")] fn shops_cb_item_info_popup_open_type(t: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_point_in_rect")] fn shops_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_interface_input_ready")] fn shops_cb_interface_input_ready() -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_input_os_mouse_was_pressed")] fn shops_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_input_os_mouse_was_double_clicked")] fn shops_cb_mouse_was_double_clicked(button: i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_input_os_mouse_is_down")] fn shops_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_input_os_mouse_get_delta")] fn shops_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_game_sound_game_play_sound")] fn shops_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_game_sound_sound_play_2d")] fn shops_cb_sound_play_2d(sound: i32, volume: f32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_tooltip_set")] fn shops_cb_ui_tooltip_set(x: i32, y: i32, w: i32, h: i32, text: *const c_char);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_mem_time_rt_invalidate")] fn shops_cb_timer_invalidate(t: *mut i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_mem_time_rt_SetTimeout")] fn shops_cb_timer_set_timeout(t: *mut i32, ms: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_mem_time_rt_valid")] fn shops_cb_timer_valid(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_mem_time_rt_elapsed")] fn shops_cb_timer_elapsed(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr2d_set_color")] fn shops_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr2d_set_color_ptr")] fn shops_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_bitmap_scaled")] fn shops_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr2d_get_font_height")] fn shops_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr2d_get_string_size")] fn shops_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE")] fn shops_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    fn shops_cb_sprintf_d(out: *mut c_char, v: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_item_get_display_name")] fn shops_cb_item_get_display_name(buf: *mut c_char, t: *mut u8);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_character_meets_item_requirements")] fn shops_cb_character_meets_item_requirements(c: *mut c_void, t: *mut u8) -> bool;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_3d_begin")] fn shops_cb_ui_3d_begin(pos: *mut f32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ui_core_ui_3d_end")] fn shops_cb_ui_3d_end();
    fn shops_cb_gr_offset_get(x: *mut i32, y: *mut i32);
    fn shops_cb_gr_offset_set(x: i32, y: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_matrix_make_identity")] fn shops_cb_matrix_make_identity(m: *mut f32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr3d_setup_3d")] fn shops_cb_gr_setup_3d(orient: *mut f32, pos: *mut f32, fov: f32, zbuffer: bool, a5: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ca_mesh_set_mesh")] fn shops_cb_ca_render_set_mesh(mesh: *mut c_void);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_ca_mesh_render_mesh")] fn shops_cb_ca_render_mesh(pos: *mut f32, orient: *mut f32, light: *mut u8);
    fn shops_cb_light_desc_construct(light: *mut u8);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_path_assets_vim_load")] fn shops_cb_vim_load(name: *const c_char, arg: i32) -> *mut c_void;
    fn shops_cb_vim_num_textures(v: *mut c_void) -> i32;
    fn shops_cb_vim_texture(v: *mut c_void, i: i32) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_skeleton_vim_find_tag")] fn shops_cb_vim_find_tag(v: *mut c_void, name: *const c_char) -> i32;
    #[cfg_attr(feature = "retired_shops", link_name = "rs_gr2d_page_in")] fn shops_cb_gr_page_in(bm: i32, flags: i32);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_allocators_set_current_mempool")] fn shops_cb_set_current_mempool(pool: *mut Mempool);
    fn shops_cb_printf(s: *const c_char);
    #[cfg_attr(feature = "retired_shops", link_name = "rs_mem_time_DebugError")] fn shops_cb_debug_error(file: *const c_char, line: i32, msg: *const c_char);
}

// ---- Small accessors ------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn btn(i: usize) -> *mut ButtonState {
    (addr_of_mut!(buysell_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn btn_i(i: i32) -> *mut ButtonState {
    (addr_of_mut!(buysell_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn def(i: usize) -> *mut ButtonDef {
    (addr_of_mut!(buysell_button_defs) as *mut ButtonDef).add(i)
}
#[inline(always)]
unsafe fn ri() -> isize {
    resolution_index as isize
}
#[inline(always)]
unsafe fn pair(t: *const [[i32; 2]; 3]) -> *const [i32; 2] {
    (t as *const [i32; 2]).offset(ri())
}
#[inline(always)]
unsafe fn one(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(ri())
}
#[inline(always)]
unsafe fn page_size() -> i32 {
    one(addr_of!(buysell_page_size))
}
#[inline(always)]
unsafe fn types_base() -> *mut u8 {
    addr_of_mut!(item_types) as *mut u8
}
#[inline(always)]
unsafe fn item_type(i: i32) -> *mut u8 {
    types_base().offset(i as isize * IT_SIZE as isize)
}
#[inline(always)]
unsafe fn rd<T: Copy>(p: *mut u8, off: usize) -> T {
    (p.add(off) as *const T).read_unaligned()
}
#[inline(always)]
unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
    (p.add(off) as *mut T).write_unaligned(v)
}
#[inline(always)]
unsafe fn type_mesh(t: *mut u8) -> *mut c_void {
    rd::<*mut c_void>(t, IT_MESH)
}
#[inline(always)]
unsafe fn slot(i: i32) -> *mut PageSlot {
    (addr_of_mut!(item_page_slots) as *mut PageSlot).offset(i as isize)
}
#[inline(always)]
unsafe fn pool(i: i32) -> *mut Mempool {
    (addr_of_mut!(ip_general_mempool) as *mut Mempool).offset(i as isize)
}
#[inline(always)]
unsafe fn inv(i: i32) -> *mut PartyInvEntry {
    (addr_of_mut!(party_inventory) as *mut PartyInvEntry).offset(i as isize)
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    shops_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn timer() -> *mut i32 {
    addr_of_mut!(buysell_repeat_timer)
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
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
#[inline(always)]
unsafe fn type_index(t: *mut u8) -> i32 {
    item_type_index(t as usize, types_base() as usize) as i32
}

// ---- The shop (screen 7) --------------------------------------------------------------------------------------------

/// 0x4048d0 buysell_update_button_states.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_update_button_states() {
    count(C_UPDATE_BUTTON_STATES);
    if buysell_selected_item >= 0 {
        let entry = rs_shops_get_list_item(buysell_selected_item);
        let t = item_type((*entry).item_type);
        if buysell_mode != 1 && party_gold < (*entry).price {
            (*btn(34)).flags |= 4;
        } else {
            (*btn(34)).flags &= !4;
        }
        if shops_cb_item_type_is_identified(t) {
            (*btn(36)).flags &= !4;
        } else {
            (*btn(36)).flags |= 4;
        }
    } else {
        (*btn(34)).flags |= 4;
        (*btn(36)).flags |= 4;
    }
}

/// 0x404960 buysell_get_list_item.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_get_list_item(row: i32) -> *mut ShopItem {
    count(C_GET_LIST_ITEM);
    if buysell_mode == 0 {
        return buysell_list_entries.offset(row as isize);
    }
    let mut row = row;
    let mut i = 0;
    while i < party_inventory_count {
        let index = rs_shops_shop_find_item_type((*(*inv(i)).item).type_);
        if index >= 0 {
            if row == 0 {
                return buysell_list_entries.offset(index as isize);
            }
            row -= 1;
        }
        i += 1;
    }
    core::ptr::null_mut()
}

/// 0x4049c0 shop_find_item_type.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_shop_find_item_type(t: *mut u8) -> i32 {
    count(C_SHOP_FIND_ITEM_TYPE);
    let index = type_index(t);
    let mut i = 0;
    while i < (*buysell_shop).num_buy {
        if (*(*buysell_shop).buy.offset(i as isize)).item_type == index {
            return i;
        }
        i += 1;
    }
    -1
}

/// 0x404a00 bs_cameras_parse_table.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_bs_cameras_parse_table() {
    count(C_BS_CAMERAS_PARSE_TABLE);
    shops_cb_new_icam_load(addr_of_mut!(buysell_cameras) as *mut c_void, c"bs_cameras.tbl".as_ptr());
}

/// 0x404a20 buysell_load_bitmaps: position and size are set only for a named record (no bitmap test); the
/// scrollbar bitmap's size is truncated without + 0.5.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = shops_cb_ui_get_scale();
    for i in 0..NUM_BUTTONS {
        let b = btn(i);
        let d = def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        shops_cb_progress_update(0);
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            let mut filename = [0 as c_char; 128];
            let f = filename.as_mut_ptr();
            c_cpy(f, name);
            let suffix = *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize);
            c_cpy(f.add(c_len(f)), suffix);
            (*b).bitmap = shops_cb_bm_load(f, path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(ri());
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            shops_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    let name = *(addr_of!(buysell_scrollbar_names) as *const *const c_char).offset(ui_hires as isize);
    buysell_scrollbar_bm = shops_cb_bm_load(name, path_interface, -1);
    shops_cb_bm_get_dimensions(buysell_scrollbar_bm, addr_of_mut!(buysell_scrollbar_bm_w), addr_of_mut!(buysell_scrollbar_bm_h));
    buysell_scrollbar_bm_w = scaled_trunc(buysell_scrollbar_bm_w, scale);
    buysell_scrollbar_bm_h = scaled_trunc(buysell_scrollbar_bm_h, scale);
}

/// 0x404bd0 buysell_init.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_init() {
    count(C_INIT);
    buysell_paused_game = 6;
    if (game_flags & 1) != 0 {
        if !shops_cb_game_is_paused() {
            buysell_paused_game |= 1;
            shops_cb_game_pause(0, 0);
        }
    } else {
        shops_cb_ui_screen_stop_player();
    }
    if buysell_shop.is_null() {
        shops_cb_interface_set_screen(0, core::ptr::null_mut());
        return;
    }
    buysell_mouse_mode = 0;
    buysell_pressed_button = -1;
    buysell_hover_row = -1;
    if status_character.is_null() || (shops_cb_char_flags(status_character) & 0x100) != 0 {
        let head = addr_of_mut!(living_list) as *mut c_void;
        let mut c = shops_cb_char_live_next(head);
        while c != head {
            if shops_cb_char_type(c) == 7 && (shops_cb_char_flags(c) & 0x108) == 0 {
                shops_cb_statscreen_refresh_anim(c);
                break;
            }
            c = shops_cb_char_live_next(c);
        }
        if c == head {
            shops_cb_interface_set_screen(0, core::ptr::null_mut());
            return;
        }
    }
    rs_shops_set_category(0);
}

/// 0x404cc0 buysell_set_category.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_set_category(mode: i32) {
    count(C_SET_CATEGORY);
    buysell_scroll_pos = 0;
    buysell_mode = mode;
    buysell_selected_item = -1;
    if mode == 0 {
        (*btn(1)).flags |= 1;
        (*btn(3)).flags |= 1;
        (*btn(32)).flags |= 1;
        (*btn(2)).flags &= !1;
        (*btn(4)).flags &= !1;
        (*btn(33)).flags &= !1;
    } else {
        (*btn(2)).flags |= 1;
        (*btn(4)).flags |= 1;
        (*btn(33)).flags |= 1;
        (*btn(1)).flags &= !1;
        (*btn(3)).flags &= !1;
        (*btn(32)).flags &= !1;
    }
    if !buysell_shop.is_null() {
        rs_shops_count_party_items();
        rs_shops_update_category_buttons();
        rs_shops_update_scrollbar();
    }
}

/// 0x404dc0 buysell_update_category_buttons: records 17/20/23/26/29 (the icons) and the next ones (the hot spots).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_update_category_buttons() {
    count(C_UPDATE_CATEGORY_BUTTONS);
    for cat in 0..5 {
        let icon = 17 + 3 * cat as usize;
        if rs_shops_category_first_index(cat) >= 0 {
            (*btn(icon)).flags |= 1;
            (*btn(icon + 1)).flags &= !4;
        } else {
            (*btn(icon)).flags &= !1;
            (*btn(icon + 1)).flags |= 4;
        }
    }
}

/// 0x404f70 buysell_category_first_index; the 64-bit build carries FIXED_BUILD's K3 (ShopCategoryButtons).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_category_first_index(category: i32) -> i32 {
    count(C_CATEGORY_FIRST_INDEX);
    if buysell_mode == 0 {
        return shops_cb_shop_inventory_find_first_in_category(category, buysell_list_entries, buysell_list_count);
    }
    // FIXED_BUILD: K3 ShopCategoryButtons: the first shown row of the category in the sell list.
    let mut row = 0;
    loop {
        let entry = rs_shops_get_list_item(row);
        if entry.is_null() {
            break;
        }
        if shops_cb_item_type_shop_category((*entry).item_type) == category {
            return row;
        }
        row += 1;
    }
    -1
}

/// 0x404fe0 buysell_update_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_update_scrollbar() {
    count(C_UPDATE_SCROLLBAR);
    let page = page_size();
    if buysell_row_count <= page {
        buysell_scrollbar_visible = false;
        (*btn(13)).flags |= 4;
        (*btn(15)).flags |= 4;
        return;
    }
    (*btn(13)).flags &= !4;
    buysell_scrollbar_visible = true;
    (*btn(15)).flags &= !4;
    let track = pair(addr_of!(buysell_scrollbar_track));
    let track_h = one(addr_of!(buysell_scrollbar_track_h));
    if buysell_row_count <= 0 {
        buysell_scrollbar_x = (*track)[0];
        buysell_scrollbar_y = (*track)[1];
        buysell_scrollbar_w = buysell_scrollbar_bm_w;
        buysell_scrollbar_h = track_h;
    } else {
        buysell_scrollbar_x = (*track)[0];
        buysell_scrollbar_y = bar_frac(buysell_scroll_pos, buysell_row_count, track_h).wrapping_add((*track)[1]);
        buysell_scrollbar_w = buysell_scrollbar_bm_w;
        buysell_scrollbar_h = bar_frac(page, buysell_row_count, track_h);
    }
}

/// 0x4050f0 buysell_count_party_items.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_count_party_items() {
    count(C_COUNT_PARTY_ITEMS);
    if buysell_mode == 0 {
        buysell_list_entries = (*buysell_shop).sell;
        buysell_list_count = (*buysell_shop).num_sell;
        buysell_row_count = (*buysell_shop).num_sell;
    } else {
        buysell_list_entries = (*buysell_shop).buy;
        buysell_list_count = (*buysell_shop).num_buy;
        buysell_row_count = 0;
        let mut i = 0;
        while i < buysell_list_count {
            if shops_cb_party_inventory_find_type(item_type((*buysell_list_entries.offset(i as isize)).item_type)) >= 0 {
                buysell_row_count += 1;
            }
            i += 1;
        }
    }
    let limit = buysell_row_count.wrapping_sub(page_size());
    let pos = if buysell_scroll_pos < limit { buysell_scroll_pos } else { limit };
    buysell_scroll_pos = if pos > 0 { pos } else { 0 };
}

/// 0x4051a0 buysell_leave.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_leave() {
    count(C_LEAVE);
    rs_shops_item_page_out_all(PAGE_SLOT);
    if (buysell_paused_game & 1) != 0 {
        shops_cb_game_unpause();
    }
    if (buysell_paused_game & 2) != 0 {
        shops_cb_statscreen_refresh_anim(core::ptr::null_mut());
    }
    if (buysell_paused_game & 4) != 0 {
        buysell_shop = core::ptr::null_mut();
    }
}

/// 0x4051e0 buysell_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_frame(key: i32) -> i32 {
    count(C_FRAME);
    for i in 0..NUM_BUTTONS {
        (*btn(i)).flags &= !2;
    }
    rs_shops_update_button_states();
    if shops_cb_ui_message_box_is_active() {
        return key;
    }
    if shops_cb_item_info_popup_is_active() {
        return shops_cb_item_info_popup_frame(key);
    }
    match buysell_mouse_mode {
        0 => rs_shops_handle_click(key),
        1 => {
            rs_shops_update_buttons();
            key
        }
        2 => {
            rs_shops_drag_scrollbar();
            key
        }
        _ => key,
    }
}

/// The row click of handle_click: select the row (and page its mesh into the 3D view's slot) if it is not selected.
unsafe fn select_row(i: i32) {
    if buysell_selected_item != buysell_scroll_pos.wrapping_add(i) {
        buysell_selected_item = buysell_scroll_pos.wrapping_add(i);
        rs_shops_item_page_out_all(PAGE_SLOT);
        let it = rs_shops_get_list_item(buysell_selected_item);
        rs_shops_item_page_in((*it).item_type, PAGE_SLOT, 0);
    }
}

/// 0x405260 buysell_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    buysell_pressed_button = -1;
    // The planted state fault (SHOPS_PLANT_STATE): -2 for -1 draws the same, only the screen state hash sees it.
    buysell_hover_row = if shops_plant_state != 0 { -2 } else { -1 };
    for i in 0..NUM_BUTTONS {
        let d = def(i);
        let b = btn(i);
        if ((*d).flags & 7) != 0 && shops_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            if ((*d).flags & 4) != 0 && shops_cb_interface_input_ready() {
                rs_shops_category_tooltip(i as i32);
            }
            if ((*b).flags & 4) == 0 {
                (*b).flags |= 2;
                buysell_pressed_button = i as i32;
                if ((*d).flags & 1) != 0 {
                    if shops_cb_mouse_was_pressed(0) {
                        buysell_mouse_mode = 1;
                        shops_cb_timer_invalidate(timer());
                        return key;
                    }
                } else if ((*d).flags & 2) != 0 {
                    if shops_cb_mouse_was_pressed(0) {
                        buysell_mouse_mode = 1;
                        rs_shops_button_action(buysell_pressed_button + 1);
                        shops_cb_timer_set_timeout(timer(), 500);
                        return key;
                    }
                }
                break;
            }
        }
    }

    if shops_cb_point_in_rect(game_mouse_x, game_mouse_y, buysell_scrollbar_x, buysell_scrollbar_y, buysell_scrollbar_w,
                              buysell_scrollbar_h)
        && shops_cb_mouse_was_pressed(0)
    {
        buysell_mouse_mode = 2;
        buysell_drag_start_thumb = buysell_scrollbar_y;
        buysell_drag_start_y = game_mouse_y;
        return key;
    }

    let mut rows = buysell_row_count;
    if rows >= page_size() {
        rows = page_size();
    }
    let fh = shops_cb_gr_get_font_height(-1);
    let lp = pair(addr_of!(buysell_list_pos));
    let lw = one(addr_of!(buysell_list_width));
    if shops_cb_point_in_rect(game_mouse_x, game_mouse_y, (*lp)[0], (*lp)[1], lw, fh.wrapping_mul(rows)) {
        let mut i = 0;
        while i < rows {
            if shops_cb_point_in_rect(game_mouse_x, game_mouse_y, (*lp)[0], (*lp)[1].wrapping_add(i.wrapping_mul(fh)), lw, fh) {
                buysell_hover_row = i;
                if shops_cb_mouse_was_double_clicked(0) {
                    select_row(i);
                    if buysell_mode == 0 {
                        rs_shops_buy_item(buysell_selected_item);
                    } else {
                        rs_shops_sell_item(buysell_selected_item);
                    }
                    return key;
                }
                if shops_cb_mouse_was_pressed(0) {
                    select_row(i);
                    return key;
                }
                break;
            }
            i += 1;
        }
    }

    match key {
        KEY_ESC | KEY_B => {
            sound(0x24);
            shops_cb_interface_set_screen(0, core::ptr::null_mut());
            return 0;
        }
        KEY_I => {
            let mut page: c_char = 0;
            buysell_paused_game &= !6;
            shops_cb_interface_set_screen(1, addr_of_mut!(page) as *mut c_void);
            sound(0x27);
            return 0;
        }
        KEY_Q if (game_flags & 1) != 0 => {
            buysell_paused_game &= !6;
            shops_cb_interface_set_screen(10, core::ptr::null_mut());
            sound(0x27);
            return 0;
        }
        KEY_R => {
            buysell_paused_game &= !6;
            shops_cb_interface_set_screen(2, core::ptr::null_mut());
            sound(0x27);
            return 0;
        }
        _ => {}
    }

    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    shops_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_shops_page_up();
    } else if dz < 0 {
        rs_shops_page_down();
    }
    key
}

/// 0x4056b0 buysell_category_tooltip: records 18, 21, 24, 27, 30 show localized 640..644.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_category_tooltip(button: i32) {
    count(C_CATEGORY_TOOLTIP);
    let id = match button {
        18 => 640,
        21 => 641,
        24 => 642,
        27 => 643,
        30 => 644,
        _ => return,
    };
    let mut text = [0 as c_char; 256];
    c_cpy(text.as_mut_ptr(), xstr(id));
    let b = btn_i(button);
    shops_cb_ui_tooltip_set((*b).x, (*b).y, (*b).w, (*b).h, text.as_ptr());
}

/// 0x405790 buysell_page_up (a position of 0 still pages, to 0).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_page_up() {
    count(C_PAGE_UP);
    if buysell_scroll_pos >= 0 {
        buysell_scroll_pos = buysell_scroll_pos.wrapping_sub(page_size());
        if buysell_scroll_pos <= 0 {
            buysell_scroll_pos = 0;
        }
        rs_shops_update_scrollbar();
    }
}

/// 0x4057c0 buysell_page_down.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_page_down() {
    count(C_PAGE_DOWN);
    let mut pos = buysell_scroll_pos;
    let page = page_size();
    let mut limit = buysell_row_count.wrapping_sub(page);
    if pos < limit {
        pos = pos.wrapping_add(page);
        if pos < limit {
            limit = pos;
        }
        buysell_scroll_pos = limit;
        rs_shops_update_scrollbar();
    }
}

/// 0x4057f0 buysell_buy_item.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_buy_item(row: i32) {
    count(C_BUY_ITEM);
    if row < 0 || row >= buysell_row_count {
        return;
    }
    let entry = rs_shops_get_list_item(row);
    if entry.is_null() {
        return;
    }
    if party_gold >= (*entry).price {
        let t = item_type((*entry).item_type);
        let s = shops_cb_party_inventory_find_type(t);
        if s >= 0 && !shops_cb_item_type_is_stackable(t) {
            let charge = rd::<*mut ChargeEffect>(t, IT_CHARGE_EFFECT);
            if !charge.is_null() && (*(*inv(s)).item).charges >= (*charge).max_charges {
                let mut buttons: [*mut c_char; 1] = [xstr(213)];
                shops_cb_ui_message_box_show(xstr(645), xstr(646), -1, -1, 1, buttons.as_mut_ptr(), core::ptr::null_mut(), 0);
                shops_cb_sound_play_2d(0x24, 1.0);
                return;
            }
        }
        party_gold = party_gold.wrapping_sub((*entry).price);
        shops_cb_party_inventory_add_type((*entry).item_type, 1, -1, 1);
        shops_cb_sound_play_2d(0x2b, 1.0);
        rs_shops_update_category_buttons();
        return;
    }
    shops_cb_sound_play_2d(0x24, 1.0);
}

/// 0x405900 buysell_sell_item.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_sell_item(row: i32) {
    count(C_SELL_ITEM);
    let entry = rs_shops_get_list_item(row);
    if entry.is_null() {
        return;
    }
    let s = shops_cb_party_inventory_find_type(item_type((*entry).item_type));
    if s < 0 {
        return;
    }
    shops_cb_sound_play_2d(0x2b, 1.0);
    // The planted state fault (SHOPS_PLANT_STATE) also pays one gold more per sale: the state trace's gold sees it.
    party_gold = party_gold.wrapping_add((*entry).price).wrapping_add(shops_plant_state);
    (*inv(s)).count = (*inv(s)).count.wrapping_sub(1);
    if (*inv(s)).count <= 0 {
        shops_cb_party_inventory_remove(s, true, 1);
        buysell_selected_item = -1;
        rs_shops_count_party_items();
        rs_shops_update_scrollbar();
        rs_shops_item_page_out_all(PAGE_SLOT);
    }
    rs_shops_update_category_buttons();
}

/// 0x4059a0 buysell_button_action: id = HiLite record + 1; scroll up plays its sound first.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_button_action(id: i32) {
    count(C_BUTTON_ACTION);
    match id {
        6 => {
            rs_shops_goto_status();
            sound(0x27);
        }
        8 => {
            rs_shops_goto_inventory();
            sound(0x27);
        }
        10 | 12 => {
            if buysell_mode == 0 {
                rs_shops_set_category(1);
            } else {
                rs_shops_set_category(0);
            }
            sound(0x28);
        }
        14 => {
            sound(0x25);
            rs_shops_scroll_up();
        }
        16 => {
            rs_shops_scroll_down();
            sound(0x25);
        }
        19 => {
            rs_shops_goto_weapons();
            sound(0x25);
        }
        22 => {
            rs_shops_goto_armor();
            sound(0x25);
        }
        25 => {
            rs_shops_goto_magic_items();
            sound(0x25);
        }
        28 => {
            rs_shops_goto_jewelry();
            sound(0x25);
        }
        31 => {
            rs_shops_goto_misc();
            sound(0x25);
        }
        35 => {
            if buysell_mode == 0 {
                rs_shops_buy_item(buysell_selected_item);
            } else {
                rs_shops_sell_item(buysell_selected_item);
            }
        }
        37 => {
            rs_shops_show_item_info();
            sound(0x23);
        }
        39 => {
            shops_cb_interface_close_screen();
            sound(0x24);
        }
        _ => {}
    }
}

/// 0x405ba0 buysell_goto_status.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_status() {
    count(C_GOTO_STATUS);
    buysell_paused_game &= !6;
    shops_cb_interface_set_screen(2, core::ptr::null_mut());
}

/// 0x405bc0 buysell_goto_inventory: the journal (10) in single player, inventory page 0 in multiplayer.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_inventory() {
    count(C_GOTO_INVENTORY);
    buysell_paused_game &= !6;
    if (game_flags & 1) != 0 {
        shops_cb_interface_set_screen(10, core::ptr::null_mut());
    } else {
        // D8300: the C++ writes only page[0] of four; interface_set_screen(1, ..) reads one byte.
        let mut page: [c_char; 4] = [0; 4];
        shops_cb_interface_set_screen(1, page.as_mut_ptr() as *mut c_void);
    }
}

/// 0x405c00 buysell_scroll_up.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_scroll_up() {
    count(C_SCROLL_UP);
    if buysell_scroll_pos > 0 {
        buysell_scroll_pos -= 1;
        rs_shops_update_scrollbar();
    }
}

/// 0x405c20 buysell_scroll_down.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_scroll_down() {
    count(C_SCROLL_DOWN);
    if buysell_scroll_pos < buysell_row_count.wrapping_sub(page_size()) {
        buysell_scroll_pos += 1;
        rs_shops_update_scrollbar();
    }
}

/// The five goto_* bodies: scroll to the category's first entry, kept a page from the end.
unsafe fn goto_category(category: i32) {
    let first = rs_shops_category_first_index(category);
    let limit = buysell_row_count.wrapping_sub(page_size());
    let pos = if first < limit { first } else { limit };
    buysell_scroll_pos = if pos > 0 { pos } else { 0 };
    rs_shops_update_scrollbar();
}

/// 0x405c50 buysell_goto_weapons.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_weapons() {
    count(C_GOTO_WEAPONS);
    goto_category(0);
}
/// 0x405c90 buysell_goto_armor.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_armor() {
    count(C_GOTO_ARMOR);
    goto_category(1);
}
/// 0x405cd0 buysell_goto_magic_items.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_magic_items() {
    count(C_GOTO_MAGIC_ITEMS);
    goto_category(2);
}
/// 0x405d10 buysell_goto_jewelry.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_jewelry() {
    count(C_GOTO_JEWELRY);
    goto_category(3);
}
/// 0x405d50 buysell_goto_misc.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_goto_misc() {
    count(C_GOTO_MISC);
    goto_category(4);
}

/// 0x405d90 buysell_show_item_info.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_show_item_info() {
    count(C_SHOW_ITEM_INFO);
    if buysell_selected_item >= 0 {
        let entry = rs_shops_get_list_item(buysell_selected_item);
        if !entry.is_null() {
            shops_cb_item_info_popup_open_type((*entry).item_type);
        }
    }
}

/// 0x405db0 buysell_update_buttons: the action fires on release over the button unless the repeat timer runs, and
/// every 100 ms while held. The record tested is pressed + 1 (the Press record after the HiLite).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let id = buysell_pressed_button.wrapping_add(1);
    if buysell_pressed_button >= 0 && buysell_pressed_button < NUM_BUTTONS as i32 {
        let b = btn_i(id);
        if shops_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if !shops_cb_mouse_is_down(0) {
            if ((*b).flags & 2) != 0 && !shops_cb_timer_valid(timer()) {
                rs_shops_button_action(id);
            }
        } else {
            if shops_cb_timer_valid(timer()) && shops_cb_timer_elapsed(timer()) && ((*b).flags & 2) != 0 {
                rs_shops_button_action(id);
                shops_cb_timer_set_timeout(timer(), 100);
            }
            return;
        }
    }
    buysell_mouse_mode = 0;
}

/// 0x405e80 buysell_drag_scrollbar.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_drag_scrollbar() {
    count(C_DRAG_SCROLLBAR);
    let track = pair(addr_of!(buysell_scrollbar_track));
    let offset = buysell_drag_start_thumb.wrapping_add(game_mouse_y.wrapping_sub((*track)[1]).wrapping_sub(buysell_drag_start_y));
    let mut pos = drag_pos(offset, one(addr_of!(buysell_scrollbar_track_h)), buysell_row_count);
    if pos < 0 {
        pos = 0;
    }
    let mut limit = buysell_row_count.wrapping_sub(page_size());
    if pos < limit {
        limit = pos;
    }
    buysell_scroll_pos = limit;
    rs_shops_update_scrollbar();
    if !shops_cb_mouse_is_down(0) {
        buysell_mouse_mode = 0;
    }
}

/// 0x405f10 buysell_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_draw() {
    count(C_DRAW);
    shops_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..NUM_BUTTONS {
        let b = btn(i);
        if ((*b).flags & 3) != 0 {
            shops_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    rs_shops_draw_item_list();
    rs_shops_draw_scrollbar();
    rs_shops_draw_item_model();
    let mut gold = [0 as c_char; 16];
    shops_cb_sprintf_d(gold.as_mut_ptr(), party_gold);
    shops_cb_gr_set_color_ptr(addr_of_mut!(ui_color_gold) as *mut c_void);
    let gp = pair(addr_of!(buysell_gold_pos));
    shops_cb_gr_string((*gp)[0], (*gp)[1], gold.as_ptr(), -1, gr_string_mode);
    if shops_cb_item_info_popup_is_active() {
        shops_cb_item_info_popup_render();
    }
}

/// 0x405fd0 buysell_draw_item_list: highlight for the hovered / selected row, blue unidentified, red when
/// status_character cannot use it (misc items never), else the text colour; the price right-aligned.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_draw_item_list() {
    count(C_DRAW_ITEM_LIST);
    if buysell_shop.is_null() {
        return;
    }
    let lp = pair(addr_of!(buysell_list_pos));
    let x = (*lp)[0];
    let mut y = (*lp)[1];
    let rows = if buysell_row_count < page_size() { buysell_row_count } else { page_size() };
    let fh = shops_cb_gr_get_font_height(-1);
    let mut i = 0;
    while i < rows {
        let row = buysell_scroll_pos.wrapping_add(i);
        let entry = rs_shops_get_list_item(row);
        let t = item_type((*entry).item_type);
        let mut buf = [0 as c_char; 64];
        let (mut w, mut h) = (0i32, 0i32);
        shops_cb_item_get_display_name(buf.as_mut_ptr(), t);
        let color = if i == buysell_hover_row || row == buysell_selected_item {
            addr_of_mut!(ui_color_highlight)
        } else if !shops_cb_item_type_is_identified(t) {
            addr_of_mut!(ui_color_blue)
        } else if rd::<i32>(t, IT_KIND) == 2 || shops_cb_character_meets_item_requirements(status_character, t) {
            addr_of_mut!(ui_color_text)
        } else {
            addr_of_mut!(ui_color_red)
        };
        shops_cb_gr_set_color_ptr(color as *mut c_void);
        shops_cb_gr_string(x, y, buf.as_ptr(), -1, gr_string_mode);
        shops_cb_sprintf_d(buf.as_mut_ptr(), (*entry).price);
        shops_cb_gr_get_string_size(&mut w, &mut h, buf.as_ptr(), -1, -1);
        let px = one(addr_of!(buysell_list_width)).wrapping_sub(w).wrapping_add(x);
        shops_cb_gr_string(if shops_plant_draw != 0 { px.wrapping_add(2) } else { px }, y, buf.as_ptr(), -1, gr_string_mode);
        y = y.wrapping_add(fh);
        i += 1;
    }
}

/// 0x406150 buysell_draw_scrollbar: whole tiles, then one tile flush with the end.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_draw_scrollbar() {
    count(C_DRAW_SCROLLBAR);
    if !buysell_scrollbar_visible {
        return;
    }
    shops_cb_gr_set_color(255, 255, 255, 255);
    let n = buysell_scrollbar_h / buysell_scrollbar_bm_h;
    let mut i = 0;
    while i < n {
        shops_cb_ui_bitmap_scaled(buysell_scrollbar_bm, buysell_scrollbar_x,
                                  buysell_scrollbar_y.wrapping_add(buysell_scrollbar_bm_h.wrapping_mul(i)), gr_bitmap_wrap_mode);
        i += 1;
    }
    shops_cb_ui_bitmap_scaled(buysell_scrollbar_bm, buysell_scrollbar_x,
                              buysell_scrollbar_y.wrapping_sub(buysell_scrollbar_bm_h).wrapping_add(buysell_scrollbar_h),
                              gr_bitmap_wrap_mode);
}

/// 0x406200 buysell_draw_item_model: the selected item's mesh with the camera of bs_cameras.tbl. new_icam_get writes
/// nothing when the name is not in the table; the original then renders from uninitialised locals. The Rust starts
/// them at zero, as the C++ does under SETTLE_UNINIT (shops.md, "Settle sites").
#[no_mangle]
pub unsafe extern "C" fn rs_shops_draw_item_model() {
    count(C_DRAW_ITEM_MODEL);
    if buysell_selected_item < 0 {
        return;
    }
    let entry = rs_shops_get_list_item(buysell_selected_item);
    if entry.is_null() {
        return;
    }
    let t = item_type((*entry).item_type);
    let mesh = type_mesh(t);
    if mesh.is_null() {
        return;
    }
    let mut pos = [0f32; 3];
    let mut orient = [0f32; 9];
    shops_cb_new_icam_get(addr_of_mut!(buysell_cameras) as *mut c_void, rd::<*const c_char>(t, IT_NAME), orient.as_mut_ptr(),
                          pos.as_mut_ptr());
    rs_shops_model_view_begin();
    shops_cb_ui_3d_begin(pos.as_mut_ptr());
    rs_shops_render_item_mesh(mesh, pos.as_mut_ptr(), orient.as_mut_ptr());
    shops_cb_ui_3d_end();
    rs_shops_model_view_end();
}

/// 0x406280 buysell_model_view_begin.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_model_view_begin() {
    count(C_MODEL_VIEW_BEGIN);
    let (mut x, mut y) = (0i32, 0i32);
    shops_cb_gr_offset_get(&mut x, &mut y);
    buysell_saved_view_x = x;
    buysell_saved_view_y = y;
    let off = pair(addr_of!(buysell_model_view_offset));
    shops_cb_gr_offset_set(buysell_saved_view_x.wrapping_add((*off)[0]), buysell_saved_view_y.wrapping_add((*off)[1]));
}

/// 0x4062c0 buysell_model_view_end.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_model_view_end() {
    count(C_MODEL_VIEW_END);
    shops_cb_gr_offset_set(buysell_saved_view_x, buysell_saved_view_y);
}

#[repr(C, align(8))]
struct LightDesc([u8; LIGHT_SIZE]);

/// 0x4062e0 buysell_render_item_mesh: the light is constructed before the mesh test; viewer at (0, 0, -3), identity,
/// fov 60.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_render_item_mesh(mesh: *mut c_void, pos: *mut f32, orient: *mut f32) {
    count(C_RENDER_ITEM_MESH);
    let mut light = LightDesc([0; LIGHT_SIZE]);
    shops_cb_light_desc_construct(light.0.as_mut_ptr());
    if mesh.is_null() {
        return;
    }
    let mut view_pos: [f32; 3] = [0.0, 0.0, -3.0];
    let mut view_orient = [0f32; 9];
    shops_cb_matrix_make_identity(view_orient.as_mut_ptr());
    shops_cb_gr_setup_3d(view_orient.as_mut_ptr(), view_pos.as_mut_ptr(), 60.0, true, 1);
    shops_cb_ca_render_set_mesh(mesh);
    wr::<f32>(light.0.as_mut_ptr(), LIGHT_F14, 0.15);
    shops_cb_ca_render_mesh(pos, orient, light.0.as_mut_ptr());
    shops_cb_ca_render_set_mesh(core::ptr::null_mut());
}

/// 0x406360 shop_set_shopkeeper_from_char.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_set_shopkeeper_from_char(character: *mut c_void) {
    count(C_SET_SHOPKEEPER_FROM_CHAR);
    if !character.is_null() {
        buysell_shop = shops_cb_level_shopkeeper_find(shops_cb_char_name(character));
    } else {
        buysell_shop = core::ptr::null_mut();
    }
}

/// 0x406390 ui_has_owner_character.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_has_owner_character() -> bool {
    count(C_HAS_OWNER_CHARACTER);
    !buysell_shop.is_null()
}

/// 0x4063a0 ui_return_true (the folded *_mouse_in_panel of several screens).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_return_true(_x: i32, _y: i32) -> bool {
    count(C_RETURN_TRUE);
    true
}

// ---- Item paging (item_paging.cpp) ------------------------------------------------------------------------------------

/// 0x46c7c0 item_page_in_stub: always 0.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_page_in_stub(_t: *mut u8, _s: *mut PageSlot) -> i32 {
    count(C_ITEM_PAGE_IN_STUB);
    0
}

/// 0x46c7d0 item_page_in_mesh: the mesh pointer is reloaded from the type after every call; drop points for weapons.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_page_in_mesh(t: *mut u8, s: *mut PageSlot) -> i32 {
    count(C_ITEM_PAGE_IN_MESH);
    wr::<*mut c_void>(t, IT_MESH, shops_cb_vim_load(rd::<*const c_char>(t, IT_MODEL), (*s).vim_arg));
    if type_mesh(t).is_null() {
        shops_cb_printf(c"FAILED TO PAGE VIF MESH FOR ITEM PAGE!\n".as_ptr());
        return 0;
    }
    let mut i = 0;
    while i < shops_cb_vim_num_textures(type_mesh(t)) {
        shops_cb_gr_page_in(shops_cb_vim_texture(type_mesh(t), i), 0);
        i += 1;
    }
    (*s).type_ = type_index(t);
    if !type_mesh(t).is_null() && rd::<i32>(t, IT_KIND) == 0 {
        wr::<i32>(t, IT_DROP_TAG1, shops_cb_vim_find_tag(type_mesh(t), c"$drop-ground01".as_ptr()));
        wr::<i32>(t, IT_DROP_TAG2, shops_cb_vim_find_tag(type_mesh(t), c"$drop-ground02".as_ptr()));
    }
    1
}

/// 0x46c880 item_type_page_in: a whole type into the "IP level" pool (slot 17), not rewound first.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_type_page_in(t: i32) -> i32 {
    count(C_ITEM_TYPE_PAGE_IN);
    if t < 0 || t >= num_item_types {
        return 0;
    }
    if rs_shops_item_type_is_paged_in(t) != 0 {
        return 1;
    }
    shops_cb_set_current_mempool((*slot(ITEM_PAGE_SLOT_TYPE)).pool);
    if rs_shops_item_page_in_mesh(item_type(t), slot(ITEM_PAGE_SLOT_TYPE)) == 0 {
        shops_cb_set_current_mempool(core::ptr::null_mut());
        return 0;
    }
    shops_cb_set_current_mempool(core::ptr::null_mut());
    1
}

/// 0x46c8f0 items_reset_paging.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_items_reset_paging() {
    count(C_ITEMS_RESET_PAGING);
    let mut i = 0;
    while i < num_item_types {
        wr::<*mut c_void>(item_type(i), IT_MESH, core::ptr::null_mut());
        i += 1;
    }
    for i in 0..MAX_ITEM_PAGE_SLOTS {
        (*slot(i)).type_ = -1;
        (*slot(i)).vim_arg = -1;
        (*slot(i)).paged = 0;
        (*pool(i)).offset = 0;
        (*slot(i)).pool = pool(i);
    }
}

/// 0x46c940 item_page_in (the third argument is never read).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_page_in(t: i32, sl: i32, _unused: i32) -> i32 {
    count(C_ITEM_PAGE_IN);
    if sl == ITEM_PAGE_SLOT_TYPE {
        return rs_shops_item_type_page_in(t);
    }
    if sl < 0 || sl >= MAX_ITEM_PAGE_SLOTS || t < 0 || t >= num_item_types {
        return 0;
    }
    let s = slot(sl);
    let ty = item_type(t);
    if (*s).type_ == t {
        return 1;
    }
    if (*s).type_ >= 0 {
        rs_shops_item_page_out_all(sl);
    }
    if rs_shops_item_type_is_paged_in(t) != 0 {
        (*s).type_ = t;
        (*s).vim_arg = -1;
        (*s).paged = 0;
        return 1;
    }
    if rs_shops_item_page_in_stub(ty, s) == 0 {
        (*(*s).pool).offset = 0;
        shops_cb_set_current_mempool((*s).pool);
        if rs_shops_item_page_in_mesh(ty, s) == 0 {
            shops_cb_printf(c"MESH PAGE FAILED!\n".as_ptr());
            shops_cb_set_current_mempool(core::ptr::null_mut());
            return 0;
        }
    }
    (*s).paged = 1;
    shops_cb_set_current_mempool(core::ptr::null_mut());
    1
}

/// 0x46ca50 item_page_out_all: slot 17 is never paged out; another general slot showing the same type takes over
/// the pool; for the popup slot (18) the other slot is cleared instead and slot 18 itself is left.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_page_out_all(sl: i32) {
    count(C_ITEM_PAGE_OUT_ALL);
    if sl == ITEM_PAGE_SLOT_TYPE {
        return;
    }
    let s = slot(sl);
    if (*s).type_ >= 0 && (*s).paged != 0 {
        let mut other = -1;
        let st = (*s).type_;
        for i in 0..NUM_IP_GENERAL_POOLS {
            if i != sl && (*slot(i)).type_ == st {
                other = i;
                break;
            }
        }
        if sl == ITEM_PAGE_SLOT_POPUP && other >= 0 {
            (*slot(other)).type_ = -1;
            (*slot(other)).vim_arg = -1;
            (*slot(other)).paged = 0;
            wr::<*mut c_void>(item_type((*s).type_), IT_MESH, core::ptr::null_mut());
            return;
        }
        shops_cb_printf(c"FULL PAGEOUT!\n".as_ptr());
        if other >= 0 {
            let p = (*slot(other)).pool;
            (*slot(other)).pool = (*s).pool;
            (*s).pool = p;
            (*slot(other)).paged = 1;
        } else {
            wr::<*mut c_void>(item_type((*s).type_), IT_MESH, core::ptr::null_mut());
            (*(*s).pool).offset = 0;
        }
    }
    (*s).type_ = -1;
    (*s).vim_arg = -1;
    (*s).paged = 0;
}

/// 0x46cb30 item_type_is_paged_in.
#[no_mangle]
pub unsafe extern "C" fn rs_shops_item_type_is_paged_in(t: i32) -> i32 {
    count(C_ITEM_TYPE_IS_PAGED_IN);
    if t < 0 {
        return 0;
    }
    (!type_mesh(item_type(t)).is_null()) as i32
}

/// 0x46cb50 item_paging_find_player_slot: single player by species, multiplayer by position in party_list (DebugError
/// forever past the fourth).
#[no_mangle]
pub unsafe extern "C" fn rs_shops_find_player_slot(character: *mut c_void, slot1: *mut i32, slot2: *mut i32) {
    count(C_FIND_PLAYER_SLOT);
    if (game_flags & 2) == 0 {
        let (a, b) = match shops_cb_char_species(character) {
            0 => (0, 1),
            1 => (2, 3),
            3 => (6, 7),
            2 => (4, 5),
            _ => (-1, -1),
        };
        *slot1 = a;
        *slot2 = b;
        return;
    }
    if shops_cb_char_type(character) == 7 {
        let head = addr_of_mut!(party_list) as *mut c_void;
        let mut i = 0;
        let mut p = shops_cb_player_next(head);
        while p != head {
            if shops_cb_player_handle(p) == shops_cb_char_handle(character) {
                break;
            }
            i += 1;
            p = shops_cb_player_next(p);
        }
        if i < 4 {
            *slot1 = i * 2;
            *slot2 = i * 2 + 1;
            return;
        }
        loop {
            shops_cb_debug_error(c"D:\\projects\\Summoner\\pccode\\Engine\\objects\\item_paging.cpp".as_ptr(), 671,
                                 c"Unable to find paging slot for player\n".as_ptr());
        }
    }
    *slot1 = -1;
    *slot2 = -1;
}

} // mod game
