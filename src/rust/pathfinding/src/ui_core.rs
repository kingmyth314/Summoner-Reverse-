//! Round 8 of the parallel Rust port, module ui_core (2026-12-17; src/rust/notes/ui_core.md): the interface core in
//! Rust. Not original code.
//!   - game/unnamed_interface_0x411270.cpp (Sum.exe 0x411270-0x414d20): all 69 functions (the screen switch with every
//!     screen's init / leave / frame / draw dispatch, the 3D view clip, the status screen's model copy, party cycling,
//!     the panel frame and text box, the choice popup, the message box, the tooltip, the HUD message lines, the UI
//!     model lights, the cutscene loading bar, the pulse colours and show_ui). The static initialisers (the colours,
//!     the timers, ui_character_instance, ccmd_show_ui) stay C++ (constructors).
//!   - game/unnamed_icam_0x410760.cpp (0x410760-0x410ce6): new_icam_find and new_icam_get. new_icam_load stays C++
//!     (a TextFile local with a destructor).
//!
//! The data stays C++'s (every global of the two units, the colours, the timers, the popup and message box objects),
//! read and written here by their plain names. Every call into other C++ goes through the glue's extern "C" shims
//! (ui_core_cb_*, modern/rust_ui_core.cpp): the screens, the renderer (through the widescreen wrappers exactly where
//! the unit's ui_shift.h puts them), characters, players, lights, timers. Exports: rs_ui_core_<name>.
//!
//! Float semantics (-ffp-eval-method=double): every expression in f64, rounded to f32 at stores, arguments, casts and
//! returns; `1.0f / 255.0f` is folded in double (rust-port.md, "Traps found"); (int) and (ubyte) casts are cvttsd2si
//! (glue::cvtt). sinf is the CRT's (the same function the C++ calls).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! `[resolution_index]` and `[ui_hires]` table read, `ui_3d_lights[ui_3d_light_count++]` (no limit of 10 in the
//! original: counted as an event past 10), the message box's 64-byte line buffer (a line of more than 63 bytes
//! overflows the C++'s stack buffer; the Rust draws it from a larger buffer and counts it), `screen_refresh_table`,
//! the choice popup's enabled / values arrays.

use crate::glue::cvtt;
use core::ffi::c_char;

pub const C_NEW_ICAM_FIND: usize = 0;
pub const C_NEW_ICAM_GET: usize = 1;
pub const C_INTERFACE_INIT_GLOBAL: usize = 2;
pub const C_INTERFACE_RESET_STATE: usize = 3;
pub const C_INTERFACE_LOAD_ALL: usize = 4;
pub const C_INTERFACE_FRAME: usize = 5;
pub const C_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY: usize = 6;
pub const C_INTERFACE_DRAW: usize = 7;
pub const C_UI_TOOLTIP_DRAW: usize = 8;
pub const C_HUD_DRAW_MESSAGE: usize = 9;
pub const C_HUD_DRAW_CHAIN_MESSAGE: usize = 10;
pub const C_INTERFACE_PULSE_UPDATE: usize = 11;
pub const C_INTERFACE_SET_VIEW_CLIP: usize = 12;
pub const C_UI_LOAD_MODEL_LIGHTS: usize = 13;
pub const C_UI_MODEL_LIGHTS_RESET: usize = 14;
pub const C_UI_3D_BEGIN: usize = 15;
pub const C_UI_3D_END: usize = 16;
pub const C_INTERFACE_GET_SCREEN: usize = 17;
pub const C_INTERFACE_SET_SCREEN: usize = 18;
pub const C_INTERFACE_SCREEN_IS_FULLSCREEN: usize = 19;
pub const C_INTERFACE_MOUSE_OVER_PANEL: usize = 20;
pub const C_INTERFACE_REFRESH_CUR_SCREEN: usize = 21;
pub const C_STATSCREEN_SET_REDUCED_TEXTURES: usize = 22;
pub const C_STATSCREEN_REFRESH_ANIM: usize = 23;
pub const C_STATSCREEN_CLONE_INSTANCE: usize = 24;
pub const C_STATSCREEN_RESTORE_INSTANCE: usize = 25;
pub const C_PARTY_FIND_NEXT_MEMBER: usize = 26;
pub const C_PARTY_FIND_PREV_MEMBER: usize = 27;
pub const C_STATSCREEN_SHOW_NEXT_MEMBER: usize = 28;
pub const C_STATSCREEN_SHOW_PREV_MEMBER: usize = 29;
pub const C_PARTY_CYCLE: usize = 30;
pub const C_POINT_IN_RECT: usize = 31;
pub const C_UI_GET_SCALE: usize = 32;
pub const C_UI_DRAW_PANEL_FRAME: usize = 33;
pub const C_UI_DRAW_TEXT_BOX: usize = 34;
pub const C_UI_CHOICE_POPUP_SHOW: usize = 35;
pub const C_CLEAR_FRAME_FLAG_5BD77C: usize = 36;
pub const C_UI_CHOICE_POPUP_FRAME: usize = 37;
pub const C_UI_CHOICE_POPUP_HANDLE_CLICK: usize = 38;
pub const C_UI_CHOICE_POPUP_HIT_TEST: usize = 39;
pub const C_UI_CHOICE_POPUP_UPDATE_BUTTONS: usize = 40;
pub const C_UI_CHOICE_POPUP_WAIT_RELEASE: usize = 41;
pub const C_UI_CHOICE_POPUP_DRAW: usize = 42;
pub const C_UI_CHOICE_POPUP_IS_ACTIVE: usize = 43;
pub const C_UI_MESSAGE_BOX_SHOW: usize = 44;
pub const C_CLEAR_FRAME_FLAG_5BD504: usize = 45;
pub const C_UI_MESSAGE_BOX_FRAME: usize = 46;
pub const C_UI_MESSAGE_BOX_HANDLE_CLICK: usize = 47;
pub const C_UI_MESSAGE_BOX_HIT_TEST: usize = 48;
pub const C_UI_MESSAGE_BOX_UPDATE_BUTTONS: usize = 49;
pub const C_UI_MESSAGE_BOX_DRAW: usize = 50;
pub const C_UI_MESSAGE_BOX_IS_ACTIVE: usize = 51;
pub const C_UI_BITMAP_SCALED: usize = 52;
pub const C_UI_CLEAR_PICK_OVERRIDES: usize = 53;
pub const C_UI_GET_PICK_SCREEN_OVERRIDE: usize = 54;
pub const C_UI_GET_PICK_WORLD_OVERRIDE: usize = 55;
pub const C_GAME_DRAW_LEADER_MARKER: usize = 56;
pub const C_UI_INPUT_LOCK: usize = 57;
pub const C_UI_INPUT_UNLOCK: usize = 58;
pub const C_OPTIONS_DRAW_VERSION: usize = 59;
pub const C_UI_TOOLTIP_SET: usize = 60;
pub const C_INTERFACE_START_INPUT_DELAY: usize = 61;
pub const C_INTERFACE_INPUT_READY: usize = 62;
pub const C_CUTSCENE_DRAW_LOADING: usize = 63;
pub const C_CUTSCENE_BEGIN_LOADING: usize = 64;
pub const C_CUTSCENE_LOADING_FINISH: usize = 65;
pub const C_HUD_SHOW_MESSAGE: usize = 66;
pub const C_HUD_SHOW_CHAIN_MESSAGE: usize = 67;
pub const C_COLOR_PULSE_SCALE: usize = 68;
pub const C_UI_APPLY_PULSE_RGB: usize = 69;
pub const C_CMD_SHOW_UI: usize = 70;
pub const C_FN_COUNT: usize = 71;
/// Events: a message box line of more than 63 bytes (the C++'s line buffer overflows), a vfx with more than 10
/// lights (ui_3d_lights overflows in the C++ too: the Rust writes where the C++ writes).
pub const C_EV_LINE_OVER: usize = 71;
pub const C_EV_LIGHTS_OVER: usize = 72;
pub const C_COUNT: usize = 73;
rs_counters!(rs_ui_core_counters, UiCoreCounters, C_COUNT);


#[allow(dead_code)]
const KEY_ESC: i32 = 0x01;
#[allow(dead_code)]
const GF_SINGLE_PLAYER: i32 = 0x1;
#[allow(dead_code)]
const GF_MULTIPLAYER: i32 = 0x2;
#[allow(dead_code)]
const GF_CUTSCENE: i32 = 0x20;
#[allow(dead_code)]
const GF_LEADER_SOUND: i32 = 0x200;
#[allow(dead_code)]
const CF_SUMMONLIKE: u32 = 0x2;
#[allow(dead_code)]
const CF_HIDDEN: u32 = 0x8;
#[allow(dead_code)]
const CF_DEAD: u32 = 0x80;
#[allow(dead_code)]
const CF_SUMMON: u32 = 0x100;
#[allow(dead_code)]
const UI_CHOICE_MAX: i32 = 16;
#[allow(dead_code)]
const UI_MESSAGE_BOX_BUTTONS: i32 = 3;
#[allow(dead_code)]
const LOCO_INVENTORY: i32 = 3;
#[allow(dead_code)]
const LOCO_STATSCREEN: i32 = 17;

/// The choice popup's object (game/unnamed_interface_0x411270.cpp, ui_choice_popup_state): 0x2b0 bytes in the
/// 64-bit build (the glue asserts the same offsets).
#[repr(C)]
pub struct ChoicePopup {
    pub title: [c_char; 0x201],
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub count: i32,
    pub choices: [*mut c_char; 16],
    pub values: *mut i32,
    pub enabled: *mut u8,
    pub hover: i32,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<ChoicePopup>() == 0x2b0);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    core::mem::offset_of!(ChoicePopup, x) == 0x204
        && core::mem::offset_of!(ChoicePopup, count) == 0x214
        && core::mem::offset_of!(ChoicePopup, choices) == 0x218
        && core::mem::offset_of!(ChoicePopup, values) == 0x298
        && core::mem::offset_of!(ChoicePopup, enabled) == 0x2a0
        && core::mem::offset_of!(ChoicePopup, hover) == 0x2a8
);

/// The message box's object (ui_message_box_state): 0x194 bytes.
#[repr(C)]
pub struct MessageBox {
    pub title: [c_char; 0x21],
    pub text: [c_char; 0x100],
    pub x: i32,
    pub y: i32,
    pub button_count: i32,
    pub button_labels: [[c_char; 32]; 3],
    pub hover_button: i32,
}
const _: () = assert!(core::mem::size_of::<MessageBox>() == 0x194);
const _: () = assert!(
    core::mem::offset_of!(MessageBox, x) == 0x124
        && core::mem::offset_of!(MessageBox, button_count) == 0x12c
        && core::mem::offset_of!(MessageBox, button_labels) == 0x130
        && core::mem::offset_of!(MessageBox, hover_button) == 0x190
);

/// The icam table (new_icam_data): 0x3628 bytes.
#[repr(C)]
pub struct IcamData {
    pub count: i32,
    pub filename: [c_char; 0x21],
    pub is_item: [u8; 0x200],
    pub index: [u16; 0x200],
    pub offset: [[f32; 3]; 0x200],
    pub pbh: [[f32; 3]; 0x200],
}
const _: () = assert!(core::mem::size_of::<IcamData>() == 0x3628);
const _: () = assert!(
    core::mem::offset_of!(IcamData, is_item) == 0x25
        && core::mem::offset_of!(IcamData, index) == 0x226
        && core::mem::offset_of!(IcamData, offset) == 0x628
        && core::mem::offset_of!(IcamData, pbh) == 0x1e28
);

/// A 3x3 matrix (vsdk/math/matrix.h): three vector3 rows, 36 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matrix(pub [f32; 9]);

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// The fade of the HUD message lines: remaining * 0.00025f in double, stored to float, clamped to 0..1.
#[inline(always)]
pub fn message_alpha(remaining: i32) -> f32 {
    let mut a = (remaining as f64 * w(0.00025f32)) as f32;
    if a >= 1.0 {
        a = 1.0;
    } else if a <= 0.0 {
        a = 0.0;
    }
    a
}

/// `(ubyte)(c.a * alpha + 0.5f)`: int and float to double, cvttsd2si, the low byte.
#[inline(always)]
pub fn faded_alpha(a: u8, alpha: f32) -> u8 {
    cvtt(a as f64 * w(alpha) + 0.5) as u8
}

/// The x of a message box button: `(int)((float)(i + 1) / (count + 1) * size + 0.5f)` (the cast rounds to float, the
/// rest in double).
#[inline(always)]
pub fn button_x(i: i32, count: i32, size: i32) -> i32 {
    cvtt(w(i.wrapping_add(1) as f32) / count.wrapping_add(1) as f64 * size as f64 + 0.5)
}

/// One component of color_pulse_scale / ui_apply_pulse_rgb, the first two (stored at each step: the last stored
/// value is returned): v = c * (phase + bias); v >= 1 -> 1; v <= 0 -> 0.
#[inline(always)]
pub fn pulse_component(c: f32, phase: f32, bias: f32) -> f32 {
    let mut v = (w(c) * (w(phase) + w(bias))) as f32;
    if v >= 1.0 {
        v = 1.0;
    }
    if v <= 0.0 {
        v = 0.0;
    }
    v
}
/// The third: the same clamps, but the last written as `if (v > 0) b = v; else b = 0` (a NaN becomes 0 here, where
/// the first two keep it).
#[inline(always)]
pub fn pulse_component_last(c: f32, phase: f32, bias: f32) -> f32 {
    let mut v = (w(c) * (w(phase) + w(bias))) as f32;
    if v >= 1.0 {
        v = 1.0;
    }
    if v > 0.0 {
        v
    } else {
        0.0
    }
}

/// point_in_rect (0x413460): the sums wrap as the 64-bit build's 32-bit adds do.
#[inline(always)]
pub fn point_in_rect_pure(px: i32, py: i32, x: i32, y: i32, w_: i32, h: i32) -> bool {
    px >= x && px < x.wrapping_add(w_) && py >= y && py < y.wrapping_add(h)
}

