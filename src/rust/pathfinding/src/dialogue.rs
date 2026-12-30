//! Round 8 of the parallel Rust port, module dialogue (2026-12-17; src/rust/notes/dialogue.md): the conversation
//! screen (screen 13) in Rust. Not original code.
//!   - the dialogue box unit (game/unnamed_dialogue_box_0x4d6660.cpp, Sum.exe 0x4d6660-0x4d7b2f): the text box and the
//!     topic list, their line and entry records, the free helpers (28 functions; the constructors, the destructor and
//!     the static initialisers stay C++);
//!   - the panel (game/new_dialogue.cpp, 0x408d80-0x4099ac): all 6;
//!   - the conversation records' small members of game/unnamed_dialogue_table_0x4feb50.cpp (0x4feb50-0x500a22): 23
//!     (the table parser conversation::parse_table stays C++: TextFile and three NoRlsAllocPool locals with
//!     destructors, an EH frame; its two inline helpers are ported, made public under RUST_DIALOGUE).
//!
//! The data stays C++'s: the two boxes, the colours, the "more" / "end" text slots, dialogue_selected_topic, the panel's
//! button table, records, title, mode and built flag, the panel's position tables (extern under RUST_DIALOGUE), the
//! conversation records. Every call into other C++ goes through the glue's extern "C" shims (dialogue_cb_*,
//! modern/rust_dialogue.cpp). Virtual calls (the boxes' reset and layout, the records' draw) go through the C++ object's
//! vtable, as the C++ makes them, so they reach the same glue forwarders. Exports: rs_dialogue_<name>.
//!
//! The 64-bit layouts (dialogue_line's text and dialogue_action's name / flag are PTR32: 4 bytes, truncated on store
//! and zero-extended on read, as clang's __ptr32 __uptr) are asserted here and in engine/rust/dialogue_rust.h.
//!
//! Float semantics (-ffp-eval-method=double): the scroll step stays in double (D27236: the elapsed ms times the f32
//! constant 1/7, added to the f32 scroll in double and rounded once at the store); the compares of an int with the
//! f32 scroll are both widened to double; the visibility sum is `(f64)(f32)height + top + scroll`; the scaled bitmap
//! size is `(int)(w * scale + 0.5f)` in double, then cvttsd2si; `(int)scroll` is a truncation (cvtt).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): the box
//! rings `(first + i) % 64` (C remainder), line_fits / item_visible / item_y with any index (line_fits gets -1 when the
//! text box is empty: it reads inside the box object, as the 64-bit C++ does), dialogue_frame's and dialogue_draw's
//! `entry[i]` (not the ring index), `pos[resolution_index]`, `ui_bitmap_suffix_tga[ui_hires]`. The stack buffers of the
//! two record drawers are larger than the C++'s (rows of 0x400 bytes, 2048 segment slots): where the C++ would overflow its
//! 100-byte rows or 32 segment slots the Rust counts an event (E_ROW_OVERFLOW, E_SEG_OVERFLOW) and draws on.

use crate::glue::cvtt;
use core::ffi::{c_char, c_void};

// The function slots (the order of engine/rust/dialogue_rust.h's RS_DIALOGUE_* enum).
pub const C_SPLIT_QUOTES: usize = 0;
pub const C_BOX_LAYOUT: usize = 1;
pub const C_ALLOC_LABEL: usize = 2;
pub const C_FREE_LABEL: usize = 3;
pub const C_TOPIC_LAYOUT: usize = 4;
pub const C_LINE_INIT: usize = 5;
pub const C_LINE_DRAW: usize = 6;
pub const C_ENTRY_INIT: usize = 7;
pub const C_ENTRY_DRAW: usize = 8;
pub const C_BASE_RESET: usize = 9;
pub const C_SET_RECT: usize = 10;
pub const C_ADD_TEXT: usize = 11;
pub const C_FIRST_VISIBLE_LINE: usize = 12;
pub const C_LAST_VISIBLE_LINE: usize = 13;
pub const C_SCROLL_NEXT_PAGE: usize = 14;
pub const C_LINE_FITS: usize = 15;
pub const C_BOX_RESET: usize = 16;
pub const C_BOX_DRAW: usize = 17;
pub const C_TOPIC_ADD: usize = 18;
pub const C_ITEM_VISIBLE: usize = 19;
pub const C_ITEM_Y: usize = 20;
pub const C_TOPIC_RESET: usize = 21;
pub const C_TOPIC_DRAW: usize = 22;
pub const C_TOPIC_BOX_RESET: usize = 23;
pub const C_TOPIC_BOX_ADD_KIND3: usize = 24;
pub const C_SCREEN_OPEN: usize = 25;
pub const C_SCREEN_CLOSE: usize = 26;
pub const C_SHOW_LINE: usize = 27;
pub const C_LOAD_BITMAPS: usize = 28;
pub const C_INIT: usize = 29;
pub const C_LEAVE: usize = 30;
pub const C_FRAME: usize = 31;
pub const C_DRAW: usize = 32;
pub const C_MOUSE_IN_PANEL: usize = 33;
pub const C_SPEAKER_INIT: usize = 34;
pub const C_FIND_TOPIC: usize = 35;
pub const C_REFRESH_TOPIC_FLAGS: usize = 36;
pub const C_TOPIC_INIT: usize = 37;
pub const C_ADD_TOPIC: usize = 38;
pub const C_ADD_LINE: usize = 39;
pub const C_PUSH_ADD_TOPIC: usize = 40;
pub const C_PUSH_REMOVE_TOPIC: usize = 41;
pub const C_PUSH_ADD_INITIAL_TOPIC: usize = 42;
pub const C_PUSH_REMOVE_INITIAL_TOPIC: usize = 43;
pub const C_PUSH_HIDE_TOPIC: usize = 44;
pub const C_PUSH_UNHIDE_TOPIC: usize = 45;
pub const C_PUSH_HIDE_QUEST: usize = 46;
pub const C_PUSH_UNHIDE_QUEST: usize = 47;
pub const C_PUSH_SET_IMPORTANT: usize = 48;
pub const C_PUSH_CLEAR_IMPORTANT: usize = 49;
pub const C_PUSH_SET_HAIL_TOPIC: usize = 50;
pub const C_PARSE_CFLAGS: usize = 51;
pub const C_ACCEPT_LINE_KIND: usize = 52;
pub const C_ACCEPT_REF_KIND: usize = 53;
pub const C_ACTION_INIT: usize = 54;
pub const C_LINE_REC_INIT: usize = 55;
pub const C_APPEND_ACTION: usize = 56;
pub const C_COUNT: usize = 57;
// Events after the functions.
pub const E_ROW_OVERFLOW: usize = 57; // a wrapped row of 100 bytes or more (the C++'s char[16][100] overflows)
pub const E_SEG_OVERFLOW: usize = 58; // more than 32 quote segments in a row (the C++'s int[32] overflows)
pub const C_SLOTS: usize = 59;
rs_counters!(rs_dialogue_counters, DialogueCounters, C_SLOTS);


const RING: i32 = 64;
const LABELS: usize = 32;
const MAX_WRAP: i32 = 16;
const ROW: usize = 0x400; // the C++ rows are 100 bytes (see the index notes)
const SEG: usize = 2 * ROW; // a row of n bytes has at most 2n segments (the C++ has 32 slots)
const SCROLL_SPEED: f32 = 0.142857149; // 0x581c74
const KEY_ESC: i32 = 0x01;

// ---- The layouts (64-bit) ----------------------------------------------------------------------------------------

/// dialogue_box_base: 0x30 bytes.
#[repr(C)]
pub struct BoxBase {
    pub vptr: *const usize,
    pub x: i32,
    pub y: i32,
    pub scroll: f32,
    pub scroll_target: i32,
    pub w: i32,
    pub text_height: i32,
    pub lines: i32,
    pub first: i32,
    pub count: i32,
    pub timer: i32, // GameTimer
}
const _: () = assert!(core::mem::size_of::<BoxBase>() == 0x30);
const _: () = assert!(core::mem::offset_of!(BoxBase, scroll) == 0x10 && core::mem::offset_of!(BoxBase, scroll_target) == 0x14);
const _: () = assert!(core::mem::offset_of!(BoxBase, lines) == 0x20 && core::mem::offset_of!(BoxBase, count) == 0x28);
const _: () = assert!(core::mem::offset_of!(BoxBase, timer) == 0x2c);

/// dialogue_line: 0x28 bytes; text is PTR32.
#[repr(C)]
pub struct Line {
    pub vptr: *const usize,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub kind: i32,
    pub text: u32,
    pub talker: *mut c_void,
}
const _: () = assert!(core::mem::size_of::<Line>() == 0x28);
const _: () = assert!(core::mem::offset_of!(Line, text) == 0x18 && core::mem::offset_of!(Line, talker) == 0x20);

/// dialogue_label: 0x81 bytes.
#[repr(C)]
pub struct Label {
    pub used: u8,
    pub text: [u8; 0x80],
}
const _: () = assert!(core::mem::size_of::<Label>() == 0x81);

