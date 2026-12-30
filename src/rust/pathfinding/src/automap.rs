//! Round 9 of the parallel Rust port, module automap (2026-12-17; src/rust/notes/automap.md): the map screen (screen 3:
//! game/new_automap.cpp, Sum.exe 0x401e80-0x404871) and the unit 0x42f1e0-0x430baf (game/unnamed_worldmap_automap_0x42f1e0.cpp:
//! the world map's location markers, the map labels, corners and reveal grid, the console commands and game states 7
//! and 9) in Rust. Not original code.
//!
//! 64 functions: the 33 of new_automap.cpp (the folded automap_leave included; the inline automap_get_zoom is `zoom`
//! here) and 31 of the other unit. Left in C++: automap_labels_parse_table and automap_labels_save (TextFile / File
//! locals with destructors: called through the glue); not ported: pxo_read_login and pxo_login_step (multiplayer
//! only: their one caller chain is the PXO chat screen's frame). The static initialisers (the timer, the colours, the
//! five console_command objects, the corners' empty constructors) stay C++.
//!
//! The data stays C++'s: every .bss / .data variable and table of the two units is read and written here by its plain
//! name (the .rdata tables get extern declarations under RUST_AUTOMAP). C++ bools are read as u8 (0 / 1). Character,
//! Player, navpoint, the level info block, the level script table, the camera and the savegame are reached through
//! the glue's accessor shims (their 64-bit layouts differ from the comments' 32-bit offsets); the units' own records
//! (the button definition and state, automap_label, worldmap_location, gr_vertex) are mirrored with size and offset
//! asserts here and in automap_rust.h. Every call into other C++ goes through the glue's extern "C" shims automap_cb_*
//! (modern/rust_automap.cpp). Exports: rs_automap_<name>.
//!
//! Float semantics (-ffp-eval-method=double): float expressions evaluate in f64 and round to f32 at stores, arguments,
//! casts and returns; an implicit int to float conversion is exact (to double), an explicit (float) cast rounds to f32.
//! Every float to int conversion is cvttsd2si (glue::cvtt). clang calls sinf / cosf for sin / cos of a float (the C++
//! float overloads; observed with llvm-nm on the unit's object, 2026-12-17), and vector3::len is sqrtsd of the double sum
//! rounded to float (observed in the disassembly).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! layout table [resolution_index], the bitmap name tables [ui_hires], automap_labels[i] / automap_label_screen_pos[i]
//! by label index, automap_buttons[pressed + 1], automap_label_type_colors[type], level_layer_maps[layer],
//! level_layer_automap_index[layer] and level_script_table[level]. Integer sums wrap as the C++'s do in practice.

use crate::glue::cvtt;
use core::ffi::{c_char, c_void};
use core::ptr::null;

pub const C_LOAD_BITMAPS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_LEAVE: usize = 2;
pub const C_SELECT_LABEL: usize = 3;
pub const C_CENTER_ON_PLAYER: usize = 4;
pub const C_LABELS_UPDATE_POSITIONS: usize = 5;
pub const C_SHOW_PLAYER_LAYER: usize = 6;
pub const C_SET_LAYER: usize = 7;
pub const C_UPDATE_LAYER_BUTTONS: usize = 8;
pub const C_FRAME: usize = 9;
pub const C_HANDLE_CLICK: usize = 10;
pub const C_MAP_POINT_REVEALED: usize = 11;
pub const C_UPDATE_BUTTONS: usize = 12;
pub const C_BUTTON_ACTION: usize = 13;
pub const C_LAYER_DOWN: usize = 14;
pub const C_LAYER_UP: usize = 15;
pub const C_DRAG_SCROLL: usize = 16;
pub const C_ADD_LABEL_AT_MOUSE: usize = 17;
pub const C_MOUSE_TO_MAP_CELL: usize = 18;
pub const C_MAP_TO_WORLD: usize = 19;
pub const C_LABEL_TEXT_INPUT: usize = 20;
pub const C_LABEL_BOX_HOVER: usize = 21;
pub const C_LABELS_HOVER: usize = 22;
pub const C_DRAW: usize = 23;
pub const C_DRAW_MAP: usize = 24;
pub const C_DRAW_LABEL: usize = 25;
pub const C_DRAW_TITLE: usize = 26;
pub const C_GET_PANEL_WIDTH: usize = 27;
pub const C_MOUSE_IN_PANEL: usize = 28;
pub const C_CMD_MAP_MASK: usize = 29;
pub const C_CMD_MAP_GRID: usize = 30;
pub const C_CMD_SHOW_COORDINATES: usize = 31;
pub const C_CMD_RESET_MAP_LABELS: usize = 32;
pub const C_PXO_LOGIN_RESET: usize = 33;
pub const C_WM_LOAD_OVERLAY: usize = 34;
pub const C_WM_INIT_LOCATIONS: usize = 35;
pub const C_WM_FRAME: usize = 36;
pub const C_WM_SCALE_FOR_DISTANCE: usize = 37;
pub const C_WM_SCREEN_ANGLE: usize = 38;
pub const C_WM_PLACE_ON_EDGE: usize = 39;
pub const C_WM_CLAMP_TO_EDGE: usize = 40;
pub const C_WM_CENTER_LABEL: usize = 41;
pub const C_WM_DRAW_LOCATIONS: usize = 42;
pub const C_WM_DRAW_LOCATION: usize = 43;
pub const C_CLEAR_ALL: usize = 44;
pub const C_FIND_MAP_CORNERS: usize = 45;
pub const C_REVEAL_AROUND_PARTY: usize = 46;
pub const C_WORLD_TO_MAP: usize = 47;
pub const C_GET_WORLD_SCALE: usize = 48;
pub const C_WORLD_TO_REVEAL_CELL: usize = 49;
pub const C_HAS_MAP_CORNERS: usize = 50;
pub const C_IS_CELL_REVEALED: usize = 51;
pub const C_REVEAL_CELL: usize = 52;
pub const C_LAYER_MAP_INDEX: usize = 53;
pub const C_LABEL_ALLOC: usize = 54;
pub const C_LABEL_DELETE: usize = 55;
pub const C_LABELS_CLEAR: usize = 56;
pub const C_LABELS_RESET_DEFAULT: usize = 57;
pub const C_CMD_SAVE_MAP_LABELS: usize = 58;
pub const C_STATE_DEBUG_HELP_ENTER: usize = 59;
pub const C_STATE7_LEAVE: usize = 60;
pub const C_STATE7_FRAME: usize = 61;
pub const C_STATE_CREDITS_ENTER: usize = 62;
pub const C_STATE_CREDITS_FRAME: usize = 63;
pub const C_COUNT: usize = 64;
rs_counters!(rs_automap_counters, AutomapCounters, C_COUNT);


pub const AUTOMAP_NUM_BUTTONS: usize = 9;
pub const AUTOMAP_MAX_LABELS: i32 = 32;
pub const AUTOMAP_LABEL_CUSTOM: i32 = 1;
pub const WORLDMAP_NUM_LOCATIONS: usize = 8;
pub const NUM_LEVEL_SCRIPTS: i32 = 51;

// The keys (vsdk/os/key.h).
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const BACKSPACE: i32 = 0x0e;
    pub const R: i32 = 0x13;
    pub const I: i32 = 0x17;
    pub const ENTER: i32 = 0x1c;
    pub const LCONTROL: i32 = 0x1d;
    pub const S: i32 = 0x1f;
    pub const L: i32 = 0x26;
    pub const C: i32 = 0x2e;
    pub const M: i32 = 0x32;
    pub const RCONTROL: i32 = 0x9d;
    pub const DELETE: i32 = 0xd3;
}
// The console's argument types (vsdk/os/console.h).
const ARG_NONE: u32 = 0x01;
const ARG_TRUE: u32 = 0x40;
const ARG_FALSE: u32 = 0x80;
const CF_HIDDEN: u32 = 0x8;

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

/// automap_label (summoner/automap.h): 0x30 bytes.
#[repr(C)]
pub struct Label {
    pub ty: i32,
    pub x: f32,
    pub z: f32,
    pub layer: i32,
    pub text: [c_char; 0x20],
}
const _: () = assert!(core::mem::size_of::<Label>() == 0x30);
const _: () = assert!(core::mem::offset_of!(Label, layer) == 0xc && core::mem::offset_of!(Label, text) == 0x10);

/// worldmap_location (summoner/unnamed_worldmap_automap_0x42f1e0.h) in the 64-bit build: 0x38 bytes.
#[repr(C)]
pub struct Location {
    pub flags: u32,
    pub nav: *mut c_void,
    pub scale: f32,
    pub angle: f32,
    pub x: f32,
    pub y: f32,
    pub label_x: f32,
    pub label_y: f32,
    pub label_w: i32,
    pub label_h: i32,
    pub name: *const c_char,
}
const _: () = assert!(core::mem::size_of::<Location>() == 0x38);
const _: () = assert!(core::mem::offset_of!(Location, nav) == 8 && core::mem::offset_of!(Location, scale) == 0x10);
const _: () = assert!(core::mem::offset_of!(Location, x) == 0x18 && core::mem::offset_of!(Location, label_x) == 0x20);
const _: () = assert!(core::mem::offset_of!(Location, label_w) == 0x28 && core::mem::offset_of!(Location, name) == 0x30);