/// interface_screen_is_fullscreen's table (0x412ab0): screens 0, 3-6, 9, 13, 19 and 20 show the 3D view.
#[inline(always)]
pub fn screen_is_fullscreen(screen: i32) -> bool {
    !matches!(screen, 0 | 3 | 4 | 5 | 6 | 9 | 13 | 19 | 20)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_is_double() {
        assert_eq!(message_alpha(4000), 1.0);
        assert_eq!(message_alpha(-5), 0.0);
        assert_eq!(message_alpha(2000), 0.5);
        assert_eq!(faded_alpha(196, 0.5), 98);
        assert_eq!(faded_alpha(255, 1.0), 255);
    }
    #[test]
    fn buttons() {
        assert_eq!(button_x(0, 1, 293), 147);
        assert_eq!(button_x(1, 2, 366), 244);
    }
    #[test]
    fn pulse() {
        assert_eq!(pulse_component(2.0, 0.9, 0.0), 1.0);
        assert_eq!(pulse_component(-1.0, 0.5, 0.0), 0.0);
        assert!(pulse_component(f32::NAN, 0.5, 0.0).is_nan());
        assert_eq!(pulse_component_last(f32::NAN, 0.5, 0.0), 0.0);
    }
    #[test]
    fn rects_and_screens() {
        assert!(point_in_rect_pure(5, 5, 0, 0, 10, 10));
        assert!(!point_in_rect_pure(10, 5, 0, 0, 10, 10));
        assert!(!screen_is_fullscreen(0));
        assert!(screen_is_fullscreen(1));
        assert!(screen_is_fullscreen(22));
        assert!(!screen_is_fullscreen(20));
        assert!(screen_is_fullscreen(-1));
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
use crate::features::play_space::{self, placed, Place};

extern "C" {
    // ---- The units' data (game/unnamed_interface_0x411270.cpp) ----
    static ui_frame_border: [i32; 3];
    static ui_frame_inset_x: [i32; 3];
    static ui_frame_inset_y: [i32; 3];
    static ui_choice_popup_margin: [i32; 3];
    static ui_choice_popup_margin_y: [i32; 3];
    static ui_choice_popup_title_gap: [i32; 3];
    static ui_message_box_size: [[i32; 2]; 3];
    static ui_message_box_title_pos: [[i32; 2]; 3];
    static ui_message_box_text_pos: [[i32; 2]; 3];
    static ui_message_box_text_size: [[i32; 2]; 3];
    static hud_message_y: [i32; 3];
    static hud_chain_message_pos: [[i32; 2]; 3];
    static mut cursoricon_chain_bm: i32;
    static mut hud_target_mode: i32;
    static mut ui_pick_override_x: f32;
    static mut ui_pick_override_y: f32;
    static mut interface_pulse_time: f32;
    static screen_refresh_table: [Option<unsafe extern "C" fn()>; 23];
    static mut ui_scale: f32;
    static mut ui_scale_640: f32;
    static message_popup_bkgrnd_names: [*const c_char; 2];
    static mut cursorspot_focus_bm: i32;
    static mut cursorspot_focus_large_bm: i32;
    static ui_tooltip_offset_y: [i32; 3];
    static ui_tooltip_pad_left: i32;
    static ui_tooltip_pad_right: i32;
    static ui_tooltip_pad_top: i32;
    static ui_tooltip_pad_bottom: i32;
    static cutscene_loading_names: [*const c_char; 2];
    static cutscene_loading_bg_pos: [[i32; 2]; 3];
    static cutscene_loading_bar_pos: [[i32; 2]; 3];
    static cutscene_loading_bar_size: [[i32; 2]; 3];
    static mut ui_color_text: [u8; 4];
    static mut ui_color_highlight: [u8; 4];
    static mut ui_color_disabled: [u8; 4];
    static mut ui_color_chain_message: [u8; 4];
    static mut ui_color_loading_bar: [u8; 4];
    static mut ui_color_text_box_bg: [u8; 4];
    static mut ui_color_panel_shadow: [u8; 4];
    static mut ui_color_panel_frame: [u8; 4];
    static mut ui_color_panel_inner: [u8; 4];
    static mut ui_pick_world_override_pos: [f32; 3];
    static mut ui_character_instance: u8; // only its address (the copy and the memset go through the glue)
    static mut interface_input_delay_timer: i32; // RealtimeTimer: its methods through the glue
    static mut hud_message_timer: i32; // GameTimer
    static mut hud_chain_message_timer: i32; // GameTimer
    static mut ui_tooltip_rect_w: i32;
    static mut ui_tooltip_rect_h: i32;
    static mut ui_3d_saved_ambient_b: f32;
    static mut ui_3d_saved_ambient_r: f32;
    static mut ui_3d_saved_ambient_g: f32;
    static mut hud_chain_message_text: [c_char; 16];
    static mut ui_hires: i32;
    static mut ui_tooltip_rect_x: i32;
    static mut ui_tooltip_rect_y: i32;
    static mut hud_message_text: [c_char; 68];
    static mut ui_message_box: MessageBox;
    static mut ui_message_box_flags: u32;
    static mut ui_message_box_callback: Option<unsafe extern "C" fn(i32)>;
    static mut ui_using_equipped_item: bool;
    static mut cutscene_loading_total: i32;
    static mut ui_choice_popup: ChoicePopup;
    static mut ui_choice_popup_flags: u32;
    static mut ui_choice_popup_mouse_mode: i32;
    static mut ui_tooltip_x: i32;
    static mut ui_tooltip_y: i32;
    static mut ui_pulse_rgb_phase: f32;
    static mut ui_using_list_item: bool;
    static mut cursoricon_quest_bm: i32;
    static mut ui_tooltip_text: [c_char; 64];
    static mut ui_tooltip_text_w: i32;
    static mut ui_tooltip_text_h: i32;
    static mut status_character: *mut c_void;
    static mut interface_cur_screen: i32;
    static mut interface_view_fov: f32;
    static mut ui_pending_use_skill: i32;
    static mut ui_pulse_scale_phase: f32;
    static mut ui_3d_lights: [i32; 10];
    static mut cutscene_loading_progress: i32;
    static mut ui_message_box_mouse_mode: i32;
    static mut cursoricon_incidental_bm: i32;
    static mut ui_3d_saved_max_lights: i32;
    static mut ui_tooltip_visible: bool;
    static mut cutscene_loading_bm: i32;
    static mut statscreen_saved_instance: *mut c_void;
    static mut message_popup_bkgrnd_bm: i32;
    static mut ui_pick_screen_override_on: bool;
    static mut ui_pick_world_override_on: bool;
    static mut ui_input_locked: bool;
    static mut ui_3d_light_count: i32;
    static mut ui_model_lights_vfx: *mut c_void;
    static mut leader_marker_phase: f32;
    // FIXED_BUILD G170 (not static in the unit under RUST_UI_CORE).
    static mut ui_message_box_paused: bool;

    // ---- Other units' data ----
    static resolution_index: i32;
    static mut game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static cur_level_index: i32;
    static reported_frametime: f32;
    static gr_string_mode: u32; // gr::Mode, one dword
    static gr_rect_mode: u32;
    static gr_line_mode: u32;
    static gr_bitmap_wrap_mode: u32;
    static itemtrade_gold_input_active: bool;
    static mut light_ambient_r: f32;
    static mut light_ambient_g: f32;
    static mut light_ambient_b: f32;
    static lights_max_per_object: i32;
    static calling_a_command_function: i32;
    static checking_status_for_command: i32;
    static doing_help_for_comand: i32;

    // ---- The glue's shims (modern/rust_ui_core.cpp) ----
    static ui_core_sizeof_character_instance: usize;
    // camera_fov is a field of game_camera (a macro in camera.h)
    fn ui_core_cb_camera_fov() -> f32;
    fn ui_core_cb_set_camera_fov(fov: f32);
    fn ui_core_cb_party_list() -> *mut c_void;
    fn ui_core_cb_living_list() -> *mut c_void;
    fn ui_core_cb_party_leader() -> *mut c_void;
    fn ui_core_cb_cur_character() -> *mut c_void;
    fn ui_core_cb_cur_summon() -> *mut c_void;
    fn ui_core_cb_mp_local_player() -> *mut c_void;
    fn ui_core_cb_mp_local_player_handle() -> i32;
    fn ui_core_cb_cutscene_data_flags() -> i32;
    fn ui_core_cb_texture_quality() -> i32;
    fn ui_core_cb_item_type_name(i: i32) -> *const c_char;
    fn ui_core_cb_charinfo_name(i: i32) -> *const c_char;
    fn ui_core_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn ui_core_cb_matrix_mul(out: *mut Matrix, a: *const Matrix, b: *const Matrix);
    // characters and players
    fn ui_core_cb_char_handle(c: *mut c_void) -> i32;
    fn ui_core_cb_char_flags(c: *mut c_void) -> u32;
    fn ui_core_cb_char_type(c: *mut c_void) -> i32;
    fn ui_core_cb_char_live_next(c: *mut c_void) -> *mut c_void;
    fn ui_core_cb_char_anim_statscreen(c: *mut c_void) -> i32;
    fn ui_core_cb_char_loco_anim(c: *mut c_void, i: i32) -> i32;
    fn ui_core_cb_char_equipment(c: *mut c_void, i: i32) -> *mut c_void;
    fn ui_core_cb_item_slot(item: *mut c_void) -> i32;
    fn ui_core_cb_char_info(c: *mut c_void) -> *mut c_void;
    fn ui_core_cb_info_flags(info: *mut c_void) -> u32;
    fn ui_core_cb_info_size(info: *mut c_void) -> i32;
    fn ui_core_cb_char_pos(c: *mut c_void) -> *mut f32;
    fn ui_core_cb_char_instance(c: *mut c_void) -> *mut c_void;
    fn ui_core_cb_char_set_instance(c: *mut c_void, ci: *mut c_void);
    fn ui_core_cb_char_vim_textures(c: *mut c_void) -> *mut i32;
    fn ui_core_cb_char_vim_num_textures(c: *mut c_void) -> i32;
    #[link_name = "rs_bitmaps_set_reduced"] fn ui_core_cb_bm_set_reduced(bm: i32, reduce: bool);
    #[link_name = "rs_characterinfo_statscreen_load_anim"] fn ui_core_cb_statscreen_load_anim(c: *mut c_void, heavy: i32);
    #[link_name = "rs_characterinfo_statscreen_unload_anim"] fn ui_core_cb_statscreen_unload_anim(c: *mut c_void);
    fn ui_core_cb_ci_assign(dst: *mut c_void, src: *mut c_void);
    fn ui_core_cb_player_next(p: *mut c_void) -> *mut c_void;
    fn ui_core_cb_player_prev(p: *mut c_void) -> *mut c_void;
    fn ui_core_cb_player_handle(p: *mut c_void) -> i32;
    fn ui_core_cb_player_mp_owner(p: *mut c_void) -> *mut c_void;
    // lights
    fn ui_core_cb_vfx_lights(v: *mut c_void) -> *mut c_void;
    fn ui_core_cb_base_light_tracks(base: *mut c_void) -> *mut u8;
    fn ui_core_cb_light_pos(l: *mut c_void, out: *mut f32);
    #[link_name = "rs_lights_sample"] fn ui_core_cb_light_sample(l: *mut c_void, track: *mut u8, t: f32);
    fn ui_core_cb_light_fields(l: *mut c_void, range: *mut i32, r: *mut i32, g: *mut i32, b: *mut i32);
    fn ui_core_cb_light_next(l: *mut c_void) -> *mut c_void;
    fn ui_core_cb_light_create_point(pos: *mut f32, a: f32, range: f32, c: f32, r: f32, g: f32, b: f32, d: i32) -> i32;
    #[link_name = "rs_lights_delete"] fn ui_core_cb_light_delete(h: i32);
    #[link_name = "rs_lights_set_all_enabled"] fn ui_core_cb_light_set_all_enabled(on: bool);
    #[link_name = "rs_lights_set_max_per_object"] fn ui_core_cb_lights_set_max_per_object(n: i32);
    // timers
    #[link_name = "rs_mem_time_gt_invalidate"] fn ui_core_cb_gametimer_invalidate(t: *mut i32);
    #[link_name = "rs_mem_time_gt_SetTimeout"] fn ui_core_cb_gametimer_set_timeout(t: *mut i32, ms: i32);
    #[link_name = "rs_mem_time_rt_SetTimeout"] fn ui_core_cb_realtimer_set_timeout(t: *mut i32, ms: i32);
    // the renderer (the widescreen wrappers where ui_shift.h puts them)
    #[link_name = "rs_gr2d_set_color"] fn ui_core_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn ui_core_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "_Z10ui_gr_lineffffN2gr4ModeE"] fn ui_core_cb_gr_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
    #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn ui_core_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn ui_core_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn ui_core_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z18ui_gr_screen_widthv"] fn ui_core_cb_gr_screen_width() -> i32;
    #[link_name = "_Z19ui_gr_screen_heightv"] fn ui_core_cb_gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_reset_clip"] fn ui_core_cb_gr_reset_clip();
    #[link_name = "rs_gr2d_get_string_size"] fn ui_core_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn ui_core_cb_gr_get_font_height(font: i32) -> i32;
    #[link_name = "rs_gr2d_split_str"] fn ui_core_cb_gr_split_str(len: *mut i32, off: *mut i32, s: *const c_char, max_w: i32, max_lines: i32, ignore: c_char,
                               font: i32) -> i32;
    #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"] fn ui_core_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
    #[link_name = "rs_bitmaps_get_dimensions"] fn ui_core_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[link_name = "rs_gr2d_clear"] fn ui_core_cb_gr_clear();
    #[link_name = "rs_gr2d_flip"] fn ui_core_cb_gr_flip();
    fn ui_core_cb_gr_setup_3d_camera(fov: f32);
    #[link_name = "rs_gr3d_get_view_fov"] fn ui_core_cb_gr_get_view_fov(h: *mut f32, v: *mut f32);
    #[link_name = "rs_gr3d_fov_to_vertical"] fn ui_core_cb_gr_fov_to_vertical(fov: f32) -> f32;
    // interface_set_view_clip's forms (the raw clip and the 3D view's sizes)
    #[link_name = "rs_gr2d_set_clip"] fn ui_core_cb_view_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z17exp_ws_view_widthv"] fn ui_core_cb_view_width() -> i32;
    #[link_name = "_Z18exp_ws_view_heightv"] fn ui_core_cb_view_height() -> i32;
    fn ui_core_cb_view_automap_panel_width() -> i32;
    fn ui_core_cb_view_spells_panel_width() -> i32;
    fn ui_core_cb_view_skills_panel_width() -> i32;
    fn ui_core_cb_view_itemtrade_panel_width() -> i32;
    #[link_name = "rs_hud_get_panel_height"] fn ui_core_cb_hud_get_panel_height() -> i32;
    // FIXED_BUILD widescreen
    #[link_name = "_Z25exp_ws_real_screen_heightv"] fn ui_core_cb_ws_real_screen_height() -> i32;
    #[link_name = "_Z23exp_ws_side_panel_beginb"] fn ui_core_cb_ws_side_panel_begin(frame: bool) -> i32;
    #[link_name = "_Z21exp_ws_side_panel_endi"] fn ui_core_cb_ws_side_panel_end(undo: i32);
    // input, sound, game
    #[link_name = "rs_input_os_mouse_get_delta"] fn ui_core_cb_mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[link_name = "rs_input_os_mouse_is_down"] fn ui_core_cb_mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn ui_core_cb_mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_flush"] fn ui_core_cb_mouse_flush();
    #[link_name = "rs_game_sound_game_play_sound"] fn ui_core_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[link_name = "rs_level_load_game_pause"] fn ui_core_cb_game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn ui_core_cb_game_unpause();
    #[link_name = "rs_level_load_game_is_paused"] fn ui_core_cb_game_is_paused() -> bool;
    #[link_name = "rs_game_misc_gameseq_get_state"] fn ui_core_cb_gameseq_get_state() -> i32;
    fn ui_core_cb_ui_screen_stop_player();
    #[link_name = "rs_hud_drag_icon_begin"] fn ui_core_cb_hud_drag_icon_begin(x: i32, y: i32, w: i32, h: i32, kind: i32, id: i32);
    #[link_name = "rs_hud_drag_icon_draw"] fn ui_core_cb_hud_drag_icon_draw();
    #[link_name = "rs_cutscene_cleanup"] fn ui_core_cb_cutscene_cleanup();
    #[link_name = "rs_side_screens_tutorial_is_active"] fn ui_core_cb_tutorial_is_active() -> bool;
    #[link_name = "rs_side_screens_tutorial_mouse_in_panel"] fn ui_core_cb_tutorial_mouse_in_panel(x: i32, y: i32) -> bool;
    #[link_name = "rs_hud_mouse_in_panel"] fn ui_core_cb_hud_mouse_in_panel(x: i32, y: i32) -> bool;
    #[link_name = "rs_party_inventory_clear"] fn ui_core_cb_party_inventory_clear();
    // the frame's other parts
    #[link_name = "rs_automap_worldmap_frame"] fn ui_core_cb_worldmap_frame(key: i32) -> i32;
    #[link_name = "rs_automap_worldmap_draw_locations"] fn ui_core_cb_worldmap_draw_locations();
    fn ui_core_cb_elevator_popup_frame();
    fn ui_core_cb_chat_input_frame(key: i32) -> i32;
    fn ui_core_cb_chat_draw();
    #[link_name = "rs_hud_frame"] fn ui_core_cb_hud_frame(key: i32) -> i32;
    #[link_name = "rs_hud_draw"] fn ui_core_cb_hud_draw();
    #[link_name = "rs_render_scene_overhead_label_slots_clear"] fn ui_core_cb_overhead_label_slots_clear();
    // the screens: frame / draw / mouse_in_panel / leave / init by screen number (the glue's switch-free tables of
    // single calls: one shim per screen function, see the glue)
    fn ui_core_cb_screen_frame(fnid: i32, key: i32) -> i32;
    fn ui_core_cb_screen_draw(fnid: i32);
    fn ui_core_cb_screen_mouse_in_panel(fnid: i32, x: i32, y: i32) -> bool;
    fn ui_core_cb_screen_leave(fnid: i32);
    fn ui_core_cb_screen_init(fnid: i32, a: *mut c_void, b: i32);
    fn ui_core_cb_global_init(fnid: i32);
    fn ui_core_cb_load_all(fnid: i32);
}
#[inline(always)]
unsafe fn ui_core_cb_matrix_set_from_angles(m: *mut Matrix, p: f32, b: f32, h: f32) { crate::matrix::rs_matrix_set_from_angles(m.cast(), p, b, h) }
#[inline(always)]
unsafe fn ui_core_cb_char_is_main_hero(c: *mut c_void) -> i32 { crate::char_records::game::rs_char_records_is_main_hero(c.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_char_update_locomotion_anim(c: *mut c_void) { crate::char_motion::rs_char_motion_update_locomotion_anim(c.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_charinfo_get_multi_appearance(info: *mut c_void) -> *mut i32 { crate::characterinfo::rs_characterinfo_charinfo_get_multi_appearance(info.cast()).cast() }
#[inline(always)]
unsafe fn ui_core_cb_ci_clear_action_anims(ci: *mut c_void) { crate::character_instance::rs_ci_clear_action_anims(ci.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_ci_clear_state_anims(ci: *mut c_void) { crate::character_instance::rs_ci_clear_state_anims(ci.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_ci_set_state_weight(ci: *mut c_void, anim: i32, weight: f32) { crate::character_instance::rs_ci_set_state_weight(ci.cast(), anim, weight) }
#[inline(always)]
unsafe fn ui_core_cb_ci_process(ci: *mut c_void, t: f32, b: bool, i: i32) { crate::character_instance::rs_ci_process(ci.cast(), t, b, i) }
#[inline(always)]
unsafe fn ui_core_cb_player_from_handle(h: i32) -> *mut c_void { crate::player::rs_player_from_handle(h).cast() }
#[inline(always)]
unsafe fn ui_core_cb_living_from_handle(h: i32) -> *mut c_void { crate::objects::rs_living_from_handle(h).cast() }
#[inline(always)]
unsafe fn ui_core_cb_party_select_member(p: *mut c_void) { crate::gameplay::rs_gameplay_party_select_member(p.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_vfx_load(name: *const c_char, a: i32) -> *mut c_void { crate::effect_mem::rs_effect_mem_vfx_load(name, a).cast() }
#[inline(always)]
unsafe fn ui_core_cb_vfx_instance_free(v: *mut c_void) { crate::effect_mem::rs_effect_mem_vfx_instance_free(v.cast()) }
#[inline(always)]
unsafe fn ui_core_cb_effect_get_base(id: i32) -> *mut c_void { crate::effect_mem::rs_effect_mem_effect_get_base(id).cast() }
#[inline(always)]
unsafe fn ui_core_cb_gametimer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const()) }
#[inline(always)]
unsafe fn ui_core_cb_gametimer_valid(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_valid(t.cast_const()) }
#[inline(always)]
unsafe fn ui_core_cb_gametimer_remaining(t: *mut i32) -> i32 { crate::mem_time::rs_mem_time_gt_GetRemainingTime(t.cast_const()) }
#[inline(always)]
unsafe fn ui_core_cb_realtimer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_rt_elapsed(t.cast_const()) }
#[inline(always)]
unsafe fn ui_core_cb_gr_set_color_ptr(c: *mut u8) { crate::gr2d::rs_gr2d_set_color_ptr(c.cast_const().cast()) }
#[inline(always)]
unsafe fn ui_core_cb_bm_load(name: *const c_char, path: i32, unk: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(name.cast(), path, unk) }
#[inline(always)]
unsafe fn ui_core_cb_place_ground_decal(bm: i32, pos: *mut f32, yaw: f32, w: f32, h: f32) { crate::scene_effects::rs_scene_effects_place_ground_decal(bm, pos.cast_const().cast(), yaw, w, h) }
#[inline(always)]
unsafe fn ui_core_cb_print_to_console(s: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(s.cast(), flags) }

// The screen functions' ids for the dispatch shims: each id names exactly one C++ function (the glue's tables), so
// the switch over screens is the Rust's; the glue only turns an id into a call.
pub mod sf {
    // frame / draw / mouse_in_panel / leave: the screen number itself (1..22; leave 0..22).
    // init: the screen number; the arguments are the Rust's.
    // global init (interface_init_global, file order):
    pub const BS_CAMERAS_PARSE_TABLE: i32 = 0;
    pub const MP_CHARCREATE_LOAD_BITMAPS: i32 = 1;
    pub const GAMECREATE_LOAD_BITMAPS: i32 = 2;
    pub const GAMELIST_LOAD_BITMAPS: i32 = 3;
    pub const INV_CAMERAS_PARSE_TABLE: i32 = 4;
    pub const MP_LEVELSELECT_LOAD_BITMAPS: i32 = 5;
    pub const MAINMENU_LOAD_BITMAPS: i32 = 6;
    pub const OPTIONS_LOAD_BITMAPS: i32 = 7;
    pub const PXOCHAT_LOAD_BITMAPS: i32 = 8;
    pub const SAVELOAD_LOAD_BITMAPS: i32 = 9;
    pub const STATUS_CAMERAS_PARSE_TABLE: i32 = 10;
    pub const GLOBAL_COUNT: i32 = 11;
    // interface_load_all (file order):
    pub const ASSESS_LOAD_BITMAPS: i32 = 0;
    pub const AUTOMAP_LOAD_BITMAPS: i32 = 1;
    pub const BUYSELL_LOAD_BITMAPS: i32 = 2;
    pub const DIALOGUE_LOAD_BITMAPS: i32 = 3;
    pub const HUD_LOAD_BITMAPS: i32 = 4;
    pub const INVENTORY_LOAD_BITMAPS: i32 = 5;
    pub const ITEM_INFO_POPUP_LOAD_BITMAPS: i32 = 6;
    pub const ITEMTRADE_LOAD_BITMAPS: i32 = 7;
    pub const JOURNAL_LOAD_BITMAPS: i32 = 8;
    pub const CHAT_RESET: i32 = 9;
    pub const PICKUP_LOAD_BITMAPS: i32 = 10;
    pub const PLAYMENU_LOAD_BITMAPS: i32 = 11;
    pub const SKILLS_LOAD_BITMAPS: i32 = 12;
    pub const SPELLS_LOAD_BITMAPS: i32 = 13;
    pub const STATUS_LOAD_BITMAPS: i32 = 14;
    pub const HELP_RESET_PAGE: i32 = 15;
    pub const TUTORIAL_RESET: i32 = 16;
    pub const WORLDMAP_LOAD_OVERLAY: i32 = 17;
    pub const LOAD_ALL_COUNT: i32 = 18;
}

/// The screens with a case in the switches: lo..=22 (lo 0 for the leave switch, 1 for the others).
#[inline(always)]
fn in_screens(s: i32, lo: i32) -> bool {
    s >= lo && s <= 22
}
#[inline(always)]
unsafe fn res() -> isize {
    resolution_index as isize
}
#[inline(always)]
unsafe fn t1(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(res())
}
#[inline(always)]
unsafe fn t2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    (*(t as *const [i32; 2]).offset(res()))[k]
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    ui_core_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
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
/// strncpy(dst, src, n): copies up to n bytes, pads the rest with zeros.
unsafe fn c_ncpy(dst: *mut c_char, src: *const c_char, n: usize) {
    let mut k = 0;
    while k < n {
        let c = *src.add(k);
        *dst.add(k) = c;
        k += 1;
        if c == 0 {
            break;
        }
    }
    while k < n {
        *dst.add(k) = 0;
        k += 1;
    }
}

// ---- The icam tables (game/unnamed_icam_0x410760.cpp) -------------------------------------------------------------------

unsafe fn icam_find(table: *mut IcamData, name: *const c_char) -> i32 {
    let mut i = 0;
    while i < (*table).count {
        let idx = *(addr_of!((*table).index) as *const u16).offset(i as isize) as i32;
        if *(addr_of!((*table).is_item) as *const u8).offset(i as isize) == 1 {
            if ui_core_cb_stricmp(name, ui_core_cb_item_type_name(idx)) == 0 {
                return i;
            }
        } else if ui_core_cb_stricmp(name, ui_core_cb_charinfo_name(idx)) == 0 {
            return i;
        }
        i += 1;
    }
    -1
}

/// 0x410af0 new_icam_find: the entry for a name (item type or character, case-insensitive), -1 when none.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_new_icam_find(table: *mut c_void, name: *const c_char) -> i32 {
    count(C_NEW_ICAM_FIND);
    icam_find(table as *mut IcamData, name)
}

/// 0x410b70 new_icam_get: the model's orientation from the entry's PBH (heading + 180 degrees) and its offset;
/// unchanged when the name has no entry (the C++ formats a message into a local buffer that is never shown).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_new_icam_get(table: *mut c_void, name: *const c_char, orient: *mut Matrix, pos: *mut [f32; 3]) {
    count(C_NEW_ICAM_GET);
    let table = table as *mut IcamData;
    let idx = rs_ui_core_new_icam_find(table as *mut c_void, name);
    if idx < 0 {
        return;
    }
    const DEG2RAD: f32 = 0.017453;
    let pbh = (addr_of!((*table).pbh) as *const [f32; 3]).offset(idx as isize);
    let p = (*pbh)[0];
    let b = (*pbh)[1];
    let mut hm = Matrix([0.0; 9]);
    let mut bm = Matrix([0.0; 9]);
    let mut pm = Matrix([0.0; 9]);
    ui_core_cb_matrix_set_from_angles(&mut hm, 0.0, 0.0, ((w((*pbh)[2]) + 180.0) * w(DEG2RAD)) as f32);
    ui_core_cb_matrix_set_from_angles(&mut bm, 0.0, (w(b) * w(DEG2RAD)) as f32, 0.0);
    ui_core_cb_matrix_set_from_angles(&mut pm, (w(p) * w(DEG2RAD)) as f32, 0.0, 0.0);
    let mut bh = Matrix([0.0; 9]);
    ui_core_cb_matrix_mul(&mut bh, &bm, &hm);
    let mut r = Matrix([0.0; 9]);
    ui_core_cb_matrix_mul(&mut r, &pm, &bh);
    *orient = r;
    *pos = *(addr_of!((*table).offset) as *const [f32; 3]).offset(idx as isize);
}

// ---- The interface manager ------------------------------------------------------------------------------------------

/// 0x4116c0 interface_init_global: the UI scale, the 3D view, the screens' one-time set-up (file order; the empty
/// bodies, folded into empty_function, are not called) and the cursor / popup bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_init_global() {
    count(C_INTERFACE_INIT_GLOBAL);
    let base_w: f32;
    match resolution_index {
        2 => {
            ui_hires = 1;
            base_w = 1024.0;
        }
        _ => {
            ui_hires = 0;
            base_w = 640.0;
        }
    }
    let mut screen_w: f32 = 640.0;
    if resolution_index == 1 {
        screen_w = 800.0;
    } else if resolution_index == 2 {
        screen_w = 1024.0;
    }
    ui_scale = (w(screen_w) / w(base_w)) as f32;
    status_character = core::ptr::null_mut();
    interface_cur_screen = 0;
    ui_scale_640 = (w(screen_w) * w(0.0015625f32)) as f32;
    // fixed build: InterfaceScale (the fov measured on the real screen's shape).
    // The arguments left to right, as clang evaluates them: the width first.
    let sw = ui_core_cb_gr_screen_width();
    let h = cvtt(ui_core_cb_ws_real_screen_height() as f64 * 0.875 + 0.5);
    ui_core_cb_gr_set_clip(0, 0, sw, h);
    let fov = ui_core_cb_camera_fov();
    ui_core_cb_gr_setup_3d_camera(fov);
    let mut h_fov: f32 = 0.0;
    ui_core_cb_gr_get_view_fov(&mut h_fov, addr_of_mut!(interface_view_fov));
    ui_choice_popup_flags = 0;
    ui_message_box_flags = 0;
    for f in 0..sf::GLOBAL_COUNT {
        ui_core_cb_global_init(f);
    }
    let nul = |s: &'static [u8]| s.as_ptr() as *const c_char;
    cursoricon_chain_bm = ui_core_cb_bm_load(nul(b"cursoricon-chain.tga\0"), -1, -1);
    cursoricon_incidental_bm = ui_core_cb_bm_load(nul(b"cursoricon-incidental.vbm\0"), -1, -1);
    cursoricon_quest_bm = ui_core_cb_bm_load(nul(b"cursoricon-quest.vbm\0"), -1, -1);
    cursorspot_focus_bm = ui_core_cb_bm_load(nul(b"cursorspot-focus.tga\0"), -1, -1);
    cursorspot_focus_large_bm = ui_core_cb_bm_load(nul(b"cursorspot-focus-large.tga\0"), -1, -1);
    message_popup_bkgrnd_bm =
        ui_core_cb_bm_load(*(addr_of!(message_popup_bkgrnd_names) as *const *const c_char).offset(ui_hires as isize), -1, -1);
    cutscene_loading_bm =
        ui_core_cb_bm_load(*(addr_of!(cutscene_loading_names) as *const *const c_char).offset(ui_hires as isize), -1, -1);
}

/// 0x4118c0 interface_reset_state (game_cleanup): the model copy zeroed, the party inventory freed, the game unpaused.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_reset_state() {
    count(C_INTERFACE_RESET_STATE);
    core::ptr::write_bytes(addr_of_mut!(ui_character_instance), 0, ui_core_sizeof_character_instance);
    ui_core_cb_party_inventory_clear();
    ui_core_cb_game_unpause();
}

/// 0x4118e0 interface_load_all (state_game_enter): back to the HUD and every screen's bitmaps (file order).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_load_all() {
    count(C_INTERFACE_LOAD_ALL);
    status_character = core::ptr::null_mut();
    rs_ui_core_interface_set_screen(0, core::ptr::null_mut());
    for f in 0..sf::LOAD_ALL_COUNT {
        ui_core_cb_load_all(f);
    }
    ui_core_cb_gametimer_invalidate(addr_of_mut!(hud_message_timer));
    ui_core_cb_gametimer_invalidate(addr_of_mut!(hud_chain_message_timer));
    hud_target_mode = -1;
}

/// 0x4119a0 interface_frame: the frame input of the open screen; the HUD runs after every screen that is not
/// full-screen. During a cutscene only Esc is handled.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_frame(key: i32) -> i32 {
    count(C_INTERFACE_FRAME);
    play_space::update();
    if crate::settings::page_host::frame() {
        return 0; // the settings pages, the battle setup and the battle's menu take all input (round 19)
    }
    if placed(Place::Middle, || crate::skirmish::takes_input(key)) { return 0; } // round 19: the battle mode
    let mut key = key;
    if ui_core_cb_gametimer_elapsed(addr_of_mut!(hud_message_timer)) {
        ui_core_cb_gametimer_invalidate(addr_of_mut!(hud_message_timer));
    }
    placed(play_space::tooltip_place(), || rs_ui_core_ui_tooltip_hide_on_mouse_activity(key));
    play_space::tooltip_none();
    if game_flags & GF_CUTSCENE != 0 {
        if key == KEY_ESC && ui_core_cb_cutscene_data_flags() & 1 == 0 {
            ui_core_cb_cutscene_cleanup();
            return 0;
        }
        return key;
    }
    if !ui_model_lights_vfx.is_null() {
        *(ui_model_lights_vfx as *mut u32) &= !4; // vfx_instance::id_bits (+0, the glue asserts it)
    }
    if placed(message_box_place(), || rs_ui_core_ui_message_box_frame(key)) {
        key = 0;
    }
    if cur_level_index == 4 && interface_cur_screen == 0 {
        key = placed(Place::World, || ui_core_cb_worldmap_frame(key));
    }
    if game_flags & GF_MULTIPLAYER != 0 && ui_core_cb_gameseq_get_state() == 4 {
        ui_core_cb_elevator_popup_frame();
        if interface_cur_screen != 19 || !itemtrade_gold_input_active {
            key = ui_core_cb_chat_input_frame(key);
        }
        if hud_target_mode == 1 && ui_pending_use_skill >= 0x26 && ui_pending_use_skill <= 0x35
            && !ui_core_cb_cur_summon().is_null()
        {
            hud_target_mode = -1;
        }
    }
    let ws_undo = ui_core_cb_ws_side_panel_begin(true); // fixed build: widescreen (side panels: raw cursor)
    if in_screens(interface_cur_screen, 1) {
        key = placed(play_space::screen_place(interface_cur_screen), || ui_core_cb_screen_frame(interface_cur_screen, key));
    }
    ui_core_cb_ws_side_panel_end(ws_undo);
    if !rs_ui_core_interface_screen_is_fullscreen() {
        key = ui_core_cb_hud_frame(key);
    }
    key
}

/// 0x411be0 ui_tooltip_hide_on_mouse_activity: while the tooltip is shown, only the wheel, a button, a key or
/// leaving the owner's rectangle hides it; while hidden, any mouse activity restarts the 600 ms delay.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_tooltip_hide_on_mouse_activity(key: i32) {
    count(C_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY);
    let (mut dx, mut dy, mut dz) = (0i32, 0i32, 0i32);
    ui_core_cb_mouse_get_delta(&mut dx, &mut dy, &mut dz);
    if ui_tooltip_visible {
        if dz == 0 && !ui_core_cb_mouse_is_down(0) && !ui_core_cb_mouse_is_down(1) && key == 0
            && rs_ui_core_point_in_rect(game_mouse_x, game_mouse_y, ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w,
                                        ui_tooltip_rect_h)
        {
            return;
        }
    } else if dx == 0 && dy == 0 && dz == 0 && !ui_core_cb_mouse_is_down(0) && !ui_core_cb_mouse_is_down(1) && key == 0 {
        return;
    }
    ui_tooltip_visible = false;
    ui_core_cb_realtimer_set_timeout(addr_of_mut!(interface_input_delay_timer), 600);
}

/// 0x411cd0 interface_draw: nothing during a cutscene or in the script editor (game_flags 0x80).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_draw() {
    count(C_INTERFACE_DRAW);
    if play_space::update() {
        rs_ui_core_interface_set_view_clip(); // the frame's own is of the other space
    }
    rs_ui_core_interface_pulse_update(reported_frametime);
    if game_flags & (GF_CUTSCENE | 0x80) != 0 {
        return;
    }
    let fullscreen = rs_ui_core_interface_screen_is_fullscreen();
    if !ui_input_locked {
        if cur_level_index == 4 && interface_cur_screen == 0 {
            placed(Place::World, || ui_core_cb_worldmap_draw_locations());
        }
        if !fullscreen {
            crate::loot_names::draw(); // round 20: while its key is held
            crate::fight_info::draw_box(); // round 22: [Game] EnemyInfo
            ui_core_cb_hud_draw();
        }
    }
    if crate::settings::page_host::covers() {
        crate::settings::page_host::draw(); // the settings pages or the battle setup fill the screen
        return;
    }
    let ws_undo = ui_core_cb_ws_side_panel_begin(false); // fixed build: widescreen (side panels stay left)
    if in_screens(interface_cur_screen, 1) {
        placed(play_space::screen_place(interface_cur_screen), || ui_core_cb_screen_draw(interface_cur_screen));
    }
    ui_core_cb_ws_side_panel_end(ws_undo);
    if crate::settings::page_host::is_open() {
        crate::settings::page_host::draw(); // a question over the main menu, or the battle's menu
    }
    placed(Place::Middle, || crate::skirmish::draw()); // round 19: the battle mode
    placed(message_box_place(), || rs_ui_core_ui_message_box_draw());
    if !ui_input_locked && !fullscreen {
        ui_core_cb_hud_drag_icon_draw();
    }
    placed(play_space::tooltip_place(), || rs_ui_core_ui_tooltip_draw());
    if !fullscreen {
        if interface_cur_screen != 13 && ui_core_cb_gametimer_valid(addr_of_mut!(hud_message_timer)) {
            placed(Place::Top, || rs_ui_core_hud_draw_message());
        }
        if ui_core_cb_gametimer_valid(addr_of_mut!(hud_chain_message_timer)) {
            placed(Place::Top, || rs_ui_core_hud_draw_chain_message());
        }
    }
    if game_flags & GF_MULTIPLAYER != 0 && ui_core_cb_gameseq_get_state() == 4 {
        ui_core_cb_chat_draw();
    }
}

