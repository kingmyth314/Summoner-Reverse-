//! Round 8 of the parallel Rust port (2026-12-17): the module ui_window, for the 64-bit player build only
//! (src/rust/notes/ui_window.md):
//! - the VSDK window `ui_window` (vsdk/window.cpp): 17 members (the list, navigation, drawing, per-frame input);
//! - the pickup screen, screen 4 (game/new_pickup.cpp): 21 functions.
//!
//! The widget glue design of round 7 (ui_gadget.md): C++ owns every window and gadget object, its vtable and all the
//! data (the UI manager's globals, window.cpp's three globals, new_pickup.cpp's tables and .bss); the glue
//! (modern/rust_ui_window.cpp) defines each ported member and function and forwards here (rs_ui_window_*). The Rust
//! reads the objects through the `#[repr(C)]` mirrors below (x64 layout; engine/rust/ui_window_rust.h asserts the same
//! offsets). Virtual calls on **gadgets** go back through C++ shims (`ui_window_cb_v_*`): a gadget may be any widget.
//! `ui_window` is final in the game (MODERN_FINAL), so its own virtual self-calls (`is_disabled`, `send_event`, `dtor`)
//! are direct Rust calls, as clang devirtualises them. Everything else in C++ (ui_element's and ui_gadget's members,
//! which are ui_widgets' and ui_gadget's, the 2D calls through the widescreen wrappers of experimental/ui_shift.h, the
//! mouse, timers, sounds, the container and its items, the screens) goes through the shims too.
//!
//! Floats: the pickup screen's bitmap scale and its two scroll-bar conversions, evaluated in f64 as the 64-bit build
//! does (`-ffp-eval-method=double`: the `(float)` cast rounds to f32, the rest is double, truncated by cvttsd2si).
//! Integer arithmetic wraps as the C++'s does in practice. Indexes keep the C++'s raw pointer arithmetic (the
//! resolution and hi-res indexes, `pickup_buttons[pressed + 1]`, `pickup_item_selected[hover]`): no panic, the same
//! access. Integer division by zero (pickup_draw_scrollbar with a 0-high thumb bitmap; pickup_thumb_height with a 0
//! item count, which its caller excludes) ends the game in both (the C++'s divide fault, the Rust's panic -> abort).
//! The one index the Rust cannot keep: pickup_take_selected's `items[16]` (the C++ writes past it for a container of
//! more than 16 items, MAX_CONTAINER_ITEMS); the Rust stops storing and counts the event (slot C_TAKE_OVERFLOW).