/// gr_vertex (vsdk/gr/gr.h): 0x30 bytes.
#[repr(C)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub sx: f32,
    pub sy: f32,
    pub sw: f32,
    pub codes: u8,
    pub flags: u8,
    pub unk1a: u8,
    pub index: u8,
    pub rest: [f32; 5],
}
const _: () = assert!(core::mem::size_of::<Vertex>() == 0x30);
const _: () = assert!(core::mem::offset_of!(Vertex, sx) == 0xc && core::mem::offset_of!(Vertex, flags) == 0x19);
impl Vertex {
    const fn zero() -> Vertex {
        Vertex { x: 0.0, y: 0.0, z: 0.0, sx: 0.0, sy: 0.0, sw: 0.0, codes: 0, flags: 0, unk1a: 0, index: 0, rest: [0.0; 5] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const _: () = assert!(core::mem::size_of::<V3>() == 12);

/// The label margins of both units (four ints, {1, 0, 1, 1}).
#[repr(C)]
pub struct Margins {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
}

// ---- Pure helpers (cargo test builds these) ---------------------------------------------------------------------

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn wi(x: i32) -> f64 {
    x as f64
}
unsafe fn c_strlen(s: *const c_char) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn c_strcpy(d: *mut c_char, s: *const c_char) {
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
unsafe fn c_strcat(d: *mut c_char, s: *const c_char) {
    c_strcpy(d.add(c_strlen(d)), s);
}
/// strncpy: at most n bytes, the rest of the n bytes zero when the source is shorter.
unsafe fn c_strncpy(d: *mut c_char, s: *const c_char, n: usize) {
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    while i < n {
        *d.add(i) = 0;
        i += 1;
    }
}
unsafe fn c_strchr(s: *const c_char, c: u8) -> *const c_char {
    let mut p = s;
    loop {
        if *p as u8 == c {
            return p;
        }
        if *p == 0 {
            return null();
        }
        p = p.add(1);
    }
}
/// The player's map pixel (x or y) at the zoom: (int)(size * fraction * zoom + 0.5f).
#[inline(always)]
fn map_px(size: i32, frac: f32, z: f32) -> i32 {
    cvtt(wi(size) * w(frac) * w(z) + 0.5)
}
/// (float)fabs(a - b) of two floats: the float overload (fabsf) of the difference rounded to float.
#[inline(always)]
fn fabs_f(d: f64) -> f32 {
    let f = d as f32;
    f32::from_bits(f.to_bits() & 0x7fff_ffff)
}
#[inline(always)]
fn bit_index(layer: i32, x: i32, y: i32) -> i32 {
    (((layer << 6).wrapping_add(y)) << 6).wrapping_add(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_pixel_in_double() {
        // (int)(size * fraction * zoom + 0.5f) in double: 0.5 rounds up exactly, 1.25 zoom.
        assert_eq!(map_px(100, 0.5, 1.25), 63);
        assert_eq!(map_px(0, 0.3, 1.6), 0);
        assert_eq!(map_px(2048, f32::NAN, 1.0), i32::MIN);
    }
    #[test]
    fn fabs_of_the_rounded_difference() {
        assert_eq!(fabs_f(-3.0), 3.0);
        assert_eq!(fabs_f(1e300), f32::INFINITY);
        assert_eq!(fabs_f(-0.0).to_bits(), 0);
    }
    #[test]
    fn reveal_bit_index() {
        assert_eq!(bit_index(0, 0, 0), 0);
        assert_eq!(bit_index(1, 2, 3), (64 + 3) * 64 + 2);
        assert_eq!(bit_index(-1, 5, 0), -4096 + 5);
    }
    #[test]
    fn strncpy_pads() {
        let src = *b"ab\0zz";
        let mut dst = [7i8; 6];
        unsafe { c_strncpy(dst.as_mut_ptr() as *mut c_char, src.as_ptr() as *const c_char, 5) };
        assert_eq!(dst, [b'a' as i8, b'b' as i8, 0, 0, 0, 7]);
        assert_eq!(unsafe { c_strlen(dst.as_ptr() as *const c_char) }, 2);
        let mut buf = [0 as c_char; 8];
        unsafe {
            c_strcpy(buf.as_mut_ptr(), b"x\n\0".as_ptr() as *const c_char);
            c_strcat(buf.as_mut_ptr(), b"y\0".as_ptr() as *const c_char);
            assert_eq!(c_strlen(buf.as_ptr()), 3);
            assert!(c_strchr(buf.as_ptr(), b'\n') == buf.as_ptr().add(1));
            assert!(c_strchr(buf.as_ptr(), b'q').is_null());
        }
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};
use crate::glue::{cvtt, sqrt_f64};

#[allow(non_upper_case_globals)]
extern "C" {
    // ---- game/new_automap.cpp: .rdata (extern under RUST_AUTOMAP), .data, .bss
    static automap_button_defs: [ButtonDef; AUTOMAP_NUM_BUTTONS];
    static automap_view_pos: [[i32; 2]; 3];
    static automap_view_size: [[i32; 2]; 3];
    static automap_camera_bm_name: [c_char; 1];
    static automap_you_are_here_bm_name: [c_char; 1];
    static automap_label_wrap_w: [i32; 3];
    static automap_label_margin: Margins;
    static automap_label_box_gap: [i32; 3];
    static automap_title_y: [i32; 3];
    static automap_layer_text_y: [i32; 3];
    static automap_mask_bm_name: *const c_char;
    static mut Map_mask: u8;
    static automap_label_bm_names: [*const c_char; 2];
    static mut Show_coordinates: u8;
    static mut automap_label_w: i32;
    static mut automap_label_h: i32;
    static mut automap_label_type_colors: [[u8; 4]; 2]; // Color
    static mut automap_saved_scroll_x: i32;
    static mut automap_saved_scroll_y: i32;
    static mut automap_label_edit_mode: i32;
    static mut automap_layer_w: i32;
    static mut automap_layer_h: i32;
    static mut automap_centered: u8;
    static mut automap_mouse_mode: i32;
    static mut automap_label_text: [c_char; 0x120];
    static mut automap_mask_bm: i32;
    static mut automap_scale_x: f32;
    static mut automap_scale_y: f32;
    static mut automap_drag_start_mouse_x: i32;
    static mut automap_drag_start_mouse_y: i32;
    static mut automap_scroll_x: i32;
    static mut automap_scroll_y: i32;
    static mut automap_mask_tile_w: i32;
    static mut automap_mask_tile_h: i32;
    static mut automap_pressed_button: i32;
    static mut automap_mask_scale: f32;
    static mut automap_label_bm_w: i32;
    static mut automap_label_bm_h: i32;
    static mut automap_selected_label: i32;
    static mut automap_hover_label: i32;
    static mut automap_label_screen_pos: [[i32; 2]; 32];
    static mut automap_you_are_here_w: i32;
    static mut automap_you_are_here_h: i32;
    static mut automap_label_cursor_on: u8;
    static mut automap_on_player_layer: u8;
    static mut automap_mask_w: i32;
    static mut automap_mask_h: i32;
    static mut automap_label_box_x: i32;
    static mut automap_label_box_y: i32;
    static mut automap_drag_start_scroll_x: i32;
    static mut automap_drag_start_scroll_y: i32;
    static mut automap_label_bm: i32;
    static mut automap_you_are_here_bm: i32;
    static mut automap_layer: i32;
    static mut automap_buttons: [ButtonState; AUTOMAP_NUM_BUTTONS];
    static mut automap_label_editing: u8;
    static mut automap_camera_bm: i32;
    static mut automap_camera_bm_w: i32;
    static mut automap_camera_bm_h: i32;
    static mut Map_grid: u8;

    // ---- game/unnamed_worldmap_automap_0x42f1e0.cpp
    static worldmap_screen_edge_x: [[i32; 2]; 3];
    static worldmap_screen_edge_y: [[i32; 2]; 3];
    static worldmap_label_margin: Margins;
    static worldmap_marker_label_offset: [i32; 3];
    static worldmap_marker_bitmap: *const c_char;
    static worldmap_location_tags: [*const c_char; WORLDMAP_NUM_LOCATIONS];
    static worldmap_location_names: [*const c_char; WORLDMAP_NUM_LOCATIONS];
    static mut pxo_login_state: i32;
    static mut worldmap_overlay_w: i32;
    static mut worldmap_overlay_h: i32;
    static mut worldmap_locations: [Location; WORLDMAP_NUM_LOCATIONS];
    static mut worldmap_center_x: f32;
    static mut worldmap_center_y: f32;
    static mut worldmap_overlay_bm: i32;
    static mut worldmap_show_locations: u8;
    static mut automap_labels: [Label; 32];
    static mut automap_lower_right: V3;
    static mut automap_upper_left: V3;
    static mut automap_num_labels: i32;
    static mut automap_cells_x: i32;
    static mut automap_cells_z: i32;
    static mut automap_corners_found: i32;
    static mut state7_message: [c_char; 1024];

    // ---- other units' plain globals
    static resolution_index: i32;
    static ui_hires: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static path_interface: i32;
    static game_flags: i32;
    static cur_level_index: i32;
    static player_input: [u32; 3];
    static calling_a_command_function: i32;
    static doing_help_for_comand: i32;
    static checking_status_for_command: i32;
    static arg_type: u32;
    static mut string_buffer: [c_char; 1];
    static mut cursor_visible: u8;
    static level_shopkeeper_count: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static mut ui_color_text: u32;
    static gr_bitmap_wrap_mode: u32;
    static gr_string_mode: u32;
    static gr_line_mode: u32;
    static gr_rect_mode: u32;
    static gr_mode_automap_additive: u32;
    static gr_mode_ui_bitmap: u32;
}

// The glue's shims (modern/rust_automap.cpp).
extern "C" {
    fn automap_cb_cur_character() -> *mut c_void;
    fn automap_cb_char_pos(c: *mut c_void) -> *mut V3;
    fn automap_cb_char_layer(c: *mut c_void) -> i32;
    fn automap_cb_char_flags(c: *mut c_void) -> u32;
    fn automap_cb_char_live_next(c: *mut c_void) -> *mut c_void;
    fn automap_cb_living_list_head() -> *mut c_void;
    fn automap_cb_char_start_nav(c: *mut c_void) -> *mut c_void;
    fn automap_cb_nav_pos(nav: *mut c_void) -> *mut V3;
    fn automap_cb_nav_layer(nav: *mut c_void) -> i32;
    fn automap_cb_party_head() -> *mut c_void;
    fn automap_cb_player_next(p: *mut c_void) -> *mut c_void;
    fn automap_cb_player_handle(p: *mut c_void) -> i32;
    fn automap_cb_shopkeeper_name(i: i32) -> *const c_char;
    fn automap_cb_level_num_layers() -> i32;
    fn automap_cb_level_layer_maps() -> *const i32;
    fn automap_cb_level_layer_automap_index() -> *const i32;
    fn automap_cb_level_script_name() -> *const c_char;
    fn automap_cb_level_automap_layers(level: i32) -> i32;
    fn automap_cb_camera_heading() -> f32;
    fn automap_cb_sg_get_bit(level: i32, index: i32) -> i32;
    fn automap_cb_sg_set_bit(level: i32, index: i32, value: bool);
    fn automap_cb_sg_get_flag(level: i32, name: *const c_char) -> i32;
    fn automap_cb_sg_label_add(level: i32, script: i32, label: *mut Label);
    fn automap_cb_sg_label_remove(level: i32, script: i32, label: *mut Label);
    fn automap_cb_sg_labels_reset_level(level: i32, script: i32);
    fn automap_cb_sg_label_count() -> i32;
    #[link_name = "rs_ls_core_level_script_find_index"] fn automap_cb_level_script_find_index(level: i32, name: *const c_char) -> i32;
    #[link_name = "rs_ls_core_level_table_find_id"] fn automap_cb_level_table_find_id(level: i32) -> i32;
    #[link_name = "rs_ls_core_level_table_display_name"] fn automap_cb_level_table_display_name(level: i32) -> *const c_char;
    #[link_name = "rs_ls_core_level_format_display_name"] fn automap_cb_level_format_display_name(out: *mut c_char, level: i32);
    #[link_name = "rs_ls_core_game_stage_get"] fn automap_cb_game_stage_get() -> i32;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn automap_cb_gameseq_get_state() -> i32;
    #[link_name = "rs_game_misc_gameseq_set_state"] fn automap_cb_gameseq_set_state(s: i32);
    #[link_name = "rs_game_misc_gameseq_get_prev_state"] fn automap_cb_gameseq_get_prev_state() -> i32;
    fn automap_cb_ui_poll_and_process() -> i32;
    #[link_name = "rs_level_load_PollInputEvents"] fn automap_cb_poll_input_events() -> i32;
    #[link_name = "rs_ui_core_interface_frame"] fn automap_cb_interface_frame(key: i32) -> i32;
    #[link_name = "rs_ui_core_interface_draw"] fn automap_cb_interface_draw();
    #[link_name = "rs_ui_core_interface_set_view_clip"] fn automap_cb_interface_set_view_clip();
    #[link_name = "rs_ui_core_interface_set_screen"] fn automap_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[link_name = "rs_inventory_interface_close_screen"] fn automap_cb_interface_close_screen();
    #[link_name = "rs_game_sound_game_play_sound"] fn automap_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[link_name = "rs_ui_core_ui_get_scale"] fn automap_cb_ui_get_scale() -> f32;
    #[link_name = "rs_ui_gadget_progress_update"] fn automap_cb_progress_update(flags: i32) -> bool;
    #[link_name = "rs_bitmaps_get_dimensions"] fn automap_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[link_name = "rs_gr2d_split_str"] fn automap_cb_gr_split_str(lengths: *mut i32, starts: *mut i32, s: *const c_char, max_w: i32, max_lines: i32,
                               ignore: c_char, font: i32) -> i32;
    #[link_name = "rs_gr2d_get_string_size"] fn automap_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn automap_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn automap_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "rs_gr2d_reset_clip"] fn automap_cb_gr_reset_clip();
    #[link_name = "rs_gr2d_clear"] fn automap_cb_gr_clear();
    #[link_name = "_Z18ui_gr_screen_widthv"] fn automap_cb_gr_screen_width() -> i32;
    #[link_name = "_Z19ui_gr_screen_heightv"] fn automap_cb_gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_set_color"] fn automap_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_ui_core_ui_bitmap_scaled"] fn automap_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"] fn automap_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32,
                                      mode: u32);
    fn automap_cb_mode_automap_masked() -> u32;
    #[link_name = "_Z10ui_gr_lineffffN2gr4ModeE"] fn automap_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
    #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn automap_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "_Z18ui_gr_bitmap_floatiffffN2gr4ModeE"] fn automap_cb_gr_bitmap_float(bm: i32, x: f32, y: f32, scale: f32, angle: f32, mode: u32);
    #[link_name = "_Z12ui_gr_bitmapiiiN2gr4ModeE"] fn automap_cb_gr_bitmap(bm: i32, x: i32, y: i32, mode: u32);
    #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn automap_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[link_name = "rs_gr2d_get_font_height"] fn automap_cb_gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_ui_core_ui_draw_text_box"] fn automap_cb_ui_draw_text_box(x: i32, y: i32, w: i32, h: i32);
    fn automap_cb_empty_frame_hook();
    #[link_name = "rs_ui_core_point_in_rect"] fn automap_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn automap_cb_mouse_was_pressed(button: i32) -> bool;
    #[link_name = "rs_input_os_mouse_is_down"] fn automap_cb_mouse_is_down(button: i32) -> bool;
    #[link_name = "rs_input_os_key_is_down"] fn automap_cb_key_is_down(key: i32) -> bool;
    #[link_name = "rs_input_os_key_to_ascii"] fn automap_cb_key_to_ascii(key: i32) -> i32;
    fn automap_cb_timer_set_timeout(ms: i32);
    fn automap_cb_timer_elapsed() -> bool;
    #[link_name = "rs_console_saves_process_command"] fn automap_cb_process_command(arg_types: i32);
    fn automap_cb_sprintf_s(out: *mut c_char, f: *const c_char, a: *const c_char) -> i32;
    fn automap_cb_sprintf_ss(out: *mut c_char, f: *const c_char, a: *const c_char, b: *const c_char) -> i32;
    fn automap_cb_sprintf_ii(out: *mut c_char, f: *const c_char, a: i32, b: i32) -> i32;
    fn automap_cb_xstr(id: i32) -> *const c_char;
    fn automap_cb_puts(s: *const c_char);
    #[link_name = "rs_vq_angle_and_axis"] fn automap_cb_vector3_angle_and_axis(a: *const V3, b: *const V3, axis: *const V3) -> f32;
    #[link_name = "rs_vq_project_onto_normal"] fn automap_cb_vector3_project_onto_normal(out: *mut V3, v: *const V3, n: *const V3) -> f32;
    #[link_name = "rs_vq_v3_normalize_safe"] fn automap_cb_vector3_normalize_safe(v: *mut V3);
    #[link_name = "rs_tables_levels_automap_labels_parse_table"] fn automap_cb_labels_parse_table();
    #[link_name = "rs_console_saves_automap_labels_save"] fn automap_cb_labels_save() -> i32;
    fn sinf(x: f32) -> f32;
    fn cosf(x: f32) -> f32;
}
#[inline(always)]
unsafe fn automap_cb_char_get_name(c: *mut c_void) -> *const c_char { crate::char_records::game::rs_char_records_get_name(c.cast()).cast_const() }
#[inline(always)]
unsafe fn automap_cb_char_get_display_name(c: *mut c_void, buf: *mut c_char) { crate::char_records::game::rs_char_records_display_name(c.cast(), buf) }
#[inline(always)]
unsafe fn automap_cb_living_from_handle(h: i32) -> *mut c_void { crate::objects::rs_living_from_handle(h).cast() }
#[inline(always)]
unsafe fn automap_cb_level_marker_find(name: *const c_char, pos: *mut V3, orient: *mut f32) -> bool { crate::goals_doors::rs_goals_doors_level_marker_find(name, pos.cast(), orient) }
#[inline(always)]
unsafe fn automap_cb_navpoint_find(name: *const c_char) -> *mut c_void { crate::ls_common::internal::rs_ls_common_navpoint_find(name).cast() }
#[inline(always)]
unsafe fn automap_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(name.cast(), path_id, unk) }
#[inline(always)]
unsafe fn automap_cb_gr_set_color_ptr(c: *mut u32) { crate::gr2d::rs_gr2d_set_color_ptr(c.cast_const().cast()) }
#[inline(always)]
unsafe fn automap_cb_gr_rotate_vertex(out: *mut Vertex, p: *const V3) -> u8 { crate::gr3d::rs_gr3d_rotate_vertex(out.cast(), p.cast()) }
#[inline(always)]
unsafe fn automap_cb_gr_project_vertex(v: *mut Vertex) -> u8 { crate::gr3d::rs_gr3d_project_vertex(v.cast()) }
#[inline(always)]
unsafe fn automap_cb_gr_cull_sphere(pos: *const V3, radius: f32, ignore_far: bool) -> bool { crate::gr3d::rs_gr3d_cull_sphere(pos.cast(), radius, ignore_far) }
#[inline(always)]
unsafe fn automap_cb_print_to_console(text: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }

// ---- Helpers --------------------------------------------------------------------------------------------------------


/// automap_get_zoom (the inline of new_automap.cpp): the resolution zoom of the map bitmap.
#[inline(always)]
unsafe fn zoom() -> f32 {
    match resolution_index {
        0 => 1.0,
        1 => 1.25,
        2 => 1.6,
        _ => 1.0,
    }
}

macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *const c_char
    };
}

#[inline(always)]
unsafe fn view_pos(k: usize) -> i32 {
    *(addr_of!(automap_view_pos) as *const i32).offset(resolution_index as isize * 2 + k as isize)
}
#[inline(always)]
unsafe fn view_size(k: usize) -> i32 {
    *(addr_of!(automap_view_size) as *const i32).offset(resolution_index as isize * 2 + k as isize)
}
#[inline(always)]
unsafe fn res_table(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(resolution_index as isize)
}
#[inline(always)]
unsafe fn label(i: i32) -> *mut Label {
    (addr_of_mut!(automap_labels) as *mut Label).offset(i as isize)
}
#[inline(always)]
unsafe fn spos(i: i32) -> *mut [i32; 2] {
    (addr_of_mut!(automap_label_screen_pos) as *mut [i32; 2]).offset(i as isize)
}
#[inline(always)]
unsafe fn button(i: i32) -> *mut ButtonState {
    (addr_of_mut!(automap_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn layer_map(i: i32) -> i32 {
    *automap_cb_level_layer_maps().offset(i as isize)
}
#[inline(always)]
unsafe fn color_ptr(ty: i32) -> *mut u32 {
    (addr_of_mut!(automap_label_type_colors) as *mut u32).offset(ty as isize)
}
#[inline(always)]
unsafe fn suffix() -> *const c_char {
    *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize)
}
unsafe fn cur_pos() -> V3 {
    *automap_cb_char_pos(automap_cb_cur_character())
}
unsafe fn script_index() -> i32 {
    automap_cb_level_script_find_index(cur_level_index, automap_cb_level_script_name())
}
unsafe fn play(handle: i32) {
    automap_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}

// ---- new_automap.cpp ------------------------------------------------------------------------------------------------

unsafe fn load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = automap_cb_ui_get_scale();
    for i in 0..AUTOMAP_NUM_BUTTONS {
        let b = button(i as i32);
        let d = addr_of!(automap_button_defs[i]);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        automap_cb_progress_update(0);
        if (*d).name[0] != 0 {
            let mut filename = [0 as c_char; 128];
            c_strcpy(filename.as_mut_ptr(), (*d).name.as_ptr());
            c_strcat(filename.as_mut_ptr(), suffix());
            (*b).bitmap = automap_cb_bm_load(filename.as_ptr(), path_interface, -1);
            let p = (addr_of!((*d).pos) as *const i32).offset(resolution_index as isize * 2);
            (*b).x = *p;
            (*b).y = *p.add(1);
            automap_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = cvtt(wi((*b).w) * w(scale) + 0.5);
            (*b).h = cvtt(wi((*b).h) * w(scale) + 0.5);
            if i == 0 {
                (*b).flags |= 1;
            }
        }
    }
    if automap_cb_level_num_layers() > 0 {
        let z = zoom();
        let (mut ww, mut hh) = (0i32, 0i32);
        let (mut wx, mut wz) = (0f32, 0f32);
        automap_cb_bm_get_dimensions(layer_map(0), &mut ww, &mut hh);
        get_world_scale(&mut wx, &mut wz);
        automap_scale_x = (wi(ww) * w(wx) * w(z)) as f32;
        automap_scale_y = (wi(hh) * w(wz) * w(z)) as f32;
    }
    automap_mask_bm = automap_cb_bm_load(automap_mask_bm_name, path_interface, -1);
    automap_cb_bm_get_dimensions(automap_mask_bm, addr_of_mut!(automap_mask_w), addr_of_mut!(automap_mask_h));
    let m = if automap_scale_x > automap_scale_y { automap_scale_x } else { automap_scale_y };
    automap_mask_tile_w = cvtt(w(automap_scale_x) + w(m) + 1.0);
    let m = if automap_scale_x > automap_scale_y { automap_scale_x } else { automap_scale_y };
    automap_mask_tile_h = cvtt(w(automap_scale_y) + w(m) + 1.0);
    automap_cb_progress_update(0);

    automap_label_bm =
        automap_cb_bm_load(*(addr_of!(automap_label_bm_names) as *const *const c_char).offset(ui_hires as isize), path_interface, -1);
    automap_cb_bm_get_dimensions(automap_label_bm, addr_of_mut!(automap_label_bm_w), addr_of_mut!(automap_label_bm_h));
    automap_label_bm_w = cvtt(wi(automap_label_bm_w) * w(scale) + 0.5);
    automap_label_bm_h = cvtt(wi(automap_label_bm_h) * w(scale) + 0.5);
    automap_cb_progress_update(0);

    automap_camera_bm = automap_cb_bm_load(addr_of!(automap_camera_bm_name) as *const c_char, path_interface, -1);
    automap_cb_bm_get_dimensions(automap_camera_bm, addr_of_mut!(automap_camera_bm_w), addr_of_mut!(automap_camera_bm_h));
    automap_cb_progress_update(0);

    automap_you_are_here_bm = automap_cb_bm_load(addr_of!(automap_you_are_here_bm_name) as *const c_char, path_interface, -1);
    automap_cb_bm_get_dimensions(automap_you_are_here_bm, addr_of_mut!(automap_you_are_here_w), addr_of_mut!(automap_you_are_here_h));
    let sh = (w(automap_mask_tile_h as f32) / wi(automap_mask_h)) as f32;
    automap_mask_scale = ((w(sh) + w(automap_mask_tile_w as f32) / wi(automap_mask_w)) * 0.375) as f32;
}

unsafe fn init() {
    count(C_INIT);
    crate::map_notes::opened(cur_level_index);
    show_player_layer();
    automap_mouse_mode = 0;
    automap_pressed_button = -1;
    center_on_player();
    labels_update_positions();
    select_label(-1);
}

unsafe fn select_label(index: i32) {
    count(C_SELECT_LABEL);
    let text = addr_of_mut!(automap_label_text) as *mut c_char;
    let mut lengths = [0i32; 4];
    let mut starts = [0i32; 4];
    *text = 0;
    automap_selected_label = index;
    if index >= 0 {
        let lab = label(index);
        let n = automap_cb_gr_split_str(lengths.as_mut_ptr(), starts.as_mut_ptr(), (*lab).text.as_ptr(),
                                        res_table(addr_of!(automap_label_wrap_w)), 4, 0, -1);
        let mut pos: i32 = 0;
        let mut i = 0;
        while i < n {
            if i > 0 {
                *text.offset(pos as isize) = b'\n' as c_char;
                pos += 1;
            }
            let li = *lengths.as_ptr().offset(i as isize);
            let si = *starts.as_ptr().offset(i as isize);
            c_strncpy(text.offset(pos as isize), (*lab).text.as_ptr().offset(si as isize), li as isize as usize);
            pos = pos.wrapping_add(li);
            i += 1;
        }
        *text.offset(pos as isize) = 0;
        automap_cb_gr_get_string_size(addr_of_mut!(automap_label_w), addr_of_mut!(automap_label_h), text, -1, -1);
        let sp = spos(automap_selected_label);
        automap_label_box_x = (*sp)[0]
            .wrapping_sub(automap_label_w / 2)
            .wrapping_sub(automap_label_margin.left)
            .wrapping_add(1);
        automap_label_box_y = (*sp)[1]
            .wrapping_sub(res_table(addr_of!(automap_label_box_gap)))
            .wrapping_sub(automap_label_bm_h / 2)
            .wrapping_sub(automap_label_margin.top)
            .wrapping_sub(automap_label_margin.bottom)
            .wrapping_sub(automap_label_h)
            .wrapping_sub(2);
    }
}


unsafe fn center_on_player() {
    count(C_CENTER_ON_PLAYER);
    let z = zoom();
    let (mut mx, mut my) = (0f32, 0f32);
    let p = cur_pos();
    world_to_map(&mut mx, &mut my, p.x, p.z);
    let x0 = map_px(automap_layer_w, mx, z);
    let y0 = map_px(automap_layer_h, my, z);
    if automap_centered != 0 {
        automap_scroll_x = (view_size(0) / 2).wrapping_sub(x0);
        automap_scroll_y = (view_size(1) / 2).wrapping_sub(y0);
    } else {
        automap_scroll_x = automap_saved_scroll_x;
        automap_scroll_y = automap_saved_scroll_y;
    }
}

unsafe fn labels_update_positions() {
    count(C_LABELS_UPDATE_POSITIONS);
    let z = zoom();
    let (mut mx, mut my) = (0f32, 0f32);
    let mut i = 0;
    while i < automap_num_labels {
        let lab = label(i);
        let sp = spos(i);
        if (*lab).layer != automap_layer {
            (*sp)[0] = -1;
            (*sp)[1] = -1;
        } else {
            world_to_map(&mut mx, &mut my, (*lab).x, (*lab).z);
            (*sp)[0] = map_px(automap_layer_w, mx, z);
            (*sp)[1] = map_px(automap_layer_h, my, z);
        }
        i += 1;
    }
}

unsafe fn show_player_layer() {
    count(C_SHOW_PLAYER_LAYER);
    set_layer(layer_map_index(automap_cb_char_layer(automap_cb_cur_character())));
    automap_on_player_layer = 1;
    automap_centered = 1;
    automap_saved_scroll_x = 0;
    automap_saved_scroll_y = 0;
}

unsafe fn set_layer(layer: i32) {
    count(C_SET_LAYER);
    if layer >= 0 && layer < automap_cb_level_num_layers() {
        automap_layer = layer;
        automap_cb_bm_get_dimensions(layer_map(layer), addr_of_mut!(automap_layer_w), addr_of_mut!(automap_layer_h));
        labels_update_positions();
        select_label(-1);
        update_layer_buttons();
    }
}

unsafe fn update_layer_buttons() {
    count(C_UPDATE_LAYER_BUTTONS);
    if automap_layer <= 0 {
        (*button(1)).flags |= 4;
        (*button(2)).flags |= 4;
    } else {
        (*button(1)).flags &= !4;
        (*button(2)).flags &= !4;
    }
    if automap_layer >= automap_cb_level_num_layers().wrapping_sub(1) {
        (*button(3)).flags |= 4;
        (*button(4)).flags |= 4;
    } else {
        (*button(3)).flags &= !4;
        (*button(4)).flags &= !4;
    }
}

unsafe fn frame(mut key: i32) -> i32 {
    count(C_FRAME);
    if crate::map_notes::on() {
        crate::map_notes::mouse_at(game_mouse_x, game_mouse_y);
    }
    for i in 0..AUTOMAP_NUM_BUTTONS as i32 {
        (*button(i)).flags &= !2;
    }
    center_on_player();
    if automap_on_player_layer != 0 {
        let layer = layer_map_index(automap_cb_char_layer(automap_cb_cur_character()));
        if layer != automap_layer {
            set_layer(layer);
        }
    }
    if player_input[0] & 0x10 == 0 {
        match automap_mouse_mode {
            0 => key = handle_click(key),
            1 => update_buttons(),
            2 => drag_scroll(),
            3 => add_label_at_mouse(),
            4 => key = label_text_input(key),
            5 => label_box_hover(),
            6 => labels_hover(),
            _ => {}
        }
    }
    key
}

unsafe fn handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    automap_pressed_button = -1;
    for i in 0..AUTOMAP_NUM_BUTTONS as i32 {
        let b = button(i);
        if (*b).flags & 4 == 0
            && automap_button_defs[i as usize].flags & 1 != 0
            && automap_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h)
        {
            (*b).flags |= 2;
            automap_pressed_button = i;
            if automap_cb_mouse_was_pressed(0) {
                automap_mouse_mode = 1;
                return key;
            }
            break;
        }
    }