/// 0x411ea0 ui_tooltip_draw: over the whole screen, then the caller's clip is restored.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_tooltip_draw() {
    count(C_UI_TOOLTIP_DRAW);
    if !ui_tooltip_visible {
        return;
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    ui_core_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    ui_core_cb_gr_set_clip(0, 0, ui_core_cb_gr_screen_width(), ui_core_cb_gr_screen_height());
    rs_ui_core_ui_draw_text_box(
        ui_tooltip_x,
        ui_tooltip_y,
        ui_tooltip_text_w + ui_tooltip_pad_left + ui_tooltip_pad_right + 2,
        ui_tooltip_text_h + ui_tooltip_pad_top + ui_tooltip_pad_bottom + 2,
    );
    let _size = crate::text_size::Scope::enter();
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
    ui_core_cb_gr_string(ui_tooltip_x + ui_tooltip_pad_left + 1, ui_tooltip_y + ui_tooltip_pad_top + 1,
                         addr_of!(ui_tooltip_text) as *const c_char, -1, gr_string_mode);
    ui_core_cb_gr_set_clip(cx, cy, cw, ch);
}

/// 0x411f80 hud_draw_message: the message line across the top of the 3D view, fading over its last second.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_hud_draw_message() {
    count(C_HUD_DRAW_MESSAGE);
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    let (mut tw, mut th) = (0i32, 0i32);
    ui_core_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let _size = crate::text_size::Scope::enter();
    let mut text = [0 as c_char; 0x100];
    if crate::text_size::on() {
        c_ncpy(text.as_mut_ptr(), addr_of!(hud_message_text) as *const c_char, core::mem::size_of_val(&*addr_of!(hud_message_text)).min(0xff));
        crate::text_size::wrap_c(text.as_mut_ptr(), cw - 2 * t1(addr_of!(hud_message_y)));
    }
    ui_core_cb_gr_get_string_size(&mut tw, &mut th, if crate::text_size::on() { text.as_ptr() } else { addr_of!(hud_message_text) as *const c_char }, -1, -1);
    let alpha = message_alpha(ui_core_cb_gametimer_remaining(addr_of_mut!(hud_message_timer)));
    let mut c = ui_color_text_box_bg;
    c[3] = faded_alpha(c[3], alpha);
    ui_core_cb_gr_set_color_ptr(c.as_mut_ptr());
    ui_core_cb_gr_rect(0, t1(addr_of!(hud_message_y)), cw, th, gr_rect_mode, 1.0);
    c = ui_color_text;
    c[3] = faded_alpha(c[3], alpha);
    ui_core_cb_gr_set_color_ptr(c.as_mut_ptr());
    if crate::text_size::on() {
        // each line in the middle, as the one line of the original
        let line_h = ui_core_cb_gr_get_font_height(-1);
        let n = c_len(text.as_ptr()) as usize;
        for (i, line) in text[..n].split_mut(|&c| c == b'\n' as c_char).enumerate() {
            let mut one = [0 as c_char; 0x100];
            one[..line.len()].copy_from_slice(line);
            ui_core_cb_gr_get_string_size(&mut tw, &mut th, one.as_ptr(), -1, -1);
            ui_core_cb_gr_string((cw - tw) / 2, t1(addr_of!(hud_message_y)) + i as i32 * line_h, one.as_ptr(), -1, gr_string_mode);
        }
        return;
    }
    ui_core_cb_gr_string((cw - tw) / 2, t1(addr_of!(hud_message_y)), addr_of!(hud_message_text) as *const c_char, -1,
                         gr_string_mode);
}