#![allow(dead_code, unused_imports, non_upper_case_globals)]
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The counters (the order of the C++ header's enum) ----------------------------------------------------------
pub const UW_CLEAR_BITMAPS: usize = 0;
pub const UW_HANDLE_ARROW_KEY: usize = 1;
pub const UW_NAV_UP: usize = 2;
pub const UW_NAV_DOWN: usize = 3;
pub const UW_NAV_LEFT: usize = 4;
pub const UW_NAV_RIGHT: usize = 5;
pub const UW_SEND_EVENT: usize = 6;
pub const UW_INIT: usize = 7;
pub const UW_DTOR: usize = 8;
pub const UW_GET_FLAGS: usize = 9;
pub const UW_CONTAINS_POINT: usize = 10;
pub const UW_GADGET_AT: usize = 11;
pub const UW_DRAW: usize = 12;
pub const UW_PROCESS: usize = 13;
pub const UW_GET_MASK_PIXEL: usize = 14;
pub const UW_IS_HIDDEN: usize = 15;
pub const UW_IS_DISABLED: usize = 16;
pub const PK_LOAD_BITMAPS: usize = 17;
pub const PK_INIT: usize = 18;
pub const PK_THUMB_HEIGHT: usize = 19;
pub const PK_UPDATE_SCROLLBAR: usize = 20;
pub const PK_LEAVE: usize = 21;
pub const PK_FRAME: usize = 22;
pub const PK_HANDLE_CLICK: usize = 23;
pub const PK_PAGE_UP: usize = 24;
pub const PK_PAGE_DOWN: usize = 25;
pub const PK_TAKE_SELECTED: usize = 26;
pub const PK_CLOSE: usize = 27;
pub const PK_BUTTON_ACTION: usize = 28;
pub const PK_SCROLL_UP: usize = 29;
pub const PK_SCROLL_DOWN: usize = 30;
pub const PK_UPDATE_BUTTONS: usize = 31;
pub const PK_LIST_HANDLE_CLICK: usize = 32;
pub const PK_DRAG_SCROLLBAR: usize = 33;
pub const PK_DRAW: usize = 34;
pub const PK_DRAW_SCROLLBAR: usize = 35;
pub const PK_DRAW_ITEM_LIST: usize = 36;
pub const PK_MOUSE_IN_PANEL: usize = 37;
pub const C_FUNCS: usize = 38;
/// Event: pickup_take_selected met a container of more than 16 items (the C++ would write past `items[16]`).
pub const C_TAKE_OVERFLOW: usize = 38;
pub const C_COUNT: usize = 39;

rs_counters!(rs_ui_window_counters, UiWindowCounters, C_COUNT);

/// The planted-fault switch ([Debug] RustUiWindowFault, set by the glue at the first frame; 0 in a game): 1 the pickup
/// list opens with its first item unchecked, 2 the window never records the gadget under the mouse, 3 the pickup count
/// column one pixel right, 4 the window does not draw its first top-level gadget.
#[no_mangle]
pub static mut rs_ui_window_fault: i32 = 0;

// ---- The layouts (x64; engine/rust/ui_window_rust.h asserts the same numbers) ----------------------------------
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[repr(C)]
pub struct UiTooltip {
    pub next: *mut UiTooltip,
    pub prev: *mut UiTooltip,
    pub owner: *mut UiElement,
    pub text: [u8; 0x100],
    pub delay: i32,
    pub colors: *mut Color,
    pub x: i32,
    pub y: i32,
    pub font: i32,
}

pub type UiCallback = Option<unsafe extern "C" fn(i32, i32) -> bool>;

#[repr(C)]
pub struct UiElement {
    pub vptr: *const c_void,
    pub initialized: u8,
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub hidden: u8,
    pub disabled: u8,
    pub name: [u8; 0x102],
    pub id: i32,
    pub tooltips: UiTooltip,
    pub callback: UiCallback,
}

#[repr(C)]
pub struct UiGadget {
    pub e: UiElement,
    pub owned: u8,
    pub hotkeys: [i32; 2],
    pub gadget_type: i32,
    pub hotspot: i32,
    pub window: *mut UiElement,
    pub window_prev: *mut UiGadget,
    pub window_next: *mut UiGadget,
    pub parent: *mut UiGadget,
    pub first_child: *mut UiGadget,
    pub next_sibling: *mut UiGadget,
}

#[repr(C)]
pub struct UiWindow {
    pub e: UiElement,
    pub flags: i32,
    pub group: i32,
    pub gadgets: UiGadget,
    pub first_gadget: *mut UiGadget,
    pub mouse_over: *mut UiGadget,
    pub selected: *mut UiGadget,
    pub mask_bm: i32,
    pub background_bm: i32,
    pub mask_data: *mut u8,
    pub refresh: u8,
    pub colors: *mut Color,
    pub next: *mut UiWindow,
    pub prev: *mut UiWindow,
}

/// One button record of the pickup screen (`screen_button` = `ui_button_state`, 0x18 bytes).
#[repr(C)]
pub struct ScreenButton {
    pub flags: i32,
    pub bitmap: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// `screen_button_def` (0x40 bytes): name, {x, y} per resolution_index, flags (1 fires on release, 4 on press).
#[repr(C)]
pub struct ScreenButtonDef {
    pub name: [u8; 0x24],
    pub pos: [Point; 3],
    pub flags: i32,
}

#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

macro_rules! off {
    ($t:ty, $f:ident, $n:expr) => {
        const _: () = assert!(core::mem::offset_of!($t, $f) == $n);
    };
}
const _: () = assert!(core::mem::size_of::<UiElement>() == 616);
off!(UiElement, kind, 12);
off!(UiElement, x, 16);
off!(UiElement, hidden, 32);
off!(UiElement, disabled, 33);
off!(UiElement, name, 34);
off!(UiElement, id, 292);
off!(UiElement, tooltips, 296);
off!(UiElement, callback, 608);
const _: () = assert!(core::mem::size_of::<UiTooltip>() == 312);
const _: () = assert!(core::mem::size_of::<UiGadget>() == 688);
off!(UiGadget, owned, 616);
off!(UiGadget, window, 640);
off!(UiGadget, window_prev, 648);
off!(UiGadget, window_next, 656);
off!(UiGadget, parent, 664);
off!(UiGadget, next_sibling, 680);
const _: () = assert!(core::mem::size_of::<UiWindow>() == 1384);
off!(UiWindow, flags, 616);
off!(UiWindow, group, 620);
off!(UiWindow, gadgets, 624);
off!(UiWindow, first_gadget, 1312);
off!(UiWindow, mouse_over, 1320);
off!(UiWindow, selected, 1328);
off!(UiWindow, mask_bm, 1336);
off!(UiWindow, background_bm, 1340);
off!(UiWindow, mask_data, 1344);
off!(UiWindow, refresh, 1352);
off!(UiWindow, colors, 1360);
off!(UiWindow, next, 1368);
off!(UiWindow, prev, 1376);
const _: () = assert!(core::mem::size_of::<ScreenButton>() == 24);
const _: () = assert!(core::mem::size_of::<ScreenButtonDef>() == 64);
off!(ScreenButtonDef, pos, 0x24);
off!(ScreenButtonDef, flags, 0x3c);

// ---- Constants ---------------------------------------------------------------------------------------------------
const UI_USE_ID: i32 = -99999;
const UI_NO_ID: i32 = -99998;
const UI_EVENT_DRAW_BEGIN: i32 = 0;
const UI_EVENT_DRAW_END: i32 = 1;
const UI_EVENT_MOUSE_LEFT: i32 = 5;
const UI_EVENT_SELECTED: i32 = 7;
const UI_EVENT_DESELECTED: i32 = 8;
const UI_WINDOW_BORDER_MASK: i32 = 0x03;
const UI_WINDOW_ALLOW_ARROWS: i32 = 0x04;
const UI_WINDOW_ALLOW_WRAP: i32 = 0x08;
const UI_WINDOW_ALWAYS_SEL: i32 = 0x10;
const UI_WINDOW_MODAL: i32 = 0x20;
const UI_WINDOW_MODELESS: i32 = 0x40;
const UI_WINDOW_DESTROY: i32 = 0x80000000u32 as i32;
const KEY_ESC: i32 = 0x01;
const KEY_ENTER: i32 = 0x1c;
const KEY_UP: i32 = 0xc8;
const KEY_LEFT: i32 = 0xcb;
const KEY_RIGHT: i32 = 0xcd;
const KEY_DOWN: i32 = 0xd0;

/// `(int)(v * scale + 0.5f)` and `(int)(v * scale)` of the 64-bit build: int and float to double, mulsd, addsd,
/// cvttsd2si.
#[inline(always)]
fn scaled_round(v: i32, scale: f32) -> i32 {
    crate::glue::cvtt(v as f64 * scale as f64 + 0.5)
}
#[inline(always)]
fn scaled_trunc(v: i32, scale: f32) -> i32 {
    crate::glue::cvtt(v as f64 * scale as f64)
}
/// `(int)((float)a / b * c + 0.5f)`: the cast rounds to f32, the rest in double.
#[inline(always)]
fn ratio_round(a: i32, b: i32, c: i32) -> i32 {
    crate::glue::cvtt((a as f32) as f64 / b as f64 * c as f64 + 0.5)
}

/// `sprintf(buf, "%d", v)` (the count column of the pickup list): decimal, '-' for negatives, NUL-terminated.
fn format_int(buf: &mut [u8; 64], v: i32) {
    let mut tmp = [0u8; 12];
    let mut n = 0;
    let neg = v < 0;
    let mut u = if neg { (v as i64).unsigned_abs() } else { v as u64 };
    loop {
        tmp[n] = b'0' + (u % 10) as u8;
        n += 1;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    let mut k = 0;
    if neg {
        buf[k] = b'-';
        k += 1;
    }
    while n > 0 {
        n -= 1;
        buf[k] = tmp[n];
        k += 1;
    }
    buf[k] = 0;
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data, the glue's shims and the ported functions (not linked by cargo test; the layouts above
// are checked at compile time in both).
#[cfg(not(test))]
#[allow(clippy::missing_safety_doc)]
mod game {
use super::*;

// ---- C++ data (all of it stays C++'s) and the glue's shims ----------------------------------------------------
extern "C" {
    // window.cpp's .bss and the UI manager's globals (vsdk/unnamed_ui_manager_0x52f570.cpp).
    static mut ui_nav_best_gadget: *mut UiGadget;
    static mut ui_nav_best_distance: i32;
    static mut ui_window_processing: u8;
    static ui_group_depth: i32;
    static mut ui_window_sentinel: UiWindow;
    static mut ui_window_colors: Color;
    static ui_mouse_x: i32;
    static ui_mouse_y: i32;
    static mut ui_left_pressed: u8;
    static mut ui_left_released: u8;
    static mut ui_right_pressed: u8;
    static mut ui_right_released: u8;
    static mut ui_left_double_clicked: u8;
    static mut ui_right_double_clicked: u8;
    static ui_current_gadget: *mut UiGadget;
    static mut game_mouse_z: i32;

    // new_pickup.cpp's tables and .bss.
    static pickup_button_defs: [ScreenButtonDef; 9];
    static pickup_list_origin: [Point; 3];
    static pickup_list_row_width: [i32; 3];
    static pickup_list_count_x: [i32; 3];
    static pickup_list_button_x: [i32; 3];
    static pickup_checkbox_names: [[*const c_char; 2]; 2];
    static pickup_crossbox_names: [[*const c_char; 2]; 2];
    static pickup_scrollbar_names: [*const c_char; 2];
    static pickup_scrollbar_track: [Point; 3];
    static pickup_scrollbar_track_height: [i32; 3];
    static pickup_page_size: [i32; 3];
    static mut pickup_item_selected: [u8; 16];
    static mut pickup_mouse_mode: i32;
    static mut pickup_buttons: [ScreenButton; 9];
    static mut pickup_thumb_x: i32;
    static mut pickup_thumb_y: i32;
    static mut pickup_item_bm: [i32; 2];
    static mut pickup_thumb_w: i32;
    static mut pickup_thumb_h: i32;
    static mut pickup_drag_start_thumb_y: i32;
    static mut pickup_button_timer: i32; // RealtimeTimer (its int)
    static mut pickup_item_pressed_bm: [i32; 2];
    static mut pickup_thumb_bm_w: i32;
    static mut pickup_thumb_bm_h: i32;
    static mut pickup_flags: u32;
    static mut pickup_pressed_button: i32;
    static mut pickup_list_pressed: u8;
    static mut pickup_hover_item: i32;
    static mut pickup_drag_start_mouse_y: i32;
    static mut pickup_scroll_pos: i32;
    static mut pickup_scrollbar_bm: i32;
    static mut pickup_container: *mut c_void;
    static mut pickup_scrollbar_visible: u8;

    // Game globals the screen reads.
    static resolution_index: i32;
    static ui_hires: i32;
    static path_interface: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static game_flags: i32;
    static player_input: [u32; 3];
    static game_mouse_x: i32;
    static game_mouse_y: i32;

    // Virtual calls on gadgets.
    fn ui_window_cb_v_gadget_process(g: *mut UiGadget, key: i32) -> i32;
    fn ui_window_cb_v_gadget_send_event(g: *mut UiGadget, event: i32, value: i32) -> u8;
    fn ui_window_cb_v_gadget_draw(g: *mut UiGadget);
    fn ui_window_cb_v_gadget_is_selectable(g: *mut UiGadget) -> u8;
    fn ui_window_cb_v_gadget_dtor(g: *mut UiGadget);
    // ui_gadget's and ui_element's members (other modules' units).
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_delete_ui_gadget")] fn ui_window_cb_gadget_delete(g: *mut UiGadget);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_is_owned")] fn ui_window_cb_gadget_is_owned(g: *mut UiGadget) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_hit_test")] fn ui_window_cb_gadget_hit_test(g: *mut UiGadget, x: i32, y: i32) -> *mut UiGadget;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_get_screen_x")] fn ui_window_cb_gadget_get_screen_x(g: *mut UiGadget, offset: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_get_screen_y")] fn ui_window_cb_gadget_get_screen_y(g: *mut UiGadget, offset: i32) -> i32;
    fn ui_window_cb_gadget_find_nearest(dir: i32, g: *mut UiGadget, x: i32, y: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_clear_focus")] fn ui_window_cb_gadget_clear_focus(g: *mut UiGadget);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_el_get_size")] fn ui_window_cb_element_get_size(e: *mut c_void, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_el_init")] fn ui_window_cb_element_init(e: *mut c_void, kind: i32, x: i32, y: i32, w: i32, h: i32, id: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_el_dtor")] fn ui_window_cb_element_dtor(e: *mut c_void);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_el_is_hidden")] fn ui_window_cb_element_is_hidden(e: *mut c_void) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_el_is_disabled")] fn ui_window_cb_element_is_disabled(e: *mut c_void) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_ui_init")] fn ui_window_cb_ui_init();
    // 2D (through the widescreen wrappers, as the units call them).
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_gr2d_reset_clip")] fn ui_window_cb_gr_reset_clip();
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_gr2d_set_color")] fn ui_window_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_gr2d_set_color_ptr")] fn ui_window_cb_gr_set_color_ptr(c: *mut Color);
    fn ui_window_cb_gr_set_color_text();
    fn ui_window_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32);
    fn ui_window_cb_gr_rect(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_widgets_draw_bevel")] fn ui_window_cb_draw_bevel(x: i32, y: i32, w: i32, h: i32, light: *mut Color, dark: *mut Color, width: i32, inset: i32);
    fn ui_window_cb_gr_string(x: i32, y: i32, s: *const u8);
    fn ui_window_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const u8);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_gr2d_get_font_height")] fn ui_window_cb_gr_get_font_height(font: i32) -> i32;
    fn ui_window_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_bitmaps_load")] fn ui_window_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_bitmaps_get_dimensions")] fn ui_window_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_core_ui_get_scale")] fn ui_window_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_gadget_progress_update")] fn ui_window_cb_progress_update(flags: i32);
    // OS, timers, sounds.
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_input_os_mouse_get_delta")] fn ui_window_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_input_os_mouse_is_down")] fn ui_window_cb_mouse_is_down(button: i32) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_input_os_mouse_was_pressed")] fn ui_window_cb_mouse_was_pressed(button: i32) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_ui_core_point_in_rect")] fn ui_window_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_mem_time_rt_invalidate")] fn ui_window_cb_timer_invalidate(t: *mut i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_mem_time_rt_SetTimeout")] fn ui_window_cb_timer_set(t: *mut i32, ms: i32);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_mem_time_rt_valid")] fn ui_window_cb_timer_valid(t: *mut i32) -> u8;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_mem_time_rt_elapsed")] fn ui_window_cb_timer_elapsed(t: *mut i32) -> u8;
    fn ui_window_cb_game_play_sound(handle: i32);
    fn ui_window_cb_sound_play_2d(sound: i32);
    // The game: pause, the container and its items, the party, the screens, text.
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_level_load_game_is_paused")] fn ui_window_cb_game_is_paused() -> u8;
    fn ui_window_cb_game_pause();
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_level_load_game_unpause")] fn ui_window_cb_game_unpause();
    #[cfg_attr(feature = "retired_ui_window", link_name = "_Z21ui_screen_stop_playerv")] fn ui_window_cb_ui_screen_stop_player();
    fn ui_window_cb_mp_send_container_close(c: *mut c_void, num_taken: i32, num_items: i32, items: *mut *mut c_void,
                                            selected: *mut u8);
    fn ui_window_cb_container_num_items(c: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_container_get_item")] fn ui_window_cb_container_get_item(c: *mut c_void, i: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_container_remove_item")] fn ui_window_cb_container_remove_item(c: *mut c_void, it: *mut c_void);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_item_obj_is_gold")] fn ui_window_cb_item_is_gold(it: *mut c_void) -> i32;
    fn ui_window_cb_item_count(it: *mut c_void) -> i32;
    fn ui_window_cb_item_display_name(buf: *mut u8, it: *mut c_void);
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_item_obj_pickup")] fn ui_window_cb_item_obj_pickup(it: *mut c_void, flag: i32);
    fn ui_window_cb_party_inventory_sort();
    #[cfg_attr(feature = "retired_ui_window", link_name = "rs_game_misc_obj_mark_for_delete")] fn ui_window_cb_obj_mark_for_delete(o: *mut c_void);
    fn ui_window_cb_message_one();
    fn ui_window_cb_message_many(picked: i32);
    fn ui_window_cb_interface_close_to_play();
}