/// dialogue_box: 0x1a58 bytes.
#[repr(C)]
pub struct TextBox {
    pub base: BoxBase,
    pub line: [Line; 64],
    pub label: [Label; 32],
    pub unk: [u8; 4],
}
const _: () = assert!(core::mem::size_of::<TextBox>() == 0x1a58);
const _: () = assert!(core::mem::offset_of!(TextBox, line) == 0x30 && core::mem::offset_of!(TextBox, label) == 0xa30);

/// dialogue_topic_entry: 0x20 bytes.
#[repr(C)]
pub struct Entry {
    pub vptr: *const usize,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub state: i32,
    pub topic: *mut Topic,
}
const _: () = assert!(core::mem::size_of::<Entry>() == 0x20 && core::mem::offset_of!(Entry, topic) == 0x18);

/// dialogue_topic_list: 0x830 bytes.
#[repr(C)]
pub struct TopicList {
    pub base: BoxBase,
    pub entry: [Entry; 64],
}
const _: () = assert!(core::mem::size_of::<TopicList>() == 0x830);

/// conversation_speaker: 0x30 bytes.
#[repr(C)]
pub struct Speaker {
    pub next: *mut Speaker,
    pub flags: u16,
    pub move_in_time: u16,
    pub move_out_time: u16,
    pub pad: u16,
    pub name: *const c_char,
    pub topics: *mut Topic,
    pub topics_tail: *mut Topic,
    pub greeting: *mut Topic,
}
const _: () = assert!(core::mem::size_of::<Speaker>() == 0x30 && core::mem::offset_of!(Speaker, name) == 0x10);
const _: () = assert!(core::mem::offset_of!(Speaker, greeting) == 0x28);

/// conversation_topic: 0x88 bytes; lists[0..11] are add_topics .. set_hail_topics.
#[repr(C)]
pub struct Topic {
    pub next: *mut Topic,
    pub flags: u32,
    pub name: *const c_char,
    pub text: *const c_char,
    pub lines: *mut CLine,
    pub lines_tail: *mut CLine,
    pub lists: [*mut c_void; 11],
}
const _: () = assert!(core::mem::size_of::<Topic>() == 0x88 && core::mem::offset_of!(Topic, flags) == 8);
const _: () = assert!(core::mem::offset_of!(Topic, name) == 0x10 && core::mem::offset_of!(Topic, lines) == 0x20);
const _: () = assert!(core::mem::offset_of!(Topic, lists) == 0x30);

/// conversation_line: 0x28 bytes.
#[repr(C)]
pub struct CLine {
    pub next: *mut CLine,
    pub text: *const c_char,
    pub kind: i32,
    pub who: *const c_char,
    pub actions: *mut Action,
}
const _: () = assert!(core::mem::size_of::<CLine>() == 0x28 && core::mem::offset_of!(CLine, actions) == 0x20);

/// dialogue_action: 0x20 bytes; name and flag are PTR32.
#[repr(C)]
pub struct Action {
    pub name: u32,
    pub flag: u32,
    pub kind: i32,
    pub value: i32,
    pub species: i32,
    pub next: *mut Action,
}
const _: () = assert!(core::mem::size_of::<Action>() == 0x20 && core::mem::offset_of!(Action, next) == 0x18);

/// ui_button_def: 0x40 bytes.
#[repr(C)]
pub struct ButtonDef {
    pub name: [c_char; 0x24],
    pub pos: [[i32; 2]; 3],
    pub flags: i32,
}
const _: () = assert!(core::mem::size_of::<ButtonDef>() == 0x40 && core::mem::offset_of!(ButtonDef, pos) == 0x24);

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

// The next pointer of the three reference kinds (conversation_topic_ref +0x10, quest and speaker refs +0x8).
const TOPIC_REF_NEXT: usize = 0x10;
const SMALL_REF_NEXT: usize = 0x8;

// conversation_db: speaker +0x408, topic +0x410, journal_updated +0x458 (conversation_rust.h asserts the class).
const DB_SPEAKER: usize = 0x408;
const DB_TOPIC: usize = 0x410;
const DB_JOURNAL_UPDATED: usize = 0x458;

const CFLAG_NO_ABORT: u16 = 0x04;
const CTOPIC_LISTED_FRESH: u32 = 0x02 | 0x10;

// ---- Pure helpers (also used by cargo test) -----------------------------------------------------------------------

/// The scroll step of the two box drawers (D27236): the elapsed ms times 1/7 in double, added to the f32 scroll in
/// double, rounded once; then the clamp at the target. Returns the new scroll.
#[inline(always)]
pub fn scroll_step(scroll: f32, target_i: i32, elapsed: i32) -> f32 {
    scroll_by(scroll, target_i, elapsed as f64 * SCROLL_SPEED as f64)
}
fn scroll_by(scroll: f32, target_i: i32, step: f64) -> f32 {
    let target = target_i as f32;
    let mut s = scroll;
    if s < target {
        s = (s as f64 + step) as f32;
        if s > target {
            s = target;
        }
    } else {
        s = (s as f64 - step) as f32;
        if s < target {
            s = target;
        }
    }
    s
}

/// The scaled bitmap size: `(int)(w * scale + 0.5f)` in double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// C's `a % 64` on ints (truncating remainder; wrapping for i32::MIN).
#[inline(always)]
fn ring(a: i32) -> i32 {
    a.wrapping_rem(RING)
}

unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn strchr(s: *const u8, c: u8) -> *const u8 {
    let mut p = s;
    loop {
        if *p == c {
            return p;
        }
        if *p == 0 {
            return core::ptr::null();
        }
        p = p.add(1);
    }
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
unsafe fn strcat(d: *mut u8, s: *const u8) {
    strcpy(d.add(strlen(d)), s);
}
/// strncpy: at most n bytes, the rest padded with zeros.
unsafe fn strncpy(d: *mut u8, s: *const u8, n: i32) {
    let mut i = 0;
    let mut end = false;
    while i < n {
        let c = if end { 0 } else { *s.add(i as usize) };
        if c == 0 {
            end = true;
        }
        *d.add(i as usize) = c;
        i += 1;
    }
}
unsafe fn strcmp_eq(a: *const u8, b: *const u8) -> bool {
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

/// dialogue_line::split_quotes 0x4d68c0: the segments of one wrapped line in and out of double quotes.
pub unsafe fn split_quotes(n: *mut i32, lengths: *mut i32, starts: *mut i32, text: *const u8, in_quote: bool) -> bool {
    count(C_SPLIT_QUOTES);
    let count = n;
    let mut quoted = in_quote || *text == b'"';
    let mut p = text;
    *count = 0;
    if *p != 0 {
        loop {
            let c = *count as isize;
            *starts.offset(c) = p.offset_from(text) as i32;
            if quoted {
                let q = if *count == 0 && in_quote { strchr(p, b'"') } else { strchr(p.add(1), b'"') };
                if !q.is_null() {
                    *lengths.offset(c) = (q.offset_from(p) + 1) as i32;
                    quoted = false;
                } else {
                    *lengths.offset(c) = strlen(p) as i32;
                }
            } else {
                let q = strchr(p, b'"');
                if !q.is_null() {
                    *lengths.offset(c) = q.offset_from(p) as i32;
                    quoted = true;
                } else {
                    *lengths.offset(c) = strlen(p) as i32;
                }
            }
            p = p.offset(*lengths.offset(c) as isize);
            *count += 1;
            if *p == 0 {
                break;
            }
        }
    }
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_is_double() {
        // The f32-rounded step of the old 64-bit build gives other values for some elapsed times.
        let mut found = 0;
        for e in 1..200 {
            let old_step = (e as f64 * SCROLL_SPEED as f64) as f32;
            let old = (-37.25f32 as f64 + old_step as f64) as f32;
            if old != scroll_step(-37.25, 100, e) && old < 100.0 {
                found += 1;
            }
        }
        assert!(found > 0);
        assert_eq!(scroll_step(0.0, 10, 1000), 10.0);
        assert_eq!(scroll_step(0.0, -10, 1000), -10.0);
    }
    #[test]
    fn quotes() {
        let mut n = 0;
        let mut l = [0i32; 8];
        let mut s = [0i32; 8];
        let t = b"ab \"cd\" ef\0";
        let q = unsafe { split_quotes(&mut n, l.as_mut_ptr(), s.as_mut_ptr(), t.as_ptr(), false) };
        assert_eq!((n, l[0], l[1], l[2], s[1], q), (3, 3, 4, 3, 3, false));
        let t2 = b"go on\" x\0";
        let q2 = unsafe { split_quotes(&mut n, l.as_mut_ptr(), s.as_mut_ptr(), t2.as_ptr(), true) };
        assert_eq!((n, l[0], l[1], q2), (2, 6, 2, false));
        assert_eq!(ring(-1), -1);
        assert_eq!(scaled_size(100, 2.5), 250);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ptr::{addr_of, addr_of_mut, null_mut};

extern "C" {
    // The dialogue box unit's data.
    static mut dialogue_text_box: TextBox;
    static mut dialogue_topic_box: TopicList;
    static mut dialogue_selected_topic: i32;
    static mut dialogue_color_blue: u8; // Color: only the address is passed
    static mut dialogue_color_green: u8;
    static mut dialogue_color_red: u8;
    static mut dialogue_color_gray: u8;
    static mut dialogue_color_yellow: u8;
    static mut dialogue_color_highlight: u8;
    static dialogue_more_text: *mut *mut c_char;
    static dialogue_end_text: *mut *mut c_char;
    // The panel's data (game/new_dialogue.cpp; the position tables are extern under RUST_DIALOGUE).
    static mut dialogue_title: [u8; 64];
    static mut dialogue_buttons: [ButtonState; 2];
    static mut dialogue_button_table: [ButtonDef; 2];
    static mut dialogue_topic_box_built: bool;
    static mut dialogue_mode: i32;
    static dialogue_title_pos: [[i32; 2]; 3];
    static dialogue_text_pos: [[i32; 2]; 3];
    static dialogue_text_lines: [i32; 3];
    static dialogue_topic_pos: [[i32; 2]; 3];
    static dialogue_topic_lines: [i32; 3];
    static dialogue_up_arrow: [u8; 2];
    static dialogue_down_arrow: [u8; 2];
    static dialogue_up_arrow_pos: [[i32; 2]; 3];
    static dialogue_down_arrow_pos: [[i32; 2]; 3];
    // Other units' data.
    static mut game_mouse_z: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const u8; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static mut ui_color_highlight: u8;
    static mut ui_color_text: u8;
    static mut conversation_db: u8;

    // The glue's shims (modern/rust_dialogue.cpp).
    #[link_name = "rs_gr2d_get_font_height"] fn dialogue_cb_gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_gr2d_set_color"] fn dialogue_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn dialogue_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn dialogue_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z16ui_mouse_get_posPiS_S_"] fn dialogue_cb_mouse_get_pos(x: *mut i32, y: *mut i32, z: *mut i32) -> i32;
    #[link_name = "rs_localize_topic_name"] fn dialogue_cb_localize_topic_name(name: *const u8) -> *mut u8;
    #[link_name = "rs_mem_time_gt_SetTimeout"] fn dialogue_cb_timer_set_timeout(t: *mut i32, ms: i32);
    #[link_name = "rs_mem_time_gt_invalidate"] fn dialogue_cb_timer_invalidate(t: *mut i32);
    #[link_name = "rs_ui_core_interface_set_screen"] fn dialogue_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[link_name = "rs_ui_core_ui_get_scale"] fn dialogue_cb_ui_get_scale() -> f32;
    #[link_name = "rs_ui_gadget_progress_update"] fn dialogue_cb_progress_update(flags: i32) -> bool;
    #[link_name = "rs_bitmaps_load"] fn dialogue_cb_bm_load(name: *const u8, path: i32, unk: i32) -> i32;
    #[link_name = "rs_bitmaps_get_dimensions"] fn dialogue_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[link_name = "rs_ui_core_ui_bitmap_scaled"] fn dialogue_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[link_name = "rs_ui_core_hud_show_message"] fn dialogue_cb_hud_show_message(text: *const c_char);
    #[link_name = "rs_ui_core_point_in_rect"] fn dialogue_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn dialogue_cb_mouse_was_pressed(button: i32) -> bool;
    fn dialogue_cb_end_cleanup(open_shop: bool);
    #[link_name = "rs_object_life_empty_function"] fn dialogue_cb_empty_function();
    #[link_name = "rs_game_sound_sound_play_2d"] fn dialogue_cb_sound_play_2d(sound: i32, volume: f32) -> i32;
    fn dialogue_cb_request_end();
    fn dialogue_cb_choose_topic(t: *mut Topic);
    fn dialogue_cb_stricmp(a: *const u8, b: *const u8) -> i32;
}
#[inline(always)]
unsafe fn dialogue_cb_gr_split_str(len: *mut i32, off: *mut i32, s: *const u8, max_w: i32, max_lines: i32, ignore: c_char, font: i32) -> i32 { let _size = crate::text_size::Scope::at(crate::text_size::talk()); crate::gr2d::rs_gr2d_split_str(len, off, s.cast(), max_w, max_lines, ignore, font) }
#[inline(always)]
unsafe fn dialogue_cb_gr_set_color_ptr(c: *mut u8) { crate::gr2d::rs_gr2d_set_color_ptr(c.cast_const().cast()) }
#[inline(always)]
unsafe fn dialogue_cb_gr_string(x: i32, y: i32, s: *const u8, font: i32, mode: u32) { let _size = crate::text_size::Scope::at(crate::text_size::talk()); crate::features::widescreen::ui_gr_string(x, y, s.cast(), font, mode) }
#[inline(always)]
unsafe fn dialogue_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const u8, len: i32, font: i32) { let _size = crate::text_size::Scope::at(crate::text_size::talk()); crate::gr2d::rs_gr2d_get_string_size(w, h, s.cast(), len, font) }
#[inline(always)]
unsafe fn dialogue_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut u8 { crate::localize::rs_localize_string_or_invalid(p.cast()) }
#[inline(always)]
unsafe fn dialogue_cb_timer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const()) }
#[inline(always)]
unsafe fn dialogue_cb_timer_get_elapsed(t: *mut i32) -> i32 { crate::mem_time::rs_mem_time_gt_GetElapsedTime(t.cast_const()) }
#[inline(always)]
unsafe fn dialogue_cb_tf_peek(tf: *mut c_void, s: *const u8) -> bool { crate::parse_strings::rs_parse_strings_Peek(tf.cast(), s.cast()) }
#[inline(always)]
unsafe fn dialogue_cb_tf_accept(tf: *mut c_void, s: *const u8) -> bool { crate::parse_strings::rs_parse_strings_Accept(tf.cast(), s.cast()) }
#[inline(always)]
unsafe fn dialogue_cb_tf_parse_string(tf: *mut c_void, dest: *mut u8, size: i32, open: c_char, close: c_char) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(tf.cast(), dest.cast(), size, open, close) }
#[inline(always)]
unsafe fn dialogue_cb_tf_close(tf: *mut c_void) { crate::parse_strings::rs_parse_strings_Close(tf.cast()) }

macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr()
    };
}

#[inline(always)]
unsafe fn font_h() -> i32 {
    let _size = crate::text_size::Scope::at(crate::text_size::talk());
    dialogue_cb_gr_get_font_height(-1)
}

