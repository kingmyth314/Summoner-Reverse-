//! Round 13 of the parallel Rust port (2026-12-21, stage 2): the list box (module `listbox`): the unit
//! vsdk/unnamed_listbox_0x52ca60.cpp (`ui_listbox`, `ui_listbox_entry`, `ui_listbox_text_entry`), as the 64-bit
//! experimental build compiles it (FIXED_BUILD, MODERN_BUILD). Notes: src/rust/notes/listbox.md.
//!
//! The glue design of the widget lanes (src/rust/notes/ui_gadget.md, "The widget glue design"; ui_widgets.md): C++
//! owns every list box and entry object, their vtables and every UI global; this module reads and writes them through
//! `#[repr(C)]` mirrors of the x64 layout (asserted here and in engine/rust/listbox_rust.h). Every call out of the unit
//! goes through the glue's `listbox_cb_*` shims (modern/rust_listbox.cpp): the virtual calls (`is_disabled`,
//! `send_event`, an entry's `set_text`), the gadget base's members, the slider and button members (ui_widgets,
//! ui_gadget), the 2D calls (the widescreen wrappers, as the unit's `experimental/ui_shift.h` makes them), the timer,
//! the keys, `trim_whitespace`, `_stricmp`, `tolower`, and the allocation of entries and scroll bars. Calls between this
//! module's own functions stay in Rust (each export counts its calls).
//!
//! No float arithmetic in the unit. Integer arithmetic is the C++'s 32-bit wrap (release, no overflow checks); a
//! division by zero (a font height of -line_spacing) ends the game on both sides.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments, non_upper_case_globals)]
#![cfg_attr(test, allow(unused_imports, dead_code))]

use core::ffi::c_void;
use core::mem::offset_of;

// ---- The counters (the order is the glue's function table) ---------------------------------------------------------

pub const F_COUNT: usize = 56;
/// Events after the functions: wrap_text laid out more than 20 lines (F6202: the original writes past its two line
/// tables, and so does the Rust, at the same addresses); draw copied a line of 1,024 bytes or more (the original's
/// buffer is 512: past it the original overwrites its stack; the Rust clamps); a snap or page scroll read the ring
/// head's never-written fields (F6210 and the like: both sides read the same C++ memory, so nothing is settled).
pub const E_LINES_OVERRUN: usize = 56;
pub const E_DRAW_LINE_LONG: usize = 57;
pub const E_HEAD_READ: usize = 58;
rs_counters!(rs_listbox_counters, ListboxCounters, 59);

/// The planted faults of the acceptance (`[Debug] RustListboxFault`, set by the glue at the first frame; 0 in normal
/// runs): 1 = a state fault (recalc_content_size spaces the entries one pixel more: every entry below the first moves
/// down a pixel, the load screen's list and the scroll positions change), 2 = a draw fault (draw puts the text shadow
/// at x + 2: only the draws see it).
#[no_mangle]
pub static mut rs_listbox_fault: i32 = 0;

const F_E_WRAP_TEXT: usize = 0;
const F_E_LINE_TOP: usize = 1;
const F_E_LINE_BOTTOM: usize = 2;
const F_E_LINE_AT_Y_WITH_SPACING: usize = 3;
const F_E_LINE_AT_Y: usize = 4;
const F_LAYOUT_ENTRY: usize = 5;
const F_GET_VIEW_WIDTH: usize = 6;
const F_IS_ENTRY_VISIBLE: usize = 7;
const F_GET_VIEW_HEIGHT: usize = 8;
const F_IS_ENTRY_FULLY_VISIBLE: usize = 9;
const F_UPDATE_VSCROLLBAR: usize = 10;
const F_GET_CONTENT_HEIGHT: usize = 11;
const F_UPDATE_HSCROLLBAR: usize = 12;
const F_GET_CONTENT_WIDTH: usize = 13;
const F_RECALC_CONTENT_SIZE: usize = 14;
const F_ENTRY_AT: usize = 15;
const F_ENTRY_ABOVE: usize = 16;
const F_ENTRY_AT_Y: usize = 17;
const F_RELAYOUT_DIRTY: usize = 18;
const F_SYNC_SCROLLBARS: usize = 19;
const F_SCROLL_RIGHT: usize = 20;
const F_SCROLL_LEFT: usize = 21;
const F_SET_HSCROLL: usize = 22;
const F_SCROLL_LINE_DOWN: usize = 23;
const F_SCROLL_LINE_UP: usize = 24;
const F_SET_VSCROLL: usize = 25;
const F_PROCESS: usize = 26;
const F_SELECT_PREV: usize = 27;
const F_SELECT_NEXT: usize = 28;
const F_SELECT_PAGE_UP: usize = 29;
const F_SELECT_PAGE_DOWN: usize = 30;
const F_SELECT_ENTRY: usize = 31;
const F_DTOR: usize = 32;
const F_TE_CTOR: usize = 33;
const F_E_CTOR: usize = 34;
const F_TE_SET_TEXT: usize = 35;
const F_E_LINE_AT_Y_OR_NONE: usize = 36;
const F_E_SET_FONT: usize = 37;
const F_E_SET_TEXT: usize = 38;
const F_CTOR: usize = 39;
const F_CREATE: usize = 40;
const F_GET_SELECTED: usize = 41;
const F_SELECT_BY_DATA: usize = 42;
const F_SELECT_BY_TEXT: usize = 43;
const F_FIND_BY_TEXT: usize = 44;
const F_CLEAR_SELECTION: usize = 45;
const F_ADD_ENTRY: usize = 46;
const F_REMOVE_ENTRY: usize = 47;
const F_CLEAR: usize = 48;
const F_SCROLL_PAGE_UP: usize = 49;
const F_SCROLL_PAGE_DOWN: usize = 50;
const F_SNAP_SCROLL_BOTTOM: usize = 51;
const F_SNAP_SCROLL_TOP: usize = 52;
const F_DRAW: usize = 53;
const F_SET_SORTED: usize = 54;
const F_E_DTOR: usize = 55;

// ui_listbox::flags (vsdk/ui/ui_gadgets.h)
pub const LB_WRAP: i32 = 0x001;
pub const LB_NO_SELECT: i32 = 0x008;
pub const LB_BY_ENTRY: i32 = 0x010;
pub const LB_BY_PIXELS: i32 = 0x020;
pub const LB_SORTED: i32 = 0x040;
pub const LB_ALIGN_BOTTOM: i32 = 0x080;
pub const LB_NO_BACKGROUND: i32 = 0x100;
pub const LB_MOUSEOVER: i32 = 0x200;
pub const LB_PREALLOCATED: i32 = 0x400;
pub const LB_VSCROLLBAR: i32 = 0x002;
pub const LB_HSCROLLBAR: i32 = 0x004;

const UI_TYPE_LISTBOX: i32 = 8;
const UI_USE_ID: i32 = -99999;
const UI_EVENT_LIST_SELECT: i32 = 0x18;
const UI_EVENT_LIST_DBLCLICK: i32 = 0x19;
const KEY_BACKSPACE: i32 = 0x0e;
const KEY_ENTER: i32 = 0x1c;
const KEY_UP: i32 = 0xc8;
const KEY_PAGEUP: i32 = 0xc9;
const KEY_LEFT: i32 = 0xcb;
const KEY_RIGHT: i32 = 0xcd;
const KEY_DOWN: i32 = 0xd0;
const KEY_PAGEDOWN: i32 = 0xd1;
const KEY_SHIFTED: i32 = 0x1000;

// ---- The layout mirrors (x64) ------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// ui_gadget (0x2b0 bytes in the x64 build): only what the unit reads (the element's w and h, the gadget's owned).
#[repr(C)]
pub struct UiGadget {
    pub vptr: *const c_void,
    pub initialized: u8,
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub _el: [u8; 0x268 - 0x20],
    pub owned: u8,
    pub _g: [u8; 0x2b0 - 0x269],
}