    if automap_mask_bm >= 0
        && automap_cb_point_in_rect(game_mouse_x, game_mouse_y, view_pos(0), view_pos(1), view_size(0), view_size(1))
    {
        if automap_cb_mouse_was_pressed(0) {
            if automap_cb_key_is_down(key::LCONTROL) || automap_cb_key_is_down(key::RCONTROL) {
                automap_label_edit_mode = AUTOMAP_LABEL_CUSTOM;
                automap_mouse_mode = 3;
                return key;
            }
            if automap_selected_label >= 0 {
                let sp = spos(automap_selected_label);
                if map_point_revealed((*sp)[0], (*sp)[1], true) {
                    let x = view_pos(0).wrapping_add(automap_scroll_x).wrapping_add(automap_label_box_x);
                    let y = view_pos(1).wrapping_add(automap_scroll_y).wrapping_add(automap_label_box_y);
                    if automap_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, automap_label_w, automap_label_h) {
                        if (*label(automap_selected_label)).ty == AUTOMAP_LABEL_CUSTOM {
                            automap_label_editing = 1;
                            automap_mouse_mode = 5;
                        }
                        return key;
                    }
                }
            }
            let mut i = 0;
            while i < automap_num_labels {
                let sp = spos(i);
                if (*label(i)).layer == automap_layer && map_point_revealed((*sp)[0], (*sp)[1], true) {
                    let x = view_pos(0)
                        .wrapping_sub(automap_label_bm_w / 2)
                        .wrapping_add((*sp)[0])
                        .wrapping_add(automap_scroll_x);
                    let y = view_pos(1)
                        .wrapping_sub(automap_label_bm_h / 2)
                        .wrapping_add(automap_scroll_y)
                        .wrapping_add((*sp)[1]);
                    if automap_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, automap_label_bm_w, automap_label_bm_h) {
                        automap_hover_label = i;
                        automap_label_editing = 1;
                        automap_mouse_mode = 6;
                        return key;
                    }
                }
                i += 1;
            }
            // round 22, MapNotes: the text of a note that is not open, clicked like its marker
            let own = if crate::map_notes::on() { crate::map_notes::text_at(game_mouse_x, game_mouse_y, automap_num_labels) } else { None };
            select_label(own.unwrap_or(-1));
            return key;
        }
        if automap_cb_mouse_was_pressed(1) {
            automap_mouse_mode = 2;
            if automap_centered != 0 {
                let z = zoom();
                let (mut mx, mut my) = (0f32, 0f32);
                let p = cur_pos();
                world_to_map(&mut mx, &mut my, p.x, p.z);
                let x = map_px(automap_layer_w, mx, z);
                automap_drag_start_scroll_x = (view_size(0) / 2).wrapping_sub(x);
                let y = map_px(automap_layer_h, my, z);
                automap_drag_start_scroll_y = (view_size(1) / 2).wrapping_sub(y);
            } else {
                automap_drag_start_scroll_x = automap_saved_scroll_x;
                automap_drag_start_scroll_y = automap_saved_scroll_y;
            }
            automap_drag_start_mouse_x = game_mouse_x;
            automap_drag_start_mouse_y = game_mouse_y;
            return key;
        }
    }

    match key {
        key::DELETE => {
            if automap_selected_label >= 0 && (*label(automap_selected_label)).ty == AUTOMAP_LABEL_CUSTOM {
                let lab = label(automap_selected_label);
                if (*lab).ty == AUTOMAP_LABEL_CUSTOM {
                    let idx = script_index();
                    automap_cb_sg_label_remove(cur_level_index, idx, lab);
                }
                label_delete(automap_selected_label);
                labels_update_positions();
                select_label(-1);
                return 0;
            }
        }
        key::ESC | key::M => {
            automap_cb_interface_close_screen();
            play(0x24);
            return 0;
        }
        key::C => {
            automap_cb_interface_set_screen(5, null_mut());
            play(0x27);
            return 0;
        }
        key::I => {
            let mut arg: bool = false;
            automap_cb_interface_set_screen(1, &mut arg as *mut bool as *mut c_void);
            play(0x27);
            return 0;
        }
        key::R => {
            automap_cb_interface_set_screen(2, null_mut());
            play(0x27);
            return 0;
        }
        key::S => {
            automap_cb_interface_set_screen(6, null_mut());
            play(0x27);
            return 0;
        }
        _ => {}
    }
    key
}