/// 0x4120d0 hud_draw_chain_message: not drawn while a tutorial page is shown.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_hud_draw_chain_message() {
    count(C_HUD_DRAW_CHAIN_MESSAGE);
    if ui_core_cb_tutorial_is_active() {
        return;
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0i32, 0i32, 0i32, 0i32);
    ui_core_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    let mut x = (cw - ui_core_cb_gr_screen_width()) / 2 + t2(addr_of!(hud_chain_message_pos), 0);
    if x <= 0 {
        x = 0;
    }
    let y = t2(addr_of!(hud_chain_message_pos), 1);
    let _size = crate::text_size::Scope::enter();
    if crate::text_size::on() {
        let (mut tw, mut th) = (0i32, 0i32);
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, addr_of!(hud_chain_message_text) as *const c_char, -1, -1);
        x = x.min(cw - tw - 5).max(0);
    }
    let alpha = message_alpha(ui_core_cb_gametimer_remaining(addr_of_mut!(hud_chain_message_timer)));
    let mut c = ui_color_chain_message;
    c[3] = faded_alpha(c[3], alpha);
    ui_core_cb_gr_set_color_ptr(c.as_mut_ptr());
    ui_core_cb_gr_string(x, y, addr_of!(hud_chain_message_text) as *const c_char, -1, gr_string_mode);
}