/// ui_listbox_entry (0x58).
#[repr(C)]
pub struct Entry {
    pub vptr: *const c_void,
    pub dirty: u8,
    pub next: *mut Entry,
    pub prev: *mut Entry,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub indent: i32,
    pub wrap_indent: i32,
    pub line_spacing: i32,
    pub font: i32,
    pub num_lines: i32,
    pub text: *mut u8,
    pub data: i32,
    pub colors: *mut Color,
}

/// ui_listbox_text_entry (0x158).
#[repr(C)]
pub struct TextEntry {
    pub e: Entry,
    pub buffer: [u8; 0x100],
}

pub type WidthCb = Option<unsafe extern "C" fn(i32, i32) -> i32>;

/// ui_listbox (0x390).
#[repr(C)]
pub struct Listbox {
    pub g: UiGadget,
    pub flags: i32,
    pub typeahead: [u8; 0x20],
    pub typeahead_len: i32,
    pub typeahead_timer: u32,
    pub max_content_w: i32,
    pub max_content_h: i32,
    pub content_width: i32,
    pub content_height: i32,
    pub user_selected: u8,
    pub selected: *mut Entry,
    pub bm_background: i32,
    pub margin: i32,
    pub v_margin: i32,
    pub hscroll: i32,
    pub vscroll: i32,
    pub entry_spacing: i32,
    pub hscroll_step: i32,
    pub entries: Entry,
    pub vscrollbar: *mut c_void,
    pub hscrollbar: *mut c_void,
    pub colors: *mut Color,
    pub wrap_width_cb: WidthCb,
}

/// ui_slider_base's two arrow buttons (x64 offsets; ui_widgets.rs asserts the same).
pub const SL_INC_BUTTON: usize = 0x2e0;
pub const SL_DEC_BUTTON: usize = 0x2e8;

const _: () = {
    assert!(core::mem::size_of::<UiGadget>() == 0x2b0);
    assert!(offset_of!(UiGadget, w) == 24 && offset_of!(UiGadget, h) == 28 && offset_of!(UiGadget, owned) == 0x268);
    assert!(core::mem::size_of::<Entry>() == 0x58 && core::mem::size_of::<TextEntry>() == 0x158);
    assert!(offset_of!(Entry, dirty) == 8 && offset_of!(Entry, next) == 0x10 && offset_of!(Entry, y) == 0x20);
    assert!(offset_of!(Entry, num_lines) == 0x3c && offset_of!(Entry, text) == 0x40 && offset_of!(Entry, colors) == 0x50);
    assert!(core::mem::size_of::<Listbox>() == 0x390);
    assert!(offset_of!(Listbox, flags) == 0x2b0 && offset_of!(Listbox, typeahead_len) == 0x2d4);
    assert!(offset_of!(Listbox, typeahead_timer) == 0x2d8 && offset_of!(Listbox, user_selected) == 0x2ec);
    assert!(offset_of!(Listbox, selected) == 0x2f0 && offset_of!(Listbox, hscroll_step) == 0x310);
    assert!(offset_of!(Listbox, entries) == 0x318 && offset_of!(Listbox, vscrollbar) == 0x370);
    assert!(offset_of!(Listbox, colors) == 0x380 && offset_of!(Listbox, wrap_width_cb) == 0x388);
};

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
use super::*;
use core::ptr::{addr_of_mut, null_mut};

// ---- The C++ data -------------------------------------------------------------------------------------------------

extern "C" {
    static mut ui_listbox_line_starts: [*mut u8; 20];
    static mut ui_listbox_line_lengths: [i32; 20];
    static mut ui_listbox_colors: [Color; 8];
    static mut ui_listbox_entry_colors: [Color; 6];
    static mut ui_left_pressed: u8;
    static mut ui_left_double_clicked: u8;
    static mut ui_mouse_x: i32;
    static mut ui_mouse_y: i32;
    static mut ui_mouse_wheel: i32;
    static mut ui_current_gadget: *mut c_void;
}

// ---- The shims (modern/rust_listbox.cpp) -----------------------------------------------------------------------------

extern "C" {
    // virtual calls (the object's vtable decides)
    fn listbox_cb_v_is_disabled(g: *mut c_void) -> bool;
    fn listbox_cb_v_send_event(g: *mut c_void, event: i32, value: i32) -> bool;
    fn listbox_cb_v_set_text(e: *mut Entry, s: *const u8);
    // the gadget base's members (qualified: ui_gadget::...), and the element's set_hidden / set_visible
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_is_hidden")] fn listbox_cb_g_is_hidden(g: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_is_mouse_over")] fn listbox_cb_g_is_mouse_over(g: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_has_hotkey")] fn listbox_cb_g_has_hotkey(g: *mut c_void, key: i32) -> bool;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_set_focus")] fn listbox_cb_g_set_focus(g: *mut c_void);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_get_screen_x")] fn listbox_cb_g_screen_x(g: *mut c_void, off: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_get_screen_y")] fn listbox_cb_g_screen_y(g: *mut c_void, off: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_init")] fn listbox_cb_g_init(g: *mut c_void, window: *mut c_void, ty: i32, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_process")] fn listbox_cb_g_process(g: *mut c_void, key: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_draw")] fn listbox_cb_g_draw(g: *mut c_void);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_dtor")] fn listbox_cb_g_dtor(g: *mut c_void);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_g_draw_sunken")] fn listbox_cb_g_draw_sunken(g: *mut c_void, colors: *mut Color, width: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_el_set_hidden")] fn listbox_cb_el_set_hidden(e: *mut c_void, hide: bool);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_el_set_visible")] fn listbox_cb_el_set_visible(e: *mut c_void, show: bool);
    // the scroll bars and their buttons
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_sl_set_range")] fn listbox_cb_sl_set_range(s: *mut c_void, content: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_sl_set_pos")] fn listbox_cb_sl_set_pos(s: *mut c_void, pos: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_sl_get_pos")] fn listbox_cb_sl_get_pos(s: *mut c_void) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_new_ui_slider")] fn listbox_cb_sl_new() -> *mut c_void;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_sl_create_scrollbar")] fn listbox_cb_sl_create_scrollbar(s: *mut c_void, lb: *mut c_void, horizontal: bool, marker: i32, id: i32, flags: i32, owned: bool);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_gadget_button_was_clicked")] fn listbox_cb_btn_was_clicked(b: *mut c_void) -> bool;
    // the entries (new / delete as the unit's types)
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_new_ui_listbox_entry")] fn listbox_cb_new_entry(preallocated: bool) -> *mut Entry;
    fn listbox_cb_delete_entry(e: *mut Entry, preallocated: bool);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_delete_ui_listbox_entry")] fn listbox_cb_delete_base(e: *mut Entry);
    // sound, timer, keys, strings
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_ui_widgets_play_sound")] fn listbox_cb_play_sound(index: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_mem_time_rt_SetTimeout")] fn listbox_cb_timer_set(t: *mut u32, ms: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_mem_time_rt_GetElapsedTime")] fn listbox_cb_timer_elapsed_ms(t: *mut u32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_input_os_key_to_ascii")] fn listbox_cb_key_to_ascii(key: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "tolower")] fn listbox_cb_tolower(c: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_parse_strings_trim_whitespace")] fn listbox_cb_trim_whitespace(dest: *mut u8, src: *const u8, max: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "_stricmp")] fn listbox_cb_stricmp(a: *const u8, b: *const u8) -> i32;
    // 2D (the widescreen wrappers under FIXED_BUILD; the modes are read on the C++ side)
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_get_font_height")] fn listbox_cb_gr_font_height(font: i32) -> i32;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_font_fit_string")] fn listbox_cb_gr_fit_string(split: *mut i32, s: *mut u8, max_w: i32, font: i32) -> *mut u8;
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_get_string_size")] fn listbox_cb_gr_string_size(w: *mut i32, h: *mut i32, s: *const u8, len: i32, font: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_reset_clip")] fn listbox_cb_gr_reset_clip();
    #[cfg_attr(feature = "retired_listbox", link_name = "_ZN2gr11ui_set_clipEiiii")] fn listbox_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_set_color")] fn listbox_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_listbox", link_name = "rs_gr2d_set_color_ptr")] fn listbox_cb_gr_set_color_ptr(c: *mut Color);
    fn listbox_cb_gr_bitmap(bm: i32, x: i32, y: i32);
    fn listbox_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32);
}