unsafe fn map_point_revealed(mut x: i32, mut y: i32, scaled: bool) -> bool {
    count(C_MAP_POINT_REVEALED);
    if Map_mask == 0 {
        return true;
    }
    if scaled {
        let z = zoom();
        x = cvtt(wi(x) / w(z) + 0.5);
        y = cvtt(wi(y) / w(z) + 0.5);
    }
    if x < 0 {
        x = 0;
    } else if x >= automap_layer_w {
        x = automap_layer_w.wrapping_sub(1);
    }
    if y < 0 {
        y = 0;
    } else if y >= automap_layer_h {
        y = automap_layer_h.wrapping_sub(1);
    }
    let (mut cw, mut ch) = (0f32, 0f32);
    get_world_scale(&mut cw, &mut ch);
    let cx = cvtt(wi(x) / (wi(automap_layer_w) * w(cw)));
    let cy = cvtt(wi(y) / (wi(automap_layer_h) * w(ch)));
    is_cell_revealed(cur_level_index, automap_layer, cx, cy) != 0
}

unsafe fn update_buttons() {
    count(C_UPDATE_BUTTONS);
    let b = automap_pressed_button;
    let press = b.wrapping_add(1);
    if b >= 0 && b < AUTOMAP_NUM_BUTTONS as i32 {
        let bt = button(press);
        if automap_cb_point_in_rect(game_mouse_x, game_mouse_y, (*bt).x, (*bt).y, (*bt).w, (*bt).h) {
            (*bt).flags |= 2;
        }
        if automap_cb_mouse_is_down(0) {
            return;
        }
        if (*bt).flags & 2 != 0 {
            button_action(press);
        }
    }
    automap_mouse_mode = 0;
}

unsafe fn button_action(id: i32) {
    count(C_BUTTON_ACTION);
    match id {
        2 => {
            layer_down();
            play(0x27);
        }
        4 => {
            layer_up();
            play(0x27);
        }
        6 => {
            show_player_layer();
            play(0x23);
        }
        8 => {
            automap_cb_interface_close_screen();
            play(0x24);
        }
        _ => {}
    }
}

unsafe fn layer_down() {
    count(C_LAYER_DOWN);
    if automap_layer > 0 {
        set_layer(automap_layer - 1);
        automap_on_player_layer = 0;
    }
}

unsafe fn layer_up() {
    count(C_LAYER_UP);
    if automap_layer < automap_cb_level_num_layers().wrapping_sub(1) {
        set_layer(automap_layer + 1);
        automap_on_player_layer = 0;
    }
}

unsafe fn drag_scroll() {
    count(C_DRAG_SCROLL);
    let z = zoom();
    let x = automap_drag_start_scroll_x.wrapping_sub(automap_drag_start_mouse_x).wrapping_add(game_mouse_x);
    let half = view_size(0) / 2;
    let m = if x < half { x } else { half };
    {
        let mut lim = cvtt(wi(half) - wi(automap_layer_w) * w(z) + 0.5);
        if m > lim {
            lim = m;
        }
        automap_saved_scroll_x = lim;
    }
    let y = automap_drag_start_scroll_y.wrapping_sub(automap_drag_start_mouse_y).wrapping_add(game_mouse_y);
    let half = view_size(1) / 2;
    let mut m = if y < half { y } else { half };
    {
        let lim = cvtt(wi(half) - wi(automap_layer_h) * w(z) + 0.5);
        if m <= lim {
            m = lim;
        }
        automap_saved_scroll_y = m;
    }
    automap_centered = 0;
    if !automap_cb_mouse_is_down(1) {
        automap_mouse_mode = 0;
    }
}

unsafe fn add_label_at_mouse() {
    count(C_ADD_LABEL_AT_MOUSE);
    let (mut x, mut y) = (0i32, 0i32);
    if automap_cb_mouse_is_down(0) {
        return;
    }
    if mouse_to_map_cell(&mut x, &mut y, game_mouse_x, game_mouse_y)
        && map_point_revealed(x, y, false)
        && (automap_label_edit_mode != AUTOMAP_LABEL_CUSTOM || automap_cb_sg_label_count() < 0x80)
    {
        let index = label_alloc();
        if index >= 0 {
            let lab = label(index);
            let script = script_index();
            (*lab).ty = automap_label_edit_mode;
            map_to_world(addr_of_mut!((*lab).x), addr_of_mut!((*lab).z), x, y);
            (*lab).layer = automap_layer;
            (*lab).text[0] = 0;
            if automap_label_edit_mode == AUTOMAP_LABEL_CUSTOM {
                automap_cb_sg_label_add(cur_level_index, script, lab);
            }
            labels_update_positions();
            select_label(index);
            automap_cb_timer_set_timeout(500);
            automap_label_cursor_on = 1;
            automap_mouse_mode = 4;
            return;
        }
    }
    automap_mouse_mode = 0;
}

unsafe fn mouse_to_map_cell(out_x: *mut i32, out_y: *mut i32, mx: i32, my: i32) -> bool {
    count(C_MOUSE_TO_MAP_CELL);
    let z = zoom();
    *out_x = cvtt(wi(mx.wrapping_sub(view_pos(0)).wrapping_sub(automap_scroll_x)) / w(z) + 0.5);
    *out_y = cvtt(wi(my.wrapping_sub(view_pos(1)).wrapping_sub(automap_scroll_y)) / w(z) + 0.5);
    *out_x >= 0 && *out_x < automap_layer_w && *out_y >= 0 && *out_y < automap_layer_h
}

unsafe fn map_to_world(out_x: *mut f32, out_z: *mut f32, mx: i32, my: i32) {
    count(C_MAP_TO_WORLD);
    let step_z = ((w(automap_lower_right.z) - w(automap_upper_left.z)) / wi(automap_layer_h)) as f32;
    let step_x = ((w(automap_lower_right.x) - w(automap_upper_left.x)) / wi(automap_layer_w)) as f32;
    *out_x = (w(step_x) * wi(mx) + w(automap_upper_left.x)) as f32;
    *out_z = (wi(my) * w(step_z) + w(automap_upper_left.z)) as f32;
}