#[inline(always)]
unsafe fn res() -> isize {
    resolution_index as isize
}
#[inline(always)]
unsafe fn hires() -> isize {
    ui_hires as isize
}
#[inline(always)]
unsafe fn sentinel() -> *mut UiWindow {
    addr_of_mut!(ui_window_sentinel)
}
#[inline(always)]
unsafe fn gadgets_head(w: *mut UiWindow) -> *mut UiGadget {
    addr_of_mut!((*w).gadgets)
}

// ================================================================================================================
// ui_window (vsdk/window.cpp)
// ================================================================================================================

/// 0x52abc0: forgets the bitmaps without unlocking or releasing them.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_clear_bitmaps(w: *mut UiWindow) {
    count(UW_CLEAR_BITMAPS);
    if (*w).mask_bm >= 0 {
        (*w).mask_bm = -1;
    }
    if (*w).background_bm >= 0 {
        (*w).background_bm = -1;
    }
}

/// 0x52abf0: the arrow keys move the keyboard selection; returns the key if it was not an arrow, else 0.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_handle_arrow_key(w: *mut UiWindow, key: i32) -> i32 {
    count(UW_HANDLE_ARROW_KEY);
    let mut sw: i32 = 0;
    let mut sh: i32 = 0;
    ui_nav_best_distance = 999999999;
    ui_nav_best_gadget = null_mut();
    if !(*w).selected.is_null() {
        ui_window_cb_element_get_size((*w).selected as *mut c_void, &mut sw, &mut sh);
        let sx = ui_window_cb_gadget_get_screen_x((*w).selected, 0);
        let sy = ui_window_cb_gadget_get_screen_y((*w).selected, 0);
        let right = sx.wrapping_add(sw);
        let bottom = sy.wrapping_add(sh);
        let cx = sx.wrapping_add(right) / 2;
        let cy = bottom.wrapping_add(sy) / 2;
        match key {
            KEY_UP => rs_ui_window_nav_up(w, cx, sy),
            KEY_DOWN => rs_ui_window_nav_down(w, cx, bottom),
            KEY_LEFT => rs_ui_window_nav_left(w, sx, cy),
            KEY_RIGHT => rs_ui_window_nav_right(w, right, cy),
            _ => return key,
        }
    } else {
        let head = gadgets_head(w);
        match key {
            KEY_UP => {
                let mut g = (*head).window_next;
                while g != head {
                    ui_window_cb_gadget_get_screen_y(g, 0);
                    ui_window_cb_element_get_size(g as *mut c_void, &mut sw, &mut sh);
                    let d = (*w).e.y.wrapping_add((*w).e.h).wrapping_sub((*g).e.y.wrapping_add((*g).e.h));
                    if d < ui_nav_best_distance {
                        ui_nav_best_distance = d;
                        ui_nav_best_gadget = g;
                    }
                    g = (*g).window_next;
                }
            }
            KEY_DOWN => {
                let mut g = (*head).window_next;
                while g != head {
                    ui_window_cb_gadget_get_screen_y(g, 0);
                    let d = (*g).e.y.wrapping_sub((*w).e.y);
                    if d < ui_nav_best_distance {
                        ui_nav_best_distance = d;
                        ui_nav_best_gadget = g;
                    }
                    g = (*g).window_next;
                }
            }
            KEY_LEFT => {
                let mut g = (*head).window_next;
                while g != head {
                    ui_window_cb_gadget_get_screen_x(g, 0);
                    ui_window_cb_element_get_size(g as *mut c_void, &mut sw, &mut sh);
                    let mut d = (*w).e.w.wrapping_sub((*g).e.w).wrapping_sub((*g).e.x);
                    d = d.wrapping_add((*w).e.x);
                    if d < ui_nav_best_distance {
                        ui_nav_best_distance = d;
                        ui_nav_best_gadget = g;
                    }
                    g = (*g).window_next;
                }
            }
            KEY_RIGHT => {
                let mut g = (*head).window_next;
                while g != head {
                    ui_window_cb_gadget_get_screen_x(g, 0);
                    let d = (*g).e.x.wrapping_sub((*w).e.x);
                    if d < ui_nav_best_distance {
                        ui_nav_best_distance = d;
                        ui_nav_best_gadget = g;
                    }
                    g = (*g).window_next;
                }
            }
            _ => return key,
        }
    }
    if !ui_nav_best_gadget.is_null() {
        (*w).selected = ui_nav_best_gadget;
    }
    0
}