extern "C" {
    fn sinf(x: f32) -> f32;
}

/// 0x4121d0 interface_pulse_update: two pulses in 0..1, one per 2 s and one three times as fast.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_pulse_update(frametime: f32) {
    count(C_INTERFACE_PULSE_UPDATE);
    interface_pulse_time = (w(interface_pulse_time) + w(frametime)) as f32;
    ui_pulse_scale_phase = ((w(sinf((w(interface_pulse_time) * w(3.1415927f32)) as f32)) + 1.0) * 0.5) as f32;
    ui_pulse_rgb_phase = ((w(sinf((w(interface_pulse_time) * w(9.424778f32)) as f32)) + 1.0) * 0.5) as f32;
}

/// 0x412220 interface_set_view_clip: the 3D view (fixed build: widescreen, the real screen and the side panels'
/// widths through exp_ws_*, an unshifted clip).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_set_view_clip() {
    count(C_INTERFACE_SET_VIEW_CLIP);
    let (x, y, wd, h);
    ui_core_cb_gr_reset_clip();
    if game_flags & GF_CUTSCENE != 0 {
        wd = ui_core_cb_view_width();
        x = 0;
        h = wd / 2;
        y = (ui_core_cb_view_height() - h) / 2;
    } else if ui_input_locked {
        x = 0;
        y = 0;
        wd = ui_core_cb_view_width();
        h = ui_core_cb_view_height();
    } else {
        match interface_cur_screen {
            0 | 4 | 9 | 13 | 20 => {
                x = 0;
                y = 0;
                wd = ui_core_cb_view_width();
                h = ui_core_cb_view_height() - ui_core_cb_hud_get_panel_height();
            }
            3 | 5 | 6 | 19 => {
                x = match interface_cur_screen {
                    3 => ui_core_cb_view_automap_panel_width(),
                    5 => ui_core_cb_view_spells_panel_width(),
                    6 => ui_core_cb_view_skills_panel_width(),
                    _ => ui_core_cb_view_itemtrade_panel_width(),
                };
                y = 0;
                wd = ui_core_cb_view_width() - x;
                h = ui_core_cb_view_height() - ui_core_cb_hud_get_panel_height();
            }
            _ => {
                x = 0;
                y = 0;
                wd = ui_core_cb_view_width();
                h = ui_core_cb_view_height();
            }
        }
    }
    ui_core_cb_view_set_clip(x, y, wd, h);
    if game_flags & GF_CUTSCENE == 0 {
        ui_core_cb_set_camera_fov(ui_core_cb_gr_fov_to_vertical(interface_view_fov));
    }
}

/// 0x4123c0 ui_load_model_lights.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_load_model_lights() {
    count(C_UI_LOAD_MODEL_LIGHTS);
    if !ui_model_lights_vfx.is_null() {
        ui_core_cb_vfx_instance_free(ui_model_lights_vfx);
    }
    ui_model_lights_vfx = ui_core_cb_vfx_load(b"inv-lights1.vfx\0".as_ptr() as *const c_char, 1);
}

/// 0x4123f0 ui_model_lights_reset (level_load).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_model_lights_reset() {
    count(C_UI_MODEL_LIGHTS_RESET);
    ui_model_lights_vfx = core::ptr::null_mut();
}

/// 0x412400 ui_3d_begin: the UI model view: ambient 0.5, up to 10 lights per object, the world lights off and one
/// point light per light of "inv-lights1.vfx", placed relative to pos.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_3d_begin(pos: *mut [f32; 3]) {
    count(C_UI_3D_BEGIN);
    ui_3d_saved_max_lights = lights_max_per_object;
    ui_3d_saved_ambient_r = light_ambient_r;
    ui_3d_saved_ambient_g = light_ambient_g;
    ui_3d_saved_ambient_b = light_ambient_b;
    light_ambient_b = 0.5;
    light_ambient_g = 0.5;
    light_ambient_r = 0.5;
    ui_core_cb_lights_set_max_per_object(10);
    if ui_model_lights_vfx.is_null() {
        rs_ui_core_ui_load_model_lights();
        if ui_model_lights_vfx.is_null() {
            return;
        }
    }
    ui_core_cb_light_set_all_enabled(false);
    let base = ui_core_cb_effect_get_base((*(ui_model_lights_vfx as *const u32) >> 9) as i32);
    let mut light = ui_core_cb_vfx_lights(ui_model_lights_vfx);
    if !light.is_null() {
        let mut track: isize = 0;
        loop {
            let mut lp = [0f32; 3];
            ui_core_cb_light_pos(light, lp.as_mut_ptr());
            let mut p = [(w(lp[0]) + w((*pos)[0])) as f32, (w(lp[1]) + w((*pos)[1])) as f32, (w(lp[2]) + w((*pos)[2])) as f32];
            ui_core_cb_light_sample(light, ui_core_cb_base_light_tracks(base).offset(track), reported_frametime);
            let (mut range, mut r, mut g, mut b) = (0i32, 0i32, 0i32, 0i32);
            ui_core_cb_light_fields(light, &mut range, &mut r, &mut g, &mut b);
            let h = ui_core_cb_light_create_point(
                p.as_mut_ptr(),
                0.0,
                (range as f64 * (1.0f64 / 256.0)) as f32,
                0.5,
                (r as f64 * (1.0f64 / 255.0)) as f32,
                (g as f64 * (1.0f64 / 255.0)) as f32,
                (b as f64 * (1.0f64 / 255.0)) as f32,
                0,
            );
            if ui_3d_light_count >= 10 {
                count(C_EV_LIGHTS_OVER);
            }
            *(addr_of_mut!(ui_3d_lights) as *mut i32).offset(ui_3d_light_count as isize) = h;
            ui_3d_light_count += 1;
            track += 0x70;
            light = ui_core_cb_light_next(light);
            if light == ui_core_cb_vfx_lights(ui_model_lights_vfx) {
                break;
            }
            if light.is_null() {
                break;
            }
        }
    }
}

/// 0x4125a0 ui_3d_end.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_3d_end() {
    count(C_UI_3D_END);
    let mut i = 0;
    while i < ui_3d_light_count {
        ui_core_cb_light_delete(*(addr_of!(ui_3d_lights) as *const i32).offset(i as isize));
        i += 1;
    }
    ui_3d_light_count = 0;
    ui_core_cb_light_set_all_enabled(true);
    ui_core_cb_lights_set_max_per_object(ui_3d_saved_max_lights);
    light_ambient_r = ui_3d_saved_ambient_r;
    light_ambient_g = ui_3d_saved_ambient_g;
    light_ambient_b = ui_3d_saved_ambient_b;
}

/// 0x412610 interface_get_screen.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_get_screen() -> i32 {
    count(C_INTERFACE_GET_SCREEN);
    interface_cur_screen
}

/// 0x412620 interface_set_screen: leaves the current screen, picks the character of the inventory / status /
/// buy-sell / journal screens when the current screen is not full-screen, then enters the new one.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_set_screen(id: i32, arg: *mut c_void) {
    count(C_INTERFACE_SET_SCREEN);
    if id == 12 && crate::settings::game_page::instead_of_options() {
        return; // the settings pages open over the screen that is there (round 19)
    }
    if crate::skirmish::instead_of_screen(id) { return; } // round 19: the battle mode
    let prev = interface_cur_screen;
    if in_screens(interface_cur_screen, 0) {
        ui_core_cb_screen_leave(interface_cur_screen);
    }
    if rs_ui_core_interface_screen_is_fullscreen() {
        if id == 0 {
            ui_core_cb_mouse_flush();
        }
    } else if matches!(id, 1 | 2 | 7 | 10) && status_character.is_null() {
        let cur = ui_core_cb_cur_character();
        if !cur.is_null() && ui_core_cb_char_is_main_hero(cur) != 0 {
            rs_ui_core_statscreen_refresh_anim(cur);
        } else if game_flags & GF_MULTIPLAYER != 0 {
            let c = ui_core_cb_living_from_handle(ui_core_cb_mp_local_player_handle());
            if c.is_null() || ui_core_cb_char_flags(c) & (CF_HIDDEN | CF_SUMMON) != 0 {
                rs_ui_core_interface_set_screen(0, core::ptr::null_mut());
                return;
            }
            rs_ui_core_statscreen_refresh_anim(c);
        } else {
            let list = ui_core_cb_living_list();
            let mut c = ui_core_cb_char_live_next(list);
            while c != list {
                let fl = ui_core_cb_char_flags(c);
                if ui_core_cb_char_type(c) == 7 && (cur_level_index == 4 || fl & CF_HIDDEN == 0) && fl & CF_SUMMON == 0 {
                    rs_ui_core_statscreen_refresh_anim(c);
                    break;
                }
                c = ui_core_cb_char_live_next(c);
            }
            if c == list {
                rs_ui_core_interface_set_screen(0, core::ptr::null_mut());
                return;
            }
        }
    }
    interface_cur_screen = id;
    // The init calls: the argument read here (a byte for the bool screens, a pointer for the others), the shim only
    // calls. Screens 3, 5 and 6 clear the overhead labels first.
    match id {
        0 | 2 | 7 | 9 | 10 | 11 | 14 | 15 | 16 | 17 | 18 | 19 | 21 => ui_core_cb_screen_init(id, core::ptr::null_mut(), 0),
        1 => {
            if !arg.is_null() {
                ui_core_cb_screen_init(id, core::ptr::null_mut(), *(arg as *const u8) as i32);
            }
        }
        3 | 5 | 6 => {
            ui_core_cb_overhead_label_slots_clear();
            ui_core_cb_screen_init(id, core::ptr::null_mut(), 0);
        }
        4 | 13 | 20 => {
            if !arg.is_null() {
                ui_core_cb_screen_init(id, *(arg as *const *mut c_void), 0);
            }
        }
        8 => {
            if !arg.is_null() {
                // saveload_init(*(bool *)arg, prev != 14): the byte in a, the second bool in b's bit 8.
                ui_core_cb_screen_init(id, core::ptr::null_mut(), *(arg as *const u8) as i32 | (((prev != 14) as i32) << 8));
            }
        }
        12 | 22 => ui_core_cb_screen_init(id, core::ptr::null_mut(), (prev != 14) as i32),
        _ => {}
    }
    rs_ui_core_interface_start_input_delay();
}

/// 0x412ab0 interface_screen_is_fullscreen.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_screen_is_fullscreen() -> bool {
    count(C_INTERFACE_SCREEN_IS_FULLSCREEN);
    crate::settings::page_host::covers() || screen_is_fullscreen(interface_cur_screen)
}

/// 0x412af0 interface_mouse_over_panel: the open screen's panel test (the screens without one call a folded
/// ui_return_true), the tutorial's, and the HUD's when the HUD is shown.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_mouse_over_panel() -> bool {
    count(C_INTERFACE_MOUSE_OVER_PANEL);
    if crate::settings::page_host::is_open() {
        return true;
    }
    let mut over = false;
    if in_screens(interface_cur_screen, 1) {
        over = placed(play_space::screen_place(interface_cur_screen), || ui_core_cb_screen_mouse_in_panel(interface_cur_screen, game_mouse_x, game_mouse_y));
    }
    if ui_core_cb_tutorial_is_active() {
        over |= ui_core_cb_tutorial_mouse_in_panel(game_mouse_x, game_mouse_y);
    }
    if !ui_input_locked && !rs_ui_core_interface_screen_is_fullscreen() {
        return over || ui_core_cb_hud_mouse_in_panel(game_mouse_x, game_mouse_y);
    }
    over
}

/// 0x412db0 interface_refresh_cur_screen.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_refresh_cur_screen() {
    count(C_INTERFACE_REFRESH_CUR_SCREEN);
    let refresh = *(addr_of!(screen_refresh_table) as *const Option<unsafe extern "C" fn()>).offset(interface_cur_screen as isize);
    if let Some(f) = refresh {
        f();
    }
}

/// 0x412dd0 statscreen_set_reduced_textures: the model's textures (the multiplayer appearance's when the record is a
/// multiplayer copy).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_set_reduced_textures(reduced: i32) {
    count(C_STATSCREEN_SET_REDUCED_TEXTURES);
    let info = ui_core_cb_char_info(status_character);
    let textures = if ui_core_cb_info_flags(info) & 0x10000 != 0 {
        ui_core_cb_charinfo_get_multi_appearance(info)
    } else {
        ui_core_cb_char_vim_textures(status_character)
    };
    let n = ui_core_cb_char_vim_num_textures(status_character);
    let mut i = 0;
    while i < n {
        ui_core_cb_bm_set_reduced(*textures.offset(i as isize), reduced != 0);
        i += 1;
    }
}

/// 0x412e50 statscreen_refresh_anim: the old character gets its own instance back, the new one a copy playing the
/// screen's locomotion animation.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_refresh_anim(c: *mut c_void) {
    count(C_STATSCREEN_REFRESH_ANIM);
    let anim = match interface_cur_screen {
        1 => LOCO_INVENTORY,
        2 => LOCO_STATSCREEN,
        _ => -1,
    };
    if !status_character.is_null() && ui_core_cb_char_anim_statscreen(status_character) != -1 {
        ui_core_cb_statscreen_unload_anim(status_character);
    }
    rs_ui_core_statscreen_restore_instance();
    if !status_character.is_null() && ui_core_cb_texture_quality() == 0 {
        rs_ui_core_statscreen_set_reduced_textures(1);
    }
    status_character = c;
    if !status_character.is_null() && ui_core_cb_texture_quality() == 0 {
        rs_ui_core_statscreen_set_reduced_textures(0);
    }
    if !status_character.is_null() {
        if anim == LOCO_STATSCREEN {
            let e = ui_core_cb_char_equipment(status_character, 7);
            let heavy = !e.is_null() && ui_core_cb_item_slot(e) == 8;
            ui_core_cb_statscreen_load_anim(status_character, heavy as i32);
        }
        rs_ui_core_statscreen_clone_instance(anim);
    }
    rs_ui_core_interface_refresh_cur_screen();
}

