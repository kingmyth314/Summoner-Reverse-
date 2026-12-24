//! Round 7 of the parallel Rust port (2026-12-16): the module ui_gadget, the widgets, part 1, for the 64-bit player
//! build only (src/rust/notes/ui_gadget.md):
//! - the gadget base class `ui_gadget` and the state bitmap (vsdk/unnamed_gadget_0x52bfe0.cpp): 40 functions;
//! - the push button `ui_button` (vsdk/unnamed_ui_button_0x526940.cpp): 17;
//! - the static label `ui_static` (vsdk/unnamed_ui_static_0x527e20.cpp): 7;
//! - the loading progress (vsdk/unnamed_progress_0x503dd0.cpp): 2.
//!
//! The widget glue design (ui_gadget.md): C++ owns every widget object, its vtable and all the UI data; the glue
//! (modern/rust_ui_gadget.cpp) defines each ported member and forwards here (rs_ui_gadget_*). The Rust reads the
//! objects through the `#[repr(C)]` mirrors below (x64 layout; the C++ header engine/rust/ui_gadget_rust.h asserts the
//! same offsets). Every **virtual** call goes back through a C++ shim (`ui_gadget_cb_v_*`), also on `this`, because the
//! object may be a derived widget (a checkbox, a list box, a container); only qualified calls (`ui_gadget::draw()` in
//! `ui_static::draw`, `ui_gadget::get_mask_pixel` in `hit_test`, `ui_gadget::dtor` in the derived `dtor`s) and the
//! self-calls of the two final classes (`ui_button`, `ui_static`: clang devirtualises them) are direct Rust calls.
//! Everything else in C++ (ui_element's members, which are ui_widgets', the window, the 2D calls through the
//! widescreen wrappers of experimental/ui_shift.h, the timers, the mouse, the sounds) goes through the shims too.
//!
//! No floats except draw_arrow's int-to-float line coordinates (exact for screen coordinates). Integer arithmetic
//! wraps as the C++'s does (release profile; no overflow checks). Indexes keep the C++'s raw pointer arithmetic
//! (`set_hotkey`'s slot, the colour sets, strcpy without a bound): no panic, the same out-of-range access. Integer
//! division by zero in draw_arrow (a button whose inner width or height is 0) ends the game in both (the C++'s divide
//! fault, the Rust's panic -> abort).

#![allow(dead_code, unused_imports)]
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of_mut, null_mut};

// ---- The counters (the order of the C++ header's enum) ----------------------------------------------------------
pub const UG_UNLINK: usize = 0;
pub const UG_INIT: usize = 1;
pub const UG_IDENTITY: usize = 2;
pub const UG_FIND_UP: usize = 3;
pub const UG_FIND_DOWN: usize = 4;
pub const UG_FIND_LEFT: usize = 5;
pub const UG_FIND_RIGHT: usize = 6;
pub const UG_SEND_EVENT: usize = 7;
pub const UG_PROCESS: usize = 8;
pub const UG_DTOR: usize = 9;
pub const UG_SCREEN_X: usize = 10;
pub const UG_SCREEN_Y: usize = 11;
pub const UG_IS_OWNED: usize = 12;
pub const UG_IS_HIDDEN: usize = 13;
pub const UG_IS_SHOWN: usize = 14;
pub const UG_IS_DISABLED: usize = 15;
pub const UG_SET_PARENT: usize = 16;
pub const UG_GET_WINDOW: usize = 17;
pub const UG_FIRST_CHILD: usize = 18;
pub const UG_NEXT_SIBLING: usize = 19;
pub const UG_SET_FOCUS: usize = 20;
pub const UG_CLEAR_FOCUS: usize = 21;
pub const UG_IS_SELECTED: usize = 22;
pub const UG_IS_MOUSE_OVER: usize = 23;
pub const UG_GET_TYPE: usize = 24;
pub const UG_SET_HOTKEY: usize = 25;
pub const UG_CLEAR_HOTKEYS: usize = 26;
pub const UG_HAS_HOTKEY: usize = 27;
pub const UG_MASK_PIXEL: usize = 28;
pub const UG_HIT_TEST: usize = 29;
pub const UG_SET_HOTSPOT: usize = 30;
pub const UG_DRAW: usize = 31;
pub const UG_IS_SELECTABLE: usize = 32;
pub const UG_SET_DISABLED: usize = 33;
pub const UG_SET_ENABLED: usize = 34;
pub const UG_CLEAR_WINDOW_REFS: usize = 35;
pub const SB_LINK: usize = 36;
pub const SB_CLEAR: usize = 37;
pub const SB_SET: usize = 38;
pub const SB_DRAW: usize = 39;
pub const BT_FIRE_CLICK: usize = 40;
pub const BT_CAN_ACCEPT_DROP: usize = 41;
pub const BT_PROCESS: usize = 42;
pub const BT_DTOR: usize = 43;
pub const BT_CREATE: usize = 44;
pub const BT_CREATE_IN_PARENT: usize = 45;
pub const BT_SET_TOOLTIP: usize = 46;
pub const BT_SET_TEXT: usize = 47;
pub const BT_WAS_CLICKED: usize = 48;
pub const BT_IS_PRESSED: usize = 49;
pub const BT_GET_FLAGS: usize = 50;
pub const BT_GET_TEXT: usize = 51;
pub const BT_DRAG_ORIGIN: usize = 52;
pub const BT_PRESS: usize = 53;
pub const BT_DRAW_ARROW: usize = 54;
pub const BT_DRAW: usize = 55;
pub const BT_IS_SELECTABLE: usize = 56;
pub const ST_DTOR: usize = 57;
pub const ST_PROCESS: usize = 58;
pub const ST_CREATE: usize = 59;
pub const ST_SET_TOOLTIP: usize = 60;
pub const ST_SET_TEXT: usize = 61;
pub const ST_GET_TEXT: usize = 62;
pub const ST_DRAW: usize = 63;
pub const PR_SET_CALLBACK: usize = 64;
pub const PR_UPDATE: usize = 65;
pub const C_COUNT: usize = 66;

rs_counters!(rs_ui_gadget_counters, UiGadgetCounters, C_COUNT);

// ---- The layouts (x64; engine/rust/ui_gadget_rust.h asserts the same numbers) ----------------------------------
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

#[repr(C)]
pub struct UiStateBitmap {
    pub state: i32,
    pub bm: i32,
    pub unk08: [u8; 0x0c],
    pub next: *mut UiStateBitmap,
}

#[repr(C)]
pub struct UiButton {
    pub g: UiGadget,
    pub flags: i32,
    pub state: i32,
    pub text: [u8; 0x100],
    pub repeat_timer: i32,
    pub press_timer: i32,
    pub press_x: i32,
    pub press_y: i32,
    pub font: i32,
    pub colors: *mut Color,
    pub state_normal: UiStateBitmap,
    pub state_highlighted: UiStateBitmap,
    pub state_pressed: UiStateBitmap,
    pub state_disabled: UiStateBitmap,
    pub state_drag: UiStateBitmap,
    pub drag_type: i32,
    pub drop_types: i32,
    pub count: i32,
    pub capacity: i32,
    pub drag_amount: i32,
    pub unk420: i32,
    pub drag_data: *mut UiButton,
}