/// 0x52aea0 .. 0x52af90: the four searches; with "+Allow wrap" a miss searches again from the opposite edge.
unsafe fn nav(w: *mut UiWindow, dir: i32, px: i32, py: i32, wrap_x: i32, wrap_y: i32) {
    if !(*w).first_gadget.is_null() {
        ui_window_cb_gadget_find_nearest(dir, (*w).first_gadget, px, py);
    }
    if ui_nav_best_gadget.is_null() && !(*w).first_gadget.is_null() && ((*w).flags & UI_WINDOW_ALLOW_WRAP) != 0 {
        ui_window_cb_gadget_find_nearest(dir, (*w).first_gadget, wrap_x, wrap_y);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_nav_up(w: *mut UiWindow, px: i32, py: i32) {
    count(UW_NAV_UP);
    let wy = (*w).e.y.wrapping_add((*w).e.h).wrapping_sub(1);
    nav(w, 0, px, py, px, wy);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_nav_down(w: *mut UiWindow, px: i32, py: i32) {
    count(UW_NAV_DOWN);
    nav(w, 1, px, py, px, (*w).e.y);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_nav_left(w: *mut UiWindow, px: i32, py: i32) {
    count(UW_NAV_LEFT);
    let wx = (*w).e.x.wrapping_add((*w).e.w).wrapping_sub(1);
    nav(w, 2, px, py, wx, py);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_nav_right(w: *mut UiWindow, px: i32, py: i32) {
    count(UW_NAV_RIGHT);
    nav(w, 3, px, py, (*w).e.x, py);
}

/// 0x52aff0, vtable slot 1: -99999 means "the window's id"; the callback's answer, false without one (PLAIN_SOURCE).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_send_event(w: *mut UiWindow, event: i32, value: i32) -> bool {
    count(UW_SEND_EVENT);
    let value = if value == UI_USE_ID { (*w).e.id } else { value };
    match (*w).e.callback {
        Some(f) => f(event, value),
        None => false,
    }
}

/// 0x52b100: links the window last into the window list (the two walks call get_flags on every window and ignore it).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_init(w: *mut UiWindow, x: i32, y: i32, wd: i32, h: i32, id: i32, flags: i32) {
    count(UW_INIT);
    ui_window_cb_ui_init();
    ui_window_cb_element_init(w as *mut c_void, 1, x, y, wd, h, id);
    let mut flags = flags;
    if flags & UI_WINDOW_MODAL != 0 {
        flags &= !UI_WINDOW_MODELESS;
    }
    (*w).flags = flags;
    (*w).group = ui_group_depth;
    (*w).first_gadget = null_mut();
    (*w).mouse_over = null_mut();
    (*w).selected = null_mut();
    (*w).colors = addr_of_mut!(ui_window_colors);
    let s = sentinel();
    if flags & UI_WINDOW_MODAL != 0 {
        (*w).next = s;
        (*w).prev = (*s).prev;
        (*(*s).prev).next = w;
        (*s).prev = w;
        return;
    }
    let mut win = (*s).next;
    while win != s {
        rs_ui_window_get_flags(win);
        win = (*win).next;
    }
    let p = (*win).prev;
    (*w).prev = p;
    (*win).prev = w;
    (*p).next = w;
    (*w).next = win;
}

/// 0x52b630, vtable slot 0: deferred while ui_window::process runs; else every gadget unlinked and destroyed (owned
/// ones also deleted), the window out of the list, its tooltips freed.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_dtor(w: *mut UiWindow) {
    count(UW_DTOR);
    if ui_window_processing != 0 {
        (*w).flags |= UI_WINDOW_DESTROY;
        return;
    }
    rs_ui_window_clear_bitmaps(w);
    let head = gadgets_head(w);
    while (*head).window_next != head {
        let g = (*head).window_next;
        let gp = (*g).window_prev;
        let gn = (*g).window_next;
        (*g).window_next = null_mut();
        (*g).window_prev = null_mut();
        (*gp).window_next = gn;
        (*gn).window_prev = gp;
        if ui_window_cb_gadget_is_owned(g) != 0 {
            ui_window_cb_v_gadget_dtor(g);
            ui_window_cb_gadget_delete(g);
        } else {
            ui_window_cb_v_gadget_dtor(g);
        }
    }
    let wn = (*w).next;
    if !wn.is_null() {
        let wp = (*w).prev;
        (*w).next = null_mut();
        (*wn).prev = wp;
        (*w).prev = null_mut();
        (*wp).next = wn;
    }
    ui_window_cb_element_dtor(w as *mut c_void);
}

/// 0x52b700.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_get_flags(w: *mut UiWindow) -> i32 {
    count(UW_GET_FLAGS);
    (*w).flags
}

/// 0x52b7c0.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_contains_point(w: *mut UiWindow, px: i32, py: i32) -> bool {
    count(UW_CONTAINS_POINT);
    if !rs_ui_window_is_disabled(w) {
        let dx = px.wrapping_sub((*w).e.x);
        let dy = py.wrapping_sub((*w).e.y);
        if dx >= 0 && dy >= 0 && dx < (*w).e.w && dy < (*w).e.h {
            return true;
        }
    }
    false
}