#[inline(always)]
unsafe fn lb(p: *mut c_void) -> *mut Listbox {
    p as *mut Listbox
}
#[inline(always)]
unsafe fn head(l: *mut Listbox) -> *mut Entry {
    addr_of_mut!((*l).entries)
}
#[inline(always)]
unsafe fn vh(l: *mut Listbox) -> i32 {
    rs_listbox_get_view_height(l as *mut c_void)
}
#[inline(always)]
unsafe fn vw(l: *mut Listbox) -> i32 {
    rs_listbox_get_view_width(l as *mut c_void)
}
unsafe fn c_strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn c_strcpy(d: *mut u8, s: *const u8) {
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
unsafe fn c_streq(a: *const u8, b: *const u8) -> bool {
    let mut i = 0;
    loop {
        let (x, y) = (*a.add(i), *b.add(i));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}
unsafe fn list_append(h: *mut Entry, e: *mut Entry) {
    (*e).prev = (*h).prev;
    (*e).next = h;
    (*(*h).prev).next = e;
    (*h).prev = e;
}

// ---- ui_listbox_entry -------------------------------------------------------------------------------------------------

/// 0x52ca60. The lines go into ui_listbox_line_starts / _lengths (F6202: past 20 the original writes on, and so does
/// this, through the same pointers).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_wrap_text(e: *mut Entry, width: i32, mut y: i32, width_cb: WidthCb) -> i32 {
    count(F_E_WRAP_TEXT);
    let line_h = listbox_cb_gr_font_height((*e).font) + (*e).line_spacing;
    let mut s = (*e).text;
    (*e).num_lines = 0;
    (*e).width = 0;
    let mut cur_indent = (*e).indent;
    let starts = addr_of_mut!(ui_listbox_line_starts) as *mut *mut u8;
    let lengths = addr_of_mut!(ui_listbox_line_lengths) as *mut i32;
    loop {
        let mut max_w = 0;
        if let Some(cb) = width_cb {
            max_w = cb(y, line_h);
        }
        if max_w == 0 {
            max_w = width;
        }
        let mut split: i32 = 0;
        let next = listbox_cb_gr_fit_string(&mut split, s, max_w - cur_indent, (*e).font);
        let n = (*e).num_lines;
        if n >= 20 {
            count(E_LINES_OVERRUN);
        }
        *starts.offset(n as isize) = s;
        *lengths.offset(n as isize) = if split >= 0 { split } else { c_strlen(s) as i32 };
        (*e).num_lines = n + 1;
        let (mut lw, mut lh) = (0i32, 0i32);
        listbox_cb_gr_string_size(&mut lw, &mut lh, s, split, (*e).font);
        lw += cur_indent;
        if lw > (*e).width {
            (*e).width = lw;
        }
        if next.is_null() {
            break;
        }
        cur_indent = (*e).wrap_indent;
        y += line_h;
        s = next;
    }
    (*e).height = (*e).num_lines * line_h - (*e).line_spacing;
    (*e).num_lines
}
/// 0x52cb70.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_line_top(e: *mut Entry, line: i32) -> i32 {
    count(F_E_LINE_TOP);
    (listbox_cb_gr_font_height((*e).font) + (*e).line_spacing) * line + (*e).y
}
/// 0x52cba0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_line_bottom(e: *mut Entry, line: i32) -> i32 {
    count(F_E_LINE_BOTTOM);
    let fh = listbox_cb_gr_font_height((*e).font);
    ((*e).line_spacing + fh) * line + (*e).y + fh
}
/// 0x52cbd0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_line_at_y_with_spacing(e: *mut Entry, y: i32) -> i32 {
    count(F_E_LINE_AT_Y_WITH_SPACING);
    let num = (*e).line_spacing - (*e).y + y;
    let mut line = num / (listbox_cb_gr_font_height((*e).font) + (*e).line_spacing);
    if line < 0 {
        return 0;
    }
    if line >= (*e).num_lines {
        line = (*e).num_lines - 1;
    }
    line
}
/// 0x52cc20.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_line_at_y(e: *mut Entry, y: i32) -> i32 {
    count(F_E_LINE_AT_Y);
    let num = y - (*e).y;
    let mut line = num / (listbox_cb_gr_font_height((*e).font) + (*e).line_spacing);
    if line < 0 {
        return 0;
    }
    if line >= (*e).num_lines {
        line = (*e).num_lines - 1;
    }
    line
}
/// 0x52d4f0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_line_at_y_or_none(e: *mut Entry, y: i32) -> i32 {
    count(F_E_LINE_AT_Y_OR_NONE);
    if y >= (*e).y && y < (*e).height + (*e).y {
        return (y - (*e).y) / (listbox_cb_gr_font_height((*e).font) + (*e).line_spacing);
    }
    -1
}
/// 0x52d540 (the body: the vtable is the C++ constructor's).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_ctor(e: *mut Entry) {
    count(F_E_CTOR);
    (*e).indent = 0;
    (*e).wrap_indent = 0;
    (*e).line_spacing = 0;
    (*e).font = -1;
    (*e).data = -1;
    (*e).dirty = 0;
}
/// 0x52d560 (empty body).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_dtor(_e: *mut Entry) {
    count(F_E_DTOR);
}
/// 0x52d5a0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_set_font(e: *mut Entry, font: i32) {
    count(F_E_SET_FONT);
    (*e).dirty = 1;
    (*e).font = font;
}
/// 0x52d5b0 (vtable slot 0 of 0x581e30): keeps the caller's pointer.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_e_set_text(e: *mut Entry, s: *const u8) {
    count(F_E_SET_TEXT);
    (*e).text = s as *mut u8;
}
/// 0x52d480 (the body).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_te_ctor(e: *mut TextEntry) {
    count(F_TE_CTOR);
    (*e).e.text = addr_of_mut!((*e).buffer) as *mut u8;
}
/// 0x52d4a0 (vtable slot 0 of 0x581e2c). Does not set dirty.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_te_set_text(e: *mut TextEntry, s: *const u8) {
    count(F_TE_SET_TEXT);
    let buf = addr_of_mut!((*e).buffer) as *mut u8;
    if c_strlen(s) >= 255 {
        c_strcpy(buf, b"text too long for pc version\0".as_ptr());
    } else {
        c_strcpy(buf, s);
    }
}

// ---- ui_listbox: layout and geometry ------------------------------------------------------------------------------------

