//! Round 7 of the parallel Rust port (2026-12-16): the widgets, part 2 (module `ui_widgets`): the units
//! vsdk/unnamed_ui_element_0x542cd0.cpp (ui_element), vsdk/unnamed_ui_manager_0x52f570.cpp (the UI manager: ui_init,
//! ui_draw, ui_process ...), vsdk/unnamed_ui_slider_0x55e040.cpp (the bevel drawing, the slider, the tooltip),
//! vsdk/unnamed_checkbox_0x553ba0.cpp (checkbox, radio button), vsdk/unnamed_inputbox_0x5521a0.cpp (input box) and
//! vsdk/ui_container.cpp, as the 64-bit experimental build compiles them (FIXED_BUILD, MODERN_BUILD).
//!
//! The glue design (src/rust/notes/ui_gadget.md, "The widget glue design"): C++ owns every widget object and every
//! UI global; this module only reads and writes them through `#[repr(C)]` mirrors of the x64 layout (asserted here and
//! in engine/rust/ui_widgets_rust.h). Every call out of the units goes through the glue's `ui_widgets_cb_*` shims
//! (modern/rust_ui_widgets.cpp): virtual calls (also on `self`, which may be a derived widget), the other widget
//! lane's members, the window and list box (C++), the 2D calls (the widescreen wrappers `ui_gr_*`, as the units'
//! `experimental/ui_shift.h` makes them), mouse, sound, timers, allocation. Non-virtual calls between this module's
//! own functions stay in Rust.
//!
//! Float semantics: `-ffp-eval-method=double` (f64 arithmetic, f32 at stores, arguments, casts, returns); float to
//! int is x86's truncation (`glue::cvtt`, INT_MIN out of range and for NaN). Notes: src/rust/notes/ui_widgets.md.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments, non_upper_case_globals)]
#![cfg_attr(test, allow(unused_imports, dead_code))]

use crate::glue::cvtt;
use core::ffi::c_void;
use core::mem::offset_of;
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- The counters (the order is the glue's function table) ---------------------------------------------------------

pub const F_COUNT: usize = 75;
/// Events after the functions: a set character >= 128 (the original writes past its 128-byte table), a copy past a
/// 256-byte text field or buffer, the input box tail pointer starting past the terminator (settled read).
pub const E_SET_INDEX_HIGH: usize = 75;
pub const E_TEXT_OVERFLOW: usize = 76;
pub const E_DRAW_TAIL_PAST: usize = 77;
rs_counters!(rs_ui_widgets_counters, UiWidgetsCounters, 78);

/// The planted faults of the acceptance (`[Debug] RustUiWidgetsFault`, set by the glue at the first frame; 0 in normal
/// runs): 1 = a state fault (ui_element::init stores y + 1: every gadget created moves a pixel down, which the screen
/// trace's focused-gadget record and the draws see), 2 = a draw fault (ui_draw_bevel
/// draws the dark and the light edges swapped). Never set by default.
#[no_mangle]
pub static mut rs_ui_widgets_fault: i32 = 0;

const F_EL_DTOR: usize = 0;
const F_EL_INIT: usize = 1;
const F_EL_GET_KIND: usize = 2;
const F_EL_SET_POSITION: usize = 3;
const F_EL_GET_POSITION: usize = 4;
const F_EL_SET_SIZE: usize = 5;
const F_EL_GET_SIZE: usize = 6;
const F_EL_SET_HIDDEN: usize = 7;
const F_EL_SET_VISIBLE: usize = 8;
const F_EL_SET_DISABLED: usize = 9;
const F_EL_SET_ENABLED: usize = 10;
const F_EL_IS_HIDDEN: usize = 11;
const F_EL_IS_SHOWN: usize = 12;
const F_EL_IS_DISABLED: usize = 13;
const F_ATEXIT_NOP: usize = 14;
const F_PLAY_SOUND: usize = 15;
const F_UI_INIT: usize = 16;
const F_UI_DRAW: usize = 17;
const F_UI_PROCESS: usize = 18;
const F_PUSH_GROUP: usize = 19;
const F_POP_GROUP: usize = 20;
const F_CT_GET_MASK_BUFFER: usize = 21;
const F_WIN_GET_MASK_DATA: usize = 22;
const F_DRAW_BEVEL: usize = 23;
const F_DRAW_RAISED: usize = 24;
const F_G_FILL_INSET: usize = 25;
const F_G_DRAW_BEVEL: usize = 26;
const F_G_DRAW_RAISED: usize = 27;
const F_G_DRAW_SUNKEN: usize = 28;
const F_SL_GET_MARKER_RECT: usize = 29;
const F_SL_PROCESS: usize = 30;
const F_SL_CREATE: usize = 31;
const F_SL_SET_TOOLTIP: usize = 32;
const F_SL_GET_POS: usize = 33;
const F_SL_SET_POS: usize = 34;
const F_SL_SET_MARKER_SIZE: usize = 35;
const F_SL_SET_PAGE_SIZE: usize = 36;
const F_SL_DRAW: usize = 37;
const F_SL_CREATE_SCROLLBAR: usize = 38;
const F_SL_SET_RANGE: usize = 39;
const F_SL_UPDATE_MARKER: usize = 40;
const F_TT_DRAW: usize = 41;
const F_CB_PROCESS: usize = 42;
const F_CB_DTOR: usize = 43;
const F_CB_CREATE: usize = 44;
const F_CB_SET_TOOLTIP: usize = 45;
const F_CB_TOGGLE: usize = 46;
const F_CB_SET_CHECKED: usize = 47;
const F_CB_IS_CHECKED: usize = 48;
const F_CB_DRAW: usize = 49;
const F_CB_IS_SELECTABLE: usize = 50;
const F_RB_PROCESS: usize = 51;
const F_RB_CREATE: usize = 52;
const F_CB_LINE: usize = 53;
const F_IB_NUMPAD: usize = 54;
const F_IB_IS_CHAR_ALLOWED: usize = 55;
const F_IB_PROCESS: usize = 56;
const F_IB_DTOR: usize = 57;
const F_IB_CREATE: usize = 58;
const F_IB_SET_TOOLTIP: usize = 59;
const F_IB_SET_VALID: usize = 60;
const F_IB_SET_INVALID: usize = 61;
const F_IB_SET_TEXT: usize = 62;
const F_IB_GET_TEXT: usize = 63;
const F_IB_DRAW: usize = 64;
const F_IB_IS_SELECTABLE: usize = 65;
const F_CT_PROCESS: usize = 66;
const F_CT_DTOR: usize = 67;
const F_CT_CREATE: usize = 68;
const F_CT_SET_TOOLTIP: usize = 69;
const F_CT_SET_LABEL: usize = 70;
const F_CT_LOAD_MASK: usize = 71;
const F_CT_SET_MASK: usize = 72;
const F_CT_GET_MASK_PIXEL: usize = 73;
const F_CT_DRAW: usize = 74;

// ---- The layout mirrors (x64; Observed with an offsetof dump of the headers on 2026-12-16) -------------------------

#[repr(C)]
#[derive(Clone, Copy)]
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
    pub callback: *const c_void,
}