/// 0x412f20 statscreen_clone_instance: the screen's copy of the character's instance (character_instance's implicit
/// operator=, in the glue), optionally playing one locomotion animation.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_clone_instance(loco_anim: i32) {
    count(C_STATSCREEN_CLONE_INSTANCE);
    if status_character.is_null() {
        return;
    }
    let ci = addr_of_mut!(ui_character_instance) as *mut c_void;
    ui_core_cb_ci_assign(ci, ui_core_cb_char_instance(status_character));
    if loco_anim >= 0 {
        ui_core_cb_ci_clear_action_anims(ci);
        ui_core_cb_ci_clear_state_anims(ci);
        ui_core_cb_ci_set_state_weight(ci, ui_core_cb_char_loco_anim(status_character, loco_anim), 1.0);
        ui_core_cb_ci_process(ci, 1.0, false, 0);
    }
    statscreen_saved_instance = ui_core_cb_char_instance(status_character);
    ui_core_cb_char_set_instance(status_character, ci);
}

/// 0x4131c0 statscreen_restore_instance.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_restore_instance() {
    count(C_STATSCREEN_RESTORE_INSTANCE);
    if status_character.is_null() {
        return;
    }
    ui_core_cb_char_set_instance(status_character, statscreen_saved_instance);
    ui_core_cb_char_update_locomotion_anim(status_character);
    ui_core_cb_ci_process(ui_core_cb_char_instance(status_character), 0.0, false, 0);
}

unsafe fn party_find_member(skip_summon: bool, forward: bool) -> *mut c_void {
    let mut c = status_character;
    if status_character.is_null() {
        return core::ptr::null_mut();
    }
    let mut p = ui_core_cb_player_from_handle(ui_core_cb_char_handle(status_character));
    if p.is_null() {
        return c;
    }
    let start = p;
    let mut skip = CF_SUMMONLIKE | CF_DEAD;
    if cur_level_index != 4 {
        skip |= CF_HIDDEN;
    }
    if skip_summon {
        skip |= CF_SUMMON;
    }
    let list = ui_core_cb_party_list();
    loop {
        p = if forward {
            if p == ui_core_cb_player_prev(list) { ui_core_cb_player_next(list) } else { ui_core_cb_player_next(p) }
        } else if p == ui_core_cb_player_next(list) {
            ui_core_cb_player_prev(list)
        } else {
            ui_core_cb_player_prev(p)
        };
        c = ui_core_cb_living_from_handle(ui_core_cb_player_handle(p));
        if !(p != start && (c.is_null() || ui_core_cb_char_flags(c) & skip != 0)) {
            break;
        }
    }
    c
}

/// 0x413200 party_find_next_member.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_party_find_next_member(skip_summon: bool) -> *mut c_void {
    count(C_PARTY_FIND_NEXT_MEMBER);
    party_find_member(skip_summon, true)
}

/// 0x413290 party_find_prev_member.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_party_find_prev_member(skip_summon: bool) -> *mut c_void {
    count(C_PARTY_FIND_PREV_MEMBER);
    party_find_member(skip_summon, false)
}

/// 0x413320 statscreen_show_next_member.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_show_next_member(skip_summon: bool) {
    count(C_STATSCREEN_SHOW_NEXT_MEMBER);
    rs_ui_core_statscreen_refresh_anim(rs_ui_core_party_find_next_member(skip_summon));
}

/// 0x413340 statscreen_show_prev_member.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_statscreen_show_prev_member(skip_summon: bool) {
    count(C_STATSCREEN_SHOW_PREV_MEMBER);
    rs_ui_core_statscreen_refresh_anim(rs_ui_core_party_find_prev_member(skip_summon));
}

/// 0x413360 party_cycle: selects the next (or previous) party member that is not summon-like, hidden or dead; in
/// multiplayer the next one this player owns (always forward). 1 when the leader changed.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_party_cycle(forward: i32) -> i32 {
    count(C_PARTY_CYCLE);
    let start = ui_core_cb_party_leader();
    let mut p = start;
    let list = ui_core_cb_party_list();
    const SKIP: u32 = CF_SUMMONLIKE | CF_HIDDEN | CF_DEAD;
    if game_flags & GF_MULTIPLAYER != 0 {
        loop {
            p = ui_core_cb_player_next(p);
            if p == list {
                p = ui_core_cb_player_next(list);
            }
            let c = ui_core_cb_living_from_handle(ui_core_cb_player_handle(p));
            if !(c.is_null()
                || (p != start && (ui_core_cb_char_flags(c) & SKIP != 0 || ui_core_cb_player_mp_owner(p) != ui_core_cb_mp_local_player())))
            {
                break;
            }
        }
        if p != ui_core_cb_party_leader() {
            ui_core_cb_party_select_member(p);
            return 1;
        }
        return 0;
    }
    if forward != 0 {
        loop {
            p = ui_core_cb_player_next(p);
            if p == list {
                p = ui_core_cb_player_next(list);
            }
            let c = ui_core_cb_living_from_handle(ui_core_cb_player_handle(p));
            if !(p != ui_core_cb_party_leader() && (c.is_null() || ui_core_cb_char_flags(c) & SKIP != 0)) {
                break;
            }
        }
    } else {
        loop {
            if p == ui_core_cb_player_next(list) {
                p = list;
            }
            p = ui_core_cb_player_prev(p);
            let c = ui_core_cb_living_from_handle(ui_core_cb_player_handle(p));
            if !(p != ui_core_cb_party_leader() && (c.is_null() || ui_core_cb_char_flags(c) & SKIP != 0)) {
                break;
            }
        }
    }
    ui_core_cb_party_select_member(p);
    (start != ui_core_cb_party_leader()) as i32
}

/// 0x413460 point_in_rect.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_point_in_rect(px: i32, py: i32, x: i32, y: i32, w_: i32, h: i32) -> bool {
    count(C_POINT_IN_RECT);
    point_in_rect_pure(px, py, x, y, w_, h)
}

/// 0x4134a0 ui_get_scale.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_get_scale() -> f32 {
    count(C_UI_GET_SCALE);
    ui_scale
}

/// 0x4134b0 ui_draw_panel_frame: a shadow rectangle offset by the inset, a border of ui_frame_border + 1 rectangles
/// cut at the corners, and the inner panel.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_draw_panel_frame(x: i32, y: i32, w_: i32, h: i32) {
    count(C_UI_DRAW_PANEL_FRAME);
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_panel_shadow) as *mut u8);
    ui_core_cb_gr_rect(x + t1(addr_of!(ui_frame_inset_x)), y + t1(addr_of!(ui_frame_inset_y)), w_, h, gr_rect_mode, 1.0);
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_panel_frame) as *mut u8);
    let mut i = 0;
    while i <= t1(addr_of!(ui_frame_border)) {
        let d = t1(addr_of!(ui_frame_border)) - i;
        ui_core_cb_gr_rect(x + i, y + d, w_ - 2 * i, h - d * 2, gr_rect_mode, 1.0);
        i += 1;
    }
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_panel_inner) as *mut u8);
    let b = t1(addr_of!(ui_frame_border));
    ui_core_cb_gr_rect(x + b, y + b, w_ - 2 * b, h - 2 * b, gr_rect_mode, 1.0);
}

/// 0x4135a0 ui_draw_text_box: a filled box with a one-pixel border.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_draw_text_box(x: i32, y: i32, w_: i32, h: i32) {
    count(C_UI_DRAW_TEXT_BOX);
    let (ax, ay) = (x as f32, y as f32);
    let (dx, dy) = ((x + w_) as f32, y as f32);
    let (bx, by) = (x as f32, (y + h) as f32);
    let (cx, cy) = ((x + w_) as f32, (y + h) as f32);
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text_box_bg) as *mut u8);
    ui_core_cb_gr_rect(x, y, w_, h, gr_rect_mode, 1.0);
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
    ui_core_cb_gr_line(ax, ay, bx, by, gr_line_mode);
    ui_core_cb_gr_line(bx, by, cx, cy, gr_line_mode);
    ui_core_cb_gr_line(cx, cy, dx, dy, gr_line_mode);
    ui_core_cb_gr_line(dx, dy, ax, ay, gr_line_mode);
}

/// The size of the choice popup's texts (text_size.rs); 1 at TextSize=100.
static mut CHOICE_SCALE: f32 = 1.0;

/// 0x4136a0 ui_choice_popup_show: a = flags, b = the int array of values (stored only with flag 4), c = the bool array
/// of enabled entries (NULL: all).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_show(title: *const c_char, x: i32, y: i32, num: i32, items: *mut *mut c_char,
                                                         a: i32, b: i32, c: i32) {
    // b and c are ints in the C++ signature (D103): the pointers the callers cast to int come back by the int to
    // pointer conversion, which sign-extends (the 64-bit exe is linked at 0x400000, not large-address aware).
    let b = b as isize as *mut i32;
    let c = c as isize as *mut u8;
    count(C_UI_CHOICE_POPUP_SHOW);
    let p = addr_of_mut!(ui_choice_popup);
    if num <= 0 || items.is_null() {
        return;
    }
    let tp = addr_of_mut!((*p).title) as *mut c_char;
    if !title.is_null() {
        c_ncpy(tp, title, 0x200);
        *tp.add(0x200) = 0;
    } else {
        *tp = 0;
    }
    let num = if num >= UI_CHOICE_MAX { UI_CHOICE_MAX } else { num };
    (*p).count = num;
    let mut i = 0;
    while i < (*p).count {
        *(addr_of_mut!((*p).choices) as *mut *mut c_char).offset(i as isize) = *items.offset(i as isize);
        i += 1;
    }
    if a & 4 != 0 {
        (*p).values = b;
    }
    CHOICE_SCALE = crate::text_size::factor();
    loop {
        let _size = crate::text_size::Scope::at(CHOICE_SCALE);
        (*p).w = 0;
        (*p).h = 0;
        (*p).enabled = c;
        if c_len(tp) != 0 {
            ui_core_cb_gr_get_string_size(addr_of_mut!((*p).w), addr_of_mut!((*p).h), tp, -1, -1);
        }
        let mut i = 0;
        while i < (*p).count {
            let (mut sw, mut sh) = (0i32, 0i32);
            ui_core_cb_gr_get_string_size(&mut sw, &mut sh, *(addr_of!((*p).choices) as *const *mut c_char).offset(i as isize), -1, -1);
            let lim = if (*p).w > sw { (*p).w } else { sw };
            (*p).w = lim;
            (*p).h += sh;
            i += 1;
        }
        if (*p).w == 0 {
            return;
        }
        (*p).w += 2 * t1(addr_of!(ui_choice_popup_margin));
        (*p).h += 2 * t1(addr_of!(ui_choice_popup_margin_y));
        if !title.is_null() {
            (*p).h += t1(addr_of!(ui_choice_popup_title_gap));
        }
        // text_size.rs: a list that the screen does not hold in the size is drawn in the largest step that it does
        if CHOICE_SCALE <= 1.0 || ((*p).w <= ui_core_cb_gr_screen_width() && (*p).h <= ui_core_cb_gr_screen_height()) {
            break;
        }
        CHOICE_SCALE = (CHOICE_SCALE - 0.125).max(1.0);
    }
    if x >= 0 {
        let lim = ui_core_cb_gr_screen_width() - (*p).w;
        (*p).x = if x < lim { x } else { lim };
    } else {
        (*p).x = (ui_core_cb_gr_screen_width() - (*p).w) / 2;
    }
    if y >= 0 {
        let lim = ui_core_cb_gr_screen_height() - (*p).h;
        (*p).y = if y < lim { y } else { lim };
    } else {
        (*p).y = (ui_core_cb_gr_screen_height() - (*p).h) / 2;
    }
    ui_choice_popup_mouse_mode = 0;
    ui_choice_popup_flags = a as u32 | 0x8000_0000;
}

/// 0x4138a0 ClearFrameFlag5bd77c.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_clear_frame_flag_5bd77c() {
    count(C_CLEAR_FRAME_FLAG_5BD77C);
    ui_choice_popup_flags = 0;
}

/// 0x4138b0 ui_choice_popup_frame: the choice, -1 none yet, -2 cancelled.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_frame(key: i32) -> i32 {
    count(C_UI_CHOICE_POPUP_FRAME);
    if ui_choice_popup_flags & 0x8000_0000 == 0 {
        rs_ui_core_clear_frame_flag_5bd77c();
        return -2;
    }
    match ui_choice_popup_mouse_mode {
        0 => rs_ui_core_ui_choice_popup_handle_click(key),
        1 => rs_ui_core_ui_choice_popup_update_buttons(),
        2 => rs_ui_core_ui_choice_popup_wait_release(),
        _ => {
            rs_ui_core_clear_frame_flag_5bd77c();
            -2
        }
    }
}

/// 0x413900 ui_choice_popup_handle_click: Esc cancels (sound 0x24) unless flag 8.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_handle_click(key: i32) -> i32 {
    count(C_UI_CHOICE_POPUP_HANDLE_CLICK);
    (*addr_of_mut!(ui_choice_popup)).hover = rs_ui_core_ui_choice_popup_hit_test();
    ui_choice_popup_flags |= 0x4000_0000;
    if ui_core_cb_mouse_was_pressed(0) {
        ui_choice_popup_mouse_mode = 1;
        return -1;
    }
    if ui_choice_popup_flags & 8 == 0 && key == KEY_ESC {
        rs_ui_core_clear_frame_flag_5bd77c();
        sound(0x24);
        return -2;
    }
    -1
}