/// 0x52cc60.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_layout_entry(this: *mut c_void, e: *mut Entry, y: i32) -> i32 {
    count(F_LAYOUT_ENTRY);
    let l = lb(this);
    let mut width = 999999;
    if (*l).flags & LB_WRAP != 0 {
        width = (*l).max_content_w;
        if width == 0 {
            width = vw(l);
        }
    }
    rs_listbox_e_wrap_text(e, width, y, (*l).wrap_width_cb)
}
/// 0x52f020.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_get_view_width(this: *mut c_void) -> i32 {
    count(F_GET_VIEW_WIDTH);
    let l = lb(this);
    (*l).g.w - (*l).margin * 2
}
/// 0x52f030.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_get_view_height(this: *mut c_void) -> i32 {
    count(F_GET_VIEW_HEIGHT);
    let l = lb(this);
    (*l).g.h - (*l).v_margin * 2
}
/// 0x52f040.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_get_content_width(this: *mut c_void) -> i32 {
    count(F_GET_CONTENT_WIDTH);
    (*lb(this)).content_width
}
/// 0x52f050.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_get_content_height(this: *mut c_void) -> i32 {
    count(F_GET_CONTENT_HEIGHT);
    (*lb(this)).content_height
}
/// 0x52cca0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_is_entry_visible(this: *mut c_void, e: *mut Entry) -> bool {
    count(F_IS_ENTRY_VISIBLE);
    let l = lb(this);
    if (*l).vscroll >= (*e).height + (*e).y {
        return false;
    }
    vh(l) + (*l).vscroll > (*e).y
}
/// 0x52cce0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_is_entry_fully_visible(this: *mut c_void, e: *mut Entry) -> bool {
    count(F_IS_ENTRY_FULLY_VISIBLE);
    let l = lb(this);
    if (*l).vscroll > (*e).y {
        return false;
    }
    vh(l) + (*l).vscroll >= (*e).height + (*e).y
}
/// 0x52cd50.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_update_vscrollbar(this: *mut c_void) {
    count(F_UPDATE_VSCROLLBAR);
    let l = lb(this);
    if !(*l).vscrollbar.is_null() {
        listbox_cb_sl_set_range((*l).vscrollbar, rs_listbox_get_content_height(this));
    }
}
/// 0x52cd70.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_update_hscrollbar(this: *mut c_void) {
    count(F_UPDATE_HSCROLLBAR);
    let l = lb(this);
    if !(*l).hscrollbar.is_null() {
        listbox_cb_sl_set_range((*l).hscrollbar, rs_listbox_get_content_width(this));
    }
}
/// 0x52cd90. F6203: an empty list ends with content_height = -entry_spacing.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_recalc_content_size(this: *mut c_void) {
    count(F_RECALC_CONTENT_SIZE);
    let l = lb(this);
    let h = head(l);
    // Planted fault 1 (the acceptance only): one more pixel between entries.
    let extra = if rs_listbox_fault == 1 { 1 } else { 0 };
    (*l).content_height = 0;
    (*l).content_width = 0;
    let mut e = (*h).next;
    while e != h {
        if (*e).width > (*l).content_width {
            (*l).content_width = (*e).width;
        }
        (*e).y = (*l).content_height;
        (*l).content_height = (*e).height + (*l).entry_spacing + extra + (*l).content_height;
        e = (*e).next;
    }
    if (*l).max_content_w != 0 && (*l).content_width > (*l).max_content_w {
        (*l).content_width = (*l).max_content_w;
    }
    (*l).content_height -= (*l).entry_spacing + extra;
}
/// 0x52ce20.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_entry_at(this: *mut c_void, x: i32, y: i32, clamp: bool) -> *mut Entry {
    count(F_ENTRY_AT);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h || x < 0 || x >= (*l).content_width || y >= (*l).content_height {
        return null_mut();
    }
    if y < 0 {
        return if clamp { (*h).next } else { null_mut() };
    }
    let mut e = (*h).next;
    while e != h {
        if (y >= (*e).y || clamp) && y < (*e).height + (*e).y {
            return e;
        }
        e = (*e).next;
    }
    null_mut()
}
/// 0x52ce90.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_entry_above(this: *mut c_void, y: i32) -> *mut Entry {
    count(F_ENTRY_ABOVE);
    let h = head(lb(this));
    if (*h).next == h {
        return null_mut();
    }
    if y < 0 {
        return null_mut();
    }
    let mut e = (*h).next;
    while e != h {
        if (*e).y > y {
            break;
        }
        e = (*e).next;
    }
    (*e).prev
}
/// 0x52ced0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_entry_at_y(this: *mut c_void, y: i32) -> *mut Entry {
    count(F_ENTRY_AT_Y);
    let l = lb(this);
    let h = head(l);
    if (*h).next != h && y < (*l).content_height {
        let mut e = (*h).next;
        while e != h {
            if (*e).height + (*e).y > y {
                return e;
            }
            e = (*e).next;
        }
    }
    null_mut()
}
/// 0x52cf10. F6201: dirty is never cleared.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_relayout_dirty(this: *mut c_void) {
    count(F_RELAYOUT_DIRTY);
    let l = lb(this);
    let h = head(l);
    let mut changed = false;
    let mut y = 0i32;
    let mut e = (*h).next;
    while e != h {
        if (*e).dirty != 0 {
            rs_listbox_layout_entry(this, e, y - (*l).vscroll);
            changed = true;
        }
        y += (*e).height;
        e = (*e).next;
    }
    if changed {
        rs_listbox_recalc_content_size(this);
        rs_listbox_update_vscrollbar(this);
        rs_listbox_update_hscrollbar(this);
    }
}

// ---- ui_listbox: scrolling ----------------------------------------------------------------------------------------------