/// 0x52b800: the last top-level gadget that reports a hit wins.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_gadget_at(w: *mut UiWindow, px: i32, py: i32) -> *mut UiGadget {
    count(UW_GADGET_AT);
    let mut found = null_mut();
    let mut g = (*w).first_gadget;
    while !g.is_null() {
        let hit = ui_window_cb_gadget_hit_test(g, px, py);
        if !hit.is_null() {
            found = hit;
        }
        g = (*g).next_sibling;
    }
    found
}

/// 0x52b9f0: the background bitmap stretched over the window, else border style 1, 2 or 3; the callback gets events 0
/// and 1 around the gadgets.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_draw(w: *mut UiWindow) {
    count(UW_DRAW);
    if rs_ui_window_is_disabled(w) {
        return;
    }
    ui_window_cb_gr_reset_clip();
    let (x, y, wd, h) = ((*w).e.x, (*w).e.y, (*w).e.w, (*w).e.h);
    if (*w).background_bm >= 0 {
        let mut bw: i32 = 0;
        let mut bh: i32 = 0;
        ui_window_cb_bm_get_dimensions((*w).background_bm, &mut bw, &mut bh);
        ui_window_cb_gr_set_color(255, 255, 255, 255);
        ui_window_cb_gr_bitmap_stretched((*w).background_bm, (*w).e.x, (*w).e.y, (*w).e.w, (*w).e.h, 0, 0, bw, bh);
    } else {
        let c = (*w).colors;
        match (*w).flags & UI_WINDOW_BORDER_MASK {
            1 => {
                ui_window_cb_gr_set_color_ptr(c.add(2));
                ui_window_cb_gr_rect(x, y, wd, h);
            }
            2 => {
                ui_window_cb_gr_set_color_ptr(c.add(2));
                ui_window_cb_gr_rect(x.wrapping_add(3), y.wrapping_add(3), wd.wrapping_sub(6), h.wrapping_sub(6));
                ui_window_cb_draw_bevel(x, y, wd, h, c, c.add(1), 3, 0);
            }
            3 => {
                ui_window_cb_gr_set_color_ptr(c.add(2));
                ui_window_cb_gr_rect(x.wrapping_add(5), y.wrapping_add(5), wd.wrapping_sub(10), h.wrapping_sub(10));
                ui_window_cb_draw_bevel(x, y, wd, h, c, c.add(1), 2, 0);
                ui_window_cb_draw_bevel(x, y, wd, h, c.add(3), c.add(3), 2, 2);
                ui_window_cb_draw_bevel(x, y, wd, h, c.add(1), c, 1, 4);
            }
            _ => {}
        }
    }
    rs_ui_window_send_event(w, UI_EVENT_DRAW_BEGIN, UI_NO_ID);
    let mut g = (*w).first_gadget;
    if rs_ui_window_fault == 4 && !g.is_null() {
        g = (*g).next_sibling; // planted draw fault 4: the first top-level gadget is not drawn
    }
    while !g.is_null() {
        ui_window_cb_v_gadget_draw(g);
        g = (*g).next_sibling;
    }
    rs_ui_window_send_event(w, UI_EVENT_DRAW_END, UI_NO_ID);
}

/// 0x52bc20: one frame of input (see the C++ for the "+Always a selection" loop, which never advances).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_process(w: *mut UiWindow, key: i32) -> i32 {
    count(UW_PROCESS);
    let mut key = key;
    let mut update = false;
    if rs_ui_window_is_hidden(w) || rs_ui_window_is_disabled(w) {
        let mut g = (*w).first_gadget;
        while !g.is_null() {
            key = ui_window_cb_v_gadget_process(g, key);
            g = (*g).next_sibling;
        }
        return key;
    }
    let mut dx: i32 = 0;
    let mut dy: i32 = 0;
    ui_window_processing = 1;
    ui_window_cb_mouse_get_delta(&mut dx, &mut dy, addr_of_mut!(game_mouse_z));
    if dx != 0 || dy != 0 || ui_left_released != 0 || ui_right_released != 0 || (*w).refresh != 0 {
        update = true;
        (*w).refresh = 0;
    }
    let over = rs_ui_window_gadget_at(w, ui_mouse_x, ui_mouse_y);
    if ((*w).flags & UI_WINDOW_ALWAYS_SEL) != 0 && (*w).selected.is_null() {
        let head = gadgets_head(w);
        let g = (*head).window_next;
        while g != head {
            if ui_window_cb_v_gadget_is_selectable(g) != 0 {
                (*w).selected = g;
                break;
            }
        }
    }
    if ui_window_cb_mouse_is_down(0) == 0 && ui_window_cb_mouse_is_down(1) == 0 && update {
        let mut sel: *mut UiGadget = null_mut();
        if !over.is_null() && ui_window_cb_v_gadget_is_selectable(over) != 0 {
            sel = over;
        } else if ((*w).flags & UI_WINDOW_ALWAYS_SEL) != 0 {
            sel = (*w).selected;
        }
        if (*w).selected != sel {
            if !(*w).selected.is_null() {
                ui_window_cb_v_gadget_send_event((*w).selected, UI_EVENT_DESELECTED, UI_USE_ID);
            }
            (*w).selected = sel;
            if !sel.is_null() {
                ui_window_cb_v_gadget_send_event(sel, UI_EVENT_SELECTED, UI_USE_ID);
            }
        }
    }
    if over != (*w).mouse_over {
        if !(*w).mouse_over.is_null() {
            ui_window_cb_v_gadget_send_event((*w).mouse_over, UI_EVENT_MOUSE_LEFT, UI_USE_ID);
        }
        if rs_ui_window_fault != 2 {
            (*w).mouse_over = over; // planted state fault 2 skips this
        }
    }
    let mut g = (*w).first_gadget;
    while !g.is_null() {
        key = ui_window_cb_v_gadget_process(g, key);
        g = (*g).next_sibling;
    }
    if over.is_null() && rs_ui_window_contains_point(w, ui_mouse_x, ui_mouse_y) && ui_left_pressed != 0 {
        ui_window_cb_gadget_clear_focus(ui_current_gadget);
        ui_left_pressed = 0;
    }
    if ((*w).flags & (UI_WINDOW_ALLOW_ARROWS | UI_WINDOW_ALLOW_WRAP)) != 0 {
        key = rs_ui_window_handle_arrow_key(w, key);
    }
    if !over.is_null() || rs_ui_window_contains_point(w, ui_mouse_x, ui_mouse_y) {
        ui_left_pressed = 0;
        ui_left_released = 0;
        ui_right_pressed = 0;
        ui_right_released = 0;
        ui_left_double_clicked = 0;
        ui_right_double_clicked = 0;
    }
    let f = (*w).flags;
    ui_window_processing = 0;
    if f & UI_WINDOW_DESTROY != 0 {
        rs_ui_window_dtor(w);
    }
    key
}

/// 0x52be90: the mask byte under a screen point, -1 outside the window or without mask data.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_get_mask_pixel(w: *mut UiWindow, px: i32, py: i32) -> i32 {
    count(UW_GET_MASK_PIXEL);
    let md = (*w).mask_data;
    if !md.is_null() {
        let dx = px.wrapping_sub((*w).e.x);
        let dy = py.wrapping_sub((*w).e.y);
        if dx >= 0 && dy >= 0 && dx < (*w).e.w && dy < (*w).e.h {
            return *md.offset(dy.wrapping_mul((*w).e.w).wrapping_add(dx) as isize) as i32;
        }
    }
    -1
}