/// The custom label saved again (removed, then added) in the savegame.
unsafe fn resave(lab: *mut Label) {
    if (*lab).ty == AUTOMAP_LABEL_CUSTOM {
        let script = script_index();
        automap_cb_sg_label_remove(cur_level_index, script, lab);
        automap_cb_sg_label_add(cur_level_index, script, lab);
    }
}

/// Round 22, MapNotes: a note left without a text goes away. True when it did.
unsafe fn drop_empty_note() -> bool {
    let i = automap_selected_label;
    if !crate::map_notes::on() || i < 0 || i >= automap_num_labels || (*label(i)).ty != AUTOMAP_LABEL_CUSTOM || (*label(i)).text[0] != 0 {
        return false;
    }
    automap_cb_sg_label_remove(cur_level_index, script_index(), label(i));
    label_delete(i);
    labels_update_positions();
    select_label(-1);
    automap_mouse_mode = 0;
    true
}

unsafe fn label_text_input(key: i32) -> i32 {
    count(C_LABEL_TEXT_INPUT);
    let mut changed = false;
    if automap_selected_label < 0 {
        automap_mouse_mode = 0;
        return 0;
    }
    let lab = label(automap_selected_label);
    if key != 0 {
        let c = automap_cb_key_to_ascii(key);
        if c != 0xff {
            let s: [c_char; 2] = [c as c_char, 0];
            if (c_strlen((*lab).text.as_ptr()) as i32) < 0x1f {
                c_strcat((*lab).text.as_mut_ptr(), s.as_ptr());
                changed = true;
            }
        } else {
            match key {
                key::ESC | key::ENTER => {
                    resave(lab);
                    automap_mouse_mode = 0;
                    drop_empty_note();
                    return 0;
                }
                key::BACKSPACE => {
                    let len = c_strlen((*lab).text.as_ptr()) as i32;
                    if len > 0 {
                        (*lab).text[(len - 1) as usize] = 0;
                        changed = true;
                    }
                }
                _ => {}
            }
        }
    }
    if changed {
        select_label(automap_selected_label);
    }
    if automap_cb_timer_elapsed() || changed {
        automap_cb_timer_set_timeout(500);
        if automap_label_cursor_on != 0 && !changed {
            automap_label_cursor_on = 0;
        } else {
            automap_label_cursor_on = 1;
        }
    }
    if automap_cb_mouse_was_pressed(0) {
        resave(lab);
        automap_label_editing = 0;
        automap_mouse_mode = 5;
        drop_empty_note();
    }
    0
}

unsafe fn label_box_hover() {
    count(C_LABEL_BOX_HOVER);
    if automap_selected_label < 0 || automap_cb_mouse_is_down(0) {
        return;
    }
    let x = view_pos(0).wrapping_add(automap_scroll_x).wrapping_add(automap_label_box_x);
    let y = view_pos(1).wrapping_add(automap_scroll_y).wrapping_add(automap_label_box_y);
    if automap_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, automap_label_w, automap_label_h) {
        automap_mouse_mode = 4;
        return;
    }
    if automap_label_editing != 0 {
        select_label(-1);
    }
    automap_mouse_mode = 0;
}

unsafe fn labels_hover() {
    count(C_LABELS_HOVER);
    if automap_cb_mouse_is_down(0) {
        return;
    }
    let sp = spos(automap_hover_label);
    let x = (*sp)[0].wrapping_add(view_pos(0)).wrapping_sub(automap_label_bm_w / 2).wrapping_add(automap_scroll_x);
    let y = (*sp)[1].wrapping_add(view_pos(1)).wrapping_sub(automap_label_bm_h / 2).wrapping_add(automap_scroll_y);
    if automap_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, automap_label_bm_w, automap_label_bm_h) {
        select_label(automap_hover_label);
        automap_mouse_mode = 0;
        return;
    }
    if automap_label_editing != 0 {
        select_label(-1);
    }
    automap_mouse_mode = 0;
}

unsafe fn draw() {
    count(C_DRAW);
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    automap_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let sw = automap_cb_gr_screen_width();
    let sh = automap_cb_gr_screen_height();
    automap_cb_gr_set_clip(0, 0, sw, sh);
    automap_cb_gr_set_color(255, 255, 255, 255);
    for i in 0..AUTOMAP_NUM_BUTTONS as i32 {
        let b = button(i);
        if (*b).flags & 3 != 0 {
            automap_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    draw_map();
    draw_title();
    if Show_coordinates != 0 {
        automap_cb_empty_frame_hook();
    }
    automap_cb_gr_set_clip(cx, cy, cw, ch);
}

unsafe fn draw_map() {
    count(C_DRAW_MAP);
    if automap_cb_level_num_layers() <= 0 {
        return;
    }
    let z = zoom();
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    automap_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let (mut mx, mut my) = (0f32, 0f32);
    let p = cur_pos();
    world_to_map(&mut mx, &mut my, p.x, p.z);
    let player_x = map_px(automap_layer_w, mx, z);
    let player_y = map_px(automap_layer_h, my, z);
    automap_cb_gr_set_color(255, 255, 255, 255);

    let lw_z = cvtt(wi(automap_layer_w) * w(z) + 0.5);
    let lh_z = cvtt(wi(automap_layer_h) * w(z) + 0.5);
    if Map_mask != 0 {
        let vx = view_pos(0);
        let vy = view_pos(1);
        let ox = vx.wrapping_add(automap_scroll_x);
        let oy = vy.wrapping_add(automap_scroll_y);
        let left = if vx > ox { vx } else { ox };
        let top = if vy > oy { vy } else { oy };
        let a = view_size(0).wrapping_add(vx);
        let b = cvtt(wi(automap_layer_w) * w(z) + wi(ox) + 0.5);
        let right = if a < b { a } else { b };
        let a = view_size(1).wrapping_add(vy);
        let b = cvtt(wi(automap_layer_h) * w(z) + wi(oy) + 0.5);
        let bottom = if a < b { a } else { b };
        automap_cb_gr_set_clip(left, top, right.wrapping_sub(left), bottom.wrapping_sub(top));
        let mut i = 0;
        while i < automap_cells_x {
            let mut j = 0;
            while j < automap_cells_z {
                if is_cell_revealed(cur_level_index, automap_layer, i, j) != 0 {
                    let x = cvtt((wi(i) + 0.5) * w(automap_scale_x) + 0.5)
                        .wrapping_add(view_pos(0))
                        .wrapping_add(automap_scroll_x);
                    let y = cvtt((wi(j) + 0.5) * w(automap_scale_y) + 0.5)
                        .wrapping_add(view_pos(1))
                        .wrapping_add(automap_scroll_y);
                    automap_cb_gr_bitmap_stretched(automap_mask_bm,
                                                   x.wrapping_sub(automap_mask_tile_w / 2).wrapping_sub(left),
                                                   y.wrapping_sub(automap_mask_tile_h / 2).wrapping_sub(top),
                                                   automap_mask_tile_w, automap_mask_tile_h, 0, 0, automap_mask_w,
                                                   automap_mask_h, gr_mode_automap_additive);
                }
                j += 1;
            }
            i += 1;
        }
        automap_cb_gr_set_clip(view_pos(0), view_pos(1), view_size(0), view_size(1));
        automap_cb_gr_bitmap_stretched(layer_map(automap_layer), automap_scroll_x, automap_scroll_y, lw_z, lh_z, 0, 0,
                                       automap_layer_w, automap_layer_h, automap_cb_mode_automap_masked());
    } else {
        automap_cb_gr_set_clip(view_pos(0), view_pos(1), view_size(0), view_size(1));
        automap_cb_gr_bitmap_stretched(layer_map(automap_layer), automap_scroll_x, automap_scroll_y, lw_z, lh_z, 0, 0,
                                       automap_layer_w, automap_layer_h, gr_mode_ui_bitmap);
    }

    if Map_grid != 0 {
        let rows = cvtt(wi(automap_layer_h) / w(automap_scale_y)).wrapping_add(1);
        let cols = cvtt(wi(automap_layer_w) / w(automap_scale_x)).wrapping_add(1);
        automap_cb_gr_set_color(0, 128, 0, 255);
        let mut i = 0;
        while i < rows {
            let y = (wi(i) * w(automap_scale_y) + wi(automap_scroll_y)) as f32;
            automap_cb_gr_line(automap_scroll_x as f32, y, automap_scroll_x.wrapping_add(automap_layer_w) as f32, y,
                               gr_line_mode);
            i += 1;
        }
        let mut i = 0;
        while i < cols {
            let x = (wi(i) * w(automap_scale_x) + wi(automap_scroll_x)) as f32;
            automap_cb_gr_line(x, automap_scroll_y as f32, x, automap_scroll_y.wrapping_add(automap_layer_h) as f32,
                               gr_line_mode);
            i += 1;
        }
        automap_cb_gr_set_color(0, 128, 128, 128);
        let mut i = 0;
        while i < automap_cells_x {
            let mut j = 0;
            while j < automap_cells_z {
                if is_cell_revealed(cur_level_index, automap_layer, i, j) != 0 {
                    automap_cb_gr_rect(cvtt(wi(i) * w(automap_scale_x) + wi(automap_scroll_x) + 0.5),
                                       cvtt(wi(j) * w(automap_scale_y) + wi(automap_scroll_y) + 0.5),
                                       cvtt(w(automap_scale_x) + 0.5), cvtt(w(automap_scale_y) + 0.5), gr_rect_mode, 1.0);
                }
                j += 1;
            }
            i += 1;
        }
    }

    automap_cb_gr_set_color(255, 255, 255, 255);
    let sx = automap_scroll_x.wrapping_add(player_x);
    let sy = automap_scroll_y.wrapping_add(player_y);
    if automap_camera_bm >= 0 {
        let heading = automap_cb_camera_heading();
        let size = cvtt(wi(automap_camera_bm_h) * w(automap_mask_scale) * w(z) + 0.5);
        let s = sinf(heading);
        let fx = cvtt(w(s) * wi(size) * 0.5 + 0.5).wrapping_add(view_pos(0)).wrapping_add(sx) as f32;
        let c = cosf(heading);
        let fy = view_pos(1).wrapping_sub(cvtt(w(c) * wi(size) * 0.5 + 0.5)).wrapping_add(sy) as f32;
        automap_cb_gr_bitmap_float(automap_camera_bm, fx, fy, (w(automap_mask_scale) * w(z)) as f32, heading,
                                   gr_bitmap_wrap_mode);
    }
    {
        let ww = cvtt(wi(automap_you_are_here_w) * w(z) + 0.5);
        let hh = cvtt(wi(automap_you_are_here_h) * w(z) + 0.5);
        if game_flags & 2 != 0 {
            let head = automap_cb_party_head();
            let mut pl = automap_cb_player_next(head);
            while pl != head {
                let c = automap_cb_living_from_handle(automap_cb_player_handle(pl));
                if !c.is_null() {
                    let cp = *automap_cb_char_pos(c);
                    world_to_map(&mut mx, &mut my, cp.x, cp.z);
                    automap_cb_gr_bitmap(automap_you_are_here_bm,
                                         map_px(automap_layer_w, mx, z).wrapping_sub(ww / 2).wrapping_add(automap_scroll_x),
                                         map_px(automap_layer_h, my, z).wrapping_sub(hh / 2).wrapping_add(automap_scroll_y),
                                         gr_bitmap_wrap_mode);
                }
                pl = automap_cb_player_next(pl);
            }
        } else {
            automap_cb_gr_bitmap(automap_you_are_here_bm, sx.wrapping_sub(ww / 2), sy.wrapping_sub(hh / 2),
                                 gr_bitmap_wrap_mode);
        }
    }
    if crate::map_notes::on() {
        draw_notes(); // round 22: under the markers and the open label
    }
    {
        let map_w = lw_z;
        let map_h = lh_z;
        let mut i = 0;
        while i < automap_num_labels {
            let sp = spos(i);
            if (*label(i)).layer == automap_layer
                && automap_cb_point_in_rect((*sp)[0], (*sp)[1], 0, 0, map_w, map_h)
                && map_point_revealed((*sp)[0], (*sp)[1], true)
            {
                draw_label(i);
            }
            i += 1;
        }
    }
    if crate::map_notes::on() {
        crate::map_notes::draw_over(); // round 22: the text under the mouse and the hint
    }
    automap_cb_gr_set_clip(cx, cy, cw, ch);
}

/// Round 22, MapNotes (map_notes.rs): the names and texts on the map.
unsafe fn draw_notes() {
    let n = automap_num_labels.clamp(0, AUTOMAP_MAX_LABELS) as usize;
    let z = zoom();
    let on_map = |x: f32, wz: f32| {
        let (mut mx, mut my) = (0f32, 0f32);
        world_to_map(&mut mx, &mut my, x, wz);
        [map_px(automap_layer_w, mx, z), map_px(automap_layer_h, my, z)]
    };
    let mouse_seen = || {
        let (mut x, mut y) = (0i32, 0i32);
        let m = crate::map_notes::mouse();
        mouse_to_map_cell(&mut x, &mut y, m[0], m[1]) && map_point_revealed(x, y, false)
    };
    let index = |layer: i32| if (0..40).contains(&layer) { layer_map_index(layer) } else { -1 };
    let map = crate::map_notes::Map {
        level: cur_level_index,
        layer: automap_layer,
        view: [view_pos(0), view_pos(1), view_size(0), view_size(1)],
        scroll: [automap_scroll_x, automap_scroll_y],
        upper_left: *addr_of!(automap_upper_left),
        labels: core::slice::from_raw_parts(label(0), n),
        spots: core::slice::from_raw_parts(spos(0), n),
        mark: [automap_label_bm_w / 2, automap_label_bm_h / 2],
        selected: automap_selected_label,
        typing: automap_mouse_mode == 4,
        ctrl: automap_cb_key_is_down(key::LCONTROL) || automap_cb_key_is_down(key::RCONTROL),
        wrap: res_table(addr_of!(automap_label_wrap_w)),
        on_map: &on_map,
        layer_index: &index,
        cell_seen: &|x, y| Map_mask == 0 || is_cell_revealed(cur_level_index, automap_layer, x, y) != 0,
        spot_seen: &|p| map_point_revealed(p[0], p[1], true),
        mouse_seen: &mouse_seen,
    };
    crate::map_notes::draw(&map);
}

unsafe fn draw_label(index: i32) {
    count(C_DRAW_LABEL);
    let (mut ww, mut hh) = (0i32, 0i32);
    let mut text = [0 as c_char; 0x120];
    let ty = (*label(index)).ty;
    let sp = spos(index);
    let mut x = (*sp)[0].wrapping_sub(automap_label_bm_w / 2).wrapping_add(automap_scroll_x);
    let mut y = (*sp)[1].wrapping_sub(automap_label_bm_h / 2).wrapping_add(automap_scroll_y);
    let m = &automap_label_margin;
    let ltext = addr_of!(automap_label_text) as *const c_char;
    automap_cb_gr_set_color(255, 255, 255, 255);
    automap_cb_ui_bitmap_scaled(automap_label_bm, x, y, gr_bitmap_wrap_mode);
    if index != automap_selected_label {
        return;
    }
    if automap_mouse_mode == 4 {
        c_strcpy(text.as_mut_ptr(), ltext);
        c_strcat(text.as_mut_ptr(), cs!("|"));
        automap_cb_gr_get_string_size(&mut ww, &mut hh, text.as_ptr(), -1, -1);
        ww = ww.wrapping_add(m.left.wrapping_add(m.right)).wrapping_add(2);
        hh = hh.wrapping_add(m.top.wrapping_add(m.bottom)).wrapping_add(2);
        x = (*spos(automap_selected_label))[0].wrapping_sub(ww / 2).wrapping_add(automap_scroll_x);
        y = automap_label_box_y.wrapping_add(automap_scroll_y);
        automap_cb_ui_draw_text_box(x, y, ww, hh);
        automap_cb_gr_set_color_ptr(color_ptr(ty));
        automap_cb_gr_string(m.left.wrapping_add(x).wrapping_add(1), m.top.wrapping_add(y).wrapping_add(1), ltext, -1,
                             gr_string_mode);
        if automap_label_cursor_on != 0 {
            let mut lines = 0i32;
            let mut p = c_strchr(ltext, b'\n');
            let mut last: *const c_char = null();
            while !p.is_null() {
                lines += 1;
                last = p;
                p = c_strchr(p.add(1), b'\n');
            }
            if !last.is_null() {
                automap_cb_gr_get_string_size(&mut ww, &mut hh, last.add(1), -1, -1);
                let fh = automap_cb_gr_get_font_height(-1);
                automap_cb_gr_string(m.left.wrapping_add(ww).wrapping_add(x).wrapping_add(1),
                                     fh.wrapping_mul(lines).wrapping_add(m.top).wrapping_add(y).wrapping_add(1), cs!("|"),
                                     -1, gr_string_mode);
                return;
            }
            automap_cb_gr_string(automap_label_w.wrapping_add(m.left).wrapping_add(x).wrapping_add(1),
                                 m.bottom.wrapping_add(y).wrapping_add(1), cs!("|"), -1, gr_string_mode);
            return;
        }
    } else {
        x = automap_label_box_x.wrapping_add(automap_scroll_x);
        y = automap_label_box_y.wrapping_add(automap_scroll_y);
        ww = automap_label_w.wrapping_add(m.left).wrapping_add(m.right).wrapping_add(2);
        hh = automap_label_h.wrapping_add(m.top).wrapping_add(m.bottom).wrapping_add(2);
        automap_cb_ui_draw_text_box(x, y, ww, hh);
        automap_cb_gr_set_color_ptr(color_ptr(ty));
        automap_cb_gr_string(m.left.wrapping_add(x).wrapping_add(1), m.left.wrapping_add(y).wrapping_add(1), ltext, -1,
                             gr_string_mode);
    }
}

unsafe fn draw_title() {
    count(C_DRAW_TITLE);
    let (mut ww, mut hh) = (0i32, 0i32);
    let mut text = [0 as c_char; 128];
    automap_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text));
    {
        let mut done = false;
        if game_flags & 2 != 0 {
            let level = automap_cb_level_table_find_id(cur_level_index);
            if level != -1 {
                c_strcpy(text.as_mut_ptr(), automap_cb_level_table_display_name(level));
                done = true;
            }
        }
        if !done {
            automap_cb_level_format_display_name(text.as_mut_ptr(), cur_level_index);
        }
    }
    automap_cb_gr_get_string_size(&mut ww, &mut hh, text.as_ptr(), -1, -1);
    let ty = res_table(addr_of!(automap_title_y));
    automap_cb_gr_string((*button(0)).w.wrapping_sub(ww) / 2, ty, text.as_ptr(), -1, gr_string_mode);
    let layers = automap_cb_level_automap_layers(cur_level_index);
    if layers > 0 {
        automap_cb_sprintf_ii(text.as_mut_ptr(), automap_cb_xstr(639), automap_layer.wrapping_add(1), layers);
        automap_cb_gr_get_string_size(&mut ww, &mut hh, text.as_ptr(), -1, -1);
        automap_cb_gr_string((*button(0)).w.wrapping_sub(ww) / 2, res_table(addr_of!(automap_layer_text_y)), text.as_ptr(),
                             -1, gr_string_mode);
    }
}