#[repr(C)]
pub struct UiGadget {
    pub el: UiElement,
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
pub struct UiCheckbox {
    pub g: UiGadget,
    pub checked: u8,
    pub box_w: i32,
    pub box_h: i32,
    pub label: [u8; 0x100],
    pub font: i32,
    pub label_x: i32,
    pub label_y: i32,
    pub state: i32,
    pub colors: *mut Color,
    pub bm_unchecked: i32,
    pub bm_checked: i32,
    pub bm_pressed: i32,
    pub bm_disabled: i32,
}

#[repr(C)]
pub struct UiInputbox {
    pub g: UiGadget,
    pub flags: i32,
    pub text: [u8; 0x100],
    pub valid_chars: [u8; 0x100],
    pub invalid_chars: [u8; 0x100],
    pub font: i32,
    pub colors: *mut Color,
    pub max_length: i32,
    pub password_char: u8,
    pub v_justify: i32,
    pub margin: i32,
    pub text_y: i32,
    pub cursor_y: i32,
    pub cursor_w: i32,
    pub cursor_h: i32,
    pub bm_cursor: i32,
    pub bm_normal: i32,
    pub bm_disabled: i32,
    pub char_filter: Option<unsafe extern "C" fn(*const u8, i8) -> bool>,
}

#[repr(C)]
pub struct UiSliderBase {
    pub g: UiGadget,
    pub repeat_timer: u32,
    pub drag_state: i32,
    pub drag_start: i32,
    pub drag_pos: i32,
    pub unk284: i32,
    pub count: i32,
    pub pos: i32,
    pub marker_size: i32,
    pub page_size: i32,
    pub horizontal: u8,
    pub colors: *mut Color,
    pub inc_button: *mut UiGadget,
    pub dec_button: *mut UiGadget,
}

#[repr(C)]
pub struct UiSlider {
    pub s: UiSliderBase,
    pub visible: i32,
}

#[repr(C)]
pub struct UiContainer {
    pub g: UiGadget,
    pub label: [u8; 0x100],
    pub flags: i32,
    pub mask_bm: i32,
    pub mask_data: *mut u8,
    pub font: i32,
    pub colors: *mut Color,
}

const _: () = {
    assert!(core::mem::size_of::<UiTooltip>() == 312);
    assert!(offset_of!(UiTooltip, text) == 24 && offset_of!(UiTooltip, delay) == 280);
    assert!(offset_of!(UiTooltip, colors) == 288 && offset_of!(UiTooltip, font) == 304);
    assert!(core::mem::size_of::<UiElement>() == 616);
    assert!(offset_of!(UiElement, kind) == 12 && offset_of!(UiElement, hidden) == 32);
    assert!(offset_of!(UiElement, name) == 34 && offset_of!(UiElement, id) == 292);
    assert!(offset_of!(UiElement, tooltips) == 296 && offset_of!(UiElement, callback) == 608);
    assert!(core::mem::size_of::<UiGadget>() == 688);
    assert!(offset_of!(UiGadget, owned) == 616 && offset_of!(UiGadget, hotspot) == 632);
    assert!(offset_of!(UiGadget, window) == 640 && offset_of!(UiGadget, next_sibling) == 680);
    assert!(core::mem::size_of::<UiCheckbox>() == 0x3e8);
    assert!(offset_of!(UiCheckbox, label) == 0x2bc && offset_of!(UiCheckbox, state) == 0x3c8);
    assert!(offset_of!(UiCheckbox, colors) == 0x3d0 && offset_of!(UiCheckbox, bm_disabled) == 0x3e4);
    assert!(core::mem::size_of::<UiInputbox>() == 0x5f8);
    assert!(offset_of!(UiInputbox, text) == 0x2b4 && offset_of!(UiInputbox, font) == 0x5b4);
    assert!(offset_of!(UiInputbox, password_char) == 0x5c4 && offset_of!(UiInputbox, char_filter) == 0x5f0);
    assert!(core::mem::size_of::<UiSliderBase>() == 0x2f0 && core::mem::size_of::<UiSlider>() == 0x2f8);
    assert!(offset_of!(UiSliderBase, count) == 0x2c4 && offset_of!(UiSliderBase, horizontal) == 0x2d4);
    assert!(offset_of!(UiSliderBase, colors) == 0x2d8 && offset_of!(UiSliderBase, dec_button) == 0x2e8);
    assert!(offset_of!(UiSlider, visible) == 0x2f0);
    assert!(core::mem::size_of::<UiContainer>() == 0x3d0);
    assert!(offset_of!(UiContainer, flags) == 0x3b0 && offset_of!(UiContainer, mask_data) == 0x3b8);
    assert!(offset_of!(UiContainer, font) == 0x3c0 && offset_of!(UiContainer, colors) == 0x3c8);
};

/// The range a-b of a set (either order; signed chars, as the original: memset(&allowed[(unsigned char)lo], 1,
/// hi - lo + 1)).
pub fn range(mark: &mut impl FnMut(u8), a: u8, bch: u8) {
    let (a, bb) = (a as i8, bch as i8);
    let lo = if a < bb { a } else { bb };
    let hi = if a < bb { bb } else { a };
    if lo <= hi {
        let start = lo as u8 as usize;
        let n = (hi as i32 - lo as i32 + 1) as usize;
        for k in 0..n {
            // Only ASCII ends reach here (digits, capitals or small letters); past 255 is never marked.
            if start + k < 256 {
                mark((start + k) as u8);
            }
        }
    }
}
#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;

// Offsets into classes this module does not mirror (x64; the glue header asserts them).
const WIN_MASK_DATA: usize = 0x540; // ui_window::mask_data
const WIN_NEXT: usize = 0x558; // ui_window::next
const WIN_PREV: usize = 0x560; // ui_window::prev
const BTN_FONT: usize = 0x3c8; // ui_button::font
const BTN_COLORS: usize = 0x3d0; // ui_button::colors
const BTN_STATE_DRAG: usize = 0x458; // ui_button::state_drag (ui_state_bitmap)
const BTN_COUNT: usize = 0x480;
const BTN_CAPACITY: usize = 0x484;
const BTN_DRAG_AMOUNT: usize = 0x488;
const BTN_DRAG_DATA: usize = 0x490;
const LB_VSCROLLBAR: usize = 0x370; // ui_listbox::vscrollbar
const LB_HSCROLLBAR: usize = 0x378;

#[inline(always)]
unsafe fn fld<T: Copy>(p: *mut c_void, off: usize) -> T {
    (p as *mut u8).add(off).cast::<T>().read_unaligned()
}
#[inline(always)]
unsafe fn fst<T>(p: *mut c_void, off: usize, v: T) {
    (p as *mut u8).add(off).cast::<T>().write_unaligned(v)
}
#[inline(always)]
unsafe fn fptr<T>(p: *mut c_void, off: usize) -> *mut T {
    (p as *mut u8).add(off).cast::<T>()
}

// ---- The C++ data (the UI manager's globals and the others the units read) ----------------------------------------

extern "C" {
    static mut ui_window_sentinel: [u8; 0x568];
    static mut ui_tooltip_colors: [Color; 3];
    static mut ui_container_colors: [Color; 4];
    static mut ui_window_colors: [Color; 4];
    static mut ui_button_colors: [Color; 15];
    static mut ui_static_colors: [Color; 6];
    static mut ui_checkbox_colors: [Color; 16];
    static mut ui_inputbox_colors: [Color; 12];
    static mut ui_slider_colors: [Color; 5];
    static mut ui_listbox_entry_colors: [Color; 6];
    static mut ui_listbox_colors: [Color; 8];
    static mut ui_tooltip_timer: u32;
    static mut ui_left_pressed: u8;
    static mut ui_right_released: u8;
    static mut ui_right_pressed: u8;
    static mut ui_sounds: [i32; 8];
    static mut ui_tooltip_ready: u8;
    static mut ui_left_double_clicked: u8;
    static mut ui_right_double_clicked: u8;
    static mut ui_key: i32;
    static mut ui_mouse_wheel: i32;
    static mut ui_left_released: u8;
    static mut ui_mouse_x: i32;
    static mut ui_mouse_y: i32;
    static mut ui_last_mouse_x: i32;
    static mut ui_last_mouse_y: i32;
    static mut ui_drag_gadget: *mut c_void;
    static mut ui_drop_target: *mut c_void;
    static mut ui_drag_dropped: u8;
    static mut ui_current_gadget: *mut c_void;
    static mut ui_group_depth: i32;
    static mut ui_tooltip_gadget: *mut c_void;
    static mut ui_inited: i32;
    static mut ui_last_gadget: *mut c_void;
    static mut ui_left_double_click_ok: u8;
    static mut ui_right_double_click_ok: u8;
    static mut ui_next_auto_id: i32;
    static mut game_mouse_z: i32;
}

// ---- The shims (modern/rust_ui_widgets.cpp) --------------------------------------------------------------------------

extern "C" {
    // virtual calls (the object's vtable decides)
    fn ui_widgets_cb_v_send_event(e: *mut c_void, event: i32, value: i32) -> bool;
    fn ui_widgets_cb_v_is_disabled(e: *mut c_void) -> bool;
    fn ui_widgets_cb_v_get_mask_pixel(g: *mut c_void, x: i32, y: i32) -> i32;
    // the gadget lane's members (qualified calls: ui_gadget::...)
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_process")] fn ui_widgets_cb_g_process(g: *mut c_void, key: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_draw")] fn ui_widgets_cb_g_draw(g: *mut c_void);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_dtor")] fn ui_widgets_cb_g_dtor(g: *mut c_void);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_init")] fn ui_widgets_cb_g_init(g: *mut c_void, window: *mut c_void, ty: i32, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_screen_x")] fn ui_widgets_cb_g_screen_x(g: *mut c_void, off: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_screen_y")] fn ui_widgets_cb_g_screen_y(g: *mut c_void, off: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_is_mouse_over")] fn ui_widgets_cb_g_is_mouse_over(g: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_is_selected")] fn ui_widgets_cb_g_is_selected(g: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_has_hotkey")] fn ui_widgets_cb_g_has_hotkey(g: *mut c_void, key: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_set_focus")] fn ui_widgets_cb_g_set_focus(g: *mut c_void);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_set_parent")] fn ui_widgets_cb_g_set_parent(g: *mut c_void, parent: *mut c_void);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_window")] fn ui_widgets_cb_g_get_window(g: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_type")] fn ui_widgets_cb_g_get_type(g: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_first_child")] fn ui_widgets_cb_g_first_child(g: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_get_next_sibling")] fn ui_widgets_cb_g_next_sibling(g: *mut c_void) -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_is_hidden")] fn ui_widgets_cb_g_is_hidden(g: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_is_shown")] fn ui_widgets_cb_g_is_shown(g: *mut c_void) -> bool;
    // ui_button, ui_state_bitmap (the gadget lane)
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_new_ui_button")] fn ui_widgets_cb_btn_new() -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_button_create")] fn ui_widgets_cb_btn_create(b: *mut c_void, window: *mut c_void, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_button_was_clicked")] fn ui_widgets_cb_btn_was_clicked(b: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_button_get_flags")] fn ui_widgets_cb_btn_get_flags(b: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_button_get_drag_origin")] fn ui_widgets_cb_btn_drag_origin(b: *mut c_void, x: *mut i32, y: *mut i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_button_get_text")] fn ui_widgets_cb_btn_get_text(b: *mut c_void) -> *const u8;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_gadget_bitmap_draw")] fn ui_widgets_cb_bm_draw(bm: *mut c_void, x: i32, y: i32, w: i32, h: i32, u: i32, v: i32) -> bool;
    // the list box and the window (C++)
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_listbox_get_view_width")] fn ui_widgets_cb_lb_view_width(lb: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_listbox_get_view_height")] fn ui_widgets_cb_lb_view_height(lb: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_listbox_get_content_width")] fn ui_widgets_cb_lb_content_width(lb: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_listbox_get_content_height")] fn ui_widgets_cb_lb_content_height(lb: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_window_draw")] fn ui_widgets_cb_win_draw(w: *mut c_void);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_window_process")] fn ui_widgets_cb_win_process(w: *mut c_void, key: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_window_gadget_at")] fn ui_widgets_cb_win_gadget_at(w: *mut c_void, x: i32, y: i32) -> *mut c_void;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_ui_window_get_mask_pixel")] fn ui_widgets_cb_win_mask_pixel(w: *mut c_void, x: i32, y: i32) -> i32;
    fn ui_widgets_cb_win_is_disabled(w: *mut c_void) -> bool;
    // 2D (the widescreen wrappers under FIXED_BUILD; the modes are read on the C++ side)
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_reset_clip")] fn ui_widgets_cb_gr_reset_clip();
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "_ZN2gr11ui_set_clipEiiii")] fn ui_widgets_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_set_color_ptr")] fn ui_widgets_cb_gr_set_color_ptr(c: *mut Color);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_set_color")] fn ui_widgets_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    fn ui_widgets_cb_gr_rect(x: i32, y: i32, w: i32, h: i32);
    fn ui_widgets_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32);
    fn ui_widgets_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32);
    fn ui_widgets_cb_gr_bitmap(bm: i32, x: i32, y: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_get_string_size")] fn ui_widgets_cb_gr_string_size(w: *mut i32, h: *mut i32, s: *const u8, len: i32, font: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_get_font_height")] fn ui_widgets_cb_gr_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_get_font_height2")] fn ui_widgets_cb_gr_font_height2(font: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "_Z18ui_gr_screen_widthv")] fn ui_widgets_cb_gr_screen_width() -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "_Z19ui_gr_screen_heightv")] fn ui_widgets_cb_gr_screen_height() -> i32;
    // input, sound, timers, keys, the C runtime's classes
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_was_pressed")] fn ui_widgets_cb_mouse_was_pressed(b: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_was_released")] fn ui_widgets_cb_mouse_was_released(b: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_was_double_clicked")] fn ui_widgets_cb_mouse_was_double_clicked(b: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_is_down")] fn ui_widgets_cb_mouse_is_down(b: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "_Z16ui_mouse_get_posPiS_S_")] fn ui_widgets_cb_mouse_get_pos(x: *mut i32, y: *mut i32, z: *mut i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_get_delta")] fn ui_widgets_cb_mouse_get_delta(x: *mut i32, y: *mut i32, wheel: *mut i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_mouse_clear_clicks")] fn ui_widgets_cb_mouse_clear_clicks();
    fn ui_widgets_cb_snd_play(handle: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_mem_time_rt_SetTimeout")] fn ui_widgets_cb_timer_set(t: *mut u32, ms: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_mem_time_rt_elapsed")] fn ui_widgets_cb_timer_elapsed(t: *mut u32) -> bool;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_input_os_key_to_ascii")] fn ui_widgets_cb_key_to_ascii(key: i32) -> i32;
    fn ui_widgets_cb_isdigit(c: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "isupper")] fn ui_widgets_cb_isupper(c: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "islower")] fn ui_widgets_cb_islower(c: i32) -> i32;
    // allocation, bitmaps, the start-up registration
    fn ui_widgets_cb_new_tooltip() -> *mut UiTooltip;
    fn ui_widgets_cb_delete_tooltip(t: *mut UiTooltip);
    fn ui_widgets_cb_bm_load(name: *const u8) -> i32;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_bitmaps_unlock")] fn ui_widgets_cb_bm_unlock(bm: i32);
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_bitmaps_get_dimensions")] fn ui_widgets_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    fn ui_widgets_cb_bm_lock(bm: i32, data: *mut *mut u8) -> i32;
    fn ui_widgets_cb_mask_load_error(name: *const u8) -> !;
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "_Z17exp_bm_real_pointiPiS_i")] fn ui_widgets_cb_bm_real_point(bm: i32, x: *mut i32, y: *mut i32, w: i32) -> i32;
    fn ui_widgets_cb_register_atexit_nop();
    #[cfg_attr(feature = "retired_ui_widgets", link_name = "rs_gr2d_color_set")] fn ui_widgets_cb_color_set(c: *mut Color, r: i32, g: i32, b: i32, a: i32);
}

// ---- Small things -----------------------------------------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn b(x: u8) -> bool {
    x != 0
}
unsafe fn c_strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn c_strcpy(d: *mut u8, s: *const u8) {
    let n = c_strlen(s);
    core::ptr::copy(s, d, n + 1);
}
/// strcpy into a field of `cap` bytes: copies as the C++ does (past the field too), and counts the overflow.
unsafe fn c_strcpy_field(d: *mut u8, s: *const u8, cap: usize) {
    if c_strlen(s) >= cap {
        count(E_TEXT_OVERFLOW);
    }
    c_strcpy(d, s);
}
/// strchr: the terminator matches c == 0.
unsafe fn c_strchr(s: *const u8, c: i8) -> bool {
    let c = c as u8;
    let mut p = s;
    loop {
        if *p == c {
            return true;
        }
        if *p == 0 {
            return false;
        }
        p = p.add(1);
    }
}
#[inline(always)]
unsafe fn el(p: *mut c_void) -> *mut UiElement {
    p as *mut UiElement
}
#[inline(always)]
unsafe fn gd(p: *mut c_void) -> *mut UiGadget {
    p as *mut UiGadget
}
#[inline(always)]
fn vp<T>(p: *mut T) -> *mut c_void {
    p as *mut c_void
}
unsafe fn tooltips_head(e: *mut c_void) -> *mut UiTooltip {
    addr_of_mut!((*el(e)).tooltips)
}
unsafe fn sentinel() -> *mut c_void {
    addr_of_mut!(ui_window_sentinel) as *mut c_void
}
const UI_USE_ID: i32 = -99999;

// ============================================================================================================
// vsdk/unnamed_ui_element_0x542cd0.cpp
// ============================================================================================================

/// 0x542cd0 ui_element::dtor (slot 0): frees every tooltip.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_dtor(this: *mut c_void) {
    count(F_EL_DTOR);
    element_dtor(this);
}
unsafe fn element_dtor(this: *mut c_void) {
    let head = tooltips_head(this);
    loop {
        let t = (*head).next;
        if t == head {
            break;
        }
        (*(*t).prev).next = (*t).next;
        (*(*t).next).prev = (*t).prev;
        (*t).next = null_mut();
        (*t).prev = null_mut();
        ui_widgets_cb_delete_tooltip(t);
    }
    (*el(this)).initialized = 0;
}