/// 0x52cf70.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_sync_scrollbars(this: *mut c_void) {
    count(F_SYNC_SCROLLBARS);
    let l = lb(this);
    let hs = (*l).hscrollbar;
    if !hs.is_null() {
        let inc = *((hs as *mut u8).add(SL_INC_BUTTON) as *mut *mut c_void);
        if !inc.is_null() && listbox_cb_btn_was_clicked(inc) {
            rs_listbox_scroll_right(this);
            return;
        }
        let dec = *((hs as *mut u8).add(SL_DEC_BUTTON) as *mut *mut c_void);
        if !dec.is_null() && listbox_cb_btn_was_clicked(dec) {
            rs_listbox_scroll_left(this);
            return;
        }
        if (*l).hscroll != listbox_cb_sl_get_pos(hs) {
            rs_listbox_set_hscroll(this, listbox_cb_sl_get_pos(hs));
            listbox_cb_sl_set_pos(hs, (*l).hscroll);
        }
    }
    let vs = (*l).vscrollbar;
    if !vs.is_null() {
        let inc = *((vs as *mut u8).add(SL_INC_BUTTON) as *mut *mut c_void);
        if !inc.is_null() && listbox_cb_btn_was_clicked(inc) {
            rs_listbox_scroll_line_down(this);
            return;
        }
        let dec = *((vs as *mut u8).add(SL_DEC_BUTTON) as *mut *mut c_void);
        if !dec.is_null() && listbox_cb_btn_was_clicked(dec) {
            rs_listbox_scroll_line_up(this);
            return;
        }
        if (*l).vscroll != listbox_cb_sl_get_pos(vs) {
            rs_listbox_set_vscroll(this, listbox_cb_sl_get_pos(vs), false);
            listbox_cb_sl_set_pos(vs, (*l).vscroll);
        }
    }
}
/// 0x52dfb0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_right(this: *mut c_void) {
    count(F_SCROLL_RIGHT);
    let l = lb(this);
    rs_listbox_set_hscroll(this, (*l).hscroll_step + (*l).hscroll);
}
/// 0x52df90.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_left(this: *mut c_void) {
    count(F_SCROLL_LEFT);
    let l = lb(this);
    rs_listbox_set_hscroll(this, (*l).hscroll - (*l).hscroll_step);
}
/// 0x52ea00.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_set_hscroll(this: *mut c_void, mut pos: i32) {
    count(F_SET_HSCROLL);
    let l = lb(this);
    if pos > (*l).content_width - vw(l) {
        pos = (*l).content_width - vw(l);
    }
    if pos < 0 {
        pos = 0;
    }
    (*l).hscroll = pos;
    if !(*l).hscrollbar.is_null() {
        listbox_cb_sl_set_pos((*l).hscrollbar, pos);
    }
}
/// 0x52ea50.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_set_vscroll(this: *mut c_void, mut pos: i32, force: bool) {
    count(F_SET_VSCROLL);
    let l = lb(this);
    if pos > (*l).content_height - vh(l) {
        pos = (*l).content_height - vh(l);
    }
    if pos < 0 {
        pos = 0;
    }
    if (*l).flags & LB_ALIGN_BOTTOM != 0 && pos > (*l).content_height - vh(l) {
        pos = (*l).content_height - vh(l);
    }
    if (*l).flags & LB_BY_PIXELS == 0 || force {
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            pos = rs_listbox_snap_scroll_bottom(this, pos);
        } else {
            pos = rs_listbox_snap_scroll_top(this, pos);
        }
    }
    if (*l).flags & LB_BY_PIXELS != 0 {
        if pos > (*l).content_height - vh(l) {
            pos = (*l).content_height - vh(l);
        }
        if pos < 0 {
            pos = 0;
        }
    }
    (*l).vscroll = pos;
    if !(*l).vscrollbar.is_null() {
        listbox_cb_sl_set_pos((*l).vscrollbar, pos);
    }
}
/// 0x52eb20.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_snap_scroll_top(this: *mut c_void, y: i32) -> i32 {
    count(F_SNAP_SCROLL_TOP);
    let l = lb(this);
    let h = head(l);
    let mut result = y;
    if (*h).next == h {
        return y;
    }
    let mut e = (*h).next;
    while e != h {
        if (*e).y >= y {
            break;
        }
        e = (*e).next;
    }
    if e == h {
        return (*(*h).prev).y;
    }
    if (*l).flags & LB_BY_ENTRY != 0 {
        return (*e).y;
    }
    if e == (*h).next {
        return (*e).y;
    }
    let p = (*e).prev;
    let fh = listbox_cb_gr_font_height((*p).font);
    let n = (*p).num_lines;
    let mut i = 0;
    if n > 0 {
        let line_h = (*p).line_spacing + fh;
        let mut top = (*p).y;
        loop {
            result = top;
            if top >= y {
                break;
            }
            i += 1;
            top += line_h;
            if i >= n {
                break;
            }
        }
    }
    if i == n {
        return (*(*p).next).y;
    }
    result
}
/// 0x52ebe0. F6210: at the very end the search stops at the ring head and reads its never-written num_lines / y (the
/// same C++ memory on both sides).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_snap_scroll_bottom(this: *mut c_void, mut y: i32) -> i32 {
    count(F_SNAP_SCROLL_BOTTOM);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return y;
    }
    let bottom = vh(l) + y;
    let first = (*h).next;
    let mut e = first;
    while e != h {
        if (*e).height + (*e).y > bottom {
            break;
        }
        e = (*e).next;
    }
    if e == first {
        if (*l).flags & LB_BY_ENTRY == 0 {
            let fh = listbox_cb_gr_font_height((*e).font);
            return (*e).y + fh - vh(l);
        }
    } else {
        if (*l).flags & LB_BY_ENTRY != 0 {
            e = (*e).prev;
            return (*e).height + (*e).y - vh(l);
        }
        if e == h {
            count(E_HEAD_READ);
        }
        let fh = listbox_cb_gr_font_height((*e).font);
        let mut i = 0;
        if (*e).num_lines > 0 {
            let line_h = (*e).line_spacing + fh;
            let mut line_bottom = (*e).y + fh;
            loop {
                if line_bottom > bottom {
                    break;
                }
                y = line_bottom;
                i += 1;
                line_bottom += line_h;
                if i >= (*e).num_lines {
                    break;
                }
            }
        }
        if i == 0 {
            e = (*e).prev;
        } else {
            return y - vh(l);
        }
    }
    (*e).height + (*e).y - vh(l)
}
/// 0x52e290.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_line_down(this: *mut c_void) {
    count(F_SCROLL_LINE_DOWN);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if rs_listbox_is_entry_fully_visible(this, (*h).prev) {
        return;
    }
    if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        let mut e = rs_listbox_entry_at_y(this, vh(l) + (*l).vscroll);
        if e.is_null() {
            e = (*h).prev;
            rs_listbox_set_vscroll(this, (*e).height + (*e).y - vh(l), false);
            return;
        }
        if (*l).flags & LB_BY_ENTRY != 0 {
            rs_listbox_set_vscroll(this, (*e).height + (*e).y - vh(l), false);
            return;
        }
        let line = rs_listbox_e_line_at_y_with_spacing(e, vh(l) + (*l).vscroll);
        rs_listbox_set_vscroll(this, rs_listbox_e_line_bottom(e, line) - vh(l), false);
        return;
    }
    rs_listbox_set_vscroll(this, (*l).vscroll + 1, true);
}
/// 0x52e110.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_line_up(this: *mut c_void) {
    count(F_SCROLL_LINE_UP);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if rs_listbox_is_entry_fully_visible(this, (*h).next) {
        return;
    }
    if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        let mut e = rs_listbox_entry_at_y(this, vh(l) + (*l).vscroll - 1);
        if e.is_null() {
            e = (*h).prev;
            rs_listbox_set_vscroll(this, (*e).height + (*e).y - vh(l), false);
            return;
        }
        if (*l).flags & LB_BY_ENTRY != 0 {
            if e == (*h).next {
                return;
            }
            e = (*e).prev;
            rs_listbox_set_vscroll(this, (*e).height + (*e).y - vh(l), false);
            return;
        }
        let line = rs_listbox_e_line_at_y_with_spacing(e, vh(l) + (*l).vscroll - 1);
        if line == 0 {
            if e == (*h).next {
                return;
            }
            e = (*e).prev;
            rs_listbox_set_vscroll(this, (*e).height + (*e).y - vh(l), false);
            return;
        }
        rs_listbox_set_vscroll(this, rs_listbox_e_line_bottom(e, line - 1) - vh(l), false);
        return;
    }
    let e = rs_listbox_entry_above(this, (*l).vscroll - 1);
    if e.is_null() {
        rs_listbox_set_vscroll(this, (*(*h).next).y, false);
        return;
    }
    if (*l).flags & LB_BY_ENTRY != 0 {
        rs_listbox_set_vscroll(this, (*e).y, false);
        return;
    }
    let line = rs_listbox_e_line_at_y(e, (*l).vscroll - 1);
    rs_listbox_set_vscroll(this, rs_listbox_e_line_top(e, line), false);
}
/// 0x52e380. Moves vscroll directly (no scroll bar update).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_page_up(this: *mut c_void) {
    count(F_SCROLL_PAGE_UP);
    let l = lb(this);
    let h = head(l);
    (*l).user_selected = 0;
    if (*h).next == h {
        return;
    }
    (*l).vscroll -= vh(l);
    if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        let e = (*h).next;
        if !e.is_null() && (*l).vscroll < (*e).height - vh(l) {
            (*l).vscroll = (*e).height - vh(l);
        }
    } else if (*l).vscroll < 0 {
        (*l).vscroll = 0;
    }
    if (*l).flags & LB_BY_ENTRY == 0 {
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            let e = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
            let fh = listbox_cb_gr_font_height((*e).font);
            if vh(l) + (*l).vscroll - 1 <= (*e).y {
                (*l).vscroll = (*e).y + fh - vh(l);
            } else {
                let line = rs_listbox_e_line_at_y_or_none(e, vh(l) + (*l).vscroll - 1);
                (*l).vscroll = (line + 1) * fh + (*e).y - vh(l);
            }
        } else {
            let e = rs_listbox_entry_at(this, 0, (*l).vscroll, true);
            let fh = listbox_cb_gr_font_height((*e).font);
            if (*l).vscroll <= (*e).y {
                (*l).vscroll = (*e).y;
            } else {
                let line = rs_listbox_e_line_at_y_or_none(e, (*l).vscroll);
                let top = line * fh + (*e).y;
                if (*l).vscroll == top {
                    (*l).vscroll = top;
                } else if line == (*e).num_lines - 1 {
                    if (*e).next == h {
                        count(E_HEAD_READ);
                    }
                    (*l).vscroll = (*(*e).next).y;
                } else {
                    (*l).vscroll = top + fh;
                }
            }
        }
    } else if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        let e = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
        (*l).vscroll = (*e).height + (*e).y - vh(l);
    } else {
        (*l).vscroll = (*rs_listbox_entry_at(this, 0, (*l).vscroll, true)).y;
    }
}
/// 0x52e590.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_scroll_page_down(this: *mut c_void) {
    count(F_SCROLL_PAGE_DOWN);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if (*l).vscroll > (*l).content_height - vh(l) {
        return;
    }
    (*l).user_selected = 0;
    if (*l).flags & LB_BY_ENTRY == 0 {
        (*l).vscroll += vh(l);
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            let last = (*h).prev;
            if (*l).vscroll > (*last).y + (*last).height - vh(l) {
                (*l).vscroll = (*last).y + (*last).height - vh(l);
            }
            let e = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
            let fh = listbox_cb_gr_font_height((*e).font);
            if (*l).vscroll <= (*e).y {
                (*l).vscroll = (*e).y + fh - vh(l);
            } else {
                let line = rs_listbox_e_line_at_y_or_none(e, vh(l) + (*l).vscroll - 1);
                (*l).vscroll = (line + 1) * fh + (*e).y - vh(l);
            }
        } else {
            if (*l).vscroll >= (*l).content_height {
                (*l).vscroll = (*l).content_height - 1;
            }
            let e = rs_listbox_entry_at(this, 0, (*l).vscroll, true);
            let fh = listbox_cb_gr_font_height((*e).font);
            if (*l).vscroll <= (*e).y {
                (*l).vscroll = (*e).y;
            } else {
                (*l).vscroll = rs_listbox_e_line_at_y_or_none(e, (*l).vscroll) * fh + (*e).y;
            }
        }
    } else if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        let mut e = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
        if (*e).height > vh(l) && e != (*h).prev {
            e = (*e).next;
            (*l).vscroll = (*e).height + (*e).y - vh(l);
        } else {
            (*l).vscroll += vh(l);
            let last = (*h).prev;
            if (*l).vscroll > (*last).y + (*last).height - vh(l) {
                (*l).vscroll = (*last).y + (*last).height - vh(l);
            }
            e = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
            (*l).vscroll = (*e).height + (*e).y - vh(l);
        }
    } else {
        let e = rs_listbox_entry_at(this, 0, (*l).vscroll, true);
        if (*e).height > vh(l) && e != (*h).prev {
            (*l).vscroll = (*(*e).next).y;
            return;
        }
        (*l).vscroll += vh(l);
        if (*l).vscroll >= (*l).content_height {
            (*l).vscroll = (*l).content_height - 1;
        }
        (*l).vscroll = (*rs_listbox_entry_at(this, 0, (*l).vscroll, true)).y;
    }
}