unsafe fn get_panel_width() -> i32 {
    count(C_GET_PANEL_WIDTH);
    (*button(0)).w
}

unsafe fn mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    let b = button(0);
    automap_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h)
}

/// The console's bool command (cmd_map_mask, cmd_map_grid, cmd_show_coordinates).
unsafe fn bool_command(v: *mut u8, cmd: *const c_char, var: *const c_char) {
    let buf = addr_of_mut!(string_buffer) as *mut c_char;
    if calling_a_command_function != 0 {
        automap_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as i32); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            *v = 1;
        } else if arg_type & ARG_FALSE != 0 {
            *v = 0;
        } else if arg_type & ARG_NONE != 0 {
            *v ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        automap_cb_sprintf_ss(buf, cs!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n"),
                              cmd, var);
        automap_cb_print_to_console(buf, 0);
    }
    if checking_status_for_command != 0 {
        automap_cb_sprintf_ss(buf, cs!("%s is %s\n"), cmd, if *v != 0 { cs!("TRUE") } else { cs!("FALSE") });
        automap_cb_print_to_console(buf, 0);
    }
}

unsafe fn cmd_map_mask() {
    count(C_CMD_MAP_MASK);
    bool_command(addr_of_mut!(Map_mask), cs!("map_mask"), cs!("Map_mask"));
}
unsafe fn cmd_map_grid() {
    count(C_CMD_MAP_GRID);
    bool_command(addr_of_mut!(Map_grid), cs!("map_grid"), cs!("Map_grid"));
}
unsafe fn cmd_show_coordinates() {
    count(C_CMD_SHOW_COORDINATES);
    bool_command(addr_of_mut!(Show_coordinates), cs!("show_coordinates"), cs!("Show_coordinates"));
}

unsafe fn cmd_reset_map_labels() {
    count(C_CMD_RESET_MAP_LABELS);
    if doing_help_for_comand != 0 {
        automap_cb_print_to_console(cs!("Usage: reset_map_labels"), 0);
        return;
    }
    if calling_a_command_function == 0 {
        return;
    }
    if automap_cb_gameseq_get_state() != 4 {
        automap_cb_print_to_console(cs!("Can only reset labels in gameplay mode."), 0);
        return;
    }
    if automap_mouse_mode != 0 {
        automap_cb_print_to_console(cs!("Can only reset labels in automap idle state."), 0);
        return;
    }
    if labels_reset_default() != 0 {
        automap_cb_print_to_console(cs!("Unable to reset automap labels."), 0);
        return;
    }
    automap_cb_sg_labels_reset_level(cur_level_index, script_index());
    labels_update_positions();
    select_label(-1);
    automap_cb_print_to_console(cs!("Automap labels reset."), 0);
}

// ---- unnamed_worldmap_automap_0x42f1e0.cpp --------------------------------------------------------------------------

unsafe fn pxo_login_reset() {
    count(C_PXO_LOGIN_RESET);
    pxo_login_state = 0;
}

unsafe fn worldmap_load_overlay() {
    count(C_WM_LOAD_OVERLAY);
    let mut name = [0 as c_char; 64];
    if cur_level_index == 4 {
        // sprintf(name, "%s%s", ...): the two strings one after the other.
        c_strcpy(name.as_mut_ptr(), worldmap_marker_bitmap);
        c_strcat(name.as_mut_ptr(), suffix());
        worldmap_overlay_bm = automap_cb_bm_load(name.as_ptr(), path_interface, -1);
        if worldmap_overlay_bm >= 0 {
            automap_cb_bm_get_dimensions(worldmap_overlay_bm, addr_of_mut!(worldmap_overlay_w), addr_of_mut!(worldmap_overlay_h));
        } else {
            worldmap_overlay_w = 0;
            worldmap_overlay_h = 0;
        }
        worldmap_init_locations();
        worldmap_show_locations = 1;
    }
}

#[inline(always)]
unsafe fn location(i: usize) -> *mut Location {
    (addr_of_mut!(worldmap_locations) as *mut Location).add(i)
}

unsafe fn worldmap_init_locations() {
    count(C_WM_INIT_LOCATIONS);
    let stage = automap_cb_game_stage_get();
    let early = stage < 9;
    let middle = stage >= 9 && stage < 15;
    let m = &worldmap_label_margin;
    for i in 0..WORLDMAP_NUM_LOCATIONS {
        let loc = location(i);
        let (mut ww, mut hh) = (0i32, 0i32);
        (*loc).flags = 0;
        (*loc).nav = automap_cb_navpoint_find(worldmap_location_tags[i]);
        (*loc).name = worldmap_location_names[i];
        automap_cb_gr_get_string_size(&mut ww, &mut hh, (*loc).name, -1, -1);
        (*loc).label_w = m.left.wrapping_add(m.right).wrapping_add(ww).wrapping_add(2);
        (*loc).label_h = m.top.wrapping_add(m.bottom).wrapping_add(hh).wrapping_add(2);
        let on = match i {
            0 => early,
            1 => !middle,
            2 => stage >= 2 && !middle,
            3 => automap_cb_sg_get_flag(5, cs!("got_ikaemos_map")) != 0 && !middle,
            4 => automap_cb_sg_get_flag(cur_level_index, cs!("found_khosani")) != 0 && !middle,
            5 => stage >= 14 && middle,
            6 => middle,
            _ => stage >= 13 && middle,
        };
        if on {
            (*loc).flags |= 1;
        }
    }
}