/// 0x413970 ui_choice_popup_hit_test: the entry under the mouse, -1. FIXED_BUILD K170 PopupRowOffset: the rows start
/// below the title gap, as ui_choice_popup_draw draws them.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_hit_test() -> i32 {
    count(C_UI_CHOICE_POPUP_HIT_TEST);
    let _size = crate::text_size::Scope::at(CHOICE_SCALE);
    let p = addr_of_mut!(ui_choice_popup);
    let mut y;
    let tp = addr_of!((*p).title) as *const c_char;
    if c_len(tp) != 0 {
        let (mut tw, mut th) = (0i32, 0i32);
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, tp, -1, -1);
        y = t1(addr_of!(ui_choice_popup_margin_y)) + (*p).y + th + t1(addr_of!(ui_choice_popup_title_gap));
    } else {
        y = t1(addr_of!(ui_choice_popup_margin_y)) + (*p).y;
    }
    let h = ui_core_cb_gr_get_font_height(-1);
    let mut i = 0;
    while i < (*p).count {
        if (*p).enabled.is_null() || *(*p).enabled.offset(i as isize) != 0 {
            let wd = (*p).w - 2 * t1(addr_of!(ui_choice_popup_margin));
            let x = if ui_choice_popup_flags & 2 != 0 {
                ((*p).w - wd) / 2 + (*p).x
            } else {
                (*p).x + t1(addr_of!(ui_choice_popup_margin))
            };
            if rs_ui_core_point_in_rect(game_mouse_x, game_mouse_y, x, y, wd, h) {
                return i;
            }
        }
        y += h;
        i += 1;
    }
    -1
}

/// 0x413a90 ui_choice_popup_update_buttons: mouse held, the pressed entry stays lit while the mouse is on it;
/// leaving it with flag 4 drags the entry's icon to the hot buttons; on release the entry (sound 0x23), a release
/// inside the popup re-arms it, outside cancels (sound 0x24) unless flag 8.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_update_buttons() -> i32 {
    count(C_UI_CHOICE_POPUP_UPDATE_BUTTONS);
    let _size = crate::text_size::Scope::at(CHOICE_SCALE);
    let p = addr_of_mut!(ui_choice_popup);
    let i = rs_ui_core_ui_choice_popup_hit_test();
    if (*p).hover >= 0 && i == (*p).hover {
        ui_choice_popup_flags |= 0x4000_0000;
    } else {
        ui_choice_popup_flags &= !0x4000_0000;
        if (*p).hover >= 0 && ui_choice_popup_flags & 4 != 0 {
            let line_h = ui_core_cb_gr_get_font_height(-1);
            let x = t1(addr_of!(ui_choice_popup_margin)) + (*p).x;
            let y = t1(addr_of!(ui_choice_popup_margin_y)) + (*p).hover * line_h + (*p).y;
            let (mut wd, mut h) = (0i32, 0i32);
            if ui_choice_popup_flags & 2 != 0 {
                ui_core_cb_gr_get_string_size(&mut wd, &mut h, *(addr_of!((*p).choices) as *const *mut c_char).offset((*p).hover as isize),
                                              -1, -1);
            } else {
                wd = (*p).w - 2 * t1(addr_of!(ui_choice_popup_margin));
                h = line_h;
            }
            let value = *(*p).values.offset((*p).hover as isize) as u32;
            ui_core_cb_hud_drag_icon_begin(x, y, wd, h, ((value >> 1) & 1) as i32, (value >> 2) as i32);
            ui_choice_popup_mouse_mode = 2;
            return -1;
        }
    }
    if ui_core_cb_mouse_is_down(0) {
        return -1;
    }
    if ui_choice_popup_flags & 0x4000_0000 != 0 {
        rs_ui_core_clear_frame_flag_5bd77c();
        sound(0x23);
        return (*p).hover;
    }
    if rs_ui_core_point_in_rect(game_mouse_x, game_mouse_y, (*p).x, (*p).y, (*p).w, (*p).h) {
        ui_choice_popup_mouse_mode = 0;
        return -1;
    }
    if ui_choice_popup_flags & 8 != 0 {
        return -1;
    }
    rs_ui_core_clear_frame_flag_5bd77c();
    sound(0x24);
    -2
}

/// 0x413c50 ui_choice_popup_wait_release: after a drag, waits for the button to come up.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_wait_release() -> i32 {
    count(C_UI_CHOICE_POPUP_WAIT_RELEASE);
    if !ui_core_cb_mouse_is_down(0) {
        ui_choice_popup_mouse_mode = 0;
    }
    -1
}

/// 0x413c70 ui_choice_popup_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_draw() {
    count(C_UI_CHOICE_POPUP_DRAW);
    let _size = crate::text_size::Scope::at(CHOICE_SCALE);
    if ui_choice_popup_flags & 0x8000_0000 == 0 {
        return;
    }
    let p = addr_of_mut!(ui_choice_popup);
    rs_ui_core_ui_draw_panel_frame((*p).x, (*p).y, (*p).w, (*p).h);
    let mut y = t1(addr_of!(ui_choice_popup_margin_y)) + (*p).y;
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
    let tp = addr_of!((*p).title) as *const c_char;
    let (mut tw, mut th) = (0i32, 0i32);
    if c_len(tp) != 0 {
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, tp, -1, -1);
        let mut x = if ui_choice_popup_flags & 1 != 0 { ((*p).w - tw) / 2 } else { t1(addr_of!(ui_choice_popup_margin)) };
        x += (*p).x;
        ui_core_cb_gr_string(x, y, tp, -1, gr_string_mode);
        y += t1(addr_of!(ui_choice_popup_title_gap)) + th;
    }
    let mut i = 0;
    while i < (*p).count {
        let s = *(addr_of!((*p).choices) as *const *mut c_char).offset(i as isize);
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, s, -1, -1);
        let mut x = if ui_choice_popup_flags & 2 != 0 { ((*p).w - tw) / 2 } else { t1(addr_of!(ui_choice_popup_margin)) };
        x += (*p).x;
        if i == (*p).hover && ui_choice_popup_flags & 0x4000_0000 != 0 {
            ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight) as *mut u8);
        } else if !(*p).enabled.is_null() && *(*p).enabled.offset(i as isize) == 0 {
            ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_disabled) as *mut u8);
        } else {
            ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
        }
        ui_core_cb_gr_string(x, y, s, -1, gr_string_mode);
        y += th;
        i += 1;
    }
}

/// 0x413e20 ui_choice_popup_is_active.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_choice_popup_is_active() -> bool {
    count(C_UI_CHOICE_POPUP_IS_ACTIVE);
    ui_choice_popup_flags & 0x8000_0000 != 0
}

/// text_size.rs: the larger box fits every space of play (play_space.rs), but not always in the middle: the HUD stays free.
unsafe fn message_box_place() -> Place {
    if !crate::text_size::on() {
        return Place::Middle;
    }
    Place::Box { y: (*addr_of!(ui_message_box)).y, h: crate::text_size::px(t2(addr_of!(ui_message_box_size), 1)) }
}

/// 0x413e40 ui_message_box_show: flag 1 pauses a single-player game (FIXED_BUILD G170 MessageBoxPause: the box notes
/// whether its pause took effect); the side panels (automap, spells, skills, item trade) are closed; sound 0x27 once
/// the level runs.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                                        buttons: *mut *mut c_char, callback: Option<unsafe extern "C" fn(i32)>,
                                                        flags: i32) {
    count(C_UI_MESSAGE_BOX_SHOW);
    let _size = crate::text_size::Scope::enter();
    let m = addr_of_mut!(ui_message_box);
    let tp = addr_of_mut!((*m).title) as *mut c_char;
    if !title.is_null() {
        c_ncpy(tp, title, 0x20);
        *tp.add(0x20) = 0;
    } else {
        *tp = 0;
    }
    let xp = addr_of_mut!((*m).text) as *mut c_char;
    if !text.is_null() {
        c_ncpy(xp, text, 0xff);
        *xp.add(0xff) = 0;
    } else {
        *xp = 0;
    }
    let num = if num_buttons >= UI_MESSAGE_BOX_BUTTONS { UI_MESSAGE_BOX_BUTTONS } else { num_buttons };
    (*m).button_count = num;
    let mut i = 0;
    while i < (*m).button_count {
        let l = (addr_of_mut!((*m).button_labels) as *mut [c_char; 32]).offset(i as isize) as *mut c_char;
        c_ncpy(l, *buttons.offset(i as isize), 0x1f);
        *l.add(0x1f) = 0;
        i += 1;
    }
    if x >= 0 {
        let lim = ui_core_cb_gr_screen_width() - crate::text_size::px(t2(addr_of!(ui_message_box_size), 0));
        (*m).x = if x < lim { x } else { lim };
    } else {
        (*m).x = (ui_core_cb_gr_screen_width() - crate::text_size::px(t2(addr_of!(ui_message_box_size), 0))) / 2;
    }
    if y >= 0 {
        let lim = ui_core_cb_gr_screen_height() - crate::text_size::px(t2(addr_of!(ui_message_box_size), 1));
        (*m).y = if y < lim { y } else { lim };
    } else {
        (*m).y = (ui_core_cb_gr_screen_height() - crate::text_size::px(t2(addr_of!(ui_message_box_size), 1))) / 2;
    }
    ui_message_box_flags = flags as u32 | 0x8000_0000;
    ui_message_box_callback = callback;
    ui_message_box_mouse_mode = 0;
    if ui_message_box_flags & 1 != 0 && game_flags & GF_SINGLE_PLAYER != 0 {
        if !ui_core_cb_game_is_paused() {
            ui_message_box_paused = true;
        }
        ui_core_cb_game_pause(0, 0);
    }
    if game_flags & GF_MULTIPLAYER != 0 && ui_core_cb_gameseq_get_state() == 4 {
        ui_core_cb_ui_screen_stop_player();
    }
    if matches!(interface_cur_screen, 3 | 5 | 6 | 19) {
        rs_ui_core_interface_set_screen(0, core::ptr::null_mut());
    }
    if game_flags & GF_LEADER_SOUND != 0 {
        sound(0x27);
    }
}

/// 0x414020 ClearFrameFlag5bd504 (part of FIXED_BUILD G170: unpauses only when the box's own pause took effect).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_clear_frame_flag_5bd504() {
    count(C_CLEAR_FRAME_FLAG_5BD504);
    if ui_message_box_flags & 1 != 0 && game_flags & GF_SINGLE_PLAYER != 0 && ui_message_box_paused {
        ui_message_box_paused = false;
        ui_core_cb_game_unpause();
    }
    ui_message_box_flags = 0;
}

/// 0x414050 ui_message_box_frame: the callback gets the button index.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_frame(key: i32) -> bool {
    count(C_UI_MESSAGE_BOX_FRAME);
    if !rs_ui_core_ui_message_box_is_active() {
        return false;
    }
    let choice = match ui_message_box_mouse_mode {
        0 => rs_ui_core_ui_message_box_handle_click(key),
        1 => rs_ui_core_ui_message_box_update_buttons(),
        _ => -1,
    };
    if let Some(cb) = ui_message_box_callback {
        if choice >= 0 {
            cb(choice);
        }
    }
    true
}

/// 0x4140a0 ui_message_box_handle_click: Esc closes (sound 0x23, as a button) unless flag 2.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_handle_click(key: i32) -> i32 {
    count(C_UI_MESSAGE_BOX_HANDLE_CLICK);
    (*addr_of_mut!(ui_message_box)).hover_button = rs_ui_core_ui_message_box_hit_test();
    ui_message_box_flags |= 0x4000_0000;
    if ui_core_cb_mouse_was_pressed(0) {
        ui_message_box_mouse_mode = 1;
        return -1;
    }
    if ui_message_box_flags & 2 == 0 && key == KEY_ESC {
        rs_ui_core_clear_frame_flag_5bd504();
        sound(0x23);
        return -2;
    }
    -1
}

/// 0x414110 ui_message_box_hit_test: the buttons spread evenly over the box width, on the last text line.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_hit_test() -> i32 {
    count(C_UI_MESSAGE_BOX_HIT_TEST);
    let _size = crate::text_size::Scope::enter();
    let m = addr_of_mut!(ui_message_box);
    let y = crate::text_size::px(t2(addr_of!(ui_message_box_text_pos), 1)) + crate::text_size::px(t2(addr_of!(ui_message_box_text_size), 1)) + (*m).y
        - ui_core_cb_gr_get_font_height(-1);
    let mut i = 0;
    while i < (*m).button_count {
        let (mut tw, mut th) = (0i32, 0i32);
        let l = (addr_of!((*m).button_labels) as *const [c_char; 32]).offset(i as isize) as *const c_char;
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, l, -1, -1);
        let x = button_x(i, (*m).button_count, crate::text_size::px(t2(addr_of!(ui_message_box_size), 0))) + (*m).x;
        if rs_ui_core_point_in_rect(game_mouse_x, game_mouse_y, x - tw / 2, y, tw, th) {
            return i;
        }
        i += 1;
    }
    -1
}

/// 0x414200 ui_message_box_update_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_update_buttons() -> i32 {
    count(C_UI_MESSAGE_BOX_UPDATE_BUTTONS);
    ui_message_box_flags &= !0x4000_0000;
    let i = rs_ui_core_ui_message_box_hit_test();
    let hover = (*addr_of!(ui_message_box)).hover_button;
    if hover >= 0 && i == hover {
        ui_message_box_flags |= 0x4000_0000;
    }
    if !ui_core_cb_mouse_is_down(0) {
        if ui_message_box_flags & 0x4000_0000 != 0 {
            rs_ui_core_clear_frame_flag_5bd504();
            sound(0x23);
            return (*addr_of!(ui_message_box)).hover_button;
        }
        ui_message_box_mouse_mode = 0;
    }
    -1
}