// ---- ui_listbox: selection ----------------------------------------------------------------------------------------------

/// 0x52d8a0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_get_selected(this: *mut c_void) -> *mut Entry {
    count(F_GET_SELECTED);
    (*lb(this)).selected
}
/// 0x52d9a0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_clear_selection(this: *mut c_void) {
    count(F_CLEAR_SELECTION);
    (*lb(this)).selected = null_mut();
}
/// 0x52f3d0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_set_sorted(this: *mut c_void, sorted: bool) {
    count(F_SET_SORTED);
    let l = lb(this);
    if sorted {
        (*l).flags |= LB_SORTED;
    } else {
        (*l).flags &= !LB_SORTED;
    }
}
/// 0x52d920.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_entry(this: *mut c_void, e: *mut Entry, scroll_into_view: bool) {
    count(F_SELECT_ENTRY);
    let l = lb(this);
    (*l).selected = e;
    if scroll_into_view && !rs_listbox_is_entry_fully_visible(this, e) {
        let s = (*l).selected;
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            (*l).vscroll = (*s).height + (*s).y - vh(l);
        } else {
            (*l).vscroll = (*s).y;
        }
        if !(*l).vscrollbar.is_null() {
            listbox_cb_sl_set_pos((*l).vscrollbar, (*l).vscroll);
        }
    }
}
/// 0x52d8b0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_by_data(this: *mut c_void, data: i32, scroll_into_view: bool) -> bool {
    count(F_SELECT_BY_DATA);
    let h = head(lb(this));
    let mut e = (*h).next;
    while e != h {
        if (*e).data == data {
            rs_listbox_select_entry(this, e, scroll_into_view);
            return true;
        }
        e = (*e).next;
    }
    false
}
/// 0x52d9b0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_find_by_text(this: *mut c_void, text: *const u8) -> *mut Entry {
    count(F_FIND_BY_TEXT);
    let mut trimmed = [0u8; 256];
    listbox_cb_trim_whitespace(trimmed.as_mut_ptr(), text, 256);
    let h = head(lb(this));
    let mut e = (*h).next;
    while e != h {
        if c_streq((*e).text, trimmed.as_ptr()) {
            return e;
        }
        e = (*e).next;
    }
    null_mut()
}
/// 0x52d8f0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_by_text(this: *mut c_void, text: *const u8, scroll_into_view: bool) -> bool {
    count(F_SELECT_BY_TEXT);
    let e = rs_listbox_find_by_text(this, text);
    if e.is_null() {
        return false;
    }
    rs_listbox_select_entry(this, e, scroll_into_view);
    true
}
/// 0x52dde0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_prev(this: *mut c_void) {
    count(F_SELECT_PREV);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if (*l).flags & LB_NO_SELECT != 0 {
        rs_listbox_scroll_line_up(this);
        return;
    }
    if (*l).selected == (*h).next {
        return;
    }
    if (*l).selected.is_null() {
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            (*l).selected = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
        } else {
            (*l).selected = rs_listbox_entry_at(this, 0, (*l).vscroll, true);
        }
    } else {
        (*l).selected = (*(*l).selected).prev;
    }
    let s = (*l).selected;
    if !s.is_null() && !rs_listbox_is_entry_fully_visible(this, s) {
        rs_listbox_set_vscroll(this, (*s).y, false);
    }
    listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
}
/// 0x52deb0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_next(this: *mut c_void) {
    count(F_SELECT_NEXT);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if (*l).flags & LB_NO_SELECT != 0 {
        rs_listbox_scroll_line_down(this);
        return;
    }
    if (*l).selected == (*h).prev {
        return;
    }
    if (*l).selected.is_null() {
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            (*l).selected = rs_listbox_entry_at(this, 0, vh(l) + (*l).vscroll - 1, true);
        } else {
            (*l).selected = rs_listbox_entry_at(this, 0, (*l).vscroll, true);
        }
    } else {
        (*l).selected = (*(*l).selected).next;
    }
    let s = (*l).selected;
    if !s.is_null() && !rs_listbox_is_entry_fully_visible(this, s) {
        rs_listbox_set_vscroll(this, (*s).height + (*s).y - vh(l), false);
    }
    listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
}
/// 0x52dfd0.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_page_up(this: *mut c_void) {
    count(F_SELECT_PAGE_UP);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if !(*l).selected.is_null() {
        if rs_listbox_is_entry_visible(this, (*l).selected) {
            rs_listbox_scroll_page_up(this);
        }
        let mut y = (*(*l).selected).y - vh(l);
        if y < 0 {
            y = 0;
        }
        let e = rs_listbox_entry_at(this, 0, y, true);
        if (*l).selected != e {
            (*l).selected = e;
            listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
        }
        (*l).user_selected = 1;
    } else {
        rs_listbox_scroll_page_up(this);
    }
}
/// 0x52e050. F6208: a last entry taller than the view selects the ring head.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_select_page_down(this: *mut c_void) {
    count(F_SELECT_PAGE_DOWN);
    let l = lb(this);
    let h = head(l);
    if (*h).next == h {
        return;
    }
    if !(*l).selected.is_null() {
        if rs_listbox_is_entry_visible(this, (*l).selected) {
            rs_listbox_scroll_page_down(this);
        }
        let mut e = (*l).selected;
        if (*e).height > vh(l) {
            e = (*e).next;
            if !e.is_null() {
                (*l).selected = e;
                listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
            }
        } else {
            let mut y = vh(l) + (*(*l).selected).y;
            if y > (*l).content_height - 1 {
                y = (*l).content_height - 1;
            }
            e = rs_listbox_entry_at(this, 0, y, true);
            if (*l).selected != e {
                (*l).selected = e;
                listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
            }
        }
        (*l).user_selected = 1;
    } else {
        rs_listbox_scroll_page_down(this);
    }
}

// ---- ui_listbox: the entries ------------------------------------------------------------------------------------------