unsafe fn worldmap_frame(mut key: i32) -> i32 {
    count(C_WM_FRAME);
    let cur = automap_cb_cur_character();
    if cur.is_null() {
        return key;
    }
    if key == key::L {
        worldmap_show_locations = (worldmap_show_locations == 0) as u8;
        key = 0;
        play(0x27);
    }
    let cpos = automap_cb_char_pos(cur);
    let mut v = Vertex::zero();
    let mut p = Vertex::zero();
    automap_cb_gr_rotate_vertex(&mut v, cpos);
    automap_cb_gr_project_vertex(&mut v);
    if v.flags != 1 {
        return key;
    }
    worldmap_center_x = v.sx;
    worldmap_center_y = v.sy;
    for i in 0..WORLDMAP_NUM_LOCATIONS {
        let loc = location(i);
        (*loc).flags &= !6;
        if (*loc).flags & 1 == 0 {
            continue;
        }
        let npos = automap_cb_nav_pos((*loc).nav);
        if automap_cb_gr_cull_sphere(npos, 1.0, false) {
            let c = *cpos;
            let mut d = V3 {
                x: (w((*npos).x) - w(c.x)) as f32,
                y: (w((*npos).y) - w(c.y)) as f32,
                z: (w((*npos).z) - w(c.z)) as f32,
            };
            let dist = sqrt_f64(w(d.x) * w(d.x) + w(d.y) * w(d.y) + w(d.z) * w(d.z)) as f32;
            (*loc).scale = worldmap_marker_scale_for_distance(dist);
            automap_cb_vector3_normalize_safe(&mut d);
            let c = *cpos;
            d.x = (w(d.x) + w(c.x)) as f32;
            d.y = (w(d.y) + w(c.y)) as f32;
            d.z = (w(d.z) + w(c.z)) as f32;
            automap_cb_gr_rotate_vertex(&mut p, &d);
            automap_cb_gr_project_vertex(&mut p);
            if p.flags != 1 {
                continue;
            }
            (*loc).angle = worldmap_marker_screen_angle(&p);
            worldmap_marker_place_on_edge(loc);
            worldmap_marker_clamp_to_edge(loc);
            (*loc).flags |= 6;
        } else {
            automap_cb_gr_rotate_vertex(&mut p, npos);
            automap_cb_gr_project_vertex(&mut p);
            if p.flags != 1 {
                continue;
            }
            worldmap_center_label(loc, &p);
            (*loc).flags |= 4;
        }
    }
    key
}

unsafe fn worldmap_marker_scale_for_distance(dist: f32) -> f32 {
    count(C_WM_SCALE_FOR_DISTANCE);
    let mut f = ((50.0 - w(dist)) * w(0.025f32)) as f32;
    if f <= 0.0 {
        f = 0.0;
    } else if f >= 1.0 {
        f = 1.0;
    }
    f = (w(f) * 0.5) as f32;
    (w(f) + 0.5) as f32
}

unsafe fn worldmap_marker_screen_angle(v: *const Vertex) -> f32 {
    count(C_WM_SCREEN_ANGLE);
    let x_axis = V3 { x: 1.0, y: 0.0, z: 0.0 };
    let d = V3 {
        x: (w((*v).sx) - w(worldmap_center_x)) as f32,
        y: (w((*v).sy) - w(worldmap_center_y)) as f32,
        z: 0.0,
    };
    let z_axis = V3 { x: 0.0, y: 0.0, z: 1.0 };
    automap_cb_vector3_angle_and_axis(&x_axis, &d, &z_axis)
}

/// The distance from the centre to the border on the side of the sign: (edge[1] - c) or (c - edge[0]).
#[inline(always)]
unsafe fn edge_span(t: *const [[i32; 2]; 3], c: f32, sign: f32) -> f64 {
    let e = (t as *const i32).offset(resolution_index as isize * 2);
    if sign >= 0.0 {
        wi(*e.add(1) + crate::features::play_space::border_more()[core::ptr::eq(t, addr_of!(worldmap_screen_edge_y).cast()) as usize]) - w(c)
    } else {
        w(c) - wi(*e)
    }
}

unsafe fn worldmap_marker_place_on_edge(loc: *mut Location) {
    count(C_WM_PLACE_ON_EDGE);
    let c = cosf((*loc).angle);
    (*loc).x = (edge_span(addr_of!(worldmap_screen_edge_x), worldmap_center_x, c) * w(c) + w(worldmap_center_x)) as f32;
    let s = sinf((*loc).angle);
    (*loc).y = (edge_span(addr_of!(worldmap_screen_edge_y), worldmap_center_y, s) * w(s) + w(worldmap_center_y)) as f32;
}

unsafe fn worldmap_marker_clamp_to_edge(loc: *mut Location) {
    count(C_WM_CLAMP_TO_EDGE);
    let c = cosf((*loc).angle);
    let dx = (edge_span(addr_of!(worldmap_screen_edge_x), worldmap_center_x, c) * w(c)) as f32;
    let s = sinf((*loc).angle);
    let dy = (edge_span(addr_of!(worldmap_screen_edge_y), worldmap_center_y, s) * w(s)) as f32;
    let mut dir = V3 { x: dx, y: dy, z: 0.0 };
    automap_cb_vector3_normalize_safe(&mut dir);
    let a = V3 { x: (wi((*loc).label_w) * 0.5) as f32, y: (wi((*loc).label_h) * 0.5) as f32, z: 0.0 };
    let b = V3 { x: (wi((*loc).label_w) * 0.5) as f32, y: (wi((*loc).label_h.wrapping_neg()) * 0.5) as f32, z: 0.0 };
    let mut pa = V3 { x: 0.0, y: 0.0, z: 0.0 };
    let mut pb = V3 { x: 0.0, y: 0.0, z: 0.0 };
    let da = automap_cb_vector3_project_onto_normal(&mut pa, &a, &dir);
    let db = automap_cb_vector3_project_onto_normal(&mut pb, &b, &dir);
    if da <= db {
        if da <= 0.0 {
            (*loc).label_x = (w(pa.x) + w((*loc).x)) as f32;
            (*loc).label_y = (w(pa.y) + w((*loc).y)) as f32;
        } else {
            (*loc).label_x = (w((*loc).x) - w(pa.x)) as f32;
            (*loc).label_y = (w((*loc).y) - w(pa.y)) as f32;
        }
    } else if db <= 0.0 {
        (*loc).label_x = (w(pb.x) + w((*loc).x)) as f32;
        (*loc).label_y = (w(pb.y) + w((*loc).y)) as f32;
    } else {
        (*loc).label_x = (w((*loc).x) - w(pb.x)) as f32;
        (*loc).label_y = (w((*loc).y) - w(pb.y)) as f32;
    }
    let off = wi(res_table(addr_of!(worldmap_marker_label_offset)));
    (*loc).label_x = (w((*loc).label_x) - (off * w(cosf((*loc).angle)) + wi((*loc).label_w) * 0.5)) as f32;
    (*loc).label_y = (w((*loc).label_y) - (off * w(sinf((*loc).angle)) + wi((*loc).label_h) * 0.5)) as f32;
}

unsafe fn worldmap_center_label(loc: *mut Location, v: *const Vertex) {
    count(C_WM_CENTER_LABEL);
    (*loc).label_x = (w((*v).sx) - wi((*loc).label_w) * 0.5) as f32;
    (*loc).label_y = (w((*v).sy) - wi((*loc).label_h) * 0.5) as f32;
}

unsafe fn worldmap_draw_locations() {
    count(C_WM_DRAW_LOCATIONS);
    if worldmap_show_locations != 0 && worldmap_overlay_bm >= 0 {
        for i in 0..WORLDMAP_NUM_LOCATIONS {
            if (*location(i)).flags & 6 != 0 {
                worldmap_draw_location(location(i));
            }
        }
    }
}

unsafe fn worldmap_draw_location(loc: *mut Location) {
    count(C_WM_DRAW_LOCATION);
    let scale: f32 = match resolution_index {
        0 => 1.0,
        1 => 1.25,
        2 => 1.6,
        _ => 1.0,
    };
    automap_cb_gr_set_color(0xff, 0xff, 0xff, 0xff);
    if (*loc).flags & 2 != 0 {
        automap_cb_gr_bitmap_float(worldmap_overlay_bm, (*loc).x, (*loc).y, (w(scale) * w((*loc).scale)) as f32,
                                   (w((*loc).angle) + w(3.14159265f32)) as f32, gr_bitmap_wrap_mode);
    }
    if (*loc).flags & 4 != 0 {
        let x = cvtt(w((*loc).label_x) + 0.5);
        let y = cvtt(w((*loc).label_y) + 0.5);
        automap_cb_ui_draw_text_box(x, y, (*loc).label_w, (*loc).label_h);
        automap_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text));
        let m = &worldmap_label_margin;
        let tx = m.left.wrapping_add(x).wrapping_add(1);
        automap_cb_gr_string(tx, m.top.wrapping_add(y).wrapping_add(1), (*loc).name, -1, gr_string_mode);
    }
}

unsafe fn clear_all() {
    count(C_CLEAR_ALL);
    let mut level = 0;
    while level < NUM_LEVEL_SCRIPTS {
        let mut layer = 0;
        while layer < automap_cb_level_automap_layers(level) {
            for x in 0..64 {
                for y in 0..64 {
                    reveal_cell(level, layer, x, y, false);
                }
            }
            layer += 1;
        }
        level += 1;
    }
}

unsafe fn find_map_corners() {
    count(C_FIND_MAP_CORNERS);
    let mut orient = [0f32; 9];
    automap_corners_found = 1;
    if !automap_cb_level_marker_find(cs!("$mapUpperLeft"), addr_of_mut!(automap_upper_left), orient.as_mut_ptr()) {
        automap_cb_puts(cs!("AUTOMAP ERROR : Could not find $mapUpperLeft tag..."));
        automap_corners_found = 0;
        return;
    }
    if !automap_cb_level_marker_find(cs!("$mapLowerRight"), addr_of_mut!(automap_lower_right), orient.as_mut_ptr()) {
        automap_cb_puts(cs!("AUTOMAP ERROR : Could not find $mapLowerRight tag..."));
        automap_corners_found = 0;
        return;
    }
    let n = automap_cb_level_num_layers();
    if n <= 0 {
        automap_corners_found = 0;
        return;
    }
    let mut i = 0;
    while i < n {
        if layer_map(i) < 0 {
            automap_corners_found = 0;
            return;
        }
        i += 1;
    }
    automap_cells_x = cvtt(w(fabs_f(w(automap_upper_left.x) - w(automap_lower_right.x))) * w(0.0625f32));
    automap_cells_z = cvtt(w(fabs_f(w(automap_upper_left.z) - w(automap_lower_right.z))) * w(0.0625f32));
    automap_cb_labels_parse_table();
}


unsafe fn reveal_around_party() {
    count(C_REVEAL_AROUND_PARTY);
    if has_map_corners() == 0 {
        return;
    }
    let head = automap_cb_party_head();
    let mut pl = automap_cb_player_next(head);
    while pl != head {
        let c = automap_cb_living_from_handle(automap_cb_player_handle(pl));
        if !c.is_null() && automap_cb_char_flags(c) & CF_HIDDEN == 0 {
            let (mut x, mut y) = (0i32, 0i32);
            let p = *automap_cb_char_pos(c);
            world_to_reveal_cell(&mut x, &mut y, p.x, p.z);
            let layer = *automap_cb_level_layer_automap_index().offset(automap_cb_char_layer(c) as isize);
            if layer >= 0 {
                reveal_cell(cur_level_index, layer, x, y, true);
            }
        }
        pl = automap_cb_player_next(pl);
    }
}

unsafe fn world_to_map(out_x: *mut f32, out_y: *mut f32, x: f32, z: f32) {
    count(C_WORLD_TO_MAP);
    let dz = (w(z) - w(automap_upper_left.z)) as f32;
    let dx = (w(automap_upper_left.x) - w(x)) as f32;
    *out_x = (w(dx) / w(fabs_f(w(automap_upper_left.x) - w(automap_lower_right.x)))) as f32;
    *out_y = (w(dz) / w(fabs_f(w(automap_upper_left.z) - w(automap_lower_right.z)))) as f32;
}

unsafe fn get_world_scale(out_x: *mut f32, out_z: *mut f32) {
    count(C_GET_WORLD_SCALE);
    *out_x = (16.0 / w(fabs_f(w(automap_upper_left.x) - w(automap_lower_right.x)))) as f32;
    *out_z = (16.0 / w(fabs_f(w(automap_upper_left.z) - w(automap_lower_right.z)))) as f32;
}

unsafe fn world_to_reveal_cell(out_x: *mut i32, out_y: *mut i32, x: f32, z: f32) {
    count(C_WORLD_TO_REVEAL_CELL);
    let dz = (w(z) - w(automap_upper_left.z)) as f32;
    let dx = (w(automap_upper_left.x) - w(x)) as f32;
    *out_x = cvtt(w(dx) * w(0.0625f32));
    *out_y = cvtt(w(dz) * w(0.0625f32));
}

unsafe fn has_map_corners() -> i32 {
    count(C_HAS_MAP_CORNERS);
    automap_corners_found
}