#[repr(C)]
pub struct UiStatic {
    pub g: UiGadget,
    pub text: [u8; 0x100],
    pub bm_w: i32,
    pub bm_h: i32,
    pub bm_u: i32,
    pub bm_v: i32,
    pub font: i32,
    pub colors: *mut Color,
    pub state_normal: UiStateBitmap,
    pub state_disabled: UiStateBitmap,
    pub h_justify: i32,
    pub v_justify: i32,
    pub text_x: i32,
    pub text_y: i32,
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
off!(UiTooltip, owner, 16);
off!(UiTooltip, text, 24);
off!(UiTooltip, delay, 280);
off!(UiTooltip, colors, 288);
off!(UiTooltip, x, 296);
off!(UiTooltip, y, 300);
off!(UiTooltip, font, 304);
const _: () = assert!(core::mem::size_of::<UiGadget>() == 688);
off!(UiGadget, owned, 616);
off!(UiGadget, hotkeys, 620);
off!(UiGadget, gadget_type, 628);
off!(UiGadget, hotspot, 632);
off!(UiGadget, window, 640);
off!(UiGadget, window_prev, 648);
off!(UiGadget, window_next, 656);
off!(UiGadget, parent, 664);
off!(UiGadget, first_child, 672);
off!(UiGadget, next_sibling, 680);
const _: () = assert!(core::mem::size_of::<UiWindow>() == 1384);
off!(UiWindow, gadgets, 624);
off!(UiWindow, first_gadget, 1312);
off!(UiWindow, mouse_over, 1320);
off!(UiWindow, selected, 1328);
const _: () = assert!(core::mem::size_of::<UiStateBitmap>() == 32);
off!(UiStateBitmap, bm, 4);
off!(UiStateBitmap, next, 24);
const _: () = assert!(core::mem::size_of::<UiButton>() == 1176);
off!(UiButton, flags, 688);
off!(UiButton, state, 692);
off!(UiButton, text, 696);
off!(UiButton, repeat_timer, 952);
off!(UiButton, press_timer, 956);
off!(UiButton, press_x, 960);
off!(UiButton, font, 968);
off!(UiButton, colors, 976);
off!(UiButton, state_normal, 984);
off!(UiButton, state_highlighted, 1016);
off!(UiButton, state_pressed, 1048);
off!(UiButton, state_disabled, 1080);
off!(UiButton, state_drag, 1112);
off!(UiButton, drag_type, 1144);
off!(UiButton, capacity, 1156);
off!(UiButton, drag_amount, 1160);
off!(UiButton, unk420, 1164);
off!(UiButton, drag_data, 1168);
const _: () = assert!(core::mem::size_of::<UiStatic>() == 1056);
off!(UiStatic, text, 688);
off!(UiStatic, bm_w, 944);
off!(UiStatic, bm_v, 956);
off!(UiStatic, font, 960);
off!(UiStatic, colors, 968);
off!(UiStatic, state_normal, 976);
off!(UiStatic, state_disabled, 1008);
off!(UiStatic, h_justify, 1040);
off!(UiStatic, text_y, 1052);

// ---- Constants ---------------------------------------------------------------------------------------------------
const UI_USE_ID: i32 = -99999;
const UI_TYPE_CONTAINER: i32 = 1;
const UI_TYPE_BUTTON: i32 = 2;
const UI_TYPE_STATIC: i32 = 3;
const UI_TYPE_INPUTBOX: i32 = 6;
const BF_FLAT: i32 = 0x001;
const BF_REPEATS: i32 = 0x002;
const BF_NO_BEVEL: i32 = 0x004;
const BF_BITMAP_FACE: i32 = 0x008;
const BF_DRAGGABLE: i32 = 0x010;
const BF_LATCHED: i32 = 0x020;
const BF_ARROWS: i32 = 0x040 | 0x080 | 0x100 | 0x200;
const BF_RIGHT_CLICK: i32 = 0x400;
const KEY_ESC: i32 = 0x01;
const KEY_ENTER: i32 = 0x1c;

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
    // The UI manager's globals (vsdk/unnamed_ui_manager_0x52f570.cpp) and window.cpp's search result.
    static mut ui_current_gadget: *mut UiGadget;
    static mut ui_drag_gadget: *mut UiButton;
    static mut ui_drop_target: *mut UiGadget;
    static mut ui_drag_dropped: bool;
    static ui_mouse_x: i32;
    static ui_mouse_y: i32;
    static ui_left_pressed: bool;
    static ui_right_pressed: bool;
    static ui_left_released: bool;
    static ui_right_released: bool;
    static ui_left_double_clicked: bool;
    static ui_right_double_clicked: bool;
    static mut ui_nav_best_gadget: *mut UiGadget;
    static mut ui_nav_best_distance: i32;
    static mut ui_button_colors: [Color; 15];
    static mut ui_static_colors: [Color; 6];
    static mut ui_tooltip_colors: [Color; 3];
    // The progress unit's own data.
    static mut progress_next_time: i32;
    static mut progress_step_count: i32;
    static mut progress_abortable: bool;
    static mut progress_aborted: bool;
    static mut progress_callback: *const c_void;
    static mut progress_current: i32;
    static mut progress_update_count: i32;
    static mut progress_last_draw: i32;
}

extern "C" {
    // Virtual calls (the object's own vtable decides: C++, or ui_widgets' or this module's forwarder).
    fn ui_gadget_cb_v_process(g: *mut UiGadget, key: i32) -> i32;
    fn ui_gadget_cb_v_send_event(e: *mut UiElement, event: i32, value: i32) -> bool;
    fn ui_gadget_cb_v_draw(g: *mut UiGadget);
    fn ui_gadget_cb_v_is_selectable(g: *mut UiGadget) -> bool;
    fn ui_gadget_cb_v_is_disabled(e: *mut UiElement) -> bool;
    fn ui_gadget_cb_v_get_mask_pixel(g: *mut UiGadget, x: i32, y: i32) -> i32;
    // ui_element's members (qualified, non-virtual calls; ui_widgets' unit).
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_init")] fn ui_gadget_cb_element_init(e: *mut UiElement, kind: i32, x: i32, y: i32, w: i32, h: i32, id: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_dtor")] fn ui_gadget_cb_element_dtor(e: *mut UiElement);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_is_hidden")] fn ui_gadget_cb_element_is_hidden(e: *mut UiElement) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_is_shown")] fn ui_gadget_cb_element_is_shown(e: *mut UiElement) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_is_disabled")] fn ui_gadget_cb_element_is_disabled(e: *mut UiElement) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_set_disabled")] fn ui_gadget_cb_element_set_disabled(e: *mut UiElement, disabled: bool);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_el_set_enabled")] fn ui_gadget_cb_element_set_enabled(e: *mut UiElement, enabled: bool);
    // The window (window.cpp, C++ until round 8).
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_window_is_hidden")] fn ui_gadget_cb_window_is_hidden(w: *mut UiElement) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_window_get_mask_pixel")] fn ui_gadget_cb_window_get_mask_pixel(w: *mut UiElement, x: i32, y: i32) -> i32;
    // ui_gadget's members in the slider unit (ui_widgets').
    fn ui_gadget_cb_fill_inset(g: *mut UiGadget, c: *const Color, inset: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_g_draw_raised")] fn ui_gadget_cb_draw_raised(g: *mut UiGadget, colors: *mut Color, width: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_g_draw_sunken")] fn ui_gadget_cb_draw_sunken(g: *mut UiGadget, colors: *mut Color, width: i32);
    // 2D (through experimental/ui_shift.h's wrappers where the units use them).
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_reset_clip")] fn ui_gadget_cb_gr_reset_clip();
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "_ZN2gr11ui_set_clipEiiii")] fn ui_gadget_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_set_color")] fn ui_gadget_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_set_color_ptr")] fn ui_gadget_cb_gr_set_color_ptr(c: *mut Color);
    fn ui_gadget_cb_gr_bitmap(bm: i32, x: i32, y: i32);
    fn ui_gadget_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32);
    fn ui_gadget_cb_gr_rect(x: i32, y: i32, w: i32, h: i32);
    fn ui_gadget_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_get_string_size")] fn ui_gadget_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_get_font_height")] fn ui_gadget_cb_gr_get_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_gr2d_get_font_height2")] fn ui_gadget_cb_gr_get_font_height2(font: i32) -> i32;
    // OS, sound, memory.
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_input_os_mouse_is_down")] fn ui_gadget_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_mem_time_rt_SetTimeout")] fn ui_gadget_cb_timer_set(t: *mut i32, ms: i32);
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_mem_time_rt_elapsed")] fn ui_gadget_cb_timer_elapsed(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_ui_widgets_play_sound")] fn ui_gadget_cb_play_sound(index: i32);
    fn ui_gadget_cb_new_tooltip() -> *mut UiTooltip;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_mem_time_timer_get")] fn ui_gadget_cb_timer_get(scale: i32) -> i32;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_input_os_key_queue_not_empty")] fn ui_gadget_cb_key_queue_not_empty() -> i32;
    #[cfg_attr(feature = "retired_ui_gadget", link_name = "rs_input_os_key_inkey")] fn ui_gadget_cb_key_inkey() -> i32;
}