/// 0x52bee0: hidden behind an enabled modal window later in the list, or hidden itself.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_is_hidden(w: *mut UiWindow) -> bool {
    count(UW_IS_HIDDEN);
    let s = sentinel();
    let mut win = (*w).next;
    while win != s {
        if !rs_ui_window_is_disabled(win) && ((*win).flags & UI_WINDOW_MODAL) != 0 {
            return true;
        }
        win = (*win).next;
    }
    ui_window_cb_element_is_hidden(w as *mut c_void) != 0
}

/// 0x52bf80, vtable slot 4: windows of another group count as disabled.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_is_disabled(w: *mut UiWindow) -> bool {
    count(UW_IS_DISABLED);
    if (*w).group != ui_group_depth {
        return true;
    }
    ui_window_cb_element_is_disabled(w as *mut c_void) != 0
}

// ================================================================================================================
// The pickup screen, screen 4 (game/new_pickup.cpp)
// ================================================================================================================

#[inline(always)]
unsafe fn button(i: isize) -> *mut ScreenButton {
    (addr_of_mut!(pickup_buttons) as *mut ScreenButton).offset(i)
}
#[inline(always)]
unsafe fn def(i: isize) -> *const ScreenButtonDef {
    (addr_of!(pickup_button_defs) as *const ScreenButtonDef).offset(i)
}
#[inline(always)]
unsafe fn at3(a: *const [i32; 3], i: isize) -> i32 {
    *(a as *const i32).offset(i)
}
#[inline(always)]
unsafe fn pt3(a: *const [Point; 3], i: isize) -> *const Point {
    (a as *const Point).offset(i)
}
#[inline(always)]
unsafe fn selected_ptr() -> *mut u8 {
    addr_of_mut!(pickup_item_selected) as *mut u8
}
#[inline(always)]
unsafe fn num_items() -> i32 {
    ui_window_cb_container_num_items(pickup_container)
}
#[inline(always)]
unsafe fn timer() -> *mut i32 {
    addr_of_mut!(pickup_button_timer)
}

/// 0x4205d0, from interface_load_all: the nine button records, the check box bitmaps and the scroll bar's.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_load_bitmaps() {
    count(PK_LOAD_BITMAPS);
    let scale = ui_window_cb_ui_get_scale();
    for i in 0..9isize {
        let b = button(i);
        let d = def(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        ui_window_cb_progress_update(0);
        if (*d).name[0] == 0 {
            continue;
        }
        // strcpy(name, d->name); strcat(name, ui_bitmap_suffix_tga[ui_hires]);
        let mut name = [0u8; 128];
        let mut k = 0usize;
        let src = (*d).name.as_ptr();
        while *src.add(k) != 0 {
            name[k] = *src.add(k);
            k += 1;
        }
        let suffix = *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(hires()) as *const u8;
        let mut j = 0usize;
        loop {
            let c = *suffix.add(j);
            name[k] = c;
            if c == 0 {
                break;
            }
            k += 1;
            j += 1;
        }
        (*b).bitmap = ui_window_cb_bm_load(name.as_ptr() as *const c_char, path_interface, -1);
        let p = (addr_of!((*d).pos) as *const Point).offset(res());
        (*b).x = (*p).x;
        (*b).y = (*p).y;
        ui_window_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
        (*b).w = scaled_round((*b).w, scale);
        (*b).h = scaled_round((*b).h, scale);
        if i == 0 {
            (*b).flags |= 1;
        }
    }
    let check = (addr_of!(pickup_checkbox_names) as *const [*const c_char; 2]).offset(hires());
    let cross = (addr_of!(pickup_crossbox_names) as *const [*const c_char; 2]).offset(hires());
    for i in 0..2usize {
        pickup_item_pressed_bm[i] = ui_window_cb_bm_load((*check)[i], path_interface, -1);
        pickup_item_bm[i] = ui_window_cb_bm_load((*cross)[i], path_interface, -1);
    }
    let sb = *(addr_of!(pickup_scrollbar_names) as *const *const c_char).offset(hires());
    pickup_scrollbar_bm = ui_window_cb_bm_load(sb, path_interface, -1);
    ui_window_cb_bm_get_dimensions(pickup_scrollbar_bm, addr_of_mut!(pickup_thumb_bm_w), addr_of_mut!(pickup_thumb_bm_h));
    pickup_thumb_bm_w = scaled_trunc(pickup_thumb_bm_w, scale);
    pickup_thumb_bm_h = scaled_trunc(pickup_thumb_bm_h, scale);
}

/// 0x4207d0, screen 4 init (the container from interface_set_screen).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_init(c: *mut c_void) {
    count(PK_INIT);
    pickup_container = c;
    *selected_ptr().cast::<[u8; 16]>() = [1u8; 16];
    if rs_ui_window_fault == 1 {
        *selected_ptr() = 0; // planted state fault 1
    }
    pickup_flags = 0;
    if game_flags & 1 != 0 {
        if ui_window_cb_game_is_paused() == 0 {
            pickup_flags |= 1;
            ui_window_cb_game_pause();
        }
    } else {
        ui_window_cb_ui_screen_stop_player();
        pickup_flags |= 2;
    }
    pickup_scroll_pos = 0;
    rs_ui_window_pickup_update_scrollbar();
}

/// FIXED_BUILD K12 (PickupScrollbar): the thumb height, the track scaled by page / items, no shorter than the thumb
/// bitmap (when that fits the track).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_thumb_height() -> i32 {
    count(PK_THUMB_HEIGHT);
    let track = at3(addr_of!(pickup_scrollbar_track_height), res());
    let page = at3(addr_of!(pickup_page_size), res());
    let count_ = num_items();
    let mut h = if count_ > page { track.wrapping_mul(page) / count_ } else { track };
    if h < pickup_thumb_bm_h && pickup_thumb_bm_h <= track {
        h = pickup_thumb_bm_h;
    }
    h
}

/// 0x420850: the scroll bar for a list longer than a page (FIXED_BUILD K12 sizes the thumb).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_update_scrollbar() {
    count(PK_UPDATE_SCROLLBAR);
    if num_items() <= at3(addr_of!(pickup_page_size), res()) {
        pickup_scrollbar_visible = 0;
        (*button(3)).flags |= 4;
        (*button(5)).flags |= 4;
        return;
    }
    (*button(3)).flags &= !4;
    (*button(5)).flags &= !4;
    pickup_scrollbar_visible = 1;
    let t = pt3(addr_of!(pickup_scrollbar_track), res());
    if pickup_scroll_pos <= 0 {
        pickup_thumb_x = (*t).x;
        pickup_thumb_y = (*t).y;
        pickup_thumb_w = pickup_thumb_bm_w;
        pickup_thumb_h = rs_ui_window_pickup_thumb_height();
    } else {
        pickup_thumb_x = (*t).x;
        pickup_thumb_y = ratio_round(pickup_scroll_pos, num_items(), at3(addr_of!(pickup_scrollbar_track_height), res()))
            .wrapping_add((*pt3(addr_of!(pickup_scrollbar_track), res())).y);
        pickup_thumb_w = pickup_thumb_bm_w;
        pickup_thumb_h = rs_ui_window_pickup_thumb_height();
    }
}