unsafe fn is_cell_revealed(level: i32, layer: i32, x: i32, y: i32) -> i32 {
    count(C_IS_CELL_REVEALED);
    if level < 0 || level >= NUM_LEVEL_SCRIPTS || layer >= automap_cb_level_automap_layers(level) {
        return 0;
    }
    automap_cb_sg_get_bit(level, bit_index(layer, x, y))
}

unsafe fn reveal_cell(level: i32, layer: i32, x: i32, y: i32, value: bool) {
    count(C_REVEAL_CELL);
    if level < 0 || level >= NUM_LEVEL_SCRIPTS || layer >= automap_cb_level_automap_layers(level) {
        return;
    }
    let bit = bit_index(layer, x, y);
    automap_cb_sg_set_bit(level, bit, value);
    let twin = match level {
        7 => 49,
        49 => 7,
        35 => 30,
        30 => 35,
        36 => 31,
        31 => 36,
        _ => return,
    };
    if automap_cb_level_automap_layers(twin) == automap_cb_level_automap_layers(level) {
        automap_cb_sg_set_bit(twin, bit, value);
    }
}

unsafe fn layer_map_index(layer: i32) -> i32 {
    count(C_LAYER_MAP_INDEX);
    *automap_cb_level_layer_automap_index().offset(layer as isize)
}

unsafe fn label_alloc() -> i32 {
    count(C_LABEL_ALLOC);
    if automap_num_labels < AUTOMAP_MAX_LABELS {
        let n = automap_num_labels;
        automap_num_labels += 1;
        return n;
    }
    // FIXED_BUILD: K6 MapLabelLimit (the 64-bit player build is a fixed build): full gives -1, which the callers' < 0
    // test refuses, instead of the original's 0 (label 0 overwritten).
    -1
}

unsafe fn label_delete(index: i32) {
    count(C_LABEL_DELETE);
    if index < 0 || index >= AUTOMAP_MAX_LABELS {
        return;
    }
    // memmove(&labels[index], &labels[index + 1], (char *)&labels[num] - (char *)&labels[index + 1]): the size is a
    // pointer difference (size_t), as the C++'s.
    let dst = label(index) as *mut u8;
    let src = label(index + 1) as *mut u8;
    let end = label(automap_num_labels) as *mut u8;
    let n = (end as isize).wrapping_sub(src as isize) as usize;
    core::ptr::copy(src, dst, n);
    automap_num_labels -= 1;
}

unsafe fn labels_clear() {
    count(C_LABELS_CLEAR);
    automap_num_labels = 0;
}

unsafe fn labels_reset_default() -> i32 {
    count(C_LABELS_RESET_DEFAULT);
    let mut name = [0 as c_char; 0x100];
    if cur_level_index == -1 {
        return 1;
    }
    if automap_corners_found == 0 {
        return 1;
    }
    labels_clear();
    let head = automap_cb_living_list_head();
    let mut i = 0;
    while i < level_shopkeeper_count {
        let mut c = automap_cb_char_live_next(head);
        while c != head {
            if automap_cb_shopkeeper_name(i) == automap_cb_char_get_name(c) {
                break;
            }
            c = automap_cb_char_live_next(c);
        }
        if c == head {
            i += 1;
            continue;
        }
        let index = label_alloc();
        if index < 0 {
            i += 1;
            continue;
        }
        let lab = label(index);
        (*lab).ty = 0;
        let nav = automap_cb_char_start_nav(c);
        (*lab).x = (*automap_cb_nav_pos(nav)).x;
        (*lab).z = (*automap_cb_nav_pos(automap_cb_char_start_nav(c))).z;
        (*lab).layer = *automap_cb_level_layer_automap_index()
            .offset(automap_cb_nav_layer(automap_cb_char_start_nav(c)) as isize);
        automap_cb_char_get_display_name(c, name.as_mut_ptr());
        if c_strlen(name.as_ptr()) as i32 > 0x1f {
            c_strncpy((*lab).text.as_mut_ptr(), name.as_ptr(), 0x1f);
            (*lab).text[0x1f] = 0;
        } else {
            c_strcpy((*lab).text.as_mut_ptr(), name.as_ptr());
        }
        i += 1;
    }
    0
}

unsafe fn cmd_save_map_labels() {
    count(C_CMD_SAVE_MAP_LABELS);
    let mut msg = [0 as c_char; 0x100];
    if doing_help_for_comand != 0 {
        automap_cb_print_to_console(cs!("Usage: save_map_labels"), 0);
        return;
    }
    if calling_a_command_function != 0 {
        if automap_cb_gameseq_get_state() != 4 {
            automap_cb_print_to_console(cs!("Can only save labels in gameplay mode."), 0);
            return;
        }
        let m = msg.as_mut_ptr();
        match automap_cb_labels_save() {
            0 => c_strcpy(m, cs!("Automap labels succesfully saved.")),
            1 => c_strcpy(m, cs!("No level loaded.")),
            2 => c_strcpy(m, cs!("No map for this level.")),
            3 => {
                automap_cb_sprintf_s(m, cs!("Error opening %s for reading."), cs!("automap_labels.tbl"));
            }
            4 => {
                automap_cb_sprintf_s(m, cs!("Error opening %s for writing."), cs!("automap_labels_temp.tbl"));
            }
            5 => {
                automap_cb_sprintf_s(m, cs!("Error deleting %s."), cs!("automap_labels.tbl"));
            }
            6 => {
                automap_cb_sprintf_ss(m, cs!("Error renaming %s to %s."), cs!("automap_labels_temp.tbl"),
                                      cs!("automap_labels.tbl"));
            }
            _ => c_strcpy(m, cs!("Unknown error while saving")),
        }
        automap_cb_print_to_console(m, 0);
    }
}

unsafe fn state_debug_help_enter() {
    count(C_STATE_DEBUG_HELP_ENTER);
    let m = addr_of_mut!(state7_message) as *mut c_char;
    if *m == 0 {
        c_strcpy(m, cs!("You forgot to set the 'Debug_help_str' variable up"));
    }
}

unsafe fn state7_leave() {
    count(C_STATE7_LEAVE);
    (*addr_of_mut!(state7_message))[0] = 0;
}

unsafe fn state7_frame() {
    count(C_STATE7_FRAME);
    if automap_cb_ui_poll_and_process() == 1 {
        automap_cb_gameseq_set_state(automap_cb_gameseq_get_prev_state());
    }
    automap_cb_gr_reset_clip();
    automap_cb_gr_clear();
    automap_cb_gr_set_color(0x60, 0x60, 0x60, 0xff);
    automap_cb_gr_string(0, 0, addr_of!(state7_message) as *const c_char, -1, gr_string_mode);
}

unsafe fn state_credits_enter() {
    count(C_STATE_CREDITS_ENTER);
    automap_cb_interface_set_screen(21, null_mut());
}

unsafe fn state_credits_frame() {
    count(C_STATE_CREDITS_FRAME);
    cursor_visible = 0;
    automap_cb_interface_set_view_clip();
    automap_cb_gr_clear();
    let k = automap_cb_poll_input_events();
    automap_cb_interface_frame(k);
    automap_cb_interface_draw();
}

// ---- The exports ----------------------------------------------------------------------------------------------------

macro_rules! export {
    ($name:ident => $f:ident ( $($a:ident : $t:ty),* ) $(-> $r:ty)?) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name($($a: $t),*) $(-> $r)? {
            $f($($a),*)
        }
    };
}

export!(rs_automap_load_bitmaps => load_bitmaps());
export!(rs_automap_init => init());
#[no_mangle]
pub unsafe extern "C" fn rs_automap_leave() {
    count(C_LEAVE);
    // round 22, MapNotes: the map closed in the middle of a note keeps what was typed
    if automap_mouse_mode == 4 && crate::map_notes::on_in(cur_level_index) && automap_selected_label >= 0 && automap_selected_label < automap_num_labels {
        resave(label(automap_selected_label));
        drop_empty_note();
        automap_mouse_mode = 0;
    }
}
export!(rs_automap_select_label => select_label(index: i32));
export!(rs_automap_center_on_player => center_on_player());
export!(rs_automap_labels_update_positions => labels_update_positions());
export!(rs_automap_show_player_layer => show_player_layer());
export!(rs_automap_set_layer => set_layer(layer: i32));
export!(rs_automap_update_layer_buttons => update_layer_buttons());
export!(rs_automap_frame => frame(key: i32) -> i32);
export!(rs_automap_handle_click => handle_click(key: i32) -> i32);
export!(rs_automap_map_point_revealed => map_point_revealed(x: i32, y: i32, scaled: bool) -> bool);
export!(rs_automap_update_buttons => update_buttons());
export!(rs_automap_button_action => button_action(id: i32));
export!(rs_automap_layer_down => layer_down());
export!(rs_automap_layer_up => layer_up());
export!(rs_automap_drag_scroll => drag_scroll());
export!(rs_automap_add_label_at_mouse => add_label_at_mouse());
export!(rs_automap_mouse_to_map_cell => mouse_to_map_cell(out_x: *mut i32, out_y: *mut i32, mx: i32, my: i32) -> bool);
export!(rs_automap_map_to_world => map_to_world(out_x: *mut f32, out_z: *mut f32, mx: i32, my: i32));
export!(rs_automap_label_text_input => label_text_input(key: i32) -> i32);
export!(rs_automap_label_box_hover => label_box_hover());
export!(rs_automap_labels_hover => labels_hover());
export!(rs_automap_draw => draw());
export!(rs_automap_draw_map => draw_map());
export!(rs_automap_draw_label => draw_label(index: i32));
export!(rs_automap_draw_title => draw_title());
export!(rs_automap_get_panel_width => get_panel_width() -> i32);
export!(rs_automap_mouse_in_panel => mouse_in_panel(x: i32, y: i32) -> bool);
export!(rs_automap_cmd_map_mask => cmd_map_mask());
export!(rs_automap_cmd_map_grid => cmd_map_grid());
export!(rs_automap_cmd_show_coordinates => cmd_show_coordinates());
export!(rs_automap_cmd_reset_map_labels => cmd_reset_map_labels());
export!(rs_automap_pxo_login_reset => pxo_login_reset());
export!(rs_automap_worldmap_load_overlay => worldmap_load_overlay());
export!(rs_automap_worldmap_init_locations => worldmap_init_locations());
export!(rs_automap_worldmap_frame => worldmap_frame(key: i32) -> i32);
export!(rs_automap_worldmap_marker_scale_for_distance => worldmap_marker_scale_for_distance(dist: f32) -> f32);
export!(rs_automap_worldmap_marker_screen_angle => worldmap_marker_screen_angle(v: *const Vertex) -> f32);
export!(rs_automap_worldmap_marker_place_on_edge => worldmap_marker_place_on_edge(loc: *mut Location));
export!(rs_automap_worldmap_marker_clamp_to_edge => worldmap_marker_clamp_to_edge(loc: *mut Location));
export!(rs_automap_worldmap_center_label => worldmap_center_label(loc: *mut Location, v: *const Vertex));
export!(rs_automap_worldmap_draw_locations => worldmap_draw_locations());
export!(rs_automap_worldmap_draw_location => worldmap_draw_location(loc: *mut Location));
export!(rs_automap_clear_all => clear_all());
export!(rs_automap_find_map_corners => find_map_corners());
export!(rs_automap_reveal_around_party => reveal_around_party());
export!(rs_automap_world_to_map => world_to_map(out_x: *mut f32, out_y: *mut f32, x: f32, z: f32));
export!(rs_automap_get_world_scale => get_world_scale(out_x: *mut f32, out_z: *mut f32));
export!(rs_automap_world_to_reveal_cell => world_to_reveal_cell(out_x: *mut i32, out_y: *mut i32, x: f32, z: f32));
export!(rs_automap_has_map_corners => has_map_corners() -> i32);
export!(rs_automap_is_cell_revealed => is_cell_revealed(level: i32, layer: i32, x: i32, y: i32) -> i32);
export!(rs_automap_reveal_cell => reveal_cell(level: i32, layer: i32, x: i32, y: i32, value: bool));
export!(rs_automap_layer_map_index => layer_map_index(layer: i32) -> i32);
export!(rs_automap_label_alloc => label_alloc() -> i32);
export!(rs_automap_label_delete => label_delete(index: i32));
export!(rs_automap_labels_clear => labels_clear());
export!(rs_automap_labels_reset_default => labels_reset_default() -> i32);
export!(rs_automap_cmd_save_map_labels => cmd_save_map_labels());
export!(rs_automap_state_debug_help_enter => state_debug_help_enter());
export!(rs_automap_state7_leave => state7_leave());
export!(rs_automap_state7_frame => state7_frame());
export!(rs_automap_state_credits_enter => state_credits_enter());
export!(rs_automap_state_credits_frame => state_credits_frame());

} // mod game