#[inline(always)]
unsafe fn el(g: *mut UiGadget) -> *mut UiElement {
    g as *mut UiElement
}
#[inline(always)]
unsafe fn win(g: *mut UiGadget) -> *mut UiWindow {
    (*g).window as *mut UiWindow
}
unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn strcpy(d: *mut u8, s: *const u8) {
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

// ================================ ui_gadget (vsdk/unnamed_gadget_0x52bfe0.cpp) ================================

/// 0x52bfe0: out of the parent's child chain, or the window's top-level chain.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_unlink(g: *mut UiGadget) {
    count(UG_UNLINK);
    unlink(g)
}
unsafe fn unlink(g: *mut UiGadget) {
    let mut link: *mut *mut UiGadget = if !(*g).parent.is_null() {
        addr_of_mut!((*(*g).parent).first_child)
    } else {
        addr_of_mut!((*win(g)).first_gadget)
    };
    loop {
        let x = *link;
        if x.is_null() {
            return;
        }
        if x == g {
            let next = (*g).next_sibling;
            (*g).parent = null_mut();
            *link = next;
            (*g).next_sibling = null_mut();
            return;
        }
        link = addr_of_mut!((*x).next_sibling);
    }
}

/// 0x52c040
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_init(g: *mut UiGadget, window: *mut UiElement, ty: i32, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool) {
    count(UG_INIT);
    init(g, window, ty, x, y, w, h, id, owned)
}
unsafe fn init(g: *mut UiGadget, window: *mut UiElement, ty: i32, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool) {
    ui_gadget_cb_element_init(el(g), 0, x, y, w, h, id);
    (*g).window = window;
    (*g).first_child = null_mut();
    let wn = window as *mut UiWindow;
    let last = (*wn).gadgets.window_prev;
    (*g).window_next = addr_of_mut!((*wn).gadgets);
    (*g).window_prev = last;
    (*last).window_next = g;
    (*wn).gadgets.window_prev = g;
    (*g).next_sibling = null_mut();
    (*g).parent = null_mut();
    set_parent(g, null_mut());
    (*g).owned = owned as u8;
    (*g).gadget_type = ty;
    clear_hotkeys(g);
    (*g).hotspot = 0;
}

/// 0x52c0e0 (no caller)
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_identity(_g: *mut UiGadget, x: i32) -> i32 {
    count(UG_IDENTITY);
    x
}