/// 0x52da40. With max_content_h the oldest entries are dropped while the content is too high.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_add_entry(this: *mut c_void, text: *const u8, font: i32, indent: i32, wrap_indent: i32, line_spacing: i32) -> *mut Entry {
    count(F_ADD_ENTRY);
    let l = lb(this);
    let h = head(l);
    let e = listbox_cb_new_entry((*l).flags & LB_PREALLOCATED != 0);
    listbox_cb_v_set_text(e, text);
    (*e).font = font;
    (*e).indent = indent;
    (*e).wrap_indent = wrap_indent;
    (*e).colors = addr_of_mut!(ui_listbox_entry_colors) as *mut Color;
    (*e).line_spacing = line_spacing;
    rs_listbox_layout_entry(this, e, -(*l).vscroll);

    let mut first = (*h).next;
    let mut inserted = false;
    if first == h {
        (*e).y = 0;
        (*l).content_height = (*e).height;
    } else {
        if (*l).max_content_h > 0 {
            (*l).content_height = (*e).height + (*l).entry_spacing + (*l).content_height;
            loop {
                if (*l).content_height > (*l).max_content_h {
                    (*l).content_height = (*l).content_height - (*first).height - (*l).entry_spacing;
                    rs_listbox_remove_entry(this, first);
                    first = (*h).next;
                } else {
                    break;
                }
                if first == h {
                    break;
                }
            }
        }
        if (*l).flags & LB_SORTED != 0 {
            let mut p = (*h).next;
            while p != h {
                if listbox_cb_stricmp((*e).text, (*p).text) < 0 {
                    let prev = (*p).prev;
                    (*p).prev = e;
                    (*e).prev = prev;
                    (*prev).next = e;
                    (*e).next = p;
                    inserted = true;
                    break;
                }
                p = (*p).next;
            }
        }
    }
    if !inserted {
        list_append(h, e);
    }
    rs_listbox_recalc_content_size(this);
    rs_listbox_update_vscrollbar(this);
    rs_listbox_update_hscrollbar(this);
    if (*l).flags & LB_ALIGN_BOTTOM != 0 {
        (*l).vscroll = (*e).height + (*e).y - vh(l);
    }
    e
}
/// 0x52dd00. F6207: the new scroll position is not passed to the scroll bar.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_remove_entry(this: *mut c_void, e: *mut Entry) {
    count(F_REMOVE_ENTRY);
    let l = lb(this);
    let h = head(l);
    let prev = (*e).prev;
    let next = (*e).next;
    (*e).next = null_mut();
    (*e).prev = null_mut();
    (*prev).next = next;
    (*next).prev = prev;
    listbox_cb_delete_entry(e, (*l).flags & LB_PREALLOCATED != 0);
    if (*l).selected == e {
        (*l).selected = null_mut();
    }
    rs_listbox_recalc_content_size(this);
    rs_listbox_update_vscrollbar(this);
    rs_listbox_update_hscrollbar(this);
    let top = if (*l).vscroll > (*l).content_height {
        (*h).prev
    } else {
        rs_listbox_entry_at(this, 0, (*l).vscroll, true)
    };
    if !top.is_null() {
        if top == h {
            count(E_HEAD_READ);
        }
        if (*l).flags & LB_ALIGN_BOTTOM != 0 {
            (*l).vscroll = (*top).height + (*top).y - vh(l);
        } else {
            (*l).vscroll = (*top).y;
        }
    } else {
        (*l).vscroll = 0;
    }
}
/// 0x52dc30.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_clear(this: *mut c_void) {
    count(F_CLEAR);
    let l = lb(this);
    let h = head(l);
    loop {
        let e = (*h).next;
        if e == h {
            break;
        }
        let prev = (*e).prev;
        let next = (*e).next;
        (*e).next = null_mut();
        (*e).prev = null_mut();
        (*prev).next = next;
        (*next).prev = prev;
        listbox_cb_delete_entry(e, (*l).flags & LB_PREALLOCATED != 0);
    }
    (*l).selected = null_mut();
    (*l).content_height = 0;
    (*l).content_width = 0;
    rs_listbox_set_hscroll(this, 0);
    rs_listbox_set_vscroll(this, 0, false);
    rs_listbox_update_vscrollbar(this);
    rs_listbox_update_hscrollbar(this);
}
/// 0x52d420 (vtable slot 0): every entry is deleted as a base entry.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_dtor(this: *mut c_void) {
    count(F_DTOR);
    let l = lb(this);
    let h = head(l);
    while (*h).next != h {
        (*h).prev = (*h).next;
        (*h).next = (*(*h).next).next;
        listbox_cb_delete_base((*h).prev);
    }
    (*h).next = h;
    (*h).prev = h;
    (*l).selected = null_mut();
    listbox_cb_g_dtor(this);
}
/// 0x52d5c0 (the body: the members' constructors are the C++ constructor's).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_ctor(this: *mut c_void) {
    count(F_CTOR);
    let l = lb(this);
    let h = head(l);
    (*h).next = h;
    (*h).prev = h;
    (*l).flags = 0;
    (*l).vscrollbar = null_mut();
    (*l).hscrollbar = null_mut();
    (*l).selected = null_mut();
    (*l).wrap_width_cb = None;
}
/// 0x52d650. Scroll bars for flags 2 / 4 (ui_slider::create_scrollbar stores them in vscrollbar / hscrollbar).
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_create(this: *mut c_void, window: *mut c_void, x: i32, y: i32, w: i32, h: i32, content_w: i32, content_h: i32, id: i32, flags: i32, owned: bool) {
    count(F_CREATE);
    let l = lb(this);
    listbox_cb_g_init(this, window, UI_TYPE_LISTBOX, x, y, w, h, id, owned);
    (*l).flags = flags;
    (*l).bm_background = -1;
    (*l).max_content_w = content_w;
    (*l).max_content_h = content_h;
    (*l).hscroll = 0;
    (*l).vscroll = 0;
    (*l).content_width = 0;
    (*l).content_height = 0;
    (*l).user_selected = 0;
    (*l).margin = 2;
    (*l).v_margin = 2;
    (*l).entry_spacing = 2;
    (*l).hscroll_step = 10;
    (*l).colors = addr_of_mut!(ui_listbox_colors) as *mut Color;
    (*l).typeahead_len = 0;
    listbox_cb_timer_set(addr_of_mut!((*l).typeahead_timer), 0);
    (*l).vscrollbar = null_mut();
    (*l).hscrollbar = null_mut();
    if flags & LB_VSCROLLBAR != 0 {
        let s = listbox_cb_sl_new();
        listbox_cb_sl_create_scrollbar(s, this, false, 11, -1, 1, false);
        (*(s as *mut UiGadget)).owned = 1;
    }
    if flags & LB_HSCROLLBAR != 0 {
        let s = listbox_cb_sl_new();
        listbox_cb_sl_create_scrollbar(s, this, true, 11, -1, 1, false);
        (*(s as *mut UiGadget)).owned = 1;
    }
}

// ---- ui_listbox: input and drawing ------------------------------------------------------------------------------------