/// 0x414270 ui_message_box_draw: the background bitmap, the title, the text wrapped to the text width (16 lines at
/// most, each centred) and the buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_draw() {
    count(C_UI_MESSAGE_BOX_DRAW);
    let _size = crate::text_size::Scope::enter();
    if !rs_ui_core_ui_message_box_is_active() {
        return;
    }
    let m = addr_of_mut!(ui_message_box);
    ui_core_cb_gr_set_color(255, 255, 255, 255);
    if crate::text_size::on() {
        let (mut bw, mut bh) = (0i32, 0i32);
        ui_core_cb_bm_get_dimensions(message_popup_bkgrnd_bm, &mut bw, &mut bh);
        let size = |v: i32| crate::text_size::px(cvtt(v as f64 * w(ui_scale)));
        ui_core_cb_gr_bitmap_stretched(message_popup_bkgrnd_bm, (*m).x, (*m).y, size(bw), size(bh), 0, 0, bw, bh, gr_bitmap_wrap_mode);
    } else {
        rs_ui_core_ui_bitmap_scaled(message_popup_bkgrnd_bm, (*m).x, (*m).y, gr_bitmap_wrap_mode);
    }
    let x = crate::text_size::px(t2(addr_of!(ui_message_box_title_pos), 0)) + (*m).x;
    let mut y = crate::text_size::px(t2(addr_of!(ui_message_box_title_pos), 1)) + (*m).y;
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
    ui_core_cb_gr_string(x, y, addr_of!((*m).title) as *const c_char, -1, gr_string_mode);
    let cx = crate::text_size::px(t2(addr_of!(ui_message_box_size), 0)) / 2 + (*m).x;
    y = crate::text_size::px(t2(addr_of!(ui_message_box_text_pos), 1)) + (*m).y;
    let line_h = ui_core_cb_gr_get_font_height(-1);
    let mut len = [0i32; 16];
    let mut off = [0i32; 16];
    let text = addr_of!((*m).text) as *const c_char;
    let n = ui_core_cb_gr_split_str(len.as_mut_ptr(), off.as_mut_ptr(), text, crate::text_size::px(t2(addr_of!(ui_message_box_text_size), 0)), 16, 0, -1);
    // The C++'s line buffer is 64 bytes; a longer line overflows it there (counted). The Rust's is large enough for
    // any line of the 256-byte text.
    let mut line = [0 as c_char; 0x110];
    let mut i = 0;
    while i < n {
        let l = *len.as_ptr().offset(i as isize);
        if l > 63 {
            count(C_EV_LINE_OVER);
        }
        c_ncpy(line.as_mut_ptr(), text.offset(*off.as_ptr().offset(i as isize) as isize), l as usize);
        line[l as usize] = 0;
        let (mut tw, mut th) = (0i32, 0i32);
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, line.as_ptr(), -1, -1);
        ui_core_cb_gr_string(cx - tw / 2, y, line.as_ptr(), -1, gr_string_mode);
        y += line_h;
        i += 1;
    }
    y = crate::text_size::px(t2(addr_of!(ui_message_box_text_size), 1)) + crate::text_size::px(t2(addr_of!(ui_message_box_text_pos), 1)) - line_h + (*m).y;
    let mut i = 0;
    while i < (*m).button_count {
        let (mut tw, mut th) = (0i32, 0i32);
        let l = (addr_of!((*m).button_labels) as *const [c_char; 32]).offset(i as isize) as *const c_char;
        ui_core_cb_gr_get_string_size(&mut tw, &mut th, l, -1, -1);
        let x = button_x(i, (*m).button_count, crate::text_size::px(t2(addr_of!(ui_message_box_size), 0))) + (*m).x;
        if i == (*m).hover_button && ui_message_box_flags & 0x4000_0000 != 0 {
            ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_highlight) as *mut u8);
        } else {
            ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut u8);
        }
        ui_core_cb_gr_string(x - tw / 2, y, l, -1, gr_string_mode);
        i += 1;
    }
}

/// 0x4144d0 ui_message_box_is_active.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_message_box_is_active() -> bool {
    count(C_UI_MESSAGE_BOX_IS_ACTIVE);
    ui_message_box_flags & 0x8000_0000 != 0
}

/// 0x4144f0 ui_bitmap_scaled: the bitmap at its size times ui_scale.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32) {
    count(C_UI_BITMAP_SCALED);
    if bm < 0 {
        return;
    }
    let (mut bw, mut bh) = (0i32, 0i32);
    ui_core_cb_bm_get_dimensions(bm, &mut bw, &mut bh);
    ui_core_cb_gr_bitmap_stretched(bm, x, y, cvtt(bw as f64 * w(ui_scale)), cvtt(bh as f64 * w(ui_scale)), 0, 0, bw, bh, mode);
}

/// 0x414560 ui_clear_pick_overrides.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_clear_pick_overrides() {
    count(C_UI_CLEAR_PICK_OVERRIDES);
    ui_pick_screen_override_on = false;
    ui_pick_world_override_on = false;
    ui_using_list_item = false;
    ui_using_equipped_item = false;
}

/// 0x414580 ui_get_pick_screen_override.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_get_pick_screen_override(x: *mut f32, y: *mut f32) -> bool {
    count(C_UI_GET_PICK_SCREEN_OVERRIDE);
    if ui_pick_screen_override_on {
        *x = ui_pick_override_x;
        *y = ui_pick_override_y;
        return true;
    }
    false
}

/// 0x4145b0 ui_get_pick_world_override.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_get_pick_world_override(pos: *mut [f32; 3]) -> bool {
    count(C_UI_GET_PICK_WORLD_OVERRIDE);
    if ui_pick_world_override_on {
        *pos = ui_pick_world_override_pos;
        return true;
    }
    false
}

/// 0x4145e0 game_draw_leader_marker: the leader's ground ring, turning at 90 degrees a second.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_game_draw_leader_marker() {
    count(C_GAME_DRAW_LEADER_MARKER);
    let cur = ui_core_cb_cur_character();
    if cur.is_null() {
        return;
    }
    leader_marker_phase = (w(leader_marker_phase) - w(reported_frametime) * 90.0) as f32;
    if leader_marker_phase < 0.0 {
        leader_marker_phase = (w(leader_marker_phase) + 360.0) as f32;
    }
    ui_core_cb_gr_set_color(255, 255, 255, 255);
    let bm = if ui_core_cb_info_size(ui_core_cb_char_info(cur)) != 1 { cursorspot_focus_large_bm } else { cursorspot_focus_bm };
    ui_core_cb_place_ground_decal(bm, ui_core_cb_char_pos(cur), leader_marker_phase, 1.5, 1.5);
}

/// 0x4146a0 ui_input_lock.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_input_lock() {
    count(C_UI_INPUT_LOCK);
    ui_input_locked = true;
}

/// 0x4146b0 ui_input_unlock.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_input_unlock() {
    count(C_UI_INPUT_UNLOCK);
    ui_input_locked = false;
}

/// 0x4146c0 options_draw_version: "v1.40" (the C++'s sprintf("v%d.%02d", 1, 40)), bottom right, dark grey.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_options_draw_version() {
    count(C_OPTIONS_DRAW_VERSION);
    let buf = b"v1.40\0";
    ui_core_cb_gr_set_color(64, 64, 64, 255);
    let (mut tw, mut th) = (0i32, 0i32);
    ui_core_cb_gr_get_string_size(&mut tw, &mut th, buf.as_ptr() as *const c_char, -1, -1);
    let x = ui_core_cb_gr_screen_width() - 10 - tw;
    let y = ui_core_cb_gr_screen_height() - 5 - ui_core_cb_gr_get_font_height(-1);
    ui_core_cb_gr_string(x, y, buf.as_ptr() as *const c_char, -1, gr_string_mode);
}

/// 0x414750 ui_tooltip_set: centred above the mouse and kept on the screen; (x, y, w, h) is the owner's rectangle.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_tooltip_set(x: i32, y: i32, w_: i32, h: i32, text: *const c_char) {
    count(C_UI_TOOLTIP_SET);
    if c_len(text) > 63 {
        return;
    }
    ui_tooltip_rect_x = x;
    ui_tooltip_rect_y = y;
    ui_tooltip_rect_w = w_;
    ui_tooltip_rect_h = h;
    let _size = crate::text_size::Scope::enter();
    let mut wrapped = [0 as c_char; 64];
    let mut text = text;
    if crate::text_size::on() {
        c_cpy(wrapped.as_mut_ptr(), text);
        crate::text_size::wrap_c(wrapped.as_mut_ptr(), ui_core_cb_gr_screen_width() - ui_tooltip_pad_right - ui_tooltip_pad_left - 3);
        text = wrapped.as_ptr();
    }
    ui_core_cb_gr_get_string_size(addr_of_mut!(ui_tooltip_text_w), addr_of_mut!(ui_tooltip_text_h), text, -1, -1);
    ui_tooltip_x = game_mouse_x - ui_tooltip_text_w / 2 - ui_tooltip_pad_left - 1;
    if ui_tooltip_x <= 0 {
        ui_tooltip_x = 0;
    }
    let mut lim = ui_core_cb_gr_screen_width() - ui_tooltip_pad_right - ui_tooltip_pad_left - ui_tooltip_text_w - 3;
    if ui_tooltip_x < lim {
        lim = ui_tooltip_x;
    }
    ui_tooltip_x = lim;
    ui_tooltip_y = t1(addr_of!(ui_tooltip_offset_y)) - ui_tooltip_pad_top - ui_tooltip_pad_bottom - ui_tooltip_text_h + game_mouse_y - 2;
    if ui_tooltip_y <= 0 {
        ui_tooltip_y = 0;
    }
    let mut lim = ui_core_cb_gr_screen_height() - ui_tooltip_pad_top - ui_tooltip_pad_bottom - ui_tooltip_text_h - 3;
    if ui_tooltip_y < lim {
        lim = ui_tooltip_y;
    }
    ui_tooltip_y = lim;
    c_cpy(addr_of_mut!(ui_tooltip_text) as *mut c_char, text);
    ui_tooltip_visible = true;
}

/// 0x4148c0 interface_start_input_delay.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_start_input_delay() {
    count(C_INTERFACE_START_INPUT_DELAY);
    ui_tooltip_visible = false;
    ui_core_cb_realtimer_set_timeout(addr_of_mut!(interface_input_delay_timer), 600);
}

/// 0x4148e0 interface_input_ready.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_interface_input_ready() -> bool {
    count(C_INTERFACE_INPUT_READY);
    !ui_tooltip_visible && ui_core_cb_realtimer_elapsed(addr_of_mut!(interface_input_delay_timer))
}

unsafe fn draw_loading() {
    cutscene_loading_progress += 1;
    ui_core_cb_gr_set_color(255, 255, 255, 255);
    rs_ui_core_ui_bitmap_scaled(cutscene_loading_bm, t2(addr_of!(cutscene_loading_bg_pos), 0), t2(addr_of!(cutscene_loading_bg_pos), 1),
                                gr_bitmap_wrap_mode);
    ui_core_cb_gr_set_color_ptr(addr_of_mut!(ui_color_loading_bar) as *mut u8);
    let mut f = (w(cutscene_loading_progress as f32) / cutscene_loading_total as f64) as f32;
    if f >= 1.0 {
        f = 1.0;
    }
    ui_core_cb_gr_rect(
        t2(addr_of!(cutscene_loading_bar_pos), 0),
        t2(addr_of!(cutscene_loading_bar_pos), 1),
        cvtt(t2(addr_of!(cutscene_loading_bar_size), 0) as f64 * w(f) + 0.5),
        t2(addr_of!(cutscene_loading_bar_size), 1),
        gr_rect_mode,
        1.0,
    );
    ui_core_cb_gr_flip();
}

/// 0x414900 cutscene_draw_loading: one step of the cutscene loader's bar, then the frame is shown.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_cutscene_draw_loading() {
    count(C_CUTSCENE_DRAW_LOADING);
    draw_loading();
}

/// 0x4149d0 cutscene_begin_loading.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_cutscene_begin_loading(total: i32) {
    count(C_CUTSCENE_BEGIN_LOADING);
    play_space::leave();
    cutscene_loading_progress = 0;
    cutscene_loading_total = total;
    ui_core_cb_gr_set_color(0, 0, 0, 255);
    ui_core_cb_gr_reset_clip();
    ui_core_cb_gr_clear();
    ui_core_cb_gr_flip();
    ui_core_cb_gr_clear();
}

/// 0x414a10 cutscene_loading_finish.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_cutscene_loading_finish() {
    count(C_CUTSCENE_LOADING_FINISH);
    cutscene_loading_progress = cutscene_loading_total;
    rs_ui_core_cutscene_draw_loading();
}

/// 0x414a20 hud_show_message (63 characters at most).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_hud_show_message(text: *const c_char) {
    count(C_HUD_SHOW_MESSAGE);
    if c_len(text) > 63 {
        return;
    }
    c_cpy(addr_of_mut!(hud_message_text) as *mut c_char, text);
    ui_core_cb_gametimer_set_timeout(addr_of_mut!(hud_message_timer), 4000);
}

/// 0x414a80 hud_show_chain_message (15 characters at most).
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_hud_show_chain_message(text: *const c_char) {
    count(C_HUD_SHOW_CHAIN_MESSAGE);
    if c_len(text) > 15 {
        return;
    }
    c_cpy(addr_of_mut!(hud_chain_message_text) as *mut c_char, text);
    ui_core_cb_gametimer_set_timeout(addr_of_mut!(hud_chain_message_timer), 4000);
}

/// 0x414ae0 color_pulse_scale: each component times (pulse + bias), 0..1.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_color_pulse_scale(r: *mut f32, g: *mut f32, b: *mut f32, bias: f32) {
    count(C_COLOR_PULSE_SCALE);
    *r = pulse_component(*r, ui_pulse_scale_phase, bias);
    *g = pulse_component(*g, ui_pulse_scale_phase, bias);
    *b = pulse_component_last(*b, ui_pulse_scale_phase, bias);
}

/// 0x414bb0 ui_apply_pulse_rgb: the same with the faster pulse.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_ui_apply_pulse_rgb(r: *mut f32, g: *mut f32, b: *mut f32, offset: f32) {
    count(C_UI_APPLY_PULSE_RGB);
    *r = pulse_component(*r, ui_pulse_rgb_phase, offset);
    *g = pulse_component(*g, ui_pulse_rgb_phase, offset);
    *b = pulse_component_last(*b, ui_pulse_rgb_phase, offset);
}

/// 0x414cb0 cmd_show_ui: the HUD toggle is refused while a screen is open.
#[no_mangle]
pub unsafe extern "C" fn rs_ui_core_cmd_show_ui() {
    count(C_CMD_SHOW_UI);
    let s = |b: &'static [u8]| b.as_ptr() as *const c_char;
    if calling_a_command_function != 0 {
        if rs_ui_core_interface_get_screen() != 0 {
            ui_core_cb_print_to_console(s(b"Must close all non-HUD windows first\0"), 0);
            return;
        }
        ui_input_locked = !ui_input_locked;
    }
    if checking_status_for_command != 0 {
        if ui_input_locked {
            ui_core_cb_print_to_console(s(b"HUD is currently hidden\0"), 0);
        } else {
            ui_core_cb_print_to_console(s(b"HUD is currently visible\0"), 0);
        }
    }
    if doing_help_for_comand != 0 {
        ui_core_cb_print_to_console(s(b"Toggles the visibility of the HUD.\n\0"), 0);
    }
}

} // mod game