/// 0x420960, screen 4 leave.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_leave() {
    count(PK_LEAVE);
    if pickup_flags & 1 != 0 {
        ui_window_cb_game_unpause();
    }
    if (game_flags & 2) != 0 && (pickup_flags & 2) != 0 {
        ui_window_cb_mp_send_container_close(pickup_container, 0, 0, null_mut(), selected_ptr());
    }
}

/// 0x4209b0, screen 4 per-frame input.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_frame(key: i32) -> i32 {
    count(PK_FRAME);
    let mut key = key;
    for i in 0..9isize {
        (*button(i)).flags &= !2;
    }
    if player_input[0] & 0x10 == 0 {
        match pickup_mouse_mode {
            0 => key = rs_ui_window_pickup_handle_click(key),
            1 => rs_ui_window_pickup_update_buttons(),
            2 => rs_ui_window_pickup_list_handle_click(),
            3 => rs_ui_window_pickup_drag_scrollbar(),
            _ => {}
        }
    }
    key
}

/// 0x420a30, mouse idle: buttons, thumb, list rows, ENTER / ESC and the mouse wheel.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_handle_click(key: i32) -> i32 {
    count(PK_HANDLE_CLICK);
    pickup_pressed_button = -1;
    pickup_hover_item = -1;
    pickup_list_pressed = 0;
    for i in 0..9isize {
        let b = button(i);
        let d = def(i);
        if ((*b).flags & 4) == 0
            && ((*d).flags & 5) != 0
            && ui_window_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) != 0
        {
            (*b).flags |= 2;
            pickup_pressed_button = i as i32;
            if (*d).flags & 1 != 0 {
                if ui_window_cb_mouse_was_pressed(0) != 0 {
                    pickup_mouse_mode = 1;
                    ui_window_cb_timer_invalidate(timer());
                    return key;
                }
            } else if (*d).flags & 4 != 0 {
                if ui_window_cb_mouse_was_pressed(0) != 0 {
                    pickup_mouse_mode = 1;
                    rs_ui_window_pickup_button_action(pickup_pressed_button.wrapping_add(1));
                    ui_window_cb_timer_set(timer(), 500);
                    return key;
                }
            }
            break;
        }
    }
    if ui_window_cb_point_in_rect(game_mouse_x, game_mouse_y, pickup_thumb_x, pickup_thumb_y, pickup_thumb_w, pickup_thumb_h) != 0
        && ui_window_cb_mouse_was_pressed(0) != 0
    {
        pickup_mouse_mode = 3;
        pickup_drag_start_thumb_y = pickup_thumb_y;
        pickup_drag_start_mouse_y = game_mouse_y;
        return key;
    }
    let fh = ui_window_cb_gr_get_font_height(-1);
    let first = pickup_scroll_pos;
    let mut end = first.wrapping_add(at3(addr_of!(pickup_page_size), res()));
    if end >= num_items() {
        end = num_items();
    }
    let mut i = first;
    while i < end {
        let o = pt3(addr_of!(pickup_list_origin), res());
        let x = (*o).x;
        let y = (*o).y.wrapping_add(i.wrapping_sub(first).wrapping_mul(fh));
        let w = at3(addr_of!(pickup_list_row_width), res());
        if ui_window_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, fh) != 0 {
            pickup_list_pressed = 1;
            pickup_hover_item = i;
            if ui_window_cb_mouse_was_pressed(0) != 0 {
                pickup_mouse_mode = 2;
                return key;
            }
            break;
        }
        i += 1;
    }
    match key {
        KEY_ENTER => {
            rs_ui_window_pickup_take_selected();
            ui_window_cb_game_play_sound(0x23);
            return 0;
        }
        KEY_ESC => {
            rs_ui_window_pickup_close();
            ui_window_cb_game_play_sound(0x24);
            return 0;
        }
        _ => {}
    }
    let mut dx: i32 = 0;
    let mut dy: i32 = 0;
    let mut dz: i32 = 0;
    ui_window_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if dz > 0 {
        rs_ui_window_pickup_page_up();
    } else if dz < 0 {
        rs_ui_window_pickup_page_down();
    }
    key
}

/// 0x420d20 (the clamp `x &= (x <= 0) - 1` is max(x, 0)).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_page_up() {
    count(PK_PAGE_UP);
    if pickup_scroll_pos > 0 {
        pickup_scroll_pos = pickup_scroll_pos.wrapping_sub(at3(addr_of!(pickup_page_size), res()));
        pickup_scroll_pos &= ((pickup_scroll_pos <= 0) as i32).wrapping_sub(1);
        rs_ui_window_pickup_update_scrollbar();
    }
}

/// 0x420d50.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_page_down() {
    count(PK_PAGE_DOWN);
    if pickup_scroll_pos < num_items().wrapping_sub(at3(addr_of!(pickup_page_size), res())) {
        pickup_scroll_pos = pickup_scroll_pos.wrapping_add(at3(addr_of!(pickup_page_size), res()));
        let mut last = num_items().wrapping_sub(at3(addr_of!(pickup_page_size), res()));
        if pickup_scroll_pos < last {
            last = pickup_scroll_pos;
        }
        pickup_scroll_pos = last;
        rs_ui_window_pickup_update_scrollbar();
    }
}

/// 0x420da0: takes every checked item (the party gets them), sorts the inventory, deletes an empty container and
/// reports "N items picked up" (stack sizes of non-gold items).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_take_selected() {
    count(PK_TAKE_SELECTED);
    let mut items: [*mut c_void; 16] = [null_mut(); 16];
    let mut picked: i32 = 0;
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    while i < num_items() {
        let it = ui_window_cb_container_get_item(pickup_container, i);
        if n < 16 {
            items[n as usize] = it;
        } else {
            count(C_TAKE_OVERFLOW);
        }
        n += 1;
        i += 1;
    }
    let n = if n > 16 { 16 } else { n };
    let sel = selected_ptr();
    if game_flags & 2 != 0 {
        let mut taken = 0;
        for k in 0..n {
            if *sel.add(k as usize) != 0 {
                taken += 1;
            }
        }
        ui_window_cb_mp_send_container_close(pickup_container, taken, n, items.as_mut_ptr(), sel);
        pickup_flags &= !2;
    }
    for k in 0..n as usize {
        if *sel.add(k) != 0 {
            ui_window_cb_container_remove_item(pickup_container, items[k]);
            if ui_window_cb_item_is_gold(items[k]) == 0 {
                picked = picked.wrapping_add(ui_window_cb_item_count(items[k]));
            }
            ui_window_cb_item_obj_pickup(items[k], 0);
        }
    }
    ui_window_cb_party_inventory_sort();
    ui_window_cb_sound_play_2d(0x23);
    if num_items() <= 0 {
        ui_window_cb_obj_mark_for_delete(pickup_container);
    }
    if picked == 1 {
        ui_window_cb_message_one(); // sprintf(msg, "%s", XSTR(700)) (the MODERN_BUILD form); hud_show_message(msg)
    } else if picked > 1 {
        ui_window_cb_message_many(picked); // sprintf(msg, XSTR(701), picked); hud_show_message(msg)
    }
    ui_window_cb_interface_close_to_play();
}

/// 0x420f10.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_close() {
    count(PK_CLOSE);
    if game_flags & 2 != 0 {
        ui_window_cb_mp_send_container_close(pickup_container, 0, 0, null_mut(), selected_ptr());
        pickup_flags &= !2;
    }
    ui_window_cb_interface_close_to_play();
}