#[inline(always)]
unsafe fn tb() -> *mut TextBox {
    addr_of_mut!(dialogue_text_box)
}
#[inline(always)]
unsafe fn tl() -> *mut TopicList {
    addr_of_mut!(dialogue_topic_box)
}
#[inline(always)]
unsafe fn line_at(b: *mut TextBox, i: i32) -> *mut Line {
    (addr_of_mut!((*b).line) as *mut Line).offset(i as isize)
}
#[inline(always)]
unsafe fn entry_at(b: *mut TopicList, i: i32) -> *mut Entry {
    (addr_of_mut!((*b).entry) as *mut Entry).offset(i as isize)
}
#[inline(always)]
unsafe fn label_at(b: *mut TextBox, i: usize) -> *mut Label {
    (addr_of_mut!((*b).label) as *mut Label).add(i)
}
#[inline(always)]
unsafe fn res() -> isize {
    resolution_index as isize
}
#[inline(always)]
unsafe fn pos2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    *((t as *const [i32; 2]).offset(res()) as *const i32).add(k)
}
/// pos2 in the size of the conversation's texts (text_size.rs).
#[inline(always)]
unsafe fn at2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    crate::text_size::scaled(pos2(t, k), crate::text_size::talk())
}
#[inline(always)]
unsafe fn pos1(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(res())
}
#[inline(always)]
unsafe fn btn(i: usize) -> *mut ButtonState {
    (addr_of_mut!(dialogue_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn ptr32(v: u32) -> *const u8 {
    v as usize as *const u8
}
/// The vtable slot `slot` of a C++ object (x64: `this` in the first argument).
#[inline(always)]
unsafe fn vslot(obj: *mut c_void, slot: usize) -> usize {
    let vptr = *(obj as *const *const usize);
    *vptr.add(slot)
}
unsafe fn vcall0(obj: *mut c_void, slot: usize) {
    let f: unsafe extern "C" fn(*mut c_void) = core::mem::transmute(vslot(obj, slot));
    f(obj)
}
unsafe fn vcall1(obj: *mut c_void, slot: usize, a: i32) {
    let f: unsafe extern "C" fn(*mut c_void, i32) = core::mem::transmute(vslot(obj, slot));
    f(obj, a)
}

// The conversation's records the panel tests (D27237: the typed records' flag words).
unsafe fn db_no_abort() -> bool {
    let s = *((addr_of_mut!(conversation_db) as *mut u8).add(DB_SPEAKER) as *const *const Speaker);
    ((*s).flags & CFLAG_NO_ABORT) != 0
}
unsafe fn db_topic_flag(bit: u32) -> bool {
    let t = *((addr_of_mut!(conversation_db) as *mut u8).add(DB_TOPIC) as *const *const Topic);
    ((*t).flags >> bit) & 1 != 0
}
unsafe fn db_farewell() -> bool {
    db_topic_flag(2)
}
unsafe fn db_shop() -> bool {
    db_topic_flag(6)
}

// ---- The records ---------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_split_quotes(_this: *mut Line, n: *mut i32, lengths: *mut i32, starts: *mut i32,
                                                  text: *const u8, _max: i32, in_quote: bool) -> bool {
    split_quotes(n, lengths, starts, text, in_quote)
}

unsafe fn box_layout(this: *mut TextBox) {
    count(C_BOX_LAYOUT);
    (*this).base.text_height = 0;
    let mut i = 0;
    while i < (*this).base.count {
        let l = line_at(this, ring((*this).base.first.wrapping_add(i)));
        (*l).top = (*this).base.text_height;
        (*this).base.text_height = (*this).base.text_height.wrapping_add((*l).height);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_box_layout(this: *mut TextBox) {
    box_layout(this)
}

unsafe fn alloc_label(this: *mut TextBox) -> *mut Label {
    count(C_ALLOC_LABEL);
    for i in 0..LABELS {
        if (*label_at(this, i)).used == 0 {
            return label_at(this, i);
        }
    }
    null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_alloc_label(this: *mut TextBox) -> *mut Label {
    alloc_label(this)
}

unsafe fn free_label(this: *mut TextBox, text: *const u8) {
    count(C_FREE_LABEL);
    for i in 0..LABELS {
        let lb = label_at(this, i);
        if addr_of!((*lb).text) as *const u8 == text {
            (*lb).used = 0;
            (*lb).text[0] = 0;
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_free_label(this: *mut TextBox, text: *const u8) {
    free_label(this, text)
}

unsafe fn topic_layout(this: *mut TopicList) {
    count(C_TOPIC_LAYOUT);
    (*this).base.text_height = 0;
    let mut i = 0;
    while i < (*this).base.count {
        let e = entry_at(this, ring((*this).base.first.wrapping_add(i)));
        (*e).top = (*this).base.text_height;
        (*this).base.text_height = (*this).base.text_height.wrapping_add((*e).height);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_layout(this: *mut TopicList) {
    topic_layout(this)
}

unsafe fn line_init(this: *mut Line, text: *const u8, width: i32, kind: i32, talker: *mut c_void) {
    count(C_LINE_INIT);
    let mut lengths = [0i32; MAX_WRAP as usize];
    let mut offsets = [0i32; MAX_WRAP as usize];
    (*this).width = width;
    (*this).text = text as usize as u32;
    (*this).kind = kind;
    (*this).talker = if kind == 0 || kind == 2 { talker } else { null_mut() };
    if !text.is_null() && kind == 2 {
        (*this).text = dialogue_cb_localize_topic_name(text) as usize as u32;
    }
    if (*this).text != 0 {
        let n = dialogue_cb_gr_split_str(lengths.as_mut_ptr(), offsets.as_mut_ptr(), ptr32((*this).text), (*this).width, MAX_WRAP, 0, -1);
        (*this).height = font_h().wrapping_mul(n);
    } else {
        (*this).height = font_h();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_line_init(this: *mut Line, text: *const u8, width: i32, kind: i32, talker: *mut c_void) {
    line_init(this, text, width, kind, talker)
}

/// The wrapped rows of a text (gr_split_str, then each row copied with strncpy and terminated). Counts a row the C++'s
/// 100-byte rows would overflow.
unsafe fn wrap_rows(rows: &mut [[u8; ROW]; MAX_WRAP as usize], text: *const u8, width: i32) -> i32 {
    let mut lengths = [0i32; MAX_WRAP as usize];
    let mut offsets = [0i32; MAX_WRAP as usize];
    let n = dialogue_cb_gr_split_str(lengths.as_mut_ptr(), offsets.as_mut_ptr(), text, width, MAX_WRAP, 0, -1);
    let mut i = 0;
    while i < n {
        let len = lengths[i as usize];
        if len >= 100 {
            count(E_ROW_OVERFLOW);
        }
        let len = len.clamp(0, ROW as i32 - 1);
        strncpy(rows[i as usize].as_mut_ptr(), text.offset(offsets[i as usize] as isize), len);
        rows[i as usize][len as usize] = 0;
        i += 1;
    }
    n
}

unsafe fn line_draw(this: *mut Line, scroll: i32) {
    count(C_LINE_DRAW);
    let mut rows = [[0u8; ROW]; MAX_WRAP as usize];
    let mut segment = [0u8; ROW];
    let mut seg_lengths = [0i32; SEG];
    let mut seg_starts = [0i32; SEG];
    let fh = font_h();
    if (*this).text == 0 {
        return;
    }
    let n = wrap_rows(&mut rows, ptr32((*this).text), (*this).width);
    if (*this).kind == 0 {
        let mut in_quote = false;
        let mut i = 0;
        while i < n {
            let row = rows[i as usize].as_ptr();
            let mut quoted = in_quote || *row == b'"';
            let mut segs = 0i32;
            in_quote = split_quotes(&mut segs, seg_lengths.as_mut_ptr(), seg_starts.as_mut_ptr(), row, in_quote);
            if segs > 32 {
                count(E_SEG_OVERFLOW);
            }
            let mut x = 0i32;
            let line_y = i.wrapping_mul(fh).wrapping_add((*this).top).wrapping_add(scroll);
            let mut j = 0;
            while j < segs {
                let len = seg_lengths[j as usize].clamp(0, ROW as i32 - 1);
                strncpy(segment.as_mut_ptr(), row.offset(seg_starts[j as usize] as isize), len);
                segment[len as usize] = 0;
                if quoted {
                    dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_blue));
                } else {
                    dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_green));
                }
                let px = x;
                dialogue_cb_gr_string(px, line_y, segment.as_ptr(), -1, gr_bitmap_wrap_mode);
                let (mut w, mut h) = (0i32, 0i32);
                dialogue_cb_gr_get_string_size(&mut w, &mut h, segment.as_ptr(), -1, -1);
                x = x.wrapping_add(w);
                quoted = !quoted;
                j += 1;
            }
            i += 1;
        }
    } else {
        match (*this).kind {
            1 => dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_red)),
            2 => dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_gray)),
            _ => return,
        }
        let mut i = 0;
        while i < n {
            dialogue_cb_gr_string(0, i.wrapping_mul(fh).wrapping_add((*this).top).wrapping_add(scroll), rows[i as usize].as_ptr(), -1,
                                  gr_bitmap_wrap_mode);
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_line_draw(this: *mut Line, scroll: i32) {
    line_draw(this, scroll)
}

unsafe fn entry_init(this: *mut Entry, topic: *mut Topic, width: i32, state: i32) {
    count(C_ENTRY_INIT);
    let mut lengths = [0i32; MAX_WRAP as usize];
    let mut offsets = [0i32; MAX_WRAP as usize];
    (*this).topic = topic;
    (*this).width = width;
    (*this).state = state;
    if !topic.is_null() && !(*topic).name.is_null() {
        let text = dialogue_cb_localize_topic_name((*topic).text as *const u8);
        let n = dialogue_cb_gr_split_str(lengths.as_mut_ptr(), offsets.as_mut_ptr(), text, (*this).width, MAX_WRAP, 0, -1);
        (*this).height = font_h().wrapping_mul(n);
    } else {
        (*this).height = font_h();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_entry_init(this: *mut Entry, topic: *mut Topic, width: i32, state: i32) {
    entry_init(this, topic, width, state)
}

/// The "more" (5) / "end" (6) button of a topic entry: highlighted when the mouse is over the text at the topic box's
/// origin (FIXED_BUILD K292 ConversationHover: the bottom test compares the mouse y, as the click test does).
unsafe fn entry_draw_button(this: *mut Entry, scroll: i32, slot: *mut *mut c_char) {
    let (mut mx, mut my, mut w, mut h) = (0i32, 0i32, 0i32, 0i32);
    dialogue_cb_mouse_get_pos(&mut mx, &mut my, addr_of_mut!(game_mouse_z));
    dialogue_cb_gr_get_string_size(&mut w, &mut h, dialogue_cb_localize_string_or_invalid(slot), -1, -1);
    let b = tl();
    if mx >= (*b).base.x && mx < (*b).base.x.wrapping_add(w) && my >= (*b).base.y && my < (*b).base.y.wrapping_add(h) {
        dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_highlight));
    } else {
        dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_gray));
    }
    dialogue_cb_gr_string(0, (*this).top.wrapping_add(scroll), dialogue_cb_localize_string_or_invalid(slot), -1, gr_bitmap_wrap_mode);
}

unsafe fn entry_draw(this: *mut Entry, scroll: i32) {
    count(C_ENTRY_DRAW);
    let mut rows = [[0u8; ROW]; MAX_WRAP as usize];
    let fh = font_h();
    match (*this).state {
        3 | 4 => {
            if (*this).topic.is_null() {
                return;
            }
            let s = dialogue_cb_localize_topic_name((*(*this).topic).text as *const u8);
            let wd = (*this).width;
            let n = wrap_rows(&mut rows, s, wd);
            if (*this).state == 3 {
                dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_gray));
            } else {
                dialogue_cb_gr_set_color_ptr(addr_of_mut!(dialogue_color_yellow));
            }
            let mut i = 0;
            while i < n {
                dialogue_cb_gr_string(0, i.wrapping_mul(fh).wrapping_add((*this).top).wrapping_add(scroll), rows[i as usize].as_ptr(), -1,
                                      gr_bitmap_wrap_mode);
                i += 1;
            }
        }
        5 => entry_draw_button(this, scroll, dialogue_more_text),
        6 => entry_draw_button(this, scroll, dialogue_end_text),
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_entry_draw(this: *mut Entry, scroll: i32) {
    entry_draw(this, scroll)
}

// ---- The boxes -----------------------------------------------------------------------------------------------------

unsafe fn base_reset(this: *mut BoxBase) {
    count(C_BASE_RESET);
    (*this).scroll = 0.0;
    (*this).scroll_target = 0;
    (*this).text_height = 0;
    (*this).first = 0;
    (*this).count = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_base_reset(this: *mut BoxBase) {
    base_reset(this)
}

unsafe fn set_rect(this: *mut BoxBase, x: i32, y: i32, w: i32, lines: i32) {
    count(C_SET_RECT);
    (*this).x = x;
    (*this).y = y;
    (*this).w = w;
    (*this).lines = lines;
    vcall0(this as *mut c_void, 0); // virtual reset
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_set_rect(this: *mut BoxBase, x: i32, y: i32, w: i32, lines: i32) {
    set_rect(this, x, y, w, lines)
}

unsafe fn add_text(this: *mut TextBox, text: *const u8, kind: i32, spacer: bool, talker: *mut c_void) -> *mut Line {
    count(C_ADD_TEXT);
    let b = addr_of_mut!((*this).base);
    // an empty line between two texts
    if spacer && (*b).count > 0 {
        if (*b).count == RING {
            let f = line_at(this, (*b).first);
            (*b).scroll = ((*b).scroll as f64 + (*f).height as f64) as f32;
            (*b).scroll_target = (*b).scroll_target.wrapping_add((*f).height);
            if (*f).kind == 1 {
                free_label(this, ptr32((*f).text));
            }
            line_init(f, core::ptr::null(), (*b).w, kind, null_mut());
            (*b).first = ring((*b).first.wrapping_add(1));
        } else {
            line_init(line_at(this, ring((*b).first.wrapping_add((*b).count))), core::ptr::null(), (*b).w, kind, null_mut());
            (*b).count += 1;
        }
    }
    if (*b).count == RING {
        // the oldest line goes
        // RUST_FIX: K293. The original gives the new line no speaker (0) in this branch, so nobody talked from the 65th line on.
        let f = line_at(this, (*b).first);
        (*b).scroll = ((*b).scroll as f64 + (*f).height as f64) as f32;
        (*b).scroll_target = (*b).scroll_target.wrapping_add((*f).height);
        if (*f).kind == 1 {
            free_label(this, ptr32((*f).text));
        }
        if kind == 1 {
            let lb = alloc_label(this);
            if lb.is_null() {
                return null_mut();
            }
            strcpy(addr_of_mut!((*lb).text) as *mut u8, text);
            (*lb).used = 1;
            line_init(f, addr_of!((*lb).text) as *const u8, (*b).w, 1, talker);
        } else {
            line_init(f, text, (*b).w, kind, talker);
        }
        let l = line_at(this, (*b).first);
        (*b).first = ring((*b).first.wrapping_add(1));
        vcall0(this as *mut c_void, 2); // virtual layout
        return l;
    }
    let l;
    if kind == 1 {
        let lb = alloc_label(this);
        if lb.is_null() {
            return null_mut();
        }
        strcpy(addr_of_mut!((*lb).text) as *mut u8, text);
        (*lb).used = 1;
        l = line_at(this, ring((*b).first.wrapping_add((*b).count)));
        line_init(l, addr_of!((*lb).text) as *const u8, (*b).w, 1, talker);
    } else {
        l = line_at(this, ring((*b).first.wrapping_add((*b).count)));
        line_init(l, text, (*b).w, kind, talker);
    }
    (*b).count += 1;
    vcall0(this as *mut c_void, 2);
    l
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_add_text(this: *mut TextBox, text: *const u8, kind: i32, spacer: bool, talker: *mut c_void) -> *mut Line {
    add_text(this, text, kind, spacer, talker)
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_first_visible_line(this: *mut TextBox) -> i32 {
    count(C_FIRST_VISIBLE_LINE);
    let top_y = cvtt((*this).base.scroll as f64).wrapping_neg();
    let mut i = 0;
    while i < (*this).base.count {
        let l = line_at(this, ring((*this).base.first.wrapping_add(i)));
        if (*l).text != 0 && (*l).height.wrapping_add((*l).top) > top_y {
            return i;
        }
        i += 1;
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_last_visible_line(this: *mut TextBox) -> i32 {
    count(C_LAST_VISIBLE_LINE);
    let page = font_h().wrapping_mul((*this).base.lines);
    let bottom = page.wrapping_sub(cvtt((*this).base.scroll as f64));
    let mut last = -1;
    let mut i = 0;
    while i < (*this).base.count {
        let idx = ring((*this).base.first.wrapping_add(i));
        if (*line_at(this, idx)).top >= bottom {
            return last;
        }
        last = idx;
        i += 1;
    }
    last
}

unsafe fn scroll_next_page(this: *mut TextBox) {
    count(C_SCROLL_NEXT_PAGE);
    let b = addr_of_mut!((*this).base);
    (*b).scroll_target = cvtt((*b).scroll as f64).wrapping_sub(font_h().wrapping_mul((*b).lines));
    let lim = font_h().wrapping_mul((*b).lines).wrapping_sub((*b).text_height);
    if !((*b).scroll_target > lim) {
        (*b).scroll_target = lim;
    }
    if !((*b).scroll_target < 0) {
        (*b).scroll_target = 0;
    }
    let mut i = 0;
    while i < (*b).count {
        let idx = ring((*b).first.wrapping_add(i));
        let l = line_at(this, idx);
        let neg = (*b).scroll_target.wrapping_neg();
        if neg >= (*l).top && neg < (*l).top.wrapping_add((*l).height) {
            // a page that starts on a spacer starts on the line after it
            if (*l).text == 0 {
                (*b).scroll_target = (*line_at(this, ring(idx.wrapping_add(1)))).top.wrapping_neg();
            }
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_scroll_next_page(this: *mut TextBox) {
    scroll_next_page(this)
}

unsafe fn line_fits(this: *mut TextBox, i: i32) -> bool {
    count(C_LINE_FITS);
    let l = line_at(this, i);
    let visible = font_h().wrapping_mul((*this).base.lines);
    cvtt((*this).base.scroll as f64).wrapping_add((*l).height).wrapping_add((*l).top) <= visible
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_line_fits(this: *mut TextBox, i: i32) -> bool {
    line_fits(this, i)
}

unsafe fn box_reset(this: *mut TextBox) {
    count(C_BOX_RESET);
    base_reset(addr_of_mut!((*this).base));
    for i in 0..LABELS {
        let lb = label_at(this, i);
        (*lb).used = 0;
        (*lb).text[0] = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_box_reset(this: *mut TextBox) {
    box_reset(this)
}

/// The scroll animation and the clip of the two box drawers; then each record's draw (vtable slot 0) when visible.
unsafe fn draw_records(b: *mut BoxBase, record: unsafe fn(i32) -> *mut c_void, record_top_height: unsafe fn(*mut c_void) -> (i32, i32)) {
    if (*b).count <= 0 {
        return;
    }
    let t = addr_of_mut!((*b).timer);
    if dialogue_cb_timer_elapsed(t) && ((*b).scroll_target as f64) != ((*b).scroll as f64) {
        let e = dialogue_cb_timer_get_elapsed(t);
        // larger lines go by faster, so that a page takes as long as in the original (text_size.rs; 1 at TextSize=100)
        (*b).scroll = scroll_by((*b).scroll, (*b).scroll_target, e as f64 * SCROLL_SPEED as f64 * crate::text_size::talk() as f64);
    }
    if ((*b).scroll_target as f64) != ((*b).scroll as f64) {
        dialogue_cb_timer_set_timeout(t, 0);
    } else {
        dialogue_cb_timer_invalidate(t);
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    dialogue_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    dialogue_cb_gr_set_clip((*b).x, (*b).y, (*b).w, font_h().wrapping_mul((*b).lines));
    let mut i = 0;
    while i < (*b).count {
        let r = record(ring(i.wrapping_add((*b).first)));
        let visible = font_h().wrapping_mul((*b).lines);
        let (top, height) = record_top_height(r);
        if (visible as f64) > ((*b).scroll as f64) && ((height as f32) as f64 + top as f64 + (*b).scroll as f64) >= 0.0 {
            vcall1(r, 0, cvtt((*b).scroll as f64));
        }
        i += 1;
    }
    dialogue_cb_gr_set_clip(cx, cy, cw, ch);
}

static mut DRAW_BOX: *mut TextBox = null_mut();
static mut DRAW_LIST: *mut TopicList = null_mut();
unsafe fn box_record(i: i32) -> *mut c_void {
    line_at(DRAW_BOX, i) as *mut c_void
}
unsafe fn list_record(i: i32) -> *mut c_void {
    entry_at(DRAW_LIST, i) as *mut c_void
}
unsafe fn line_top_height(r: *mut c_void) -> (i32, i32) {
    let l = r as *mut Line;
    ((*l).top, (*l).height)
}
unsafe fn entry_top_height(r: *mut c_void) -> (i32, i32) {
    let e = r as *mut Entry;
    ((*e).top, (*e).height)
}

unsafe fn box_draw(this: *mut TextBox) {
    count(C_BOX_DRAW);
    let saved = DRAW_BOX;
    DRAW_BOX = this;
    draw_records(addr_of_mut!((*this).base), box_record, line_top_height);
    DRAW_BOX = saved;
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_box_draw(this: *mut TextBox) {
    box_draw(this)
}

unsafe fn topic_add(this: *mut TopicList, topic: *mut Topic, kind: i32) -> *mut Entry {
    count(C_TOPIC_ADD);
    let b = addr_of_mut!((*this).base);
    let e;
    if (*b).count == RING {
        let f = entry_at(this, (*b).first);
        (*b).scroll = ((*b).scroll as f64 + (*f).height as f64) as f32;
        (*b).scroll_target = (*b).scroll_target.wrapping_add((*f).height);
        entry_init(f, topic, (*b).w, kind);
        e = f;
        (*b).first = ring((*b).first.wrapping_add(1));
    } else {
        e = entry_at(this, ring((*b).first.wrapping_add((*b).count)));
        entry_init(e, topic, (*b).w, kind);
        (*b).count += 1;
    }
    vcall0(this as *mut c_void, 2); // virtual layout
    e
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_add(this: *mut TopicList, topic: *mut Topic, kind: i32) -> *mut Entry {
    topic_add(this, topic, kind)
}

unsafe fn item_visible(this: *mut TopicList, item: i32) -> bool {
    count(C_ITEM_VISIBLE);
    let e = entry_at(this, item);
    let bottom = cvtt((*this).base.scroll as f64).wrapping_add((*e).height).wrapping_add((*e).top);
    bottom > 0 && bottom <= font_h().wrapping_mul((*this).base.lines)
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_item_visible(this: *mut TopicList, item: i32) -> bool {
    item_visible(this, item)
}

unsafe fn item_y(this: *mut TopicList, item: i32) -> i32 {
    count(C_ITEM_Y);
    cvtt((*this).base.scroll as f64).wrapping_add((*entry_at(this, item)).top)
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_item_y(this: *mut TopicList, item: i32) -> i32 {
    item_y(this, item)
}

unsafe fn topic_reset(this: *mut TopicList) {
    count(C_TOPIC_RESET);
    base_reset(addr_of_mut!((*this).base))
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_reset(this: *mut TopicList) {
    topic_reset(this)
}

unsafe fn topic_draw(this: *mut TopicList) {
    count(C_TOPIC_DRAW);
    let saved = DRAW_LIST;
    DRAW_LIST = this;
    draw_records(addr_of_mut!((*this).base), list_record, entry_top_height);
    DRAW_LIST = saved;
}
#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_draw(this: *mut TopicList) {
    topic_draw(this)
}

// ---- The free helpers ----------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_box_reset() {
    count(C_TOPIC_BOX_RESET);
    topic_reset(tl())
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_box_add_kind3(topic: *mut Topic) -> i32 {
    count(C_TOPIC_BOX_ADD_KIND3);
    topic_add(tl(), topic, 3);
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_screen_open(name: *const c_char) {
    count(C_SCREEN_OPEN);
    let mut arg = name;
    dialogue_cb_interface_set_screen(13, addr_of_mut!(arg) as *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_screen_close() {
    count(C_SCREEN_CLOSE);
    dialogue_cb_interface_set_screen(0, null_mut());
}

/// Round 22, for history.rs: a topic's text in the player's language.
pub unsafe fn topic_text(name: *const u8) -> *const u8 {
    dialogue_cb_localize_topic_name(name)
}
/// ... and how many of the box's texts come after the page that is shown (or scrolled to).
pub unsafe fn unread() -> usize {
    let t = tb();
    let b = addr_of!((*t).base);
    let bottom = font_h().wrapping_mul((*b).lines).wrapping_sub((*b).scroll_target);
    (0..(*b).count).map(|i| line_at(t, ring((*b).first.wrapping_add(i)))).filter(|&l| (*l).text != 0 && (*l).top >= bottom).count()
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_show_line(text: *const u8, kind: i32, talker: *mut c_void) {
    count(C_SHOW_LINE);
    crate::history::line(text, kind);
    add_text(tb(), text, kind, true, talker);
}

// ---- The panel (screen 13) -----------------------------------------------------------------------------------------

/// The screen's left edge in the layout and its width, for a panel wider than the layout. The clip's corner is also the origin of what is drawn in it,
/// so draw_panel's x are counted from there (0 at TextSize=100: the clip is the caller's).
static mut PANEL_CLIP: [i32; 2] = [0; 2];

/// text_size.rs: the panel in the size, its picture stretched, the close button in its corner; as many lines as in the original, wider ones. It is laid out once
/// for the space it is drawn in (play_space.rs, not the game's own space when InterfaceScale is above 100), and ends above the HUD there.
unsafe fn enlarge(b0: *mut ButtonState, b1: *mut ButtonState) {
    let (screen, free) = crate::features::play_space::space();
    let hud = crate::features::config::ini_int(c"Display".as_ptr(), c"CenterHud".as_ptr(), 1) != 0;
    let (left, _) = crate::features::pure::ws_shifts(screen, 0, hud);
    let old = [(*b0).x, (*b0).y, (*b0).w, (*b0).h];
    PANEL_CLIP = [-left, screen];
    let all = crate::text_size::factor();
    crate::text_size::settle_talk(free.map_or(all, |lines| crate::text_size::room(old[3], lines + crate::features::play_space::GAP - old[1], all)));
    let [x, y, w, h] = crate::text_size::panel(old, left, screen, crate::text_size::talk());
    let (fx, fy) = (w as f32 / old[2] as f32, h as f32 / old[3] as f32);
    let at = |v: i32, f: f32| crate::text_size::scaled(v, f);
    // the button about its own middle, square, in the wider of the panel's two cells
    let (mx, my) = (at((*b1).x + (*b1).w / 2 - old[0], fx), at((*b1).y + (*b1).h / 2 - old[1], fy));
    ((*b1).w, (*b1).h) = (at((*b1).w, fx.min(fy)), at((*b1).h, fx.min(fy)));
    ((*b1).x, (*b1).y) = (x + mx - (*b1).w / 2, y + my - (*b1).h / 2);
    ((*b0).x, (*b0).y, (*b0).w, (*b0).h) = (x, y, w, h);
    for (b, pos, lines) in [(addr_of_mut!((*tb()).base), addr_of!(dialogue_text_pos), addr_of!(dialogue_text_lines)),
                            (addr_of_mut!((*tl()).base), addr_of!(dialogue_topic_pos), addr_of!(dialogue_topic_lines))] {
        set_rect(b, x + at2(pos, 0), y + at2(pos, 1), (*b1).x + (*b1).w - x - 2 * at2(pos, 0), pos1(lines));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = dialogue_cb_ui_get_scale();
    for i in 0..2usize {
        let b = btn(i);
        let d = (addr_of_mut!(dialogue_button_table) as *mut ButtonDef).add(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        dialogue_cb_progress_update(0);
        if strlen(addr_of!((*d).name) as *const u8) != 0 {
            let mut filename = [0u8; 128];
            strcpy(filename.as_mut_ptr(), addr_of!((*d).name) as *const u8);
            let scaled;
            if strchr(filename.as_ptr(), b'.').is_null() {
                scaled = true;
                strcat(filename.as_mut_ptr(), *(addr_of!(ui_bitmap_suffix_tga) as *const *const u8).offset(ui_hires as isize));
            } else {
                scaled = false;
            }
            (*b).bitmap = dialogue_cb_bm_load(filename.as_ptr(), path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(res());
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            dialogue_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            if scaled {
                (*b).w = scaled_size((*b).w, scale);
                (*b).h = scaled_size((*b).h, scale);
            }
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    let (b0, b1) = (btn(0), btn(1));
    if crate::text_size::on() {
        return enlarge(b0, b1);
    }
    let tp0 = pos2(addr_of!(dialogue_text_pos), 0);
    set_rect(addr_of_mut!((*tb()).base), tp0.wrapping_add((*b0).x), pos2(addr_of!(dialogue_text_pos), 1).wrapping_add((*b0).y),
             (*b1).w.wrapping_sub(tp0.wrapping_mul(2)).wrapping_add((*b1).x), pos1(addr_of!(dialogue_text_lines)));
    let pp0 = pos2(addr_of!(dialogue_topic_pos), 0);
    set_rect(addr_of_mut!((*tl()).base), pp0.wrapping_add((*b0).x), pos2(addr_of!(dialogue_topic_pos), 1).wrapping_add((*b0).y),
             (*b1).x.wrapping_sub(pp0.wrapping_mul(2)).wrapping_add((*b1).w), pos1(addr_of!(dialogue_topic_lines)));
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_init(name: *const u8) {
    count(C_INIT);
    strcpy(addr_of_mut!(dialogue_title) as *mut u8, name);
    crate::history::meet(name); // round 22: [Game] HistoryKey
    box_reset(tb()); // dialogue_text_box.start(): its reset
    dialogue_mode = 1;
    dialogue_topic_box_built = false;
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_leave() {
    count(C_LEAVE);
    if *((addr_of_mut!(conversation_db) as *mut u8).add(DB_JOURNAL_UPDATED) as *const i32) != 0 {
        dialogue_cb_hud_show_message(localize_strings[476]); // "Quest Journal Updated"
    }
}

/// The close paths of dialogue_frame (Esc, the close button): end the conversation without the shop, the cancel sound.
unsafe fn frame_close() {
    dialogue_cb_end_cleanup(false);
    dialogue_cb_empty_function();
    dialogue_cb_sound_play_2d(0x24, 1.0);
    dialogue_mode = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_frame(key: i32) -> i32 {
    count(C_FRAME);
    if dialogue_mode == 0 {
        return key;
    }
    for i in 0..2 {
        (*btn(i)).flags &= !2;
    }
    let t = tb();
    let l = tl();
    if ((*t).base.scroll_target as f64) != ((*t).base.scroll as f64) {
        dialogue_mode = 2;
        return key;
    }
    if ((*l).base.scroll_target as f64) != ((*l).base.scroll as f64) {
        dialogue_mode = 4;
        return key;
    }
    if key == KEY_ESC && !db_no_abort() {
        frame_close();
        return 0;
    }
    let b1 = btn(1);
    if dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b1).x, (*b1).y, (*b1).w, (*b1).h) {
        (*b1).flags |= 2;
        if dialogue_cb_mouse_was_pressed(0) && !db_no_abort() {
            frame_close();
            return key;
        }
    }
    if dialogue_mode == 2 || dialogue_mode == 4 {
        dialogue_mode = if !dialogue_topic_box_built && (*l).base.count != 0 { 3 } else { 1 };
    }
    let (mut w, mut h) = (0i32, 0i32);
    match dialogue_mode {
        1 => {
            // Text: "more" (drawn by the topic box at its origin) pages on, or ends the conversation after the last line.
            let fits = line_fits(t, ring((*t).base.first.wrapping_add((*t).base.count).wrapping_sub(1)));
            let end_after = db_shop();
            if fits {
                if !db_farewell() && !end_after {
                    dialogue_cb_request_end();
                } else {
                    dialogue_cb_gr_get_string_size(&mut w, &mut h, cs!("more"), -1, -1);
                    if dialogue_cb_mouse_was_pressed(0)
                        && dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, (*l).base.x, (*l).base.y, w, h)
                    {
                        dialogue_cb_end_cleanup(end_after);
                        dialogue_cb_empty_function();
                        dialogue_mode = 0;
                        dialogue_cb_sound_play_2d(0x23, 1.0);
                        return key;
                    }
                }
            } else {
                dialogue_cb_gr_get_string_size(&mut w, &mut h, cs!("more"), -1, -1);
                if dialogue_cb_mouse_was_pressed(0) && dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, (*l).base.x, (*l).base.y, w, h) {
                    dialogue_cb_sound_play_2d(0x23, 1.0);
                    topic_reset(l); // dialogue_topic_box.reset()
                    dialogue_topic_box_built = false;
                    scroll_next_page(t);
                }
            }
        }
        3 => {
            // Topics: hover / pick, and the two scroll arrows.
            if ((*l).base.scroll_target as f64) == ((*l).base.scroll as f64) {
                let mut first = -1;
                let prev = dialogue_selected_topic;
                let mut last = -1;
                dialogue_selected_topic = -1;
                let mut i = 0;
                while i < (*l).base.count {
                    if item_visible(l, i) {
                        if first < 0 {
                            first = i;
                        }
                        last = i;
                        let x = (*l).base.x;
                        let y = item_y(l, i).wrapping_add((*l).base.y);
                        w = (*l).base.w;
                        h = (*entry_at(l, i)).height;
                        if dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h) {
                            dialogue_selected_topic = i;
                            if i != prev {
                                dialogue_cb_sound_play_2d(0x25, 1.0);
                            }
                            if dialogue_cb_mouse_was_pressed(0) {
                                dialogue_cb_sound_play_2d(0x23, 1.0);
                                dialogue_cb_choose_topic((*entry_at(l, dialogue_selected_topic)).topic);
                            }
                        }
                    }
                    i += 1;
                }
                if (*l).base.count > 0 {
                    if (*l).base.scroll < 0.0 {
                        let ax = at2(addr_of!(dialogue_up_arrow_pos), 0).wrapping_add((*btn(0)).x);
                        let ay = at2(addr_of!(dialogue_up_arrow_pos), 1).wrapping_add((*btn(0)).y);
                        let (mut aw, mut ah) = (0i32, 0i32);
                        dialogue_cb_gr_get_string_size(&mut aw, &mut ah, addr_of!(dialogue_up_arrow) as *const u8, -1, -1);
                        if dialogue_cb_mouse_was_pressed(0) && dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, ax, ay, aw, ah) && first > 0 {
                            (*l).base.scroll_target = (*entry_at(l, first - 1)).top.wrapping_neg();
                            dialogue_cb_sound_play_2d(0x25, 1.0);
                        }
                    }
                    if !item_visible(l, ring((*l).base.first.wrapping_add((*l).base.count).wrapping_sub(1))) {
                        let ax = at2(addr_of!(dialogue_down_arrow_pos), 0).wrapping_add((*btn(0)).x);
                        let ay = at2(addr_of!(dialogue_down_arrow_pos), 1).wrapping_add((*btn(0)).y);
                        let (mut aw, mut ah) = (0i32, 0i32);
                        dialogue_cb_gr_get_string_size(&mut aw, &mut ah, addr_of!(dialogue_down_arrow) as *const u8, -1, -1);
                        if dialogue_cb_mouse_was_pressed(0)
                            && dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, ax, ay, aw, ah)
                            && last < (*l).base.count - 1
                        {
                            let e = entry_at(l, last + 1);
                            (*l).base.scroll_target = font_h().wrapping_mul((*l).base.lines).wrapping_sub((*e).height).wrapping_sub((*e).top);
                            dialogue_cb_sound_play_2d(0x25, 1.0);
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if dialogue_mode != 0 {
        if ((*t).base.scroll_target as f64) != ((*t).base.scroll as f64) {
            dialogue_mode = 2;
            return key;
        }
        if ((*l).base.scroll_target as f64) != ((*l).base.scroll as f64) {
            dialogue_mode = 4;
            return key;
        }
        if !dialogue_topic_box_built {
            dialogue_mode = 3;
            if (*l).base.count != 0 {
                return key;
            }
        }
        dialogue_mode = 1;
    }
    key
}

/// One of the topic list's scroll arrows: highlighted under the mouse, drawn at the panel origin plus its offset.
unsafe fn draw_arrow(pos: *const [[i32; 2]; 3], glyph: *const u8) {
    let x = at2(pos, 0).wrapping_add((*btn(0)).x);
    let y = at2(pos, 1).wrapping_add((*btn(0)).y);
    let (mut w, mut h) = (0i32, 0i32);
    dialogue_cb_gr_get_string_size(&mut w, &mut h, glyph, -1, -1);
    if dialogue_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h) {
        dialogue_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight));
    } else {
        dialogue_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text));
    }
    dialogue_cb_gr_string(at2(pos, 0).wrapping_add((*btn(0)).x) - PANEL_CLIP[0], at2(pos, 1).wrapping_add((*btn(0)).y), glyph, -1, gr_string_mode);
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_draw() {
    count(C_DRAW);
    if !crate::text_size::on() {
        return draw_panel();
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    dialogue_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    dialogue_cb_gr_set_clip(PANEL_CLIP[0], cy, PANEL_CLIP[1], ch);
    draw_panel();
    dialogue_cb_gr_set_clip(cx, cy, cw, ch);
}
unsafe fn draw_panel() {
    dialogue_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..2 {
        let b = btn(i);
        if (*b).flags & 3 != 0 {
            if crate::text_size::on() {
                let (mut bw, mut bh) = (0i32, 0i32);
                dialogue_cb_bm_get_dimensions((*b).bitmap, &mut bw, &mut bh);
                crate::features::widescreen::ui_gr_bitmap_stretched((*b).bitmap, (*b).x - PANEL_CLIP[0], (*b).y, (*b).w, (*b).h, 0, 0, bw, bh, gr_bitmap_wrap_mode);
                continue;
            }
            dialogue_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    dialogue_cb_gr_string(at2(addr_of!(dialogue_title_pos), 0).wrapping_add((*btn(0)).x) - PANEL_CLIP[0],
                          at2(addr_of!(dialogue_title_pos), 1).wrapping_add((*btn(0)).y),
                          addr_of!(dialogue_title) as *const u8, -1, gr_string_mode);
    let t = tb();
    let l = tl();
    box_draw(t);
    match dialogue_mode {
        1 => {
            // When the text has stopped scrolling, put a "more" (5) or end (6) entry in the topic box under the last line.
            if ((*t).base.scroll_target as f64) == ((*t).base.scroll as f64) {
                if line_fits(t, ring((*t).base.count.wrapping_add((*t).base.first).wrapping_sub(1))) && !db_shop() {
                    if !db_farewell() {
                        return;
                    }
                    if (*l).base.count == 0 {
                        topic_add(l, null_mut(), 6);
                    }
                } else if (*l).base.count == 0 {
                    topic_add(l, null_mut(), 5);
                }
                dialogue_topic_box_built = true;
                topic_draw(l);
            }
        }
        3 | 4 => {
            let mut i = 0;
            while i < (*l).base.count {
                (*entry_at(l, i)).state = if i == dialogue_selected_topic { 4 } else { 3 };
                i += 1;
            }
            topic_draw(l);
            if (*l).base.scroll < 0.0 {
                draw_arrow(addr_of!(dialogue_up_arrow_pos), addr_of!(dialogue_up_arrow) as *const u8);
            }
            if !item_visible(l, ring((*l).base.first.wrapping_add((*l).base.count).wrapping_sub(1))) {
                draw_arrow(addr_of!(dialogue_down_arrow_pos), addr_of!(dialogue_down_arrow) as *const u8);
            }
        }
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    let b = btn(0);
    dialogue_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

// ---- The conversation records (game/unnamed_dialogue_table_0x4feb50.cpp) -------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_speaker_init(this: *mut Speaker, name: *const c_char) {
    count(C_SPEAKER_INIT);
    (*this).move_in_time = 3000;
    (*this).name = name;
    (*this).topics = null_mut();
    (*this).topics_tail = null_mut();
    (*this).greeting = null_mut();
    (*this).next = null_mut();
    (*this).flags = 0;
    (*this).move_out_time = 1500;
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_find_topic(this: *mut Speaker, name: *const u8) -> *mut Topic {
    count(C_FIND_TOPIC);
    let mut t = (*this).topics;
    while !t.is_null() {
        if strcmp_eq((*t).name as *const u8, name) {
            return t;
        }
        t = (*t).next;
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_refresh_topic_flags(this: *mut Speaker) {
    count(C_REFRESH_TOPIC_FLAGS);
    let mut t = (*this).topics;
    while !t.is_null() {
        if t == (*this).greeting || ((*t).flags >> 3) & 1 != 0 {
            (*t).flags |= CTOPIC_LISTED_FRESH;
        } else {
            (*t).flags &= !CTOPIC_LISTED_FRESH;
        }
        t = (*t).next;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_topic_init(this: *mut Topic, name: *const c_char, text: *const c_char) {
    count(C_TOPIC_INIT);
    (*this).name = name;
    (*this).text = text;
    (*this).lines = null_mut();
    (*this).lines_tail = null_mut();
    (*this).next = null_mut();
    (*this).flags = 0;
    for k in 0..11 {
        (*this).lists[k] = null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_add_topic(this: *mut Speaker, topic: *mut Topic) {
    count(C_ADD_TOPIC);
    if !(*this).topics.is_null() {
        (*(*this).topics_tail).next = topic;
        (*this).topics_tail = topic;
        (*topic).next = null_mut();
    } else {
        (*this).topics = topic;
        (*this).topics_tail = topic;
        (*topic).next = null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_add_line(this: *mut Topic, line: *mut CLine) {
    count(C_ADD_LINE);
    if !(*this).lines.is_null() {
        (*(*this).lines_tail).next = line;
        (*this).lines_tail = line;
        (*line).next = null_mut();
    } else {
        (*this).lines = line;
        (*this).lines_tail = line;
        (*line).next = null_mut();
    }
}

/// The eleven reference lists push on the front: r->next = list; list = r.
#[inline(always)]
unsafe fn push(this: *mut Topic, list: usize, r: *mut c_void, next_off: usize) {
    *((r as *mut u8).add(next_off) as *mut *mut c_void) = (*this).lists[list];
    (*this).lists[list] = r;
}
macro_rules! pusher {
    ($name:ident, $slot:expr, $list:expr, $off:expr) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name(this: *mut Topic, r: *mut c_void) {
            count($slot);
            push(this, $list, r, $off)
        }
    };
}
pusher!(rs_dialogue_push_add_topic, C_PUSH_ADD_TOPIC, 0, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_remove_topic, C_PUSH_REMOVE_TOPIC, 1, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_add_initial_topic, C_PUSH_ADD_INITIAL_TOPIC, 2, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_remove_initial_topic, C_PUSH_REMOVE_INITIAL_TOPIC, 3, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_hide_topic, C_PUSH_HIDE_TOPIC, 4, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_unhide_topic, C_PUSH_UNHIDE_TOPIC, 5, TOPIC_REF_NEXT);
pusher!(rs_dialogue_push_hide_quest, C_PUSH_HIDE_QUEST, 6, SMALL_REF_NEXT);
pusher!(rs_dialogue_push_unhide_quest, C_PUSH_UNHIDE_QUEST, 7, SMALL_REF_NEXT);
pusher!(rs_dialogue_push_set_important, C_PUSH_SET_IMPORTANT, 8, SMALL_REF_NEXT);
pusher!(rs_dialogue_push_clear_important, C_PUSH_CLEAR_IMPORTANT, 9, SMALL_REF_NEXT);
pusher!(rs_dialogue_push_set_hail_topic, C_PUSH_SET_HAIL_TOPIC, 10, TOPIC_REF_NEXT);

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_parse_cflags(_this: *mut c_void, tf: *mut c_void) -> i32 {
    count(C_PARSE_CFLAGS);
    let mut name = [0u8; 0x100];
    let mut result = 0i32;
    while dialogue_cb_tf_peek(tf, cs!("\"")) {
        dialogue_cb_tf_parse_string(tf, name.as_mut_ptr(), 0x100, b'"' as c_char, b'"' as c_char);
        let n = name.as_ptr();
        let flag = if dialogue_cb_stricmp(n, cs!("Cflag_None")) == 0 {
            0
        } else if dialogue_cb_stricmp(n, cs!("Cflag_DontFacePlayer")) == 0 {
            0x02
        } else if dialogue_cb_stricmp(n, cs!("Cflag_NoCameraMovement")) == 0 {
            0x01
        } else if dialogue_cb_stricmp(n, cs!("Cflag_NoAbort")) == 0 {
            0x04
        } else if dialogue_cb_stricmp(n, cs!("Cflag_Important")) == 0 {
            0x08
        } else if dialogue_cb_stricmp(n, cs!("Cflag_Persistent")) == 0 {
            0x10
        } else {
            dialogue_cb_tf_close(tf);
            return -1;
        };
        result |= flag;
    }
    result
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_accept_line_kind(tf: *mut c_void, kind: *mut i32) -> bool {
    count(C_ACCEPT_LINE_KIND);
    const KINDS: [(&str, i32); 6] = [("+PCText:\0", 0), ("+NPCText:\0", 1), ("+JosephText:\0", 2), ("+RosalindText:\0", 3),
                                     ("+FleceText:\0", 4), ("+JekharText:\0", 5)];
    for (s, k) in KINDS {
        if dialogue_cb_tf_accept(tf, s.as_ptr()) {
            *kind = k;
            return true;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_accept_ref_kind(tf: *mut c_void, kind: *mut i32, no_arg: *mut bool) -> bool {
    count(C_ACCEPT_REF_KIND);
    const KINDS: [&str; 11] = ["+Add topic:\0", "+Remove topic:\0", "+Add initial topic:\0", "+Remove initial topic:\0",
                               "+Hide topic:\0", "+Unhide topic:\0", "+Hide quest:\0", "+Unhide quest:\0", "+Set important\0",
                               "+Clear important\0", "+Set hail topic:\0"];
    for (k, s) in KINDS.iter().enumerate() {
        if dialogue_cb_tf_accept(tf, s.as_ptr()) {
            *kind = k as i32;
            if k == 8 || k == 9 {
                *no_arg = true;
            }
            return true;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_action_init(this: *mut Action, name: *const c_char, kind: i32, value: i32, species: i32) {
    count(C_ACTION_INIT);
    (*this).name = name as usize as u32;
    (*this).kind = kind;
    (*this).value = value;
    (*this).species = species;
    (*this).next = null_mut();
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_line_rec_init(this: *mut CLine, text: *const c_char, kind: i32, who: *const c_char) {
    count(C_LINE_REC_INIT);
    (*this).text = text;
    (*this).kind = kind;
    (*this).who = who;
    (*this).next = null_mut();
    (*this).actions = null_mut();
}

#[no_mangle]
pub unsafe extern "C" fn rs_dialogue_append_action(this: *mut CLine, a: *mut Action) {
    count(C_APPEND_ACTION);
    if !(*this).actions.is_null() {
        let mut p = (*this).actions;
        while !(*p).next.is_null() {
            p = (*p).next;
        }
        (*p).next = a;
        (*a).next = null_mut();
    } else {
        (*this).actions = a;
        (*a).next = null_mut();
    }
}

} // mod game