/// 0x542da0 ui_element::init.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_init(this: *mut c_void, kind: i32, x: i32, y: i32, wd: i32, h: i32, id: i32) {
    count(F_EL_INIT);
    let mut id = id;
    if id < 0 {
        id = ui_next_auto_id;
        ui_next_auto_id = ui_next_auto_id.wrapping_sub(1);
        if ui_next_auto_id > 0 {
            ui_next_auto_id = -1;
        }
    }
    let e = el(this);
    (*e).name[0] = 0;
    (*e).kind = kind;
    (*e).x = x;
    (*e).y = if rs_ui_widgets_fault == 1 { y.wrapping_add(1) } else { y };
    (*e).w = wd;
    (*e).callback = core::ptr::null();
    (*e).disabled = 0;
    (*e).hidden = 0;
    (*e).h = h;
    (*e).id = id;
    (*e).initialized = 1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_get_kind(this: *mut c_void) -> i32 {
    count(F_EL_GET_KIND);
    (*el(this)).kind
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_position(this: *mut c_void, x: i32, y: i32) {
    count(F_EL_SET_POSITION);
    (*el(this)).x = x;
    (*el(this)).y = y;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_get_position(this: *mut c_void, x: *mut i32, y: *mut i32) {
    count(F_EL_GET_POSITION);
    element_get_position(this, x, y);
}
unsafe fn element_get_position(this: *mut c_void, x: *mut i32, y: *mut i32) {
    *x = (*el(this)).x;
    *y = (*el(this)).y;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_size(this: *mut c_void, wd: i32, h: i32) {
    count(F_EL_SET_SIZE);
    (*el(this)).w = wd;
    (*el(this)).h = h;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_get_size(this: *mut c_void, wd: *mut i32, h: *mut i32) {
    count(F_EL_GET_SIZE);
    element_get_size(this, wd, h);
}
unsafe fn element_get_size(this: *mut c_void, wd: *mut i32, h: *mut i32) {
    *wd = (*el(this)).w;
    *h = (*el(this)).h;
}
/// Hiding (or disabling) the focused element takes the focus away first (event 4).
unsafe fn drop_focus_if(this: *mut c_void, flag: u8) {
    if ui_current_gadget == this && flag == 1 {
        ui_current_gadget = null_mut();
        ui_widgets_cb_v_send_event(this, 4, UI_USE_ID);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_hidden(this: *mut c_void, hide: bool) {
    count(F_EL_SET_HIDDEN);
    (*el(this)).hidden = hide as u8;
    drop_focus_if(this, (*el(this)).hidden);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_visible(this: *mut c_void, show: bool) {
    count(F_EL_SET_VISIBLE);
    (*el(this)).hidden = (!show) as u8;
    drop_focus_if(this, (*el(this)).hidden);
}
unsafe fn disabled_changed(this: *mut c_void) {
    drop_focus_if(this, (*el(this)).disabled);
    if b((*el(this)).disabled) {
        ui_widgets_cb_v_send_event(this, 9, UI_USE_ID);
    } else {
        ui_widgets_cb_v_send_event(this, 10, UI_USE_ID);
    }
}
/// 0x542f10 (slot 2): event 9 when disabled, 10 when enabled.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_disabled(this: *mut c_void, d: bool) {
    count(F_EL_SET_DISABLED);
    if (*el(this)).disabled == d as u8 {
        return;
    }
    (*el(this)).disabled = d as u8;
    disabled_changed(this);
}
/// 0x542f70 (slot 3).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_set_enabled(this: *mut c_void, en: bool) {
    count(F_EL_SET_ENABLED);
    if (*el(this)).disabled != en as u8 {
        return;
    }
    (*el(this)).disabled = (!en) as u8;
    disabled_changed(this);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_is_hidden(this: *mut c_void) -> bool {
    count(F_EL_IS_HIDDEN);
    b((*el(this)).hidden)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_is_shown(this: *mut c_void) -> bool {
    count(F_EL_IS_SHOWN);
    !b((*el(this)).hidden)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_el_is_disabled(this: *mut c_void) -> bool {
    count(F_EL_IS_DISABLED);
    b((*el(this)).disabled)
}

// ============================================================================================================
// vsdk/unnamed_ui_manager_0x52f570.cpp
// ============================================================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_atexit_nop() {
    count(F_ATEXIT_NOP);
}

/// 0x52f720: missing sounds above index 1 fall back to sound 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_play_sound(index: i32) {
    count(F_PLAY_SOUND);
    play_sound(index);
}
unsafe fn play_sound(index: i32) {
    // Unbounded, as the original: the array is read through a pointer.
    let p = addr_of!(ui_sounds) as *const i32;
    let mut handle = *p.offset(index as isize);
    if handle < 0 {
        if index <= 1 {
            return;
        }
        handle = *p.add(1);
        if handle < 0 {
            return;
        }
    }
    ui_widgets_cb_snd_play(handle);
}

unsafe fn cset(c: *mut Color, r: i32, g: i32, bl: i32, a: i32) {
    ui_widgets_cb_color_set(c, r, g, bl, a);
}

/// 0x52f760: once: the empty window list, no sounds, the default colours (in the binary's order).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ui_init() {
    count(F_UI_INIT);
    ui_init();
}
unsafe fn ui_init() {
    if ui_inited != 0 {
        return;
    }
    ui_tooltip_ready = 0;
    ui_widgets_cb_timer_set(addr_of_mut!(ui_tooltip_timer), 0);
    let s = sentinel();
    fst(s, WIN_NEXT, s);
    fst(s, WIN_PREV, s);
    ui_widgets_cb_register_atexit_nop();
    for v in (*addr_of_mut!(ui_sounds)).iter_mut() {
        *v = -1;
    }
    ui_group_depth = 0;

    let t = addr_of_mut!(ui_tooltip_colors) as *mut Color;
    cset(t, 0, 0, 0, 96);
    cset(t.add(1), 255, 255, 255, 255);
    cset(t.add(2), 0, 0, 0, 0);

    let c = addr_of_mut!(ui_container_colors) as *mut Color;
    cset(c.add(2), 144, 144, 144, 255);
    cset(c.add(3), 0, 0, 0, 255);
    cset(c, 128, 128, 128, 196);
    cset(c.add(1), 48, 48, 48, 196);

    let wc = addr_of_mut!(ui_window_colors) as *mut Color;
    cset(wc.add(2), 96, 92, 88, 224);
    cset(wc, 128, 128, 128, 224);
    cset(wc.add(3), 96, 92, 88, 224);
    cset(wc.add(1), 48, 48, 48, 224);

    let bc = addr_of_mut!(ui_button_colors) as *mut Color;
    for (g, mid, lo, face, text) in [
        (0usize, (0, 0, 0, 0), (32, 32, 32, 196), (144, 144, 144, 255), (0, 0, 0, 255)),
        (1, (255, 255, 0, 24), (32, 32, 32, 196), (160, 160, 160, 255), (0, 0, 0, 255)),
        (2, (0, 0, 0, 0), (48, 48, 48, 196), (48, 48, 48, 255), (112, 112, 112, 255)),
    ] {
        let p = bc.add(g * 5);
        cset(p.add(2), mid.0, mid.1, mid.2, mid.3);
        cset(p, 128, 128, 128, 196);
        cset(p.add(1), lo.0, lo.1, lo.2, lo.3);
        cset(p.add(3), face.0, face.1, face.2, face.3);
        cset(p.add(4), text.0, text.1, text.2, text.3);
    }

    let sc = addr_of_mut!(ui_static_colors) as *mut Color;
    cset(sc, 0, 0, 0, 0);
    cset(sc.add(1), 144, 144, 144, 255);
    cset(sc.add(2), 0, 0, 0, 255);
    cset(sc.add(3), 0, 0, 0, 0);
    cset(sc.add(4), 48, 48, 48, 255);
    cset(sc.add(5), 112, 112, 112, 255);

    let cc = addr_of_mut!(ui_checkbox_colors) as *mut Color;
    let cb: [(i32, i32, i32, i32); 16] = [
        (255, 255, 255, 255),
        (255, 0, 0, 255),
        (144, 144, 144, 255),
        (0, 0, 0, 255),
        (255, 255, 255, 255),
        (255, 0, 0, 255),
        (196, 196, 196, 255),
        (0, 0, 0, 255),
        (128, 128, 128, 255),
        (255, 0, 0, 255),
        (196, 196, 196, 255),
        (0, 0, 0, 255),
        (172, 172, 172, 255),
        (255, 0, 0, 255),
        (48, 48, 48, 255),
        (112, 112, 112, 255),
    ];
    for (i, v) in cb.iter().enumerate() {
        cset(cc.add(i), v.0, v.1, v.2, v.3);
    }

    let ic = addr_of_mut!(ui_inputbox_colors) as *mut Color;
    cset(ic.add(2), 48, 48, 48, 224);
    cset(ic, 128, 128, 128, 128);
    cset(ic.add(1), 24, 24, 24, 196);
    cset(ic.add(3), 188, 188, 188, 255);
    cset(ic.add(4), 0, 0, 0, 255);
    cset(ic.add(5), 255, 140, 0, 160);
    cset(ic.add(8), 0, 0, 0, 0);
    cset(ic.add(6), 128, 128, 128, 128);
    cset(ic.add(7), 24, 24, 24, 196);
    cset(ic.add(9), 144, 144, 144, 255);
    cset(ic.add(10), 24, 24, 24, 255);
    cset(ic.add(11), 0, 0, 0, 0);

    let sl = addr_of_mut!(ui_slider_colors) as *mut Color;
    cset(sl.add(2), 62, 66, 94, 255);
    cset(sl, 86, 92, 125, 255);
    cset(sl.add(1), 22, 25, 50, 255);
    cset(sl.add(3), 120, 120, 120, 255);
    cset(sl.add(4), 128, 128, 128, 255);

    let le = addr_of_mut!(ui_listbox_entry_colors) as *mut Color;
    cset(le, 170, 170, 170, 255);
    cset(le.add(1), 0, 0, 0, 255);
    cset(le.add(2), 170, 170, 0, 255);
    cset(le.add(3), 0, 0, 0, 255);
    cset(le.add(4), 140, 140, 0, 255);
    cset(le.add(5), 0, 0, 0, 255);

    let lb = addr_of_mut!(ui_listbox_colors) as *mut Color;
    cset(lb.add(2), 48, 48, 48, 224);
    cset(lb, 128, 128, 128, 128);
    cset(lb.add(1), 24, 24, 24, 196);
    cset(lb.add(5), 0, 0, 0, 0);
    cset(lb.add(3), 128, 128, 128, 128);
    cset(lb.add(4), 24, 24, 24, 196);
    cset(lb.add(6), 144, 144, 144, 255);
    cset(lb.add(7), 24, 24, 24, 255);

    ui_inited = 1;
}

/// 0x52ff30: every window's draw, the caller's overlay, the hovered element's tooltip, the dragged button.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ui_draw(callback: Option<unsafe extern "C" fn()>) {
    count(F_UI_DRAW);
    ui_init_public();
    ui_widgets_cb_gr_reset_clip();
    let s = sentinel();
    let mut win: *mut c_void = fld(s, WIN_NEXT);
    while win != s {
        ui_widgets_cb_win_draw(win);
        win = fld(win, WIN_NEXT);
        ui_widgets_cb_gr_reset_clip();
    }
    if let Some(cb) = callback {
        cb();
    }

    if b(ui_tooltip_ready) && !ui_tooltip_gadget.is_null() {
        let tg = ui_tooltip_gadget;
        let mut t: *mut UiTooltip = null_mut();
        let kind = (*el(tg)).kind; // ui_element::get_kind, this module's (non-virtual)
        count(F_EL_GET_KIND);
        if kind == 0 {
            match ui_widgets_cb_g_get_type(tg) {
                2 | 4 | 5 | 7 | 8 => t = (*el(tg)).tooltips.next,
                1 => {
                    count(F_CT_GET_MASK_BUFFER);
                    if !(*(tg as *mut UiContainer)).mask_data.is_null() {
                        let pixel = ui_widgets_cb_v_get_mask_pixel(tg, ui_mouse_x, ui_mouse_y);
                        let head = tooltips_head(tg);
                        t = (*head).next;
                        while t != head {
                            if (*t).font == pixel {
                                break;
                            }
                            t = (*t).next;
                        }
                    }
                }
                _ => {}
            }
        } else if kind == 1 {
            count(F_WIN_GET_MASK_DATA);
            if !fld::<*mut u8>(tg, WIN_MASK_DATA).is_null() {
                let pixel = ui_widgets_cb_win_mask_pixel(tg, ui_mouse_x, ui_mouse_y);
                let head = tooltips_head(tg);
                t = (*head).next;
                while t != head {
                    if (*t).font == pixel {
                        break;
                    }
                    t = (*t).next;
                }
            }
        }
        if !t.is_null() && t != tooltips_head(tg) {
            count(F_TT_DRAW);
            tooltip_draw(t);
        }
    }

    let dg = ui_drag_gadget;
    if !dg.is_null() {
        let flags = ui_widgets_cb_btn_get_flags(dg);
        let colors: *mut Color = fld(dg, BTN_COLORS);
        let font: i32 = fld(dg, BTN_FONT);
        let (mut wd, mut h, mut ox, mut oy) = (0i32, 0i32, 0i32, 0i32);
        count(F_EL_GET_SIZE);
        element_get_size(dg, &mut wd, &mut h);
        ui_widgets_cb_btn_drag_origin(dg, &mut ox, &mut oy);
        if !ui_widgets_cb_bm_draw(fptr(dg, BTN_STATE_DRAG), ui_mouse_x + ox, ui_mouse_y + oy, wd, h, -1, -1) {
            if flags & (1 | 4) == 0 {
                ui_widgets_cb_gr_set_color_ptr(colors.add(2));
                ui_widgets_cb_gr_rect(ui_mouse_x + ox + 2, ui_mouse_y + oy + 2, wd - 4, h - 4);
                count(F_DRAW_BEVEL);
                draw_bevel(ui_mouse_x + ox, ui_mouse_y + oy, wd, h, colors, colors.add(1), 2, 0);
            } else {
                ui_widgets_cb_gr_set_color_ptr(colors.add(2));
                ui_widgets_cb_gr_rect(ui_mouse_x + ox, ui_mouse_y + oy, wd, h);
            }
        }
        let mut text = [0u8; 0x400];
        let src = ui_widgets_cb_btn_get_text(dg);
        if c_strlen(src) >= 0x100 {
            count(E_TEXT_OVERFLOW);
        }
        let n = c_strlen(src).min(0x3ff);
        core::ptr::copy(src, text.as_mut_ptr(), n);
        if text[0] != 0 {
            let (mut tw, mut th) = (0i32, 0i32);
            ui_widgets_cb_gr_string_size(&mut tw, &mut th, text.as_ptr(), -1, font);
            th = th - ui_widgets_cb_gr_font_height(font) + ui_widgets_cb_gr_font_height2(font) + 1;
            let x = wd / 2 - tw / 2 + ui_mouse_x + ox;
            let y = h / 2 - th / 2 + ui_mouse_y + oy;
            if (*colors.add(4)).a != 0 {
                ui_widgets_cb_gr_set_color_ptr(colors.add(4));
                ui_widgets_cb_gr_string(x + 1, y + 1, text.as_ptr(), font);
            }
            ui_widgets_cb_gr_set_color_ptr(colors.add(3));
            ui_widgets_cb_gr_string(x, y, text.as_ptr(), font);
        }
    }
}

unsafe fn ui_init_public() {
    count(F_UI_INIT);
    ui_init();
}

/// 0x530330: the input pass (see the C++ comment).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ui_process(key: i32, clear_clicks: bool) -> i32 {
    count(F_UI_PROCESS);
    let mut key = key;
    let mut any_click = false;
    let mut restored = false;
    let mut hovered = false;
    let mut g: *mut c_void = null_mut();

    ui_init_public();
    ui_key = key;

    ui_left_pressed = ui_widgets_cb_mouse_was_pressed(0) as u8;
    let left_pressed = ui_left_pressed;
    ui_left_released = ui_widgets_cb_mouse_was_released(0) as u8;
    let left_released = ui_left_released;
    ui_right_pressed = (!b(ui_left_pressed) && ui_widgets_cb_mouse_was_pressed(1)) as u8;
    let right_pressed = ui_right_pressed;
    ui_right_released = ui_widgets_cb_mouse_was_released(1) as u8;
    let right_released = ui_right_released;
    ui_left_double_clicked = (b(ui_left_double_click_ok) && ui_widgets_cb_mouse_was_double_clicked(0)) as u8;
    let left_double = ui_left_double_clicked;
    ui_right_double_clicked =
        (b(ui_right_double_click_ok) && b(ui_right_pressed) && ui_widgets_cb_mouse_was_double_clicked(1)) as u8;
    let right_double = ui_right_double_clicked;
    if b(ui_left_pressed)
        || b(ui_left_released)
        || b(ui_right_pressed)
        || b(ui_right_released)
        || b(ui_left_double_clicked)
        || b(right_double)
    {
        any_click = true;
    }

    ui_last_mouse_x = ui_mouse_x;
    ui_last_mouse_y = ui_mouse_y;
    ui_widgets_cb_mouse_get_pos(addr_of_mut!(ui_mouse_x), addr_of_mut!(ui_mouse_y), addr_of_mut!(game_mouse_z));
    let (mut dx, mut dy) = (0i32, 0i32);
    ui_widgets_cb_mouse_get_delta(&mut dx, &mut dy, addr_of_mut!(ui_mouse_wheel));

    let s = sentinel();
    let mut goto_focus = false;
    if b(ui_left_pressed) || b(ui_right_pressed) {
        let mut win: *mut c_void = fld(s, WIN_PREV);
        while win != s {
            g = ui_widgets_cb_win_gadget_at(win, ui_mouse_x, ui_mouse_y);
            if !g.is_null() {
                if b(ui_left_pressed) {
                    if b(ui_left_double_clicked) && ui_last_gadget != g {
                        ui_left_double_clicked = 0;
                    }
                } else if b(ui_right_pressed) && b(ui_right_double_clicked) && ui_last_gadget != g {
                    ui_right_double_clicked = 0;
                }
                ui_last_gadget = g;
                break;
            }
            win = fld(win, WIN_PREV);
        }
        if g.is_null() {
            ui_last_gadget = null_mut();
        }
        if b(ui_left_pressed) {
            ui_left_double_click_ok = (!b(ui_left_double_clicked)) as u8;
        }
        if b(ui_right_pressed) {
            ui_right_double_click_ok = (!b(ui_right_double_clicked)) as u8;
        }
        if !g.is_null() {
            if ui_tooltip_gadget != g {
                ui_tooltip_ready = 0;
                ui_tooltip_gadget = g;
            }
            goto_focus = true;
        }
    }

    if !goto_focus {
        let mut win: *mut c_void = fld(s, WIN_PREV);
        while win != s {
            if !ui_widgets_cb_win_is_disabled(win) {
                let over = ui_widgets_cb_win_gadget_at(win, ui_mouse_x, ui_mouse_y);
                if over.is_null() {
                    let (mut ww, mut wh, mut wx, mut wy) = (0i32, 0i32, 0i32, 0i32);
                    count(F_EL_GET_SIZE);
                    element_get_size(win, &mut ww, &mut wh);
                    count(F_EL_GET_POSITION);
                    element_get_position(win, &mut wx, &mut wy);
                    wx = ui_mouse_x - wx;
                    wy = ui_mouse_y - wy;
                    if wx >= 0 && wy >= 0 && wx < ww && wy < wh && ui_widgets_cb_win_mask_pixel(win, ui_mouse_x, ui_mouse_y) != 0 {
                        hovered = true;
                        if ui_tooltip_gadget != win {
                            ui_tooltip_ready = 0;
                            ui_tooltip_gadget = win;
                        }
                    }
                } else {
                    hovered = true;
                    if ui_tooltip_gadget != over {
                        ui_tooltip_ready = 0;
                        ui_tooltip_gadget = over;
                    }
                }
            }
            win = fld(win, WIN_PREV);
        }
        if !hovered && !ui_tooltip_gadget.is_null() {
            ui_tooltip_ready = 0;
            ui_tooltip_gadget = null_mut();
        }
    }

    // focus:
    if !ui_current_gadget.is_null()
        && (ui_widgets_cb_v_is_disabled(ui_current_gadget) || ui_widgets_cb_g_is_hidden(ui_current_gadget))
    {
        ui_current_gadget = null_mut();
    }

    let mut win: *mut c_void = fld(s, WIN_PREV);
    while win != s {
        let prev: *mut c_void = fld(win, WIN_PREV);
        key = ui_widgets_cb_win_process(win, key);
        win = prev;
        if any_click
            && (ui_left_pressed != left_pressed
                || ui_left_released != left_released
                || ui_right_pressed != right_pressed
                || ui_right_released != right_released
                || ui_left_double_clicked != left_double
                || ui_right_double_clicked != right_double)
        {
            ui_left_pressed = left_pressed;
            ui_right_pressed = right_pressed;
            ui_right_released = right_released;
            restored = true;
            ui_left_released = left_released;
            ui_left_double_clicked = left_double;
            ui_right_double_clicked = right_double;
        }
    }

    if !ui_tooltip_gadget.is_null() {
        if ui_widgets_cb_mouse_is_down(0) {
            ui_tooltip_ready = 0;
            ui_widgets_cb_timer_set(addr_of_mut!(ui_tooltip_timer), 1000);
        } else if !b(ui_tooltip_ready) {
            if ui_last_mouse_x != ui_mouse_x || ui_last_mouse_y != ui_mouse_y {
                ui_tooltip_ready = 0;
                ui_widgets_cb_timer_set(addr_of_mut!(ui_tooltip_timer), 1000);
            } else if ui_widgets_cb_timer_elapsed(addr_of_mut!(ui_tooltip_timer)) {
                ui_tooltip_ready = 1;
            }
        }
    } else {
        ui_tooltip_ready = 0;
    }

    if b(ui_left_released) && !ui_drag_gadget.is_null() {
        let dg = ui_drag_gadget;
        if !b(ui_drag_dropped) {
            let target: *mut c_void = fld(dg, BTN_DRAG_DATA);
            let amount: i32 = fld(dg, BTN_DRAG_AMOUNT);
            if target.is_null() {
                if !ui_widgets_cb_g_is_mouse_over(dg) {
                    fst(dg, BTN_COUNT, fld::<i32>(dg, BTN_COUNT).wrapping_sub(amount));
                    ui_widgets_cb_v_send_event(dg, 0x10, UI_USE_ID);
                }
            } else if target != dg {
                let tcount: i32 = fld(target, BTN_COUNT);
                let tcap: i32 = fld(target, BTN_CAPACITY);
                if tcount.wrapping_add(amount) <= tcap {
                    ui_drop_target = target;
                    if tcap >= 0 {
                        fst(target, BTN_COUNT, fld::<i32>(target, BTN_COUNT).wrapping_add(fld::<i32>(dg, BTN_DRAG_AMOUNT)));
                    }
                    ui_widgets_cb_v_send_event(dg, 0x11, UI_USE_ID);
                    if fld::<i32>(dg, BTN_CAPACITY) >= 0 {
                        fst(dg, BTN_COUNT, fld::<i32>(dg, BTN_COUNT).wrapping_sub(fld::<i32>(dg, BTN_DRAG_AMOUNT)));
                    }
                    ui_widgets_cb_v_send_event(dg, 0x10, UI_USE_ID);
                }
            }
        }
        ui_drag_dropped = 0;
        ui_drag_gadget = null_mut();
        ui_drop_target = null_mut();
    }

    if restored && clear_clicks {
        ui_widgets_cb_mouse_clear_clicks();
    }
    key
}

#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_push_group() {
    count(F_PUSH_GROUP);
    ui_group_depth = ui_group_depth.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_pop_group() {
    count(F_POP_GROUP);
    ui_group_depth = ui_group_depth.wrapping_sub(1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_get_mask_buffer(this: *mut c_void) -> *mut u8 {
    count(F_CT_GET_MASK_BUFFER);
    (*(this as *mut UiContainer)).mask_data
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_win_get_mask_data(this: *mut c_void) -> *mut u8 {
    count(F_WIN_GET_MASK_DATA);
    fld(this, WIN_MASK_DATA)
}

// ============================================================================================================
// vsdk/unnamed_ui_slider_0x55e040.cpp
// ============================================================================================================

/// 0x55e040: `width` rings of lines, the dark (bottom, right) ones first; (x2, y2) arrive as the size.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_draw_bevel(x1: i32, y1: i32, x2: i32, y2: i32, light: *mut Color, dark: *mut Color, width: i32, inset: i32) {
    count(F_DRAW_BEVEL);
    draw_bevel(x1, y1, x2, y2, light, dark, width, inset);
}
unsafe fn draw_bevel(x1: i32, y1: i32, x2: i32, y2: i32, light: *mut Color, dark: *mut Color, width: i32, inset: i32) {
    let (light, dark) = if rs_ui_widgets_fault == 2 { (dark, light) } else { (light, dark) };
    let mut x2 = x1.wrapping_add(x2).wrapping_sub(1).wrapping_sub(inset);
    let mut y2 = y1.wrapping_add(y2).wrapping_sub(1).wrapping_sub(inset);
    let mut x1 = x1.wrapping_add(inset);
    let mut y1 = y1.wrapping_add(inset);
    let mut width = width;
    while width != 0 {
        width = width.wrapping_sub(1);
        ui_widgets_cb_gr_set_color_ptr(dark);
        ui_widgets_cb_gr_line((x1 + 1) as f32, y2 as f32, x2 as f32, y2 as f32);
        ui_widgets_cb_gr_line(x2 as f32, (y1 + 1) as f32, x2 as f32, (y2 - 1) as f32);
        ui_widgets_cb_gr_set_color_ptr(light);
        ui_widgets_cb_gr_line(x1 as f32, y1 as f32, x2 as f32, y1 as f32);
        ui_widgets_cb_gr_line(x1 as f32, (y1 + 1) as f32, x1 as f32, y2 as f32);
        x1 += 1;
        y1 += 1;
        x2 -= 1;
        y2 -= 1;
    }
}
/// 0x55e1a0: colors[2] face, [0] light, [1] dark.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_draw_raised(x: i32, y: i32, wd: i32, h: i32, colors: *mut Color, width: i32) {
    count(F_DRAW_RAISED);
    draw_raised(x, y, wd, h, colors, width);
}
unsafe fn draw_raised(x: i32, y: i32, wd: i32, h: i32, colors: *mut Color, width: i32) {
    ui_widgets_cb_gr_set_color_ptr(colors.add(2));
    ui_widgets_cb_gr_rect(x + width, y + width, wd - width * 2, h - width * 2);
    count(F_DRAW_BEVEL);
    draw_bevel(x, y, wd, h, colors, colors.add(1), width, 0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_g_fill_inset(this: *mut c_void, c: Color, inset: i32) {
    count(F_G_FILL_INSET);
    let mut c = c;
    ui_widgets_cb_gr_set_color_ptr(&mut c);
    let e = el(this);
    ui_widgets_cb_gr_rect(
        ui_widgets_cb_g_screen_x(this, 0) + inset,
        ui_widgets_cb_g_screen_y(this, 0) + inset,
        (*e).w - inset * 2,
        (*e).h - inset * 2,
    );
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_g_draw_bevel(this: *mut c_void, light: *mut Color, dark: *mut Color, width: i32, inset: i32) {
    count(F_G_DRAW_BEVEL);
    gadget_draw_bevel(this, light, dark, width, inset);
}
unsafe fn gadget_draw_bevel(this: *mut c_void, light: *mut Color, dark: *mut Color, width: i32, inset: i32) {
    let sx = ui_widgets_cb_g_screen_x(this, 0);
    let sy = ui_widgets_cb_g_screen_y(this, 0);
    count(F_DRAW_BEVEL);
    draw_bevel(sx, sy, (*el(this)).w, (*el(this)).h, light, dark, width, inset);
}
unsafe fn gadget_raised_sunken(this: *mut c_void, colors: *mut Color, width: i32, sunken: bool) {
    let sx = ui_widgets_cb_g_screen_x(this, 0);
    let sy = ui_widgets_cb_g_screen_y(this, 0);
    let (wd, h) = ((*el(this)).w, (*el(this)).h);
    ui_widgets_cb_gr_set_color_ptr(colors.add(2));
    ui_widgets_cb_gr_rect(sx + width, sy + width, wd - width * 2, h - width * 2);
    count(F_DRAW_BEVEL);
    if sunken {
        draw_bevel(sx, sy, wd, h, colors.add(1), colors, width, 0);
    } else {
        draw_bevel(sx, sy, wd, h, colors, colors.add(1), width, 0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_g_draw_raised(this: *mut c_void, colors: *mut Color, width: i32) {
    count(F_G_DRAW_RAISED);
    gadget_raised_sunken(this, colors, width, false);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_g_draw_sunken(this: *mut c_void, colors: *mut Color, width: i32) {
    count(F_G_DRAW_SUNKEN);
    gadget_raised_sunken(this, colors, width, true);
}

/// 0x55e420: the marker's rectangle relative to the gadget (count 1 divides 0 by 0: NaN, truncated to INT_MIN).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_get_marker_rect(this: *mut c_void, mx: *mut i32, my: *mut i32, mw: *mut i32, mh: *mut i32) {
    count(F_SL_GET_MARKER_RECT);
    marker_rect(this, mx, my, mw, mh);
}
unsafe fn marker_rect(this: *mut c_void, mx: *mut i32, my: *mut i32, mw: *mut i32, mh: *mut i32) {
    let s = this as *mut UiSliderBase;
    let e = el(this);
    let f = (w((*s).pos as f32) / ((*s).count.wrapping_sub(1)) as f64) as f32;
    *my = 0;
    *mx = 0;
    *mw = (*e).w;
    *mh = (*e).h;
    if b((*s).horizontal) {
        *mx = cvtt(((*e).w.wrapping_sub((*s).marker_size)) as f64 * w(f));
        *mw = (*s).marker_size;
    } else {
        *my = cvtt(((*e).h.wrapping_sub((*s).marker_size)) as f64 * w(f));
        *mh = (*s).marker_size;
    }
}

/// 0x55e4c0 (slot 5): marker drag, paging, repeats; the right button cancels a drag.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_process(this: *mut c_void, key: i32) -> i32 {
    count(F_SL_PROCESS);
    let s = this as *mut UiSliderBase;
    let mut key = key;
    let mut clicked = false;
    if ui_widgets_cb_v_is_disabled(this) {
        return key;
    }
    if ui_widgets_cb_g_is_hidden(this) {
        if b(ui_left_pressed) && ui_widgets_cb_g_is_mouse_over(this) {
            play_sound_counted(6);
        }
        if ui_widgets_cb_g_has_hotkey(this, key) {
            play_sound_counted(6);
        }
        return key;
    }
    key = ui_widgets_cb_g_process(this, key);
    if !(*s).dec_button.is_null() && ui_widgets_cb_btn_was_clicked(vp((*s).dec_button)) {
        (*s).pos = (*s).pos.wrapping_sub(1);
    }
    if !(*s).inc_button.is_null() && ui_widgets_cb_btn_was_clicked(vp((*s).inc_button)) {
        (*s).pos = (*s).pos.wrapping_add(1);
    }
    let (mut mx, mut my, mut mw, mut mh) = (0i32, 0i32, 0i32, 0i32);
    count(F_SL_GET_MARKER_RECT);
    marker_rect(this, &mut mx, &mut my, &mut mw, &mut mh);
    let cx = ui_mouse_x.wrapping_sub(ui_widgets_cb_g_screen_x(this, 0));
    let cy = ui_mouse_y.wrapping_sub(ui_widgets_cb_g_screen_y(this, 0));
    if b(ui_left_pressed) && ui_widgets_cb_g_is_mouse_over(this) {
        ui_widgets_cb_timer_set(addr_of_mut!((*s).repeat_timer), 450);
        clicked = true;
        if cx >= mx && cx < mx.wrapping_add(mw) && cy >= my && cy < my.wrapping_add(mh) {
            (*s).drag_state = 1;
            (*s).drag_pos = (*s).pos;
            (*s).drag_start = if b((*s).horizontal) { cx } else { cy };
        } else if cx >= mx && cy >= my {
            (*s).drag_state = 2;
        } else {
            (*s).drag_state = 3;
        }
    }
    if ui_widgets_cb_mouse_is_down(0)
        && ui_widgets_cb_g_is_mouse_over(this)
        && ui_widgets_cb_timer_elapsed(addr_of_mut!((*s).repeat_timer))
    {
        ui_widgets_cb_timer_set(addr_of_mut!((*s).repeat_timer), 150);
        clicked = true;
    }
    if clicked && ui_widgets_cb_g_is_mouse_over(this) {
        if (*s).drag_state == 3 {
            (*s).pos = (*s).pos.wrapping_sub((*s).page_size);
        }
        if (*s).drag_state == 2 {
            (*s).pos = (*s).pos.wrapping_add((*s).page_size);
        }
    }
    if (*s).drag_state == 1 {
        let e = el(this);
        let (d, len) = if b((*s).horizontal) {
            (cx.wrapping_sub((*s).drag_start), (*e).w.wrapping_sub((*s).marker_size))
        } else {
            (cy.wrapping_sub((*s).drag_start), (*e).h.wrapping_sub((*s).marker_size))
        };
        if len != 0 {
            let mut num = (*s).count.wrapping_sub(1).wrapping_mul(d);
            if num < 0 {
                num = num.wrapping_sub(len / 2);
            } else {
                num = num.wrapping_add(len / 2);
            }
            (*s).pos = num.wrapping_div(len).wrapping_add((*s).drag_pos);
        }
    }
    if (*s).drag_state == 1 && b(ui_right_pressed) {
        (*s).drag_state = 0;
        (*s).pos = (*s).drag_pos;
    }
    if !ui_widgets_cb_mouse_is_down(0) {
        (*s).drag_state = 0;
    }
    key
}
// ui_play_sound and ui_init are this module's: the bodies' calls stay in Rust (counted).
unsafe fn play_sound_counted(index: i32) {
    count(F_PLAY_SOUND);
    play_sound(index);
}

/// 0x55e7e0 ui_slider::create: flags bit 0 adds two arrow buttons, taken off the length.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, wd: i32, h: i32, horiz: bool, msize: i32, positions: i32, id: i32, flags: i32, owned: bool) {
    count(F_SL_CREATE);
    slider_create(this, window, x, y, wd, h, horiz, msize, positions, id, flags, owned);
}
unsafe fn slider_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, wd: i32, h: i32, horiz: bool, msize: i32, positions: i32, id: i32, flags: i32, owned: bool) {
    let s = this as *mut UiSliderBase;
    let (mut x, mut y, mut wd, mut h) = (x, y, wd, h);
    (*s).dec_button = null_mut();
    (*s).inc_button = null_mut();
    let flags = flags & 1;
    if flags != 0 {
        if horiz {
            x = x.wrapping_add(h).wrapping_add(1);
            wd = wd.wrapping_add((-1i32).wrapping_sub(h).wrapping_mul(2));
        } else {
            y = y.wrapping_add(wd).wrapping_add(1);
            h = h.wrapping_add((-1i32).wrapping_sub(wd).wrapping_mul(2));
        }
    }
    ui_widgets_cb_g_init(this, window, 7, x, y, wd, h, id, owned);
    if flags != 0 {
        let (dx, dy, dw, dh, df, ix, iy, iflags) = if horiz {
            (-1 - h, 0, h, h, 0x102, wd + 1, 0, 0x202)
        } else {
            (0, -1 - wd, wd, wd, 0x42, 0, h + 1, 0x82)
        };
        let d = ui_widgets_cb_btn_new();
        (*s).dec_button = d as *mut UiGadget;
        ui_widgets_cb_btn_create(d, window, dx, dy, dw, dh, -1, df, true);
        ui_widgets_cb_g_set_parent(d, this);
        let i = ui_widgets_cb_btn_new();
        (*s).inc_button = i as *mut UiGadget;
        ui_widgets_cb_btn_create(i, window, ix, iy, dw, dh, -1, iflags, true);
        ui_widgets_cb_g_set_parent(i, this);
    }
    (*s).horizontal = horiz as u8;
    (*s).marker_size = msize;
    (*s).count = positions;
    (*s).pos = 0;
    (*s).page_size = 1;
    (*s).drag_state = 0;
    (*s).colors = addr_of_mut!(ui_slider_colors) as *mut Color;
}

/// The set_tooltip of the slider, checkbox and input box (the same code): the first tooltip is unlinked (and leaked),
/// a new one appended.
unsafe fn replace_tooltip(this: *mut c_void, text: *const u8, x: i32, y: i32, delay: i32) {
    let head = tooltips_head(this);
    let t = (*head).next;
    if t != head {
        let prev = (*t).prev;
        let next = (*t).next;
        (*t).next = null_mut();
        (*t).prev = null_mut();
        (*prev).next = next;
        (*next).prev = prev;
    }
    let t = ui_widgets_cb_new_tooltip();
    (*t).owner = el(this);
    c_strcpy_field((*t).text.as_mut_ptr(), text, 0x100);
    (*t).delay = delay;
    (*t).x = x;
    let last = (*head).prev;
    (*t).next = head;
    (*head).prev = t;
    (*t).colors = addr_of_mut!(ui_tooltip_colors) as *mut Color;
    (*t).y = y;
    (*t).font = -1;
    (*t).prev = last;
    (*last).next = t;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_set_tooltip(this: *mut c_void, text: *const u8, x: i32, y: i32, delay: i32) {
    count(F_SL_SET_TOOLTIP);
    replace_tooltip(this, text, x, y, delay);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_get_pos(this: *mut c_void) -> i32 {
    count(F_SL_GET_POS);
    (*(this as *mut UiSliderBase)).pos
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_set_pos(this: *mut c_void, p: i32) {
    count(F_SL_SET_POS);
    (*(this as *mut UiSliderBase)).pos = p;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_set_marker_size(this: *mut c_void, size: i32) {
    count(F_SL_SET_MARKER_SIZE);
    (*(this as *mut UiSliderBase)).marker_size = size;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_set_page_size(this: *mut c_void, size: i32) {
    count(F_SL_SET_PAGE_SIZE);
    (*(this as *mut UiSliderBase)).page_size = size;
}

/// 0x55eb70 (slot 7): pos clamped, the two parts of the track in colours [3] and [4], the raised marker.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_draw(this: *mut c_void) {
    count(F_SL_DRAW);
    let s = this as *mut UiSliderBase;
    let e = el(this);
    if (*s).pos >= (*s).count {
        (*s).pos = (*s).count.wrapping_sub(1);
    }
    if (*s).pos < 0 {
        (*s).pos = 0;
    }
    if ui_widgets_cb_v_is_disabled(this) {
        return;
    }
    ui_widgets_cb_gr_reset_clip();
    let sx = ui_widgets_cb_g_screen_x(this, 0);
    let sy = ui_widgets_cb_g_screen_y(this, 0);
    let (mut mx, mut my, mut mw, mut mh) = (0i32, 0i32, 0i32, 0i32);
    count(F_SL_GET_MARKER_RECT);
    marker_rect(this, &mut mx, &mut my, &mut mw, &mut mh);
    if !ui_widgets_cb_g_is_hidden(this) {
        let (wd, h) = ((*e).w, (*e).h);
        let (mut cw, mut ch) = (wd, h);
        if b((*s).horizontal) {
            cw = mx;
        } else {
            ch = my;
        }
        if cw != 0 && ch != 0 {
            ui_widgets_cb_gr_set_clip(sx, sy, cw, ch);
            ui_widgets_cb_gr_set_color_ptr((*s).colors.add(3));
            ui_widgets_cb_gr_rect(0, 0, wd, h);
        }
        let mut ch = h;
        let mut cy = sy;
        let mut cw = wd;
        let mut cx = sx;
        if b((*s).horizontal) {
            cx = mx.wrapping_add(mw).wrapping_add(sx);
            cw = wd.wrapping_sub(mw).wrapping_sub(mx);
        } else {
            cy = my.wrapping_add(mh).wrapping_add(sy);
            ch = h.wrapping_sub(mh).wrapping_sub(my);
        }
        if cw != 0 && ch != 0 {
            ui_widgets_cb_gr_set_clip(cx, cy, cw, ch);
            ui_widgets_cb_gr_set_color_ptr((*s).colors.add(4));
            ui_widgets_cb_gr_rect(0, 0, wd, h);
        }
        ui_widgets_cb_gr_set_clip(sx, sy, wd, h);
        count(F_DRAW_RAISED);
        draw_raised(mx, my, mw, mh, (*s).colors, 2);
    }
    ui_widgets_cb_g_draw(this);
}

/// 0x55ed30: a 20-position bar along the list box's bottom or right edge, outside it.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_create_scrollbar(this: *mut c_void, listbox: *mut c_void, horiz: bool, msize: i32, id: i32, flags: i32, owned: bool) {
    count(F_SL_CREATE_SCROLLBAR);
    let s = this as *mut UiSlider;
    let window = ui_widgets_cb_g_get_window(listbox);
    let (x, y, wd, h);
    if horiz {
        let (mut lw, mut lh) = (0i32, 0i32);
        count(F_EL_GET_SIZE);
        element_get_size(listbox, &mut lw, &mut lh);
        x = 0;
        h = msize;
        wd = lw;
        y = lh.wrapping_add(1);
    } else {
        let (mut lw, mut lh) = (0i32, 0i32);
        count(F_EL_GET_SIZE);
        element_get_size(listbox, &mut lw, &mut lh);
        y = 0;
        wd = msize;
        x = lw.wrapping_add(1);
        h = lh;
    }
    count(F_SL_CREATE);
    slider_create(this, window, x, y, wd, h, horiz, msize, 20, id, flags, owned);
    ui_widgets_cb_g_set_parent(this, listbox);
    let view;
    if horiz {
        fst(listbox, LB_HSCROLLBAR, this);
        (*s).visible = ui_widgets_cb_lb_view_width(listbox);
        view = (*s).visible;
        (*s).s.count = ui_widgets_cb_lb_content_width(listbox).wrapping_add(1i32.wrapping_sub(view));
    } else {
        fst(listbox, LB_VSCROLLBAR, this);
        (*s).visible = ui_widgets_cb_lb_view_height(listbox);
        view = (*s).visible;
        (*s).s.count = ui_widgets_cb_lb_content_height(listbox).wrapping_add(1i32.wrapping_sub(view));
    }
    count(F_SL_SET_PAGE_SIZE);
    (*s).s.page_size = view;
    count(F_SL_UPDATE_MARKER);
    update_marker(this);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_set_range(this: *mut c_void, content: i32) {
    count(F_SL_SET_RANGE);
    let s = this as *mut UiSlider;
    (*s).s.count = content.wrapping_sub((*s).visible).wrapping_add(1);
    count(F_SL_UPDATE_MARKER);
    update_marker(this);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_sl_update_marker(this: *mut c_void) {
    count(F_SL_UPDATE_MARKER);
    update_marker(this);
}
/// 0x55eed0: the marker the visible share of the length, 7 pixels or more (NaN: the comparisons are false, INT_MIN).
unsafe fn update_marker(this: *mut c_void) {
    let s = this as *mut UiSlider;
    let e = el(this);
    let den = (*s).s.count.wrapping_add((*s).visible).wrapping_sub(1);
    let mut f = (w((*s).visible as f32) / den as f64) as f32;
    if f < 0.0 {
        f = 0.0;
    } else if f > 1.0 {
        f = 1.0;
    }
    let mut size = if b((*s).s.horizontal) {
        cvtt((*e).w as f64 * w(f))
    } else {
        cvtt((*e).h as f64 * w(f))
    };
    if size < 7 {
        size = 7;
    }
    count(F_SL_SET_MARKER_SIZE);
    (*s).s.marker_size = size;
}

/// 0x55ef60: the box kept two pixels inside the screen; [0] box, [2] shadow (alpha not 0), [1] text.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_tt_draw(this: *mut UiTooltip) {
    count(F_TT_DRAW);
    tooltip_draw(this);
}
unsafe fn tooltip_draw(t: *mut UiTooltip) {
    let (mut tw, mut th) = (0i32, 0i32);
    let (mut px, mut py) = (0i32, 0i32); // MODERN_BUILD: 0 for an owner of another kind
    ui_widgets_cb_gr_string_size(&mut tw, &mut th, (*t).text.as_ptr(), -1, -1);
    let owner = vp((*t).owner);
    count(F_EL_GET_KIND);
    let kind = (*el(owner)).kind;
    if kind == 0 {
        px = ui_widgets_cb_g_screen_x(owner, 0).wrapping_add((*t).x);
        py = ui_widgets_cb_g_screen_y(owner, 0).wrapping_add((*t).y);
    } else if kind == 1 {
        count(F_EL_GET_POSITION);
        element_get_position(owner, &mut px, &mut py);
        px = px.wrapping_add((*t).x);
        py = py.wrapping_add((*t).y);
    }
    if px < 2 {
        px = 2;
    }
    if py < 2 {
        py = 2;
    }
    if px.wrapping_add(tw) > ui_widgets_cb_gr_screen_width() - 2 {
        px = ui_widgets_cb_gr_screen_width().wrapping_add((-5i32).wrapping_sub(tw));
    }
    if py.wrapping_add(th) > ui_widgets_cb_gr_screen_height() - 2 {
        py = ui_widgets_cb_gr_screen_height().wrapping_add((-5i32).wrapping_sub(th));
    }
    let c = (*t).colors;
    ui_widgets_cb_gr_set_color_ptr(c);
    ui_widgets_cb_gr_rect(px, py, tw + 3, th + 3);
    if (*c.add(2)).a != 0 {
        ui_widgets_cb_gr_set_color_ptr(c.add(2));
        ui_widgets_cb_gr_string(px + 2, py + 2, (*t).text.as_ptr(), -1);
    }
    ui_widgets_cb_gr_set_color_ptr(c.add(1));
    ui_widgets_cb_gr_string(px + 1, py + 1, (*t).text.as_ptr(), -1);
}

// ============================================================================================================
// vsdk/unnamed_checkbox_0x553ba0.cpp
// ============================================================================================================

const KEY_ENTER: i32 = 0x1c;

unsafe fn cb_toggle(this: *mut c_void) {
    count(F_CB_TOGGLE);
    let c = this as *mut UiCheckbox;
    (*c).checked = (!b((*c).checked)) as u8;
}
/// 0x553ba0 (slot 5): state recomputed each frame; hotkey / Enter while selected toggles; a release after a press too.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_process(this: *mut c_void, key: i32) -> i32 {
    count(F_CB_PROCESS);
    let c = this as *mut UiCheckbox;
    let mut key = key;
    let prev_state = (*c).state;
    (*c).state = 0;
    if ui_widgets_cb_v_is_disabled(this) {
        return key;
    }
    if ui_widgets_cb_g_is_hidden(this) {
        let pressed = b(ui_left_pressed);
        (*c).state = 3;
        if pressed && ui_widgets_cb_g_is_mouse_over(this) {
            play_sound_counted(3);
        }
        if ui_widgets_cb_g_has_hotkey(this, key) {
            play_sound_counted(3);
        }
        return key;
    }
    if ui_widgets_cb_g_has_hotkey(this, key) || (ui_widgets_cb_g_is_selected(this) && key == KEY_ENTER) {
        cb_toggle(this);
        ui_widgets_cb_v_send_event(this, 0x13, UI_USE_ID);
        key = 0;
    }
    if ui_widgets_cb_g_is_mouse_over(this) && ui_widgets_cb_g_is_selected(this) {
        if ui_widgets_cb_mouse_is_down(0) {
            ui_widgets_cb_g_set_focus(this);
            (*c).state = 2;
        } else {
            (*c).state = 1;
        }
    }
    if b(ui_left_released) && prev_state == 2 && ui_widgets_cb_g_is_mouse_over(this) {
        cb_toggle(this);
        ui_widgets_cb_v_send_event(this, 0x13, UI_USE_ID);
    }
    key
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_dtor(this: *mut c_void) {
    count(F_CB_DTOR);
    ui_widgets_cb_g_dtor(this);
}
/// 0x553d00: the label measured with (label, font, -1): the font as the length, -1 as the font (the original's slip).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, box_w: i32, box_h: i32, label: *const u8, label_x: i32, label_y: i32, font: i32, checked: bool, id: i32, owned: bool) {
    count(F_CB_CREATE);
    let c = this as *mut UiCheckbox;
    let (mut tw, mut th) = (0i32, 0i32);
    ui_widgets_cb_gr_string_size(&mut tw, &mut th, label, font, -1);
    let wd = box_w.wrapping_add(tw).wrapping_add(label_x);
    let mut h = th.wrapping_add(label_y);
    if box_h > h {
        h = box_h;
    }
    ui_widgets_cb_g_init(this, window, 4, x, y, wd, h, id, owned);
    (*c).checked = checked as u8;
    (*c).box_w = box_w;
    (*c).box_h = box_h;
    c_strcpy_field((*c).label.as_mut_ptr(), label, 0x100);
    (*c).font = font;
    (*c).label_x = label_x;
    (*c).label_y = label_y;
    (*c).bm_unchecked = -1;
    (*c).bm_checked = -1;
    (*c).bm_pressed = -1;
    (*c).bm_disabled = -1;
    (*c).colors = addr_of_mut!(ui_checkbox_colors) as *mut Color;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_set_tooltip(this: *mut c_void, text: *const u8, x: i32, y: i32, delay: i32) {
    count(F_CB_SET_TOOLTIP);
    replace_tooltip(this, text, x, y, delay);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_toggle(this: *mut c_void) {
    cb_toggle(this);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_set_checked(this: *mut c_void, checked: bool) {
    count(F_CB_SET_CHECKED);
    (*(this as *mut UiCheckbox)).checked = checked as u8;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_is_checked(this: *mut c_void) -> bool {
    count(F_CB_IS_CHECKED);
    b((*(this as *mut UiCheckbox)).checked)
}
/// The cross's line (static inline cb_line in the unit).
unsafe fn cb_line(x0: f32, y0: f32, x1: f32, y1: f32) {
    count(F_CB_LINE);
    ui_widgets_cb_gr_line(x0, y0, x1, y1);
}
unsafe fn cb_cross(sx: i32, sy: i32, bw: i32, bh: i32) {
    cb_line(sx as f32, sy as f32, (sx + bw - 1) as f32, (sy + bh - 1) as f32);
    cb_line((sx + bw - 1) as f32, sy as f32, sx as f32, (sy + bh - 1) as f32);
}
unsafe fn cb_bitmap(this: *mut c_void, bm: i32) {
    ui_widgets_cb_gr_set_color(255, 255, 255, 255);
    let x = ui_widgets_cb_g_screen_x(this, 0);
    let y = ui_widgets_cb_g_screen_y(this, 0);
    ui_widgets_cb_gr_bitmap(bm, x, y);
}
unsafe fn cb_label(c: *mut UiCheckbox, sx: i32, sy: i32, text_col: usize, shadow_col: usize) {
    let colors = (*c).colors;
    let x = sx.wrapping_add((*c).box_w).wrapping_add((*c).label_x);
    let y = sy.wrapping_add((*c).label_y);
    if (*colors.add(shadow_col)).a != 0 {
        ui_widgets_cb_gr_set_color_ptr(colors.add(shadow_col));
        ui_widgets_cb_gr_string(x.wrapping_add(1), y.wrapping_add(1), (*c).label.as_ptr(), (*c).font);
    }
    ui_widgets_cb_gr_set_color_ptr(colors.add(text_col));
    ui_widgets_cb_gr_string(x, y, (*c).label.as_ptr(), (*c).font);
}
/// 0x553f00 (slot 7).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_draw(this: *mut c_void) {
    count(F_CB_DRAW);
    let c = this as *mut UiCheckbox;
    let sx = ui_widgets_cb_g_screen_x(this, 0);
    let sy = ui_widgets_cb_g_screen_y(this, 0);
    if ui_widgets_cb_v_is_disabled(this) {
        return;
    }
    ui_widgets_cb_gr_reset_clip();
    let colors = (*c).colors;
    let (bw, bh) = ((*c).box_w, (*c).box_h);
    if ui_widgets_cb_g_is_hidden(this) {
        if (*c).bm_disabled >= 0 {
            cb_bitmap(this, (*c).bm_disabled);
        } else {
            ui_widgets_cb_gr_set_color_ptr(colors.add(12));
            ui_widgets_cb_gr_rect(sx, sy, bw, bh);
        }
        cb_label(c, sx, sy, 14, 15);
        return;
    }
    if (*c).state == 2 {
        if (*c).bm_pressed >= 0 {
            cb_bitmap(this, (*c).bm_pressed);
        } else {
            ui_widgets_cb_gr_set_color_ptr(colors.add(8));
            ui_widgets_cb_gr_rect(sx, sy, bw, bh);
            if b((*c).checked) {
                ui_widgets_cb_gr_set_color_ptr(colors.add(9));
                cb_cross(sx, sy, bw, bh);
            }
        }
        cb_label(c, sx, sy, 10, 11);
        return;
    }
    // state 1 (mouse over) and the rest draw the box the same way; only the label colours differ.
    if b((*c).checked) {
        if (*c).bm_checked >= 0 {
            cb_bitmap(this, (*c).bm_checked);
        } else {
            ui_widgets_cb_gr_set_color_ptr(colors);
            ui_widgets_cb_gr_rect(sx, sy, bw, bh);
            ui_widgets_cb_gr_set_color_ptr(colors.add(1));
            cb_cross(sx, sy, bw, bh);
        }
    } else if (*c).bm_unchecked >= 0 {
        cb_bitmap(this, (*c).bm_unchecked);
    } else {
        ui_widgets_cb_gr_set_color_ptr(colors);
        ui_widgets_cb_gr_rect(sx, sy, bw, bh);
    }
    if (*c).state == 1 {
        cb_label(c, sx, sy, 6, 7);
    } else {
        cb_label(c, sx, sy, 2, 3);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_cb_is_selectable(this: *mut c_void) -> bool {
    count(F_CB_IS_SELECTABLE);
    ui_widgets_cb_g_is_shown(this) && !ui_widgets_cb_v_is_disabled(this)
}
/// 0x554710 (slot 5): the radio button: sound 2, pressed only while unchecked; checking one clears the parent's
/// children (the hotkey path every child's byte +0x274, the click path only radio buttons).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_rb_process(this: *mut c_void, key: i32) -> i32 {
    count(F_RB_PROCESS);
    let c = this as *mut UiCheckbox;
    let mut key = key;
    let prev_state = (*c).state;
    (*c).state = 0;
    if ui_widgets_cb_v_is_disabled(this) {
        return key;
    }
    if ui_widgets_cb_g_is_hidden(this) {
        let pressed = b(ui_left_pressed);
        (*c).state = 3;
        if pressed && ui_widgets_cb_g_is_mouse_over(this) {
            play_sound_counted(2);
        }
        if ui_widgets_cb_g_has_hotkey(this, key) {
            play_sound_counted(2);
        }
        return key;
    }
    let parent = vp((*gd(this)).parent);
    if ui_widgets_cb_g_has_hotkey(this, key) || (ui_widgets_cb_g_is_selected(this) && key == KEY_ENTER) {
        let mut g = ui_widgets_cb_g_first_child(parent);
        while !g.is_null() {
            count(F_CB_SET_CHECKED);
            (*(g as *mut UiCheckbox)).checked = 0;
            g = ui_widgets_cb_g_next_sibling(g);
        }
        cb_toggle(this);
        key = 0;
    }
    if ui_widgets_cb_g_is_mouse_over(this) && ui_widgets_cb_g_is_selected(this) {
        count(F_CB_IS_CHECKED);
        if !b((*c).checked) && ui_widgets_cb_mouse_is_down(0) {
            ui_widgets_cb_g_set_focus(this);
            (*c).state = 2;
        } else {
            (*c).state = 1;
        }
    }
    if b(ui_left_released) && prev_state == 2 && ui_widgets_cb_g_is_mouse_over(this) {
        let parent = vp((*gd(this)).parent);
        let mut g = ui_widgets_cb_g_first_child(parent);
        while !g.is_null() {
            if ui_widgets_cb_g_get_type(g) == 5 {
                count(F_CB_SET_CHECKED);
                (*(g as *mut UiCheckbox)).checked = 0;
            }
            g = ui_widgets_cb_g_next_sibling(g);
        }
        cb_toggle(this);
        ui_widgets_cb_v_send_event(this, 0x13, UI_USE_ID);
    }
    key
}
/// 0x5548a0: in the parent's window, checked when it is the parent's first child.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_rb_create(this: *mut c_void, parent: *mut c_void, x: i32, y: i32, box_w: i32, box_h: i32, label: *const u8, label_x: i32, label_y: i32, font: i32, id: i32, owned: bool) {
    count(F_RB_CREATE);
    let c = this as *mut UiCheckbox;
    let (mut tw, mut th) = (0i32, 0i32);
    ui_widgets_cb_gr_string_size(&mut tw, &mut th, label, font, -1);
    let wd = tw.wrapping_add(box_w).wrapping_add(label_x);
    let h = if box_h > label_y.wrapping_add(th) { box_h } else { label_y.wrapping_add(th) };
    let window = ui_widgets_cb_g_get_window(parent);
    ui_widgets_cb_g_init(this, window, 5, x, y, wd, h, id, owned);
    (*c).checked = ui_widgets_cb_g_first_child(parent).is_null() as u8;
    (*c).box_w = box_w;
    (*c).box_h = box_h;
    c_strcpy_field((*c).label.as_mut_ptr(), label, 0x100);
    (*c).font = font;
    (*c).label_x = label_x;
    (*c).label_y = label_y;
    (*c).bm_unchecked = -1;
    (*c).bm_checked = -1;
    (*c).bm_pressed = -1;
    (*c).bm_disabled = -1;
    (*c).colors = addr_of_mut!(ui_checkbox_colors) as *mut Color;
    ui_widgets_cb_g_set_parent(this, parent);
}

// ============================================================================================================
// vsdk/unnamed_inputbox_0x5521a0.cpp
// ============================================================================================================

const KEY_BACKSPACE: i32 = 0x0e;
const KEY_LEFT: i32 = 0xcb;
const KEY_DELETE: i32 = 0xd3;
const KEY_ESC: i32 = 0x01;
const KEY_HOME: i32 = 0xc7;
const KEY_ALTED: i32 = 0x2000;
const KEY_CTRLED: i32 = 0x4000;
const CHARSET: &[u8] = b" !\"#$%^'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";

/// 0x5521a0: keypad digits as the digit keys.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_numpad_to_ascii(_this: *mut c_void, key: i32) -> i32 {
    count(F_IB_NUMPAD);
    numpad_to_ascii(key)
}
unsafe fn numpad_to_ascii(key: i32) -> i32 {
    let k = match key {
        0x52 => 0x0b,
        0x4f => 0x02,
        0x50 => 0x03,
        0x51 => 0x04,
        0x4b => 0x05,
        0x4c => 0x06,
        0x4d => 0x07,
        0x47 => 0x08,
        0x48 => 0x09,
        0x49 => 0x0a,
        k => k,
    };
    ui_widgets_cb_key_to_ascii(k)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_is_char_allowed(this: *mut c_void, c: i8) -> bool {
    count(F_IB_IS_CHAR_ALLOWED);
    is_char_allowed(this, c)
}
unsafe fn is_char_allowed(this: *mut c_void, c: i8) -> bool {
    let ib = this as *mut UiInputbox;
    if (*ib).invalid_chars[0] != 0 && c_strchr((*ib).invalid_chars.as_ptr(), c) {
        return false;
    }
    if (*ib).valid_chars[0] != 0 && !c_strchr((*ib).valid_chars.as_ptr(), c) {
        return false;
    }
    if let Some(f) = (*ib).char_filter {
        return f((*ib).text.as_ptr(), c);
    }
    true
}
/// 0x552310 (slot 5): a click on a hidden box only plays sound 4; only the focused box takes keys.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_process(this: *mut c_void, key: i32) -> i32 {
    count(F_IB_PROCESS);
    let ib = this as *mut UiInputbox;
    if ui_widgets_cb_v_is_disabled(this) {
        return key;
    }
    if ui_widgets_cb_g_is_hidden(this) {
        if b(ui_left_pressed) && ui_widgets_cb_g_is_mouse_over(this) {
            play_sound_counted(4);
        }
        return key;
    }
    if b(ui_left_pressed) && ui_widgets_cb_g_is_mouse_over(this) {
        ui_widgets_cb_g_set_focus(this);
    }
    if ui_current_gadget != this {
        return key;
    }
    if key == 0 {
        return 0;
    }
    ui_widgets_cb_v_send_event(this, 0x14, UI_USE_ID);
    let text = (*ib).text.as_mut_ptr();
    match key {
        KEY_BACKSPACE | KEY_LEFT | KEY_DELETE => {
            let n = c_strlen(text);
            if n != 0 {
                *text.add(n - 1) = 0;
                ui_widgets_cb_v_send_event(this, 0x15, UI_USE_ID);
                return 0;
            }
            play_sound_counted(5);
            return 0;
        }
        KEY_ENTER => return 0,
        KEY_ESC | KEY_HOME => {
            if key == KEY_ESC && (*ib).flags & 2 != 0 {
                return 0;
            }
            *text = 0;
            ui_widgets_cb_v_send_event(this, 0x15, UI_USE_ID);
            return 0;
        }
        _ => {}
    }
    if key & (KEY_ALTED | KEY_CTRLED) != 0 {
        return 0;
    }
    count(F_IB_NUMPAD);
    let c = numpad_to_ascii(key);
    if c == 0 || c == 0xff {
        return 0;
    }
    count(F_IB_IS_CHAR_ALLOWED);
    if is_char_allowed(this, c as i8) {
        let n = c_strlen(text);
        if (n as i32) < (*ib).max_length {
            let mut buf = [0u8; 0x400];
            if n + 2 > 0x100 {
                count(E_TEXT_OVERFLOW);
            }
            let n = n.min(0x3fd);
            core::ptr::copy(text, buf.as_mut_ptr(), n);
            buf[n] = c as u8;
            buf[n + 1] = 0;
            let (mut tw, mut th) = (0i32, 0i32);
            ui_widgets_cb_gr_string_size(&mut tw, &mut th, buf.as_ptr(), -1, (*ib).font);
            let e = el(this);
            if (*ib).flags & 4 != 0 && tw > (*e).w - (*ib).margin * 2 - (*ib).cursor_w {
                ui_widgets_cb_v_send_event(this, 0x16, UI_USE_ID);
                return 0;
            }
            c_strcpy(text, buf.as_ptr());
            ui_widgets_cb_v_send_event(this, 0x15, UI_USE_ID);
            return 0;
        }
        ui_widgets_cb_v_send_event(this, 0x16, UI_USE_ID);
        return 0;
    }
    key
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_dtor(this: *mut c_void) {
    count(F_IB_DTOR);
    ui_widgets_cb_g_dtor(this);
}
/// 0x552700: the defaults, in the binary's store order.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, wd: i32, h: i32, id: i32, flags: i32, owned: bool) {
    count(F_IB_CREATE);
    let ib = this as *mut UiInputbox;
    ui_widgets_cb_g_init(this, window, 6, x, y, wd, h, id, owned);
    (*ib).flags = flags;
    (*ib).cursor_h = h.wrapping_sub(2);
    (*ib).text[0] = 0;
    (*ib).font = -1;
    (*ib).valid_chars[0] = 0;
    (*ib).invalid_chars[0] = 0;
    (*ib).max_length = 0x50;
    (*ib).password_char = b'*';
    (*ib).v_justify = 1;
    (*ib).margin = 2;
    (*ib).text_y = 0;
    (*ib).cursor_y = 1;
    (*ib).cursor_w = 2;
    (*ib).colors = addr_of_mut!(ui_inputbox_colors) as *mut Color;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_set_tooltip(this: *mut c_void, text: *const u8, x: i32, y: i32, delay: i32) {
    count(F_IB_SET_TOOLTIP);
    replace_tooltip(this, text, x, y, delay);
}

/// 0x552870 / 0x552c50: the character set state machine (checked against the binary's five jump tables, 2026-12-16):
/// 0 start, 1 / 3 / 5 a digit / capital / small letter pending, 2 / 4 / 6 the same then '-', 8 another character
/// pending, 7 that then '-'. Returns 0 (box unchanged) for a malformed set.
unsafe fn set_chars(dst: *mut u8, chars: *const u8) -> i32 {
    if chars.is_null() {
        return 0;
    }
    let len = c_strlen(chars);
    // The original's table is 128 bytes indexed by (unsigned char): a character >= 128 writes past it (counted).
    let mut allowed = [0u8; 256];
    let mut mark = |ch: u8| {
        if ch >= 128 {
            count(E_SET_INDEX_HIGH);
        }
        allowed[ch as usize] = 1;
    };
    let at = |i: usize| -> u8 { *chars.add(i) };
    let mut state = 0i32;
    let mut i = 0usize;
    while i <= len {
        let ch = at(i);
        if ch == 0 {
            match state {
                0 => {}
                2 | 4 | 6 => return 0,
                _ => mark(at(i - 1)),
            }
        } else if ui_widgets_cb_isdigit(ch as i8 as i32) != 0 {
            match state {
                0 => state = 1,
                2 => {
                    range(&mut mark, at(i - 2), ch);
                    state = 0;
                }
                4 | 6 | 7 => return 0,
                _ => {
                    mark(at(i - 1));
                    state = 1;
                }
            }
        } else if ui_widgets_cb_isupper(ch as i8 as i32) != 0 {
            match state {
                0 => state = 3,
                4 => {
                    range(&mut mark, at(i - 2), ch);
                    state = 0;
                }
                2 | 6 | 7 => return 0,
                _ => {
                    mark(at(i - 1));
                    state = 3;
                }
            }
        } else if ui_widgets_cb_islower(ch as i8 as i32) != 0 {
            match state {
                0 => state = 5,
                6 => {
                    range(&mut mark, at(i - 2), ch);
                    state = 0;
                }
                2 | 4 | 7 => return 0,
                _ => {
                    mark(at(i - 1));
                    state = 5;
                }
            }
        } else {
            match state {
                0 => state = 8,
                1 | 3 | 5 => {
                    if ch == b'-' {
                        state += 1;
                    } else {
                        mark(at(i - 1));
                        state = 8;
                    }
                }
                2 | 4 | 6 => {
                    if ch != b'-' {
                        return 0;
                    }
                    mark(b'-');
                    mark(at(i - 2));
                    state = 0;
                }
                7 => {
                    mark(b'-');
                    state = 0;
                }
                _ => {
                    mark(at(i - 1));
                    state = if ch == b'-' { 7 } else { 8 };
                }
            }
        }
        i += 1;
    }
    let mut n = 0usize;
    for &ch in CHARSET {
        if allowed[ch as usize] != 0 {
            *dst.add(n) = ch;
            n += 1;
        }
    }
    *dst.add(n) = 0;
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_set_valid_chars(this: *mut c_void, chars: *const u8) -> i32 {
    count(F_IB_SET_VALID);
    set_chars((*(this as *mut UiInputbox)).valid_chars.as_mut_ptr(), chars)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_set_invalid_chars(this: *mut c_void, chars: *const u8) -> i32 {
    count(F_IB_SET_INVALID);
    set_chars((*(this as *mut UiInputbox)).invalid_chars.as_mut_ptr(), chars)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_set_text(this: *mut c_void, text: *const u8) -> i32 {
    count(F_IB_SET_TEXT);
    let ib = this as *mut UiInputbox;
    if text.is_null() {
        (*ib).text[0] = 0;
        return 1;
    }
    if c_strlen(text) > (*ib).max_length as u32 as usize {
        return 0;
    }
    c_strcpy_field((*ib).text.as_mut_ptr(), text, 0x100);
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_get_text(this: *mut c_void) -> *mut u8 {
    count(F_IB_GET_TEXT);
    (*(this as *mut UiInputbox)).text.as_mut_ptr()
}
/// 0x5530b0 (slot 7): text that does not fit is drawn from the longest tail that does (measured with font -1).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_draw(this: *mut c_void) {
    count(F_IB_DRAW);
    let ib = this as *mut UiInputbox;
    let e = el(this);
    // Zeroed: the settled read (the tail can start one past the terminator; SETTLE_UNINIT zeroes the C++ buffer).
    let mut buf = [0u8; 0x400];
    let sx = ui_widgets_cb_g_screen_x(this, 0);
    let sy = ui_widgets_cb_g_screen_y(this, 0);
    let clip_w = (*e).w.wrapping_sub((*ib).margin.wrapping_mul(2));
    let clip_h = (*e).h.wrapping_sub((*ib).text_y.wrapping_mul(2));
    if ui_widgets_cb_v_is_disabled(this) {
        return;
    }
    ui_widgets_cb_gr_reset_clip();
    let (c, bm) = if ui_widgets_cb_g_is_hidden(this) {
        ((*ib).colors.add(6), (*ib).bm_disabled)
    } else {
        ((*ib).colors, (*ib).bm_normal)
    };
    let mut avail = clip_w.wrapping_sub((*ib).cursor_w);
    if bm >= 0 {
        ui_widgets_cb_gr_set_color(255, 255, 255, 255);
        let x = ui_widgets_cb_g_screen_x(this, 0);
        let y = ui_widgets_cb_g_screen_y(this, 0);
        ui_widgets_cb_gr_bitmap(bm, x, y);
    } else {
        count(F_G_DRAW_SUNKEN);
        gadget_raised_sunken(this, c, 1, true);
        avail = avail.wrapping_sub(2);
    }
    let len = c_strlen((*ib).text.as_ptr());
    if len >= 0x100 {
        count(E_TEXT_OVERFLOW);
    }
    let len = len.min(0x3fe);
    if (*ib).flags & 1 != 0 {
        for k in 0..len {
            buf[k] = (*ib).password_char;
        }
        buf[len] = 0;
    } else {
        core::ptr::copy((*ib).text.as_ptr(), buf.as_mut_ptr(), len);
        buf[len] = 0;
    }
    let (mut tw, mut th) = (0i32, 0i32);
    ui_widgets_cb_gr_string_size(&mut tw, &mut th, buf.as_ptr(), -1, -1);
    let s: *const u8;
    if tw > avail {
        tw = 0;
        let mut n: isize = 1;
        while tw <= avail {
            ui_widgets_cb_gr_string_size(&mut tw, &mut th, buf.as_ptr().offset(len as isize - n), -1, -1);
            n += 1;
        }
        let off = len as isize - n + 2;
        if off > len as isize {
            count(E_DRAW_TAIL_PAST);
        }
        s = buf.as_ptr().offset(off);
        ui_widgets_cb_gr_string_size(&mut tw, &mut th, s, -1, -1);
    } else {
        s = buf.as_ptr();
    }
    let font = (*ib).font;
    ui_widgets_cb_gr_set_clip(sx.wrapping_add((*ib).margin), sy.wrapping_add((*ib).text_y), clip_w, clip_h);
    match (*ib).v_justify {
        0 => {
            if (*c.add(4)).a != 0 {
                ui_widgets_cb_gr_set_color_ptr(c.add(4));
                ui_widgets_cb_gr_string(1, 1, s, font);
            }
            ui_widgets_cb_gr_set_color_ptr(c.add(3));
            ui_widgets_cb_gr_string(0, 0, s, font);
        }
        2 => {
            let mut y = clip_h.wrapping_sub(ui_widgets_cb_gr_font_height(-1));
            if (*c.add(4)).a != 0 {
                y -= 1;
            }
            if y < 0 {
                y = 0;
            }
            if (*c.add(4)).a != 0 {
                ui_widgets_cb_gr_set_color_ptr(c.add(4));
                ui_widgets_cb_gr_string(1, y + 1, s, font);
            }
            ui_widgets_cb_gr_set_color_ptr(c.add(3));
            ui_widgets_cb_gr_string(0, y, s, font);
        }
        _ => {
            let mut y = clip_h / 2 - (ui_widgets_cb_gr_font_height2(-1).wrapping_add(1)) / 2;
            if y < 0 {
                y = 0;
            }
            if (*c.add(4)).a != 0 {
                ui_widgets_cb_gr_set_color_ptr(c.add(4));
                ui_widgets_cb_gr_string(1, y + 1, s, font);
            }
            ui_widgets_cb_gr_set_color_ptr(c.add(3));
            ui_widgets_cb_gr_string(0, y, s, font);
        }
    }
    if ui_widgets_cb_g_is_hidden(this) || ui_current_gadget != this {
        return;
    }
    ui_widgets_cb_gr_set_clip(sx.wrapping_add((*ib).margin), sy.wrapping_add((*ib).cursor_y), clip_w, (*e).h.wrapping_sub((*ib).cursor_y));
    if (*ib).bm_cursor >= 0 {
        ui_widgets_cb_gr_set_color(255, 255, 255, 255);
        ui_widgets_cb_gr_bitmap((*ib).bm_cursor, tw, 0);
    } else {
        ui_widgets_cb_gr_set_color_ptr((*ib).colors.add(5));
        let mut i = 0;
        while i < (*ib).cursor_w {
            let x = i.wrapping_add(tw) as f32;
            ui_widgets_cb_gr_line(x, 0.0, x, ((*ib).cursor_h.wrapping_sub(1)) as f32);
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ib_is_selectable(this: *mut c_void) -> bool {
    count(F_IB_IS_SELECTABLE);
    ui_widgets_cb_g_is_shown(this) && !ui_widgets_cb_v_is_disabled(this)
}

// ============================================================================================================
// vsdk/ui_container.cpp
// ============================================================================================================

/// 0x5534f0 (slot 5): the children's result is ignored.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_process(this: *mut c_void, key: i32) -> i32 {
    count(F_CT_PROCESS);
    if ui_widgets_cb_g_is_hidden(this) || ui_widgets_cb_v_is_disabled(this) {
        return key;
    }
    ui_widgets_cb_g_process(this, key);
    key
}
/// 0x553530 (slot 0): mask_data is left as it is.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_dtor(this: *mut c_void) {
    count(F_CT_DTOR);
    let c = this as *mut UiContainer;
    if (*c).mask_bm >= 0 {
        ui_widgets_cb_bm_unlock((*c).mask_bm);
        (*c).mask_bm = -1;
    }
    ui_widgets_cb_g_dtor(this);
}
/// 0x553590: the eighth argument is never read; init gets the member `owned` (a never-written byte for a fresh heap
/// container: both sides read the same C++ byte).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, wd: i32, h: i32, id: i32, flags: i32, _allocated: bool) {
    count(F_CT_CREATE);
    let c = this as *mut UiContainer;
    let owned = b((*c).g.owned);
    ui_widgets_cb_g_init(this, window, 1, x, y, wd, h, id, owned);
    (*c).label[0] = 0;
    (*c).flags = flags;
    (*c).font = -1;
    (*c).colors = addr_of_mut!(ui_container_colors) as *mut Color;
}
/// 0x5535f0: appends a tooltip (keeps the others); font is the mask value it answers to.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_set_tooltip(this: *mut c_void, text: *const u8, font: i32, x: i32, y: i32, delay: i32) {
    count(F_CT_SET_TOOLTIP);
    let t = ui_widgets_cb_new_tooltip();
    (*t).owner = el(this);
    c_strcpy_field((*t).text.as_mut_ptr(), text, 0x100);
    (*t).delay = delay;
    (*t).x = x;
    (*t).y = y;
    (*t).font = font;
    (*t).colors = addr_of_mut!(ui_tooltip_colors) as *mut Color;
    let head = tooltips_head(this);
    (*t).next = head;
    (*t).prev = (*head).prev;
    (*(*head).prev).next = t;
    (*head).prev = t;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_set_label(this: *mut c_void, label: *const u8) {
    count(F_CT_SET_LABEL);
    c_strcpy_field((*(this as *mut UiContainer)).label.as_mut_ptr(), label, 0x100);
}
/// 0x5536b0: a missing bitmap is a fatal error (the error loop is the glue's shim).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_load_mask_bitmap(this: *mut c_void, name: *const u8) {
    count(F_CT_LOAD_MASK);
    let bm = ui_widgets_cb_bm_load(name);
    if bm < 0 {
        ui_widgets_cb_mask_load_error(name);
    }
    count(F_CT_SET_MASK);
    set_mask_bitmap(this, bm);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_set_mask_bitmap(this: *mut c_void, bm: i32, _name: *const u8) {
    count(F_CT_SET_MASK);
    set_mask_bitmap(this, bm);
}
/// 0x553710: the size is read and not used; the failure message is formatted and never shown (not reproduced: it
/// writes only the C++'s stack).
unsafe fn set_mask_bitmap(this: *mut c_void, bm: i32) {
    let c = this as *mut UiContainer;
    if bm == (*c).mask_bm {
        return;
    }
    if (*c).mask_bm >= 0 {
        ui_widgets_cb_bm_unlock((*c).mask_bm);
    }
    (*c).mask_bm = bm;
    let (mut wd, mut h) = (0i32, 0i32);
    ui_widgets_cb_bm_get_dimensions(bm, &mut wd, &mut h);
    if ui_widgets_cb_bm_lock((*c).mask_bm, addr_of_mut!((*c).mask_data)) == 0 {
        (*c).mask_bm = -1;
    }
}
/// 0x5537a0 (slot 6): the mask byte under the screen point, -1 outside or without a mask (FIXED_BUILD: an
/// upscaled mask read at the matching point of the real image).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_get_mask_pixel(this: *mut c_void, x: i32, y: i32) -> i32 {
    count(F_CT_GET_MASK_PIXEL);
    let c = this as *mut UiContainer;
    if !(*c).mask_data.is_null() {
        let mut x = x.wrapping_sub(ui_widgets_cb_g_screen_x(this, 0));
        let mut y = y.wrapping_sub(ui_widgets_cb_g_screen_y(this, 0));
        let e = el(this);
        if x >= 0 && y >= 0 && x < (*e).w && y < (*e).h {
            let stride = ui_widgets_cb_bm_real_point((*c).mask_bm, &mut x, &mut y, (*e).w);
            let idx = y.wrapping_mul(stride).wrapping_add(x) as isize;
            return *(*c).mask_data.offset(idx) as i32;
        }
    }
    -1
}
/// 0x553800 (slot 7): with a label an etched frame with a gap for the label; without one, flag 1 a double bevel.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_widgets_ct_draw(this: *mut c_void) {
    count(F_CT_DRAW);
    let c = this as *mut UiContainer;
    let e = el(this);
    ui_widgets_cb_gr_reset_clip();
    let colors = (*c).colors;
    if (*c).label[0] != 0 {
        let (mut text_w, mut text_h) = (0i32, 0i32);
        let sx = ui_widgets_cb_g_screen_x(this, 0) as f32;
        let sy = ui_widgets_cb_g_screen_y(this, 0) as f32;
        ui_widgets_cb_gr_string_size(&mut text_w, &mut text_h, (*c).label.as_ptr(), -1, (*c).font);
        let text_x = (w(sx) + 10.0) as f32;
        let text_y = (w(sy) - w((text_h / 2) as f32) + 1.0) as f32;
        let font = (*c).font;
        if (*colors.add(3)).a != 0 {
            ui_widgets_cb_gr_set_color_ptr(colors.add(3));
            ui_widgets_cb_gr_string(cvtt(w(text_x) + 1.0), cvtt(w(text_y) + 1.0), (*c).label.as_ptr(), font);
        }
        ui_widgets_cb_gr_set_color_ptr(colors.add(2));
        ui_widgets_cb_gr_string(cvtt(w(text_x)), cvtt(w(text_y)), (*c).label.as_ptr(), font);
        let right = (w(sx) + (*e).w as f64 - 1.0) as f32;
        let bottom = (w(sy) + (*e).h as f64 - 1.0) as f32;
        let f = |x: f64| x as f32;
        let (sx_, sy_, r_, b_) = (w(sx), w(sy), w(right), w(bottom));
        let tw = text_w as f64;

        ui_widgets_cb_gr_set_color_ptr(colors);
        ui_widgets_cb_gr_line(f(sx_ + 1.0), f(sy_ + 1.0), f(sx_ + 7.0), f(sy_ + 1.0));
        ui_widgets_cb_gr_line(f(sx_ + 1.0), f(sy_ + 2.0), f(sx_ + 1.0), f(b_ - 1.0));
        ui_widgets_cb_gr_line(f(sx_ + 1.0), bottom, right, bottom);
        ui_widgets_cb_gr_line(right, f(sy_ + 1.0), right, f(b_ - 1.0));
        ui_widgets_cb_gr_line(f(sx_ + 7.0), sy, f(sx_ + 7.0), sy);
        if sx_ + tw + 12.0 <= r_ - 1.0 {
            ui_widgets_cb_gr_line(f(sx_ + tw + 12.0), f(sy_ + 1.0), f(r_ - 1.0), f(sy_ + 1.0));
        }

        ui_widgets_cb_gr_set_color_ptr(colors.add(1));
        ui_widgets_cb_gr_line(sx, sy, f(sx_ + 6.0), sy);
        ui_widgets_cb_gr_line(sx, f(sy_ + 1.0), sx, bottom);
        ui_widgets_cb_gr_line(f(sx_ + 2.0), f(b_ - 1.0), f(r_ - 1.0), f(b_ - 1.0));
        ui_widgets_cb_gr_line(f(r_ - 1.0), f(sy_ + 2.0), f(r_ - 1.0), f(b_ - 2.0));
        if sx_ + tw + 11.0 <= r_ {
            ui_widgets_cb_gr_line(f(sx_ + tw + 11.0), sy, right, sy);
            ui_widgets_cb_gr_line(f(sx_ + tw + 11.0), f(sy_ + 1.0), f(sx_ + tw + 11.0), f(sy_ + 1.0));
        }
    } else if (*c).flags & 1 != 0 {
        count(F_G_DRAW_BEVEL);
        gadget_draw_bevel(this, colors.add(1), colors, 1, 0);
        count(F_G_DRAW_BEVEL);
        gadget_draw_bevel(this, colors, colors.add(1), 1, 1);
    }
    ui_widgets_cb_g_draw(this);
}

} // mod game

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_sizes() {
        assert_eq!(core::mem::size_of::<UiElement>(), 616);
        assert_eq!(core::mem::size_of::<UiInputbox>(), 0x5f8);
    }
    #[test]
    fn range_marks_signed_order() {
        let mut got = [0u8; 256];
        let mut m = |c: u8| got[c as usize] = 1;
        range(&mut m, b'c', b'a');
        assert_eq!(&got[b'a' as usize..=b'c' as usize], &[1, 1, 1]);
        assert_eq!(got[b'd' as usize], 0);
    }
}