/// 0x420f60: id = button index + 1 (2 take, 4 up, 6 down, 8 close).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_button_action(id: i32) {
    count(PK_BUTTON_ACTION);
    match id {
        4 => {
            rs_ui_window_pickup_scroll_up();
            ui_window_cb_game_play_sound(0x25);
        }
        6 => {
            rs_ui_window_pickup_scroll_down();
            ui_window_cb_game_play_sound(0x25);
        }
        2 => {
            rs_ui_window_pickup_take_selected();
            ui_window_cb_game_play_sound(0x23);
        }
        8 => {
            rs_ui_window_pickup_close();
            ui_window_cb_game_play_sound(0x24);
        }
        _ => {}
    }
}

/// 0x421000.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_scroll_up() {
    count(PK_SCROLL_UP);
    if pickup_scroll_pos > 0 {
        pickup_scroll_pos -= 1;
        rs_ui_window_pickup_update_scrollbar();
    }
}

/// 0x421020.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_scroll_down() {
    count(PK_SCROLL_DOWN);
    if pickup_scroll_pos < num_items().wrapping_sub(at3(addr_of!(pickup_page_size), res())) {
        pickup_scroll_pos += 1;
        rs_ui_window_pickup_update_scrollbar();
    }
}

/// 0x421050, mouse mode 1: the release fires without the repeat timer; held, the timer repeats it every 100 ms.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_update_buttons() {
    count(PK_UPDATE_BUTTONS);
    let id = pickup_pressed_button.wrapping_add(1);
    if pickup_pressed_button >= 0 && pickup_pressed_button < 9 {
        let b = button(id as isize);
        if ui_window_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) != 0 {
            (*b).flags |= 2;
        }
        if ui_window_cb_mouse_is_down(0) == 0 {
            if (*b).flags & 2 != 0 {
                rs_ui_window_pickup_button_action(id);
            }
        } else {
            if ui_window_cb_timer_valid(timer()) != 0 && ui_window_cb_timer_elapsed(timer()) != 0 && ((*b).flags & 2) != 0 {
                rs_ui_window_pickup_button_action(id);
                ui_window_cb_timer_set(timer(), 100);
            }
            return;
        }
    }
    pickup_mouse_mode = 0;
}

/// 0x421110, mouse mode 2: on release over the pressed row its check box toggles.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_list_handle_click() {
    count(PK_LIST_HANDLE_CLICK);
    let fh = ui_window_cb_gr_get_font_height(-1);
    let dy = pickup_hover_item.wrapping_sub(pickup_scroll_pos).wrapping_mul(fh);
    let o = pt3(addr_of!(pickup_list_origin), res());
    let x = (*o).x;
    let y = (*o).y.wrapping_add(dy);
    let w = at3(addr_of!(pickup_list_row_width), res());
    pickup_list_pressed = ui_window_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, fh);
    if ui_window_cb_mouse_is_down(0) != 0 {
        return;
    }
    if pickup_list_pressed != 0 {
        let p = selected_ptr().offset(pickup_hover_item as isize);
        *p ^= 1; // clang's `!b` on a bool byte
        ui_window_cb_game_play_sound(0x27);
    }
    pickup_mouse_mode = 0;
}

/// 0x4211c0, mouse mode 3: the thumb follows the mouse.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_drag_scrollbar() {
    count(PK_DRAG_SCROLLBAR);
    let t = pt3(addr_of!(pickup_scrollbar_track), res());
    let offset = pickup_drag_start_thumb_y
        .wrapping_add(game_mouse_y.wrapping_sub((*t).y).wrapping_sub(pickup_drag_start_mouse_y));
    let pos = ratio_round(offset, at3(addr_of!(pickup_scrollbar_track_height), res()), num_items());
    pickup_scroll_pos = if pos > 0 { pos } else { 0 };
    let mut last = num_items().wrapping_sub(at3(addr_of!(pickup_page_size), res()));
    if pickup_scroll_pos < last {
        last = pickup_scroll_pos;
    }
    pickup_scroll_pos = last;
    rs_ui_window_pickup_update_scrollbar();
    if ui_window_cb_mouse_is_down(0) == 0 {
        pickup_mouse_mode = 0;
    }
}

/// 0x421260, screen 4 draw.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_draw() {
    count(PK_DRAW);
    ui_window_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..9isize {
        let b = button(i);
        if (*b).flags & 3 != 0 {
            ui_window_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y);
        }
    }
    rs_ui_window_pickup_draw_item_list();
    rs_ui_window_pickup_draw_scrollbar();
}

/// 0x4212c0: the thumb as a column of bitmap tiles, the last one flush with its bottom.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_draw_scrollbar() {
    count(PK_DRAW_SCROLLBAR);
    if pickup_scrollbar_visible == 0 {
        return;
    }
    ui_window_cb_gr_set_color(255, 255, 255, 255);
    let n = pickup_thumb_h / pickup_thumb_bm_h;
    let mut i = 0;
    while i < n {
        ui_window_cb_ui_bitmap_scaled(pickup_scrollbar_bm, pickup_thumb_x,
                                      pickup_thumb_y.wrapping_add(pickup_thumb_bm_h.wrapping_mul(i)));
        i += 1;
    }
    ui_window_cb_ui_bitmap_scaled(pickup_scrollbar_bm, pickup_thumb_x,
                                  pickup_thumb_y.wrapping_sub(pickup_thumb_bm_h).wrapping_add(pickup_thumb_h));
}

/// 0x421370: one row per visible item: name, the stack count right-aligned at pickup_list_count_x, the check box.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_draw_item_list() {
    count(PK_DRAW_ITEM_LIST);
    if pickup_container.is_null() {
        return;
    }
    let mut buf = [0u8; 64];
    let mut w: i32 = 0;
    let mut h: i32 = 0;
    let o = pt3(addr_of!(pickup_list_origin), res());
    let x = (*o).x;
    let mut y = (*o).y;
    let fh = ui_window_cb_gr_get_font_height(-1);
    let mut end = pickup_scroll_pos.wrapping_add(at3(addr_of!(pickup_page_size), res()));
    if end >= num_items() {
        end = num_items();
    }
    let mut i = pickup_scroll_pos;
    while i < end {
        let it = ui_window_cb_container_get_item(pickup_container, i);
        ui_window_cb_gr_set_color_text();
        ui_window_cb_item_display_name(buf.as_mut_ptr(), it);
        ui_window_cb_gr_string(x, y, buf.as_ptr());
        format_int(&mut buf, ui_window_cb_item_count(it));
        ui_window_cb_gr_get_string_size(&mut w, &mut h, buf.as_ptr());
        let cx = at3(addr_of!(pickup_list_count_x), res()).wrapping_sub(w).wrapping_add(x);
        let cx = if rs_ui_window_fault == 3 { cx.wrapping_add(1) } else { cx }; // planted draw fault 3
        ui_window_cb_gr_string(cx, y, buf.as_ptr());
        ui_window_cb_gr_set_color(255, 255, 255, 255);
        let bx = at3(addr_of!(pickup_list_button_x), res()).wrapping_add(x);
        let hot = pickup_list_pressed != 0 && i == pickup_hover_item;
        let bm = if *selected_ptr().offset(i as isize) != 0 {
            if hot { pickup_item_pressed_bm[1] } else { pickup_item_pressed_bm[0] }
        } else if hot {
            pickup_item_bm[1]
        } else {
            pickup_item_bm[0]
        };
        ui_window_cb_ui_bitmap_scaled(bm, bx, y);
        y = y.wrapping_add(fh);
        i += 1;
    }
}

/// 0x421560, case 4 of interface_mouse_over_panel.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_window_pickup_mouse_in_panel(x: i32, y: i32) -> bool {
    count(PK_MOUSE_IN_PANEL);
    let b = button(0);
    ui_window_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h) != 0
}

} // mod game