/// 0x52d080 (vtable slot 5). Mouse selection, the arrow and page keys, the wheel, type-ahead (1.5 s). A hidden list
/// box plays sound 7 on a click or its hotkey. F6205: the clicked y is not corrected for v_margin.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_process(this: *mut c_void, mut key: i32) -> i32 {
    count(F_PROCESS);
    let l = lb(this);
    let h = head(l);
    if listbox_cb_v_is_disabled(this) {
        return key;
    }
    rs_listbox_relayout_dirty(this);
    if !(*l).vscrollbar.is_null() {
        if (*l).content_height <= vh(l) {
            listbox_cb_el_set_hidden((*l).vscrollbar, true);
        } else {
            listbox_cb_el_set_visible((*l).vscrollbar, true);
        }
    }
    if !(*l).hscrollbar.is_null() {
        if (*l).content_width <= vw(l) {
            listbox_cb_el_set_hidden((*l).hscrollbar, true);
        } else {
            listbox_cb_el_set_visible((*l).hscrollbar, true);
        }
    }
    if listbox_cb_g_is_hidden(this) {
        if ui_left_pressed != 0 && listbox_cb_g_is_mouse_over(this) {
            listbox_cb_play_sound(7);
        }
        if listbox_cb_g_has_hotkey(this, key) {
            listbox_cb_play_sound(7);
        }
        return key;
    }
    key = listbox_cb_g_process(this, key);
    rs_listbox_sync_scrollbars(this);

    if listbox_cb_g_is_mouse_over(this) && ui_left_pressed != 0 {
        if (*l).flags & LB_NO_SELECT == 0 {
            let mx = ui_mouse_x - listbox_cb_g_screen_x(this, 0);
            let my = ui_mouse_y - listbox_cb_g_screen_y(this, 0);
            if mx >= (*l).margin && mx < (*l).g.w - (*l).margin && my >= (*l).v_margin && my < (*l).g.h - (*l).v_margin {
                let e = rs_listbox_entry_at(this, 0, (*l).vscroll + my, false);
                if !e.is_null() {
                    if (*l).selected != e {
                        (*l).selected = e;
                        listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
                    } else if ui_left_double_clicked != 0 {
                        listbox_cb_v_send_event(this, UI_EVENT_LIST_DBLCLICK, UI_USE_ID);
                    }
                    (*l).user_selected = 1;
                }
            }
        }
        listbox_cb_g_set_focus(this);
    }

    if (*l).typeahead_len > 0 && listbox_cb_timer_elapsed_ms(addr_of_mut!((*l).typeahead_timer)) > 1500 {
        (*l).typeahead_len = 0;
    }

    if this == ui_current_gadget {
        if ui_mouse_wheel > 0 {
            rs_listbox_scroll_line_up(this);
        } else if ui_mouse_wheel < 0 {
            rs_listbox_scroll_line_down(this);
        }
        if key != 0 {
            match key {
                KEY_UP => {
                    rs_listbox_select_prev(this);
                    return 0;
                }
                KEY_DOWN => {
                    rs_listbox_select_next(this);
                    return 0;
                }
                KEY_LEFT => {
                    rs_listbox_scroll_left(this);
                    return 0;
                }
                KEY_RIGHT => {
                    rs_listbox_scroll_right(this);
                    return 0;
                }
                KEY_PAGEUP => {
                    rs_listbox_select_page_up(this);
                    return 0;
                }
                KEY_PAGEDOWN => {
                    rs_listbox_select_page_down(this);
                    return 0;
                }
                _ => {}
            }
            if key == KEY_BACKSPACE || key == KEY_ENTER {
                (*l).typeahead_len = 0;
            } else if (*l).typeahead_len < 0x20 {
                key &= !KEY_SHIFTED;
                let c = listbox_cb_key_to_ascii(key);
                if c != 0xff {
                    *(addr_of_mut!((*l).typeahead) as *mut u8).offset((*l).typeahead_len as isize) = c as u8;
                    (*l).typeahead_len += 1;
                    listbox_cb_timer_set(addr_of_mut!((*l).typeahead_timer), 0);
                }
            }
            let n = (*l).typeahead_len;
            if n != 0 {
                let ta = addr_of_mut!((*l).typeahead) as *mut u8;
                let mut e = (*h).next;
                while e != h {
                    let t = (*e).text;
                    let mut i = 0;
                    while i < n {
                        if listbox_cb_tolower(*t.offset(i as isize) as i8 as i32) != *ta.offset(i as isize) as i8 as i32 {
                            break;
                        }
                        i += 1;
                    }
                    if i == n {
                        rs_listbox_select_entry(this, e, true);
                        listbox_cb_v_send_event(this, UI_EVENT_LIST_SELECT, UI_USE_ID);
                        break;
                    }
                    e = (*e).next;
                }
            }
        }
    }
    key
}
/// 0x52f080 (vtable slot 7). A disabled list box is not drawn at all.
#[no_mangle]
pub unsafe extern "C" fn rs_listbox_draw(this: *mut c_void) {
    count(F_DRAW);
    let l = lb(this);
    let h = head(l);
    if listbox_cb_v_is_disabled(this) {
        return;
    }
    rs_listbox_relayout_dirty(this);
    if !(*l).hscrollbar.is_null() {
        if (*l).content_width > vw(l) {
            listbox_cb_el_set_visible((*l).hscrollbar, true);
        } else {
            listbox_cb_el_set_hidden((*l).hscrollbar, true);
        }
    }
    if !(*l).vscrollbar.is_null() {
        if (*l).content_height > vh(l) {
            listbox_cb_el_set_visible((*l).vscrollbar, true);
        } else {
            listbox_cb_el_set_hidden((*l).vscrollbar, true);
        }
    }
    listbox_cb_gr_reset_clip();
    if (*l).flags & LB_NO_BACKGROUND == 0 {
        if (*l).bm_background >= 0 {
            listbox_cb_gr_set_color(255, 255, 255, 255);
            let sx = listbox_cb_g_screen_x(this, 0);
            let sy = listbox_cb_g_screen_y(this, 0);
            listbox_cb_gr_bitmap((*l).bm_background, sx, sy);
        } else if listbox_cb_g_is_hidden(this) {
            listbox_cb_g_draw_sunken(this, (*l).colors.add(3), 1);
        } else {
            listbox_cb_g_draw_sunken(this, (*l).colors, 1);
        }
    }
    let mut hover: *mut Entry = null_mut();
    if (*l).flags & LB_MOUSEOVER != 0 {
        let hx = (*l).hscroll + ui_mouse_x - listbox_cb_g_screen_x(this, 0);
        let hy = (*l).vscroll + ui_mouse_y - listbox_cb_g_screen_y(this, 0);
        hover = rs_listbox_entry_at(this, hx, hy, false);
    }
    let cx = listbox_cb_g_screen_x(this, 0) + (*l).margin;
    let cy = listbox_cb_g_screen_y(this, 0) + (*l).v_margin;
    listbox_cb_gr_set_clip(cx, cy, (*l).g.w - (*l).margin * 2, (*l).g.h - (*l).v_margin * 2);

    // Planted fault 2 (the acceptance only): the text shadow one pixel further right.
    let shadow_dx = if rs_listbox_fault == 2 { 2 } else { 1 };
    let mut line = [0u8; 1024];
    let mut e = (*h).next;
    while e != h {
        if !rs_listbox_is_entry_visible(this, e) {
            e = (*e).next;
            continue;
        }
        let fh = listbox_cb_gr_font_height((*e).font);
        let c: *mut Color = if listbox_cb_g_is_hidden(this) {
            (*l).colors.add(6)
        } else if e == (*l).selected {
            (*e).colors.add(2)
        } else if (*l).flags & LB_MOUSEOVER != 0 && hover == e {
            (*e).colors.add(4)
        } else {
            (*e).colors
        };
        let mut y = (*e).y - (*l).vscroll;
        let lines = rs_listbox_layout_entry(this, e, y);
        let starts = addr_of_mut!(ui_listbox_line_starts) as *mut *mut u8;
        let lengths = addr_of_mut!(ui_listbox_line_lengths) as *mut i32;
        let mut i = 0;
        while i < lines {
            let x = (if i != 0 { (*e).wrap_indent } else { (*e).indent }) - (*l).hscroll;
            if (y >= 0 && fh + y <= vh(l)) || (*l).flags & LB_BY_PIXELS != 0 {
                // strncpy(line, start, n) then line[n] = 0: the bytes up to the first NUL within n.
                let mut n = *lengths.offset(i as isize) as u32 as usize;
                if n >= line.len() {
                    count(E_DRAW_LINE_LONG);
                    n = line.len() - 1;
                }
                let s = *starts.offset(i as isize);
                let mut k = 0;
                while k < n {
                    let ch = *s.add(k);
                    if ch == 0 {
                        break;
                    }
                    line[k] = ch;
                    k += 1;
                }
                line[k] = 0;
                if (*c.add(1)).a != 0 {
                    listbox_cb_gr_set_color_ptr(c.add(1));
                    listbox_cb_gr_string(x + shadow_dx, y + 1, line.as_ptr(), (*e).font);
                }
                listbox_cb_gr_set_color_ptr(c);
                listbox_cb_gr_string(x, y, line.as_ptr(), (*e).font);
            }
            y += (*e).line_spacing + fh;
            i += 1;
        }
        e = (*e).next;
    }
    listbox_cb_g_draw(this);
}
} // mod game