/// The four keyboard-navigation searches (0x52c0f0 up, 0x52c180 down, 0x52c210 left, 0x52c2a0 right).
#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}
unsafe fn find_nearest(g: *mut UiGadget, x: i32, y: i32, d: Dir) {
    let mut miss = 0;
    if ui_gadget_cb_v_is_selectable(g) {
        let gx = get_screen_x(g, 0);
        let gy = get_screen_y(g, 0);
        let (w, h) = ((*g).e.w, (*g).e.h);
        let dist;
        match d {
            Dir::Up | Dir::Down => {
                if gx > x {
                    miss = gx - x;
                } else if gx + w <= x {
                    miss = x - w - gx + 1;
                }
                dist = if let Dir::Up = d { y - h - gy } else { gy - y };
            }
            Dir::Left | Dir::Right => {
                if gy > y {
                    miss = gy - y;
                } else if gy + h <= y {
                    miss = y - h - gy + 1;
                }
                dist = if let Dir::Left = d { x - w - gx } else { gx - x };
            }
        }
        if dist >= miss && dist + miss < ui_nav_best_distance {
            ui_nav_best_distance = dist + miss;
            ui_nav_best_gadget = g;
        }
    }
    if !(*g).first_child.is_null() {
        find_nearest((*g).first_child, x, y, d);
    }
    if !(*g).next_sibling.is_null() {
        find_nearest((*g).next_sibling, x, y, d);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_find_nearest_up(g: *mut UiGadget, x: i32, y: i32) {
    count(UG_FIND_UP);
    find_nearest(g, x, y, Dir::Up)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_find_nearest_down(g: *mut UiGadget, x: i32, y: i32) {
    count(UG_FIND_DOWN);
    find_nearest(g, x, y, Dir::Down)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_find_nearest_left(g: *mut UiGadget, x: i32, y: i32) {
    count(UG_FIND_LEFT);
    find_nearest(g, x, y, Dir::Left)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_find_nearest_right(g: *mut UiGadget, x: i32, y: i32) {
    count(UG_FIND_RIGHT);
    find_nearest(g, x, y, Dir::Right)
}

/// 0x52c330 slot 1: the callback first; unhandled events go to the parent, else to the window. The x64 build is
/// PLAIN_SOURCE: a handled event returns true (D21001).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_send_event(g: *mut UiGadget, event: i32, value: i32) -> bool {
    count(UG_SEND_EVENT);
    send_event(g, event, value)
}
unsafe fn send_event(g: *mut UiGadget, event: i32, mut value: i32) -> bool {
    if value == UI_USE_ID {
        value = (*g).e.id;
    }
    let handled = match (*g).e.callback {
        Some(cb) => cb(event, value),
        None => false,
    };
    if !handled {
        if !(*g).parent.is_null() {
            return ui_gadget_cb_v_send_event(el((*g).parent), event, value);
        }
        return ui_gadget_cb_v_send_event((*g).window, event, value);
    }
    true
}

/// 0x52c390 slot 5: each child gets the previous child's result (D10700).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_process(g: *mut UiGadget, mut key: i32) -> i32 {
    count(UG_PROCESS);
    if !is_hidden(g) {
        let mut c = (*g).first_child;
        if !c.is_null() {
            while !c.is_null() {
                key = ui_gadget_cb_v_process(c, key);
                c = (*c).next_sibling;
            }
            return key;
        }
    }
    key
}

/// 0x52c3d0 slot 0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_dtor(g: *mut UiGadget) {
    count(UG_DTOR);
    gadget_dtor(g)
}
unsafe fn gadget_dtor(g: *mut UiGadget) {
    if ui_current_gadget == g {
        ui_current_gadget = null_mut();
    }
    (*g).window = null_mut();
    ui_gadget_cb_element_dtor(el(g));
}

/// 0x52c420 / 0x52c460
unsafe fn get_screen_x(g: *mut UiGadget, offset: i32) -> i32 {
    if !(*g).parent.is_null() {
        return get_screen_x((*g).parent, 0) + (*g).e.x + offset;
    }
    (*(*g).window).x + (*g).e.x + offset
}
unsafe fn get_screen_y(g: *mut UiGadget, offset: i32) -> i32 {
    if !(*g).parent.is_null() {
        return get_screen_y((*g).parent, 0) + (*g).e.y + offset;
    }
    (*(*g).window).y + (*g).e.y + offset
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_screen_x(g: *mut UiGadget, offset: i32) -> i32 {
    count(UG_SCREEN_X);
    get_screen_x(g, offset)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_screen_y(g: *mut UiGadget, offset: i32) -> i32 {
    count(UG_SCREEN_Y);
    get_screen_y(g, offset)
}

/// 0x52c4a0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_owned(g: *mut UiGadget) -> bool {
    count(UG_IS_OWNED);
    (*g).owned != 0
}

/// 0x52c4b0 (non-virtual)
unsafe fn is_hidden(g: *mut UiGadget) -> bool {
    if (*g).window.is_null() {
        return true;
    }
    if ui_gadget_cb_window_is_hidden((*g).window) {
        return true;
    }
    if !(*g).parent.is_null() && is_hidden((*g).parent) {
        return true;
    }
    ui_gadget_cb_element_is_hidden(el(g))
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_hidden(g: *mut UiGadget) -> bool {
    count(UG_IS_HIDDEN);
    is_hidden(g)
}

/// 0x52c4f0 (the parent tested with is_hidden)
unsafe fn is_shown(g: *mut UiGadget) -> bool {
    if (*g).window.is_null() {
        return false;
    }
    if ui_gadget_cb_window_is_hidden((*g).window) {
        return false;
    }
    if !(*g).parent.is_null() && is_hidden((*g).parent) {
        return false;
    }
    ui_gadget_cb_element_is_shown(el(g))
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_shown(g: *mut UiGadget) -> bool {
    count(UG_IS_SHOWN);
    is_shown(g)
}

/// 0x52c530 slot 4 (the body; a call on a gadget whose class may override it goes through the vtable shim).
unsafe fn is_disabled(g: *mut UiGadget) -> bool {
    if (*g).window.is_null() {
        return true;
    }
    if ui_gadget_cb_v_is_disabled((*g).window) {
        return true;
    }
    if !(*g).parent.is_null() && ui_gadget_cb_v_is_disabled(el((*g).parent)) {
        return true;
    }
    ui_gadget_cb_element_is_disabled(el(g))
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_disabled(g: *mut UiGadget) -> bool {
    count(UG_IS_DISABLED);
    is_disabled(g)
}

/// 0x52c570
unsafe fn set_parent(g: *mut UiGadget, parent: *mut UiGadget) {
    unlink(g);
    (*g).parent = parent;
    if !parent.is_null() {
        (*g).next_sibling = (*parent).first_child;
        (*parent).first_child = g;
    } else {
        let w = win(g);
        (*g).next_sibling = (*w).first_gadget;
        (*w).first_gadget = g;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_parent(g: *mut UiGadget, parent: *mut UiGadget) {
    count(UG_SET_PARENT);
    set_parent(g, parent)
}

/// 0x52c5c0 / 0x52c5e0 / 0x52c5f0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_window(g: *mut UiGadget) -> *mut UiElement {
    count(UG_GET_WINDOW);
    (*g).window
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_first_child(g: *mut UiGadget) -> *mut UiGadget {
    count(UG_FIRST_CHILD);
    (*g).first_child
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_next_sibling(g: *mut UiGadget) -> *mut UiGadget {
    count(UG_NEXT_SIBLING);
    (*g).next_sibling
}

/// 0x52c600: event 4 to the old focus, event 3 to this.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_focus(g: *mut UiGadget) {
    count(UG_SET_FOCUS);
    if !ui_current_gadget.is_null() {
        ui_gadget_cb_v_send_event(el(ui_current_gadget), 4, UI_USE_ID);
    }
    ui_current_gadget = g;
    ui_gadget_cb_v_send_event(el(g), 3, UI_USE_ID);
}

/// 0x52c630
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_clear_focus(g: *mut UiGadget) {
    count(UG_CLEAR_FOCUS);
    if ui_current_gadget == g && !ui_current_gadget.is_null() {
        ui_current_gadget = null_mut();
        ui_gadget_cb_v_send_event(el(g), 4, UI_USE_ID);
    }
}

/// 0x52c660 / 0x52c670
unsafe fn is_selected(g: *mut UiGadget) -> bool {
    (*win(g)).selected == g
}
unsafe fn is_mouse_over(g: *mut UiGadget) -> bool {
    (*win(g)).mouse_over == g
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_selected(g: *mut UiGadget) -> bool {
    count(UG_IS_SELECTED);
    is_selected(g)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_mouse_over(g: *mut UiGadget) -> bool {
    count(UG_IS_MOUSE_OVER);
    is_mouse_over(g)
}

/// 0x52c680
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_type(g: *mut UiGadget) -> i32 {
    count(UG_GET_TYPE);
    (*g).gadget_type
}

/// 0x52c690: no check of the slot (the C++'s raw index).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_hotkey(g: *mut UiGadget, key: i32, slot: i32) {
    count(UG_SET_HOTKEY);
    *(addr_of_mut!((*g).hotkeys) as *mut i32).offset(slot as isize) = key;
}

/// 0x52c6b0
unsafe fn clear_hotkeys(g: *mut UiGadget) {
    (*g).hotkeys[0] = -1;
    (*g).hotkeys[1] = -1;
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_clear_hotkeys(g: *mut UiGadget) {
    count(UG_CLEAR_HOTKEYS);
    clear_hotkeys(g)
}

/// 0x52c6c0
unsafe fn has_hotkey(g: *mut UiGadget, key: i32) -> bool {
    key > 0 && (key == (*g).hotkeys[0] || key == (*g).hotkeys[1])
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_has_hotkey(g: *mut UiGadget, key: i32) -> bool {
    count(UG_HAS_HOTKEY);
    has_hotkey(g, key)
}

/// 0x52c6f0 slot 6: the parent's (virtual) mask, else the window's.
unsafe fn get_mask_pixel(g: *mut UiGadget, x: i32, y: i32) -> i32 {
    if !(*g).parent.is_null() {
        return ui_gadget_cb_v_get_mask_pixel((*g).parent, x, y);
    }
    ui_gadget_cb_window_get_mask_pixel((*g).window, x, y)
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_get_mask_pixel(g: *mut UiGadget, x: i32, y: i32) -> i32 {
    count(UG_MASK_PIXEL);
    get_mask_pixel(g, x, y)
}

/// 0x52c730: the last child that reports a hit wins; then the gadget itself.
unsafe fn hit_test(g: *mut UiGadget, x: i32, y: i32) -> *mut UiGadget {
    let mut found: *mut UiGadget = null_mut();
    let mut c = (*g).first_child;
    while !c.is_null() {
        let hit = hit_test(c, x, y);
        if !hit.is_null() {
            found = hit;
        }
        c = (*c).next_sibling;
    }
    if !found.is_null() {
        return found;
    }
    if ui_gadget_cb_v_is_disabled(el(g)) {
        return null_mut();
    }
    let lx = x - get_screen_x(g, 0);
    let ly = y - get_screen_y(g, 0);
    if lx < 0 || ly < 0 || lx >= (*g).e.w || ly >= (*g).e.h {
        return null_mut();
    }
    let mut pixel = ui_gadget_cb_v_get_mask_pixel(g, x, y);
    if (*g).gadget_type == UI_TYPE_CONTAINER {
        if pixel >= 0 {
            return if pixel != 0 { g } else { null_mut() };
        }
        pixel = get_mask_pixel(g, x, y);
    }
    if pixel < 0 || (*g).hotspot == pixel {
        return g;
    }
    null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_hit_test(g: *mut UiGadget, x: i32, y: i32) -> *mut UiGadget {
    count(UG_HIT_TEST);
    hit_test(g, x, y)
}

/// 0x52c800
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_hotspot(g: *mut UiGadget, mut size: i32) {
    count(UG_SET_HOTSPOT);
    if size < 1 {
        size = 0;
    }
    (*g).hotspot = size;
}

/// 0x52c840 slot 7: the children, then event 2 to the gadget itself.
unsafe fn gadget_draw(g: *mut UiGadget) {
    if ui_gadget_cb_v_is_disabled(el(g)) {
        return;
    }
    let mut c = (*g).first_child;
    while !c.is_null() {
        ui_gadget_cb_v_draw(c);
        c = (*c).next_sibling;
    }
    ui_gadget_cb_v_send_event(el(g), 2, UI_USE_ID);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_draw(g: *mut UiGadget) {
    count(UG_DRAW);
    gadget_draw(g)
}

/// 0x52c880 slot 8
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_is_selectable(_g: *mut UiGadget) -> bool {
    count(UG_IS_SELECTABLE);
    false
}

/// 0x52c890 slot 2 / 0x52c8c0 slot 3
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_disabled(g: *mut UiGadget, disabled: bool) {
    count(UG_SET_DISABLED);
    ui_gadget_cb_element_set_disabled(el(g), disabled);
    if ui_gadget_cb_v_is_disabled(el(g)) {
        clear_window_refs(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_set_enabled(g: *mut UiGadget, enabled: bool) {
    count(UG_SET_ENABLED);
    ui_gadget_cb_element_set_enabled(el(g), enabled);
    if ui_gadget_cb_v_is_disabled(el(g)) {
        clear_window_refs(g);
    }
}

/// 0x52c8f0
unsafe fn clear_window_refs(g: *mut UiGadget) {
    if is_mouse_over(g) {
        (*win(g)).mouse_over = null_mut();
    }
    if is_selected(g) {
        (*win(g)).selected = null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_clear_window_refs(g: *mut UiGadget) {
    count(UG_CLEAR_WINDOW_REFS);
    clear_window_refs(g)
}

// ---- ui_state_bitmap ----------------------------------------------------------------------------------------------

/// 0x52c960: splices b (a one-element ring) in after other.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_bitmap_link(b: *mut UiStateBitmap, other: *mut UiStateBitmap) {
    count(SB_LINK);
    let n = (*other).next;
    (*other).next = b;
    (*b).next = n;
}
unsafe fn bitmap_clear(b: *mut UiStateBitmap) {
    (*b).state = 0;
}
/// 0x52c970
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_bitmap_clear(b: *mut UiStateBitmap) {
    count(SB_CLEAR);
    bitmap_clear(b)
}
/// 0x52c980
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_bitmap_set(b: *mut UiStateBitmap, bm: i32) {
    count(SB_SET);
    bitmap_clear(b);
    (*b).state = 1;
    (*b).bm = bm;
}
/// 0x52c9a0: F6204 (state 1, no bitmap: returns with the clip rectangle left set).
unsafe fn bitmap_draw(b: *mut UiStateBitmap, mut x: i32, mut y: i32, w: i32, h: i32, u: i32, v: i32) -> bool {
    if (*b).state != 2 && u >= 0 {
        ui_gadget_cb_gr_set_clip(x + u, y + v, w, h);
        x = -u;
        y = -v;
    }
    if (*b).state == 1 {
        if (*b).bm < 0 {
            return false;
        }
        ui_gadget_cb_gr_set_color(255, 255, 255, 255);
        ui_gadget_cb_gr_bitmap((*b).bm, x, y);
        if u >= 0 {
            ui_gadget_cb_gr_reset_clip();
        }
        return true;
    }
    if u >= 0 {
        ui_gadget_cb_gr_reset_clip();
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_bitmap_draw(b: *mut UiStateBitmap, x: i32, y: i32, w: i32, h: i32, u: i32, v: i32) -> bool {
    count(SB_DRAW);
    bitmap_draw(b, x, y, w, h, u, v)
}

// ================================ ui_button (vsdk/unnamed_ui_button_0x526940.cpp) ================================
// ui_button is final: its self-calls of ui_gadget's virtual methods are static (clang devirtualises them).

#[inline(always)]
unsafe fn bg(b: *mut UiButton) -> *mut UiGadget {
    b as *mut UiGadget
}

/// 0x526940
unsafe fn fire_click(b: *mut UiButton, right: i32) {
    if right == 0 {
        send_event(bg(b), 0xc, UI_USE_ID);
        (*b).state = 6;
    } else {
        send_event(bg(b), 0xd, UI_USE_ID);
        (*b).state = 7;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_fire_click(b: *mut UiButton, right: i32) {
    count(BT_FIRE_CLICK);
    fire_click(b, right)
}

/// 0x526a00
unsafe fn can_accept_drop(b: *mut UiButton) -> bool {
    let d = ui_drag_gadget;
    if !d.is_null() && ((*b).flags & BF_DRAGGABLE) != 0 && ((*b).drop_types & (*d).drag_type) != 0 {
        if (*b).capacity < 0 || (*d).drag_amount + (*b).count <= (*b).capacity {
            return true;
        }
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_can_accept_drop(b: *mut UiButton) -> bool {
    count(BT_CAN_ACCEPT_DROP);
    can_accept_drop(b)
}

/// 0x526a50 slot 5: the click states of the last frame end first; then the state machine runs until a case returns
/// (a state above 9 loops for ever, as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_process(b: *mut UiButton, mut key: i32) -> i32 {
    count(BT_PROCESS);
    let g = bg(b);
    let flags = |b: *mut UiButton| (*b).flags;
    match (*b).state {
        6 => (*b).state = if ui_gadget_cb_mouse_is_down(0) && (flags(b) & BF_REPEATS) != 0 { 2 } else { 0 },
        7 => (*b).state = if ui_gadget_cb_mouse_is_down(1) && (flags(b) & BF_REPEATS) != 0 { 3 } else { 0 },
        8 | 9 => (*b).state = 0,
        _ => {}
    }
    if is_disabled(g) {
        return key;
    }
    if is_hidden(g) {
        if (ui_left_pressed || ((flags(b) & BF_RIGHT_CLICK) != 0 && ui_right_pressed)) && is_mouse_over(g) {
            ui_gadget_cb_play_sound(2);
        }
        if has_hotkey(g, key) {
            ui_gadget_cb_play_sound(2);
        }
        return key;
    }
    loop {
        match (*b).state {
            0 => {
                let cur = ui_current_gadget;
                if ((cur.is_null() || (*cur).gadget_type != UI_TYPE_INPUTBOX) && has_hotkey(g, key))
                    || (is_selected(g) && key == KEY_ENTER)
                {
                    ui_gadget_cb_timer_set(addr_of_mut!((*b).press_timer), 100);
                    (*b).state = 1;
                    key = 0;
                    continue;
                }
                if !is_mouse_over(g) {
                    return key;
                }
                if ui_left_double_clicked {
                    (*b).state = 8;
                    continue;
                }
                if (flags(b) & BF_RIGHT_CLICK) != 0 && ui_right_double_clicked {
                    (*b).state = 9;
                    continue;
                }
                if ui_left_pressed {
                    (*b).press_x = ui_mouse_x;
                    (*b).press_y = ui_mouse_y;
                    if (flags(b) & BF_REPEATS) != 0 {
                        ui_gadget_cb_timer_set(addr_of_mut!((*b).repeat_timer), 450);
                        (*b).state = 6;
                    } else {
                        (*b).state = 2;
                    }
                    continue;
                }
                if (flags(b) & BF_RIGHT_CLICK) != 0 && ui_right_pressed {
                    (*b).press_x = ui_mouse_x;
                    (*b).press_y = ui_mouse_y;
                    if (flags(b) & BF_REPEATS) != 0 {
                        ui_gadget_cb_timer_set(addr_of_mut!((*b).repeat_timer), 450);
                        (*b).state = 7;
                    } else {
                        (*b).state = 3;
                    }
                    continue;
                }
                if !can_accept_drop(b) {
                    return key;
                }
                (*b).state = 5;
            }
            1 => {
                if !ui_gadget_cb_timer_elapsed(addr_of_mut!((*b).press_timer)) {
                    return key;
                }
                (*b).state = 6;
            }
            2 => {
                if is_mouse_over(g) {
                    if ui_left_released {
                        (*b).state = if (flags(b) & BF_REPEATS) != 0 { 0 } else { 6 };
                        continue;
                    }
                    if (flags(b) & BF_REPEATS) == 0 || !ui_gadget_cb_timer_elapsed(addr_of_mut!((*b).repeat_timer)) {
                        return key;
                    }
                    ui_gadget_cb_timer_set(addr_of_mut!((*b).repeat_timer), 150);
                    (*b).state = 6;
                    continue;
                }
                if ui_left_released {
                    (*b).state = 0;
                    continue;
                }
                if (flags(b) & BF_DRAGGABLE) == 0 || (*b).drag_type == 0 {
                    return key;
                }
                if (*b).capacity >= 0 && (*b).count < (*b).drag_amount {
                    return key;
                }
                (*b).state = 4;
                ui_drag_gadget = b;
            }
            3 => {
                if is_mouse_over(g) {
                    if ui_right_released {
                        (*b).state = if (flags(b) & BF_REPEATS) != 0 { 0 } else { 7 };
                        continue;
                    }
                    if (flags(b) & BF_REPEATS) == 0 || !ui_gadget_cb_timer_elapsed(addr_of_mut!((*b).repeat_timer)) {
                        return key;
                    }
                    ui_gadget_cb_timer_set(addr_of_mut!((*b).repeat_timer), 150);
                    (*b).state = 7;
                    continue;
                }
                if !ui_right_released {
                    return key;
                }
                (*b).state = 0;
            }
            4 => {
                if !ui_left_released {
                    return key;
                }
                (*b).state = 0;
            }
            5 => {
                if is_mouse_over(g) {
                    if !ui_left_released {
                        return key;
                    }
                    ui_drop_target = g;
                    if (*b).capacity >= 0 {
                        (*b).count += (*ui_drag_gadget).drag_amount;
                    }
                    send_event(g, 0x11, UI_USE_ID);
                    if (*ui_drag_gadget).capacity >= 0 {
                        (*ui_drag_gadget).count -= (*ui_drag_gadget).drag_amount;
                    }
                    send_event(bg(ui_drag_gadget), 0x10, UI_USE_ID);
                    ui_drag_dropped = true;
                    ui_drag_gadget = null_mut();
                    (*b).state = 0;
                    continue;
                }
                (*b).state = 0;
            }
            6 => {
                fire_click(b, 0);
                return key;
            }
            7 => {
                fire_click(b, 1);
                return key;
            }
            8 => {
                send_event(g, 0xe, UI_USE_ID);
                return key;
            }
            9 => {
                send_event(g, 0xf, UI_USE_ID);
                return key;
            }
            _ => {} // the C++'s switch has no default: the loop goes round again for ever
        }
    }
}

/// 0x526f30 slot 0 (the drag bitmap is not cleared)
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_dtor(b: *mut UiButton) {
    count(BT_DTOR);
    bitmap_clear(addr_of_mut!((*b).state_normal));
    bitmap_clear(addr_of_mut!((*b).state_disabled));
    bitmap_clear(addr_of_mut!((*b).state_highlighted));
    bitmap_clear(addr_of_mut!((*b).state_pressed));
    gadget_dtor(bg(b));
}

unsafe fn button_fields(b: *mut UiButton) {
    (*b).font = -1;
    ui_gadget_cb_timer_set(addr_of_mut!((*b).press_timer), 0);
    (*b).press_x = 0;
    (*b).press_y = 0;
    (*b).colors = addr_of_mut!(ui_button_colors) as *mut Color;
    (*b).drag_type = 0;
    (*b).drop_types = 0;
    (*b).count = 0;
    (*b).capacity = 0;
    (*b).drag_amount = 1;
    (*b).unk420 = 0xff;
    (*b).drag_data = b;
}

/// 0x527050
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_create(b: *mut UiButton, window: *mut UiElement, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool) {
    count(BT_CREATE);
    init(bg(b), window, UI_TYPE_BUTTON, x, y, w, h, id, owned);
    (*b).flags = flags;
    (*b).state = 0;
    (*b).text[0] = 0;
    button_fields(b);
}

/// 0x527100: as create, in the parent's window, always with UI_BUTTON_REPEATS.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_create_in_parent(b: *mut UiButton, parent: *mut UiGadget, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool) {
    count(BT_CREATE_IN_PARENT);
    init(bg(b), (*parent).window, UI_TYPE_BUTTON, x, y, w, h, id, owned);
    (*b).state = 0;
    (*b).text[0] = 0;
    (*b).flags = flags | BF_REPEATS;
    button_fields(b);
    set_parent(bg(b), parent);
}

/// ui_button::set_tooltip 0x5271c0 = ui_static::set_tooltip 0x527fa0: the first tooltip is unlinked (and leaked)
/// before the new one is appended.
unsafe fn set_tooltip(g: *mut UiGadget, text: *const c_char, x: i32, y: i32, delay: i32) {
    let head = addr_of_mut!((*g).e.tooltips);
    let t = (*head).next;
    if t != head {
        let prev = (*t).prev;
        let next = (*t).next;
        (*t).next = null_mut();
        (*t).prev = null_mut();
        (*prev).next = next;
        (*next).prev = prev;
    }
    let t = ui_gadget_cb_new_tooltip();
    (*t).owner = el(g);
    strcpy(addr_of_mut!((*t).text) as *mut u8, text as *const u8);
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
pub unsafe extern "C" fn rs_ui_gadget_button_set_tooltip(b: *mut UiButton, text: *const c_char, x: i32, y: i32, delay: i32) {
    count(BT_SET_TOOLTIP);
    set_tooltip(bg(b), text, x, y, delay)
}

/// 0x5272c0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_set_text(b: *mut UiButton, text: *const c_char) {
    count(BT_SET_TEXT);
    strcpy(addr_of_mut!((*b).text) as *mut u8, text as *const u8);
}

/// 0x5272f0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_was_clicked(b: *mut UiButton) -> bool {
    count(BT_WAS_CLICKED);
    if is_disabled(bg(b)) || is_hidden(bg(b)) {
        return false;
    }
    (*b).state == 6 || (*b).state == 8
}

/// 0x527370
unsafe fn is_pressed(b: *mut UiButton) -> bool {
    let s = (*b).state;
    s == 1 || ((s == 2 || s == 3) && is_mouse_over(bg(b))) || (((*b).flags & BF_REPEATS) != 0 && (s == 6 || s == 7))
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_is_pressed(b: *mut UiButton) -> bool {
    count(BT_IS_PRESSED);
    is_pressed(b)
}

/// 0x5273c0 / 0x5273d0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_get_flags(b: *mut UiButton) -> i32 {
    count(BT_GET_FLAGS);
    (*b).flags
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_get_text(b: *mut UiButton) -> *mut c_char {
    count(BT_GET_TEXT);
    addr_of_mut!((*b).text) as *mut c_char
}

/// 0x5273e0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_get_drag_origin(b: *mut UiButton, x: *mut i32, y: *mut i32) {
    count(BT_DRAG_ORIGIN);
    *x = get_screen_x(bg(b), 0) - (*b).press_x;
    *y = get_screen_y(bg(b), 0) - (*b).press_y;
}

/// 0x527420
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_press(b: *mut UiButton) {
    count(BT_PRESS);
    ui_gadget_cb_timer_set(addr_of_mut!((*b).press_timer), 100);
    (*b).state = 1;
}

/// 0x527440: a triangle of line strokes inside a quarter margin (divisions trap on an inner size of 0).
unsafe fn draw_arrow(b: *mut UiButton) {
    let mut aw = (*b).g.e.w;
    let mut ah = (*b).g.e.h;
    let mx = (aw - 4) / 4 + 2;
    let my = (ah - 4) / 4 + 2;
    let x = get_screen_x(bg(b), 0) + mx;
    let y = get_screen_y(bg(b), 0) + my;
    aw += -1 - 2 * mx;
    ah += -1 - 2 * my;
    let flags = (*b).flags;
    let from_bottom = (flags >> 6) & 1 != 0;
    let from_right = (flags >> 8) & 1 != 0;
    let min = |a: i32, b: i32| if a < b { a } else { b };
    if !from_bottom && (flags >> 7) & 1 == 0 {
        if ah < 0 {
            return;
        }
        let mut u = ah * aw * 2;
        let mut t = 0;
        let mut i = y;
        let mut n = ah + 1;
        while n != 0 {
            let d = min(t / ah, u / ah);
            if from_right {
                ui_gadget_cb_gr_line((x + aw - d) as f32, i as f32, (x + aw) as f32, i as f32);
            } else {
                ui_gadget_cb_gr_line(x as f32, i as f32, (x + d) as f32, i as f32);
            }
            t += 2 * aw;
            u -= 2 * aw;
            i += 1;
            n -= 1;
        }
    } else {
        if aw < 0 {
            return;
        }
        let mut u = ah * aw * 2;
        let mut t = 0;
        let mut i = x;
        let mut n = aw + 1;
        while n != 0 {
            let d = min(t / aw, u / aw);
            if from_bottom {
                ui_gadget_cb_gr_line(i as f32, (y + ah - d) as f32, i as f32, (y + ah) as f32);
            } else {
                ui_gadget_cb_gr_line(i as f32, y as f32, i as f32, (y + d) as f32);
            }
            t += 2 * ah;
            u -= 2 * ah;
            i += 1;
            n -= 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_draw_arrow(b: *mut UiButton) {
    count(BT_DRAW_ARROW);
    draw_arrow(b)
}

/// One of ui_button::draw's four face-and-label copies (they differ only in the colour set, the bitmap and whether
/// is_pressed() also makes the face sunken).
unsafe fn button_face(b: *mut UiButton, c: *mut Color, bmp: *mut UiStateBitmap, pressed_sinks: bool) {
    let g = bg(b);
    let flags = (*b).flags;
    let mut sunken = 0;
    if bitmap_draw(bmp, get_screen_x(g, 0), get_screen_y(g, 0), (*g).e.w, (*g).e.h, -1, -1) {
        if (flags & BF_BITMAP_FACE) != 0 {
            ui_gadget_cb_fill_inset(g, c.add(2), 0);
        }
    } else if (flags & BF_NO_BEVEL) != 0 {
        ui_gadget_cb_fill_inset(g, c.add(2), 0);
    } else if (pressed_sinks && is_pressed(b)) || (flags & BF_LATCHED) != 0 {
        ui_gadget_cb_draw_sunken(g, c, 2);
        sunken = 1;
    } else if (flags & BF_FLAT) != 0 {
        ui_gadget_cb_fill_inset(g, c.add(2), 0);
    } else {
        ui_gadget_cb_draw_raised(g, c, 2);
    }
    let text = addr_of_mut!((*b).text) as *const c_char;
    if strlen(text as *const u8) != 0 {
        let font = (*b).font;
        let (mut tw, mut th) = (0i32, 0i32);
        ui_gadget_cb_gr_get_string_size(&mut tw, &mut th, text, -1, font);
        th = th - ui_gadget_cb_gr_get_font_height(font) + ui_gadget_cb_gr_get_font_height2(font) + 1;
        let w = (*g).e.w;
        let h = (*g).e.h;
        let tx = get_screen_x(g, 0) + sunken + (w / 2 - tw / 2);
        let ty = h / 2 - th / 2 + get_screen_y(g, 0) + sunken;
        if (*c.add(4)).a != 0 {
            ui_gadget_cb_gr_set_color_ptr(c.add(4));
            ui_gadget_cb_gr_string(tx + 1, ty + 1, text, font);
        }
        ui_gadget_cb_gr_set_color_ptr(c.add(3));
        ui_gadget_cb_gr_string(tx, ty, text, font);
    }
}

/// 0x527690 slot 7: a disabled button is not drawn; a hidden one (sic) with the disabled bitmap and colour set 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_draw(b: *mut UiButton) {
    count(BT_DRAW);
    let g = bg(b);
    if is_disabled(g) {
        return;
    }
    ui_gadget_cb_gr_reset_clip();
    let colors = (*b).colors;
    let c;
    if is_hidden(g) {
        c = colors.add(10);
        button_face(b, c, addr_of_mut!((*b).state_disabled), true);
    } else if !is_pressed(b) && b != ui_drag_gadget {
        if (*b).state == 5 || (is_selected(g) && (is_mouse_over(g) || !ui_gadget_cb_mouse_is_down(0))) {
            c = colors.add(5);
            button_face(b, c, addr_of_mut!((*b).state_highlighted), false);
        } else {
            c = colors;
            button_face(b, c, addr_of_mut!((*b).state_normal), false);
        }
    } else {
        c = colors.add(5);
        button_face(b, c, addr_of_mut!((*b).state_pressed), true);
    }
    if ((*b).flags & BF_ARROWS) != 0 {
        ui_gadget_cb_gr_set_color_ptr(c.add(3));
        draw_arrow(b);
    }
}

/// 0x527df0 slot 8
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_button_is_selectable(b: *mut UiButton) -> bool {
    count(BT_IS_SELECTABLE);
    is_shown(bg(b)) && !is_disabled(bg(b))
}

// ================================ ui_static (vsdk/unnamed_ui_static_0x527e20.cpp) ================================
// ui_static is final, as ui_button.

#[inline(always)]
unsafe fn sg(s: *mut UiStatic) -> *mut UiGadget {
    s as *mut UiGadget
}

/// 0x527e20 slot 0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_dtor(s: *mut UiStatic) {
    count(ST_DTOR);
    bitmap_clear(addr_of_mut!((*s).state_normal));
    bitmap_clear(addr_of_mut!((*s).state_disabled));
    gadget_dtor(sg(s));
}

/// 0x527e50 slot 5: event 0x12 on a left press over the label.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_process(s: *mut UiStatic, key: i32) -> i32 {
    count(ST_PROCESS);
    let g = sg(s);
    if !is_disabled(g) && !is_hidden(g) && ui_left_pressed && is_mouse_over(g) {
        send_event(g, 0x12, UI_USE_ID);
    }
    key
}

/// 0x527f10
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_create(s: *mut UiStatic, window: *mut UiElement, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool) {
    count(ST_CREATE);
    init(sg(s), window, UI_TYPE_STATIC, x, y, w, h, id, owned);
    (*s).bm_h = h;
    (*s).text[0] = 0;
    (*s).font = -1;
    (*s).bm_w = w;
    (*s).bm_u = 0;
    (*s).bm_v = 0;
    (*s).h_justify = 0;
    (*s).v_justify = 1;
    (*s).text_x = -1;
    (*s).text_y = -1;
    (*s).colors = addr_of_mut!(ui_static_colors) as *mut Color;
}

/// 0x527fa0
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_set_tooltip(s: *mut UiStatic, text: *const c_char, x: i32, y: i32, delay: i32) {
    count(ST_SET_TOOLTIP);
    set_tooltip(sg(s), text, x, y, delay)
}

/// 0x528060 / 0x528090
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_set_text(s: *mut UiStatic, text: *const c_char) {
    count(ST_SET_TEXT);
    strcpy(addr_of_mut!((*s).text) as *mut u8, text as *const u8);
}
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_get_text(s: *mut UiStatic) -> *mut c_char {
    count(ST_GET_TEXT);
    addr_of_mut!((*s).text) as *mut c_char
}

/// 0x5280e0 slot 7: hidden (sic) draws the disabled bitmap and colour set 1; then the children (ui_gadget::draw).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_static_draw(s: *mut UiStatic) {
    count(ST_DRAW);
    let g = sg(s);
    if is_disabled(g) {
        return;
    }
    let sx = get_screen_x(g, 0);
    let sy = get_screen_y(g, 0);
    let (c, bmp) = if is_hidden(g) {
        ((*s).colors.add(3), addr_of_mut!((*s).state_disabled))
    } else {
        ((*s).colors, addr_of_mut!((*s).state_normal))
    };
    let (w, h) = ((*g).e.w, (*g).e.h);
    if !bitmap_draw(bmp, sx, sy, (*s).bm_w, (*s).bm_h, (*s).bm_u, (*s).bm_v) {
        ui_gadget_cb_gr_set_color_ptr(c);
        ui_gadget_cb_gr_rect(sx, sy, w, h);
    }
    let text = addr_of_mut!((*s).text) as *const c_char;
    if strlen(text as *const u8) != 0 {
        let font = (*s).font;
        let (mut tw, mut th) = (0i32, 0i32);
        ui_gadget_cb_gr_get_string_size(&mut tw, &mut th, text, -1, font);
        th = th - ui_gadget_cb_gr_get_font_height(font) + ui_gadget_cb_gr_get_font_height2(font) + 1;
        let tx = if (*s).text_x >= 0 {
            (*s).text_x + sx
        } else {
            match (*s).h_justify {
                1 => w / 2 - tw / 2 + sx,
                2 => w - tw + sx,
                _ => sx,
            }
        };
        let ty = if (*s).text_y >= 0 {
            (*s).text_y + sy
        } else {
            match (*s).v_justify {
                0 => sy,
                2 => h - th + sy,
                _ => h / 2 - th / 2 + sy,
            }
        };
        if (*c.add(2)).a != 0 {
            ui_gadget_cb_gr_set_color_ptr(c.add(2));
            ui_gadget_cb_gr_string(tx + 1, ty + 1, text, font);
        }
        ui_gadget_cb_gr_set_color_ptr(c.add(1));
        ui_gadget_cb_gr_string(tx, ty, text, font);
    }
    ui_gadget_cb_gr_reset_clip();
    gadget_draw(g);
}

// ================================ the progress callback (vsdk/unnamed_progress_0x503dd0.cpp) ======================

type ProgressCb = unsafe extern "C" fn(i32, i32);

/// 0x503dd0: NULL ends the progress with a final callback (-1, 0); a callback starts it with (0, 0).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_progress_set_callback(callback: *const c_void, num_steps: i32, abortable: bool) -> i32 {
    count(PR_SET_CALLBACK);
    if callback.is_null() {
        progress_current += 1;
        let cb: ProgressCb = core::mem::transmute(progress_callback); // NULL crashes, as the C++'s call does
        cb(-1, 0);
        progress_current -= 1;
        progress_next_time = -1;
        progress_callback = core::ptr::null();
    } else {
        progress_update_count = 0;
        progress_last_draw = 0;
        progress_step_count = num_steps;
        progress_next_time = ui_gadget_cb_timer_get(1000) + 100;
        progress_callback = callback;
        progress_current += 1;
        let cb: ProgressCb = core::mem::transmute(callback);
        cb(0, 0);
        progress_current -= 1;
    }
    progress_aborted = false;
    progress_abortable = abortable;
    progress_update_count
}

/// 0x503e80: not while the callback runs, not before the start, not without a callback.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_gadget_progress_update(flags: i32) -> bool {
    count(PR_UPDATE);
    if progress_current != 0 {
        return false;
    }
    if progress_next_time < 0 {
        return false;
    }
    if progress_callback.is_null() {
        return false;
    }
    progress_update_count += 1;
    let now = ui_gadget_cb_timer_get(1000);
    if now > progress_next_time || (progress_update_count > progress_last_draw + 0x9b && progress_step_count > 0) {
        if progress_abortable {
            while ui_gadget_cb_key_queue_not_empty() != 0 {
                if ui_gadget_cb_key_inkey() == KEY_ESC {
                    progress_aborted = true;
                }
            }
        }
        progress_last_draw = progress_update_count;
        progress_current += 1;
        let cb: ProgressCb = core::mem::transmute(progress_callback);
        cb(progress_update_count, flags);
        progress_current -= 1;
        progress_next_time = now + 100;
    }
    progress_aborted
}

} // mod game
