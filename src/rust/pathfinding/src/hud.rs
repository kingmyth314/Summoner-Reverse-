//! Round 8 of the parallel Rust port, module hud (2026-12-17; src/rust/notes/hud.md): screen 0, the in-game HUD
//! (game/new_hud.cpp, Sum.exe 0x40cb60-0x41075a). Not original code. All 61 compiled functions of the unit; the five
//! dynamic initialisers of the GameTimer globals stay C++ (static initialisers).
//!
//! The data stays C++'s: the 62 button definitions and records, the portrait records, the timers, the drag state, the
//! mouse mode and the rest of the unit's .bss, and the unit's constant layout tables (given external linkage under
//! RUST_HUD), read and written here by their plain names. Every call into other C++ (and every read of a Character,
//! Player, lobj, camera or multiplayer field) goes through the glue's extern "C" shims hud_cb_*
//! (modern/rust_hud.cpp). Exports: rs_hud_<name>.
//!
//! Build branches (the 64-bit player build, --config experimental --compiler clang --arch x64):
//!   - FIXED_BUILD K1 HotButtonHighlight (hud_frame): the hot button highlight is cleared when its 100 ms timer has
//!     run out ("elapsed"), not "valid || elapsed";
//!   - FIXED_BUILD [Game] InteractRange (hud_interact_nearest): the container range is exp_interact_range, not 5.0;
//!   - FIXED_BUILD widescreen (experimental/ui_shift.h, the unit's last include): gr_rect, gr_string,
//!     gr_bitmap_stretched, gr__set_clip, gr_get_clip, gr_screen_width / _height are the ui_* wrappers; the glue's
//!     shims include the same header, so the Rust reaches the same wrappers (and the screen trace's draw hook);
//!   - MODERN_BUILD (10 sites): a translated text used as a sprintf format goes through "%s" (hud_confirm_level_exit
//!     3, hud_key_save 1, quicksave 2, hud_draw_camera_mode 3, draw_game_over 1). The formatting stays in C (the
//!     glue's sprintf shims).
//!
//! Float semantics (-ffp-eval-method=double): every float expression is evaluated in f64 and rounded to f32 at
//! stores, arguments and returns; (int) casts are cvttsd2si (glue::cvtt).
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic):
//! hud_member() reads hud_portrait_slots[hud_selected_portrait] also when the selection is -1 (the record before the
//! array: the same bytes the C++ reads); pos[resolution_index], ui_bitmap_suffix_tga[ui_hires],
//! hud_flash_paused_names[ui_hires], skills_icon_bms[id] / spells_icon_bms[id] with the drag's 27-bit id,
//! hud_buttons[n] in hud_draw_tooltips, hud_buttons[hud_hover_button + 1] (in range: 0..62 is tested first, and record
//! 62 is the first word after the array, as in the C++).

use crate::glue::{cvtt, fabsf, sqrt_f64};
use core::ffi::c_char;

pub const C_LOAD_BITMAPS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_LEAVE: usize = 2;
pub const C_FRAME: usize = 3;
pub const C_UPDATE_PORTRAITS: usize = 4;
pub const C_PORTRAIT_SET_STATE: usize = 5;
pub const C_UPDATE_ANIM_TIME: usize = 6;
pub const C_UPDATE_COMBAT_BUTTONS: usize = 7;
pub const C_CONFIRM_LEVEL_EXIT: usize = 8;
pub const C_LEVEL_EXIT_STEP_BACK_THUNK: usize = 9;
pub const C_LEVEL_EXIT_STEP_BACK: usize = 10;
pub const C_CONFIRM_LEVEL_EXIT_CB: usize = 11;
pub const C_HANDLE_KEYS: usize = 12;
pub const C_KEY_SAVE: usize = 13;
pub const C_SELECT_PARTY_MEMBER: usize = 14;
pub const C_KEY_PLAYMENU: usize = 15;
pub const C_KEY_HELP: usize = 16;
pub const C_KEY_PAUSE: usize = 17;
pub const C_TOGGLE_SOLO_MODE: usize = 18;
pub const C_KEY_H_CB: usize = 19;
pub const C_KEY_AUTOMAP: usize = 20;
pub const C_TOGGLE_COMBAT_MODE: usize = 21;
pub const C_KEY_STATUS: usize = 22;
pub const C_KEY_SPELLS: usize = 23;
pub const C_KEY_JOURNAL: usize = 24;
pub const C_KEY_INVENTORY: usize = 25;
pub const C_KEY_SKILLS: usize = 26;
pub const C_INTERACT_NEAREST: usize = 27;
pub const C_QUICKLOAD: usize = 28;
pub const C_QUICKSAVE: usize = 29;
pub const C_KEY_CAMERA: usize = 30;
pub const C_USE_HOT_BUTTON: usize = 31;
pub const C_DRAW_TOOLTIPS: usize = 32;
pub const C_UPDATE_BUTTONS: usize = 33;
pub const C_BUTTON_ACTION: usize = 34;
pub const C_PORTRAITS_HANDLE_CLICK: usize = 35;
pub const C_PORTRAIT_ACTION: usize = 36;
pub const C_HOT_BUTTONS_HANDLE_CLICK: usize = 37;
pub const C_HOT_BUTTONS_DRAG: usize = 38;
pub const C_DEATH_TIMER_FRAME: usize = 39;
pub const C_CONFIRM_QUIT: usize = 40;
pub const C_CONFIRM_QUIT_CB: usize = 41;
pub const C_DEATH_POPUP: usize = 42;
pub const C_DRAW: usize = 43;
pub const C_PORTRAIT_GET_COLOR: usize = 44;
pub const C_DRAW_CAMERA_MODE: usize = 45;
pub const C_DRAW_CAMERA_FORCED_ICON: usize = 46;
pub const C_DRAW_HEALTH_BARS: usize = 47;
pub const C_DRAW_ANIMATED_ICONS: usize = 48;
pub const C_DRAW_HOT_BUTTONS: usize = 49;
pub const C_DRAW_GAME_OVER: usize = 50;
pub const C_MP_DRAW_LOADING_STATUS: usize = 51;
pub const C_GET_PANEL_HEIGHT: usize = 52;
pub const C_MOUSE_IN_PANEL: usize = 53;
pub const C_DRAG_ICON_BEGIN: usize = 54;
pub const C_DRAG_ICON_END: usize = 55;
pub const C_DRAG_ICON_DRAW: usize = 56;
pub const C_MODE_SET_5: usize = 57;
pub const C_PARTY_DEAD: usize = 58;
pub const C_DEAD_CLEAR_POPUPS: usize = 59;
pub const C_MODE_RESET: usize = 60;
pub const C_COUNT: usize = 61;
rs_counters!(rs_hud_counters, HudCounters, C_COUNT);

pub const HUD_NUM_BUTTONS: usize = 62;
pub const HUD_NUM_PORTRAITS: usize = 5;
pub const HUD_NUM_HOT: i32 = 6;

const HUD_BTN_PORTRAIT_BKG: usize = 1;
const HUD_BTN_PORTRAIT: usize = 6;
const HUD_BTN_PORT_SELECTED: usize = 11;
const HUD_BTN_LEVELUP: usize = 16;
const HUD_BTN_PORT_HILITE: usize = 20;
const HUD_BTN_PAUSE: usize = 30;
const HUD_BTN_PAUSE_HILITE: usize = 31;
const HUD_BTN_SOLO_ACTIVE: usize = 37;
const HUD_BTN_HOTBAR: usize = 40;
const HUD_BTN_NONCOMBAT: usize = 41;
const HUD_BTN_COMBAT: usize = 44;

const SKILL_APPRAISE: i32 = 0x14;
const SKILL_PICK_LOCK: i32 = 0x15;
const SKILL_BANISH_SUMMON: i32 = 0x34;

// The keys (vsdk/os/key.h).
#[allow(dead_code)]
pub mod key {
    pub const ESC: i32 = 0x01;
    pub const K1: i32 = 0x02;
    pub const K6: i32 = 0x07;
    pub const TAB: i32 = 0x0f;
    pub const Q: i32 = 0x10;
    pub const R: i32 = 0x13;
    pub const I: i32 = 0x17;
    pub const ENTER: i32 = 0x1c;
    pub const S: i32 = 0x1f;
    pub const F: i32 = 0x21;
    pub const H: i32 = 0x23;
    pub const L: i32 = 0x26;
    pub const X: i32 = 0x2d;
    pub const C: i32 = 0x2e;
    pub const M: i32 = 0x32;
    pub const SPACE: i32 = 0x39;
    pub const F1: i32 = 0x3b;
    pub const F2: i32 = 0x3c;
    pub const F3: i32 = 0x3d;
    pub const F4: i32 = 0x3e;
    pub const F5: i32 = 0x3f;
    pub const F6: i32 = 0x40;
    pub const F7: i32 = 0x41;
    pub const F8: i32 = 0x42;
    pub const F9: i32 = 0x43;
    pub const NUMLOCK: i32 = 0x45;
    pub const F12: i32 = 0x58;
    pub const SHIFTED: i32 = 0x1000;
    pub const CTRLED: i32 = 0x4000;
}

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

/// hud_portrait_slot (game/new_hud.cpp) in the 64-bit build: the Character pointer, the state, the GameTimer (one
/// dword) and the species; 0x18 bytes (the glue header asserts the same).
#[repr(C)]
pub struct PortraitSlot {
    pub character: *mut core::ffi::c_void,
    pub state: i32,
    pub timer: i32,
    pub species: i32,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<PortraitSlot>() == 0x18);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::offset_of!(PortraitSlot, state) == 8 && core::mem::offset_of!(PortraitSlot, timer) == 0xc
    && core::mem::offset_of!(PortraitSlot, species) == 0x10);

/// The scaled size of a bitmap: int and float to double, one multiply and add in double, then cvttsd2si, as clang
/// compiles `(int)(b->w * scale + 0.5f)` under -ffp-eval-method=double.
#[inline(always)]
pub fn scaled_size(w: i32, scale: f32) -> i32 {
    cvtt(w as f64 * scale as f64 + 0.5)
}

/// hud_update_anim_time's step: `t += reported_frametime * 15.0f; if (t >= frames) t -= frames;` in double, rounded
/// to float at each store.
#[inline(always)]
pub fn anim_step(t: f32, frametime: f32, frames: i32) -> f32 {
    let mut t = (t as f64 + frametime as f64 * 15.0) as f32;
    if t as f64 >= frames as f64 {
        t = (t as f64 - frames as f64) as f32;
    }
    t
}

/// The pulsing alpha of hud_draw (button flag 8): `t = ((int)(interface_pulse_time * 1000.0f) % 1000) * 0.001f;
/// 255 - (int)(t * 204.0f)`; t is a float local.
#[inline(always)]
pub fn pulse_alpha(pulse: f32) -> i32 {
    let ms = cvtt(pulse as f64 * 1000.0).wrapping_rem(1000);
    let t = (ms as f64 * 0.001f32 as f64) as f32;
    255 - cvtt(t as f64 * 204.0)
}

/// The red-to-white fade of a hit portrait: (ubyte)(int)((250 - remaining) * 1.02f + 0.5f), then the clamp (a no-op
/// on a byte).
#[inline(always)]
pub fn hit_fade(remaining: i32) -> u8 {
    cvtt(250i32.wrapping_sub(remaining) as f64 * 1.02f32 as f64 + 0.5) as u8
}

/// (ubyte)(int)(v * 255.0f + 0.5f).
#[inline(always)]
pub fn chan255(v: f32) -> u8 {
    cvtt(v as f64 * 255.0 + 0.5) as u8
}

/// The camera-lock icon's alpha: (ubyte)(int)((1.0f - t * 0.002f) * 255.0f + 0.5f).
#[inline(always)]
pub fn blink_alpha(t: i32) -> u8 {
    cvtt((1.0 - t as f64 * 0.002f32 as f64) * 255.0 + 0.5) as u8
}

/// The length of a vector3 difference: each component rounded to float (the vector3 constructor), the squares summed
/// in double as (x*x + y*y) + z*z, sqrtsd, rounded to float (vector3::len, D12900; hud_interact_nearest's doors and
/// containers spell the same sum out).
#[inline(always)]
pub fn dist3(ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32) -> f32 {
    let dx = (ax as f64 - bx as f64) as f32 as f64;
    let dy = (ay as f64 - by as f64) as f32 as f64;
    let dz = (az as f64 - bz as f64) as f32 as f64;
    sqrt_f64(dx * dx + dy * dy + dz * dz) as f32
}

/// The hot button slot's top-left corner (slots 0-2 the first row, 3-5 the second).
#[inline(always)]
pub fn hot_button_pos(origin: [i32; 2], spacing: [i32; 2], slot: i32) -> (i32, i32) {
    if slot < 3 {
        (origin[0].wrapping_add(spacing[0].wrapping_mul(slot)), origin[1])
    } else {
        (origin[0].wrapping_add(spacing[0].wrapping_mul(slot - 3)), origin[1].wrapping_add(spacing[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_size_is_f64() {
        assert_eq!(scaled_size(100, 2.5), 250);
        assert_eq!(scaled_size(0, 1.6), 0);
    }
    #[test]
    fn anim_wraps() {
        assert_eq!(anim_step(0.0, 0.1, 10), 1.5);
        assert_eq!(anim_step(9.5, 0.1, 10), 1.0);
        assert_eq!(anim_step(0.0, 0.0, 0), 0.0);
    }
    #[test]
    fn pulse() {
        assert_eq!(pulse_alpha(1.0), 255);
        assert_eq!(pulse_alpha(1.5), 255 - 102);
    }
    #[test]
    fn colours() {
        assert_eq!(hit_fade(250), 0);
        assert_eq!(hit_fade(0), 255);
        assert_eq!(chan255(1.0), 255);
        assert_eq!(blink_alpha(0), 255);
        assert_eq!(blink_alpha(499), 1);
    }
    #[test]
    fn hot_pos() {
        assert_eq!(hot_button_pos([514, 400], [40, 40], 0), (514, 400));
        assert_eq!(hot_button_pos([514, 400], [40, 40], 4), (554, 440));
    }
    #[test]
    fn dist() {
        assert_eq!(dist3(3.0, 4.0, 0.0, 0.0, 0.0, 0.0), 5.0);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use crate::features::quicksave;
use crate::features::play_space::{placed, Place};
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};

type P = *mut c_void;

extern "C" {
    // The unit's data (game/new_hud.cpp).
    static mut hud_button_defs: [ButtonDef; HUD_NUM_BUTTONS];
    static mut hud_buttons: [ButtonState; HUD_NUM_BUTTONS];
    static hud_portrait_species: [i32; 16];
    static hud_flash_paused_names: [*const c_char; 2];
    static hud_hot_button_size: [[i32; 2]; 3];
    static hud_camera_mode_pos: [[i32; 2]; 3];
    static hud_camera_icon_width: [i32; 3];
    static hud_portrait_prefix: [c_char; 17];
    static hud_hp_bar_pos: [[i32; 2]; 3];
    static hud_bar_size: [[i32; 2]; 3];
    static hud_pause_name: [c_char; 10];
    static hud_pause_icon_pos: [[i32; 2]; 3];
    static hud_flash_paused_pos: [[i32; 2]; 3];
    static hud_hot_button_origin: [[i32; 2]; 3];
    static hud_hot_button_spacing: [[i32; 2]; 3];
    static mp_loading_panel_width: [i32; 3];
    static mp_loading_name_width: [i32; 3];
    static hud_death_popup_y: [i32; 3];
    static mut hud_hot_button_used: i32;
    static mut hud_pause_bm: i32;
    static mut hud_shown_camera_mode: i32;
    static mut hud_hover_button: i32;
    static mut hud_portrait_slots: [PortraitSlot; HUD_NUM_PORTRAITS];
    static mut hud_hot_button_timer: i32;
    static mut hud_flash_paused_bm: i32;
    static mut hud_death_timer: i32;
    static mut hud_camera_forced_timer: i32;
    static mut hud_drag_icon_x: i32;
    static mut hud_drag_icon_y: i32;
    static mut hud_drag_icon_w: i32;
    static mut hud_drag_icon_h: i32;
    static mut hud_drag_flags: u32;
    static mut hud_hot_button_hover: i32;
    static mut hud_pause_frames: i32;
    static mut hud_mouse_mode: i32;
    static mut hud_flash_paused_frames: i32;
    static mut hud_portrait_count: i32;
    static mut hud_selected_portrait: i32;
    static mut hud_flash_paused_anim_time: f32;
    static mut hud_pause_anim_time: f32;
    static mut hud_camera_mode_timer: i32;
    // Other units' data the unit reads or writes.
    static mut hud_target_mode: i32;
    static mut game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static player_input: [u32; 3];
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static localize_strings: [*mut c_char; 1000];
    static cur_level_index: i32;
    static mut world_hover_portrait_character: P;
    static mut world_pick_portrait_clicked: bool;
    static mut world_hover_object: P;
    static mut world_interact_kind: i32;
    static mut world_interact_object: P;
    static mut level_exit_trigger: *mut c_char;
    static level_exit_block_flags: u32;
    static mut game_frozen: bool;
    static combat_mode: bool;
    static reported_frametime: f32;
    static interface_pulse_time: f32;
    static exp_interact_range: f32;
    static mp_trade_state: i32;
    static skills_icon_bms: [[i32; 4]; 56];
    static spells_icon_bms: [[i32; 4]; 38];
    static ui_choice_popup_margin: [i32; 3];
    static ui_choice_popup_margin_y: [i32; 3];
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_string_mode: u32;
    static gr_rect_mode: u32;
    static mut ui_color_text: [u8; 4]; // Color
    static mut ui_color_text_box_bg: u8;
    static mut ui_color_dark_red: u8;
    static mut ui_color_dark_blue: u8;

    // The glue's planted-fault switch (0 none, 1 HUD_PLANT_STATE, 2 HUD_PLANT_DRAW; link-build --define).
    static rs_hud_plant: i32;
    // The glue's shims (modern/rust_hud.cpp).
    static hud_cb_ptr_level_exit_step_back_thunk: extern "C" fn(i32);
    static hud_cb_ptr_confirm_level_exit_cb: extern "C" fn(i32);
    static hud_cb_ptr_key_h_cb: extern "C" fn(i32);
    static hud_cb_ptr_confirm_quit_cb: extern "C" fn(i32);
    #[link_name = "rs_ui_core_ui_get_scale"] fn hud_cb_ui_get_scale() -> f32;
    #[link_name = "rs_ui_gadget_progress_update"] fn hud_cb_progress_update(flags: i32) -> bool;
    #[link_name = "rs_bitmaps_get_dimensions"] fn hud_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    fn hud_cb_bm_get_num_frames(bm: i32) -> i32;
    #[link_name = "rs_mem_time_gt_SetTimeout"] fn hud_cb_timer_set_timeout(t: *mut i32, ms: i32);
    #[link_name = "rs_mem_time_gt_invalidate"] fn hud_cb_timer_invalidate(t: *mut i32);
    #[link_name = "rs_ui_core_statscreen_refresh_anim"] fn hud_cb_statscreen_refresh_anim(c: P);
    #[link_name = "rs_side_screens_tutorial_frame"] fn hud_cb_tutorial_frame(key: i32) -> bool;
    #[link_name = "rs_side_screens_tutorial_draw"] fn hud_cb_tutorial_draw();
    #[link_name = "rs_ui_core_interface_get_screen"] fn hud_cb_interface_get_screen() -> i32;
    #[link_name = "rs_ui_core_interface_set_screen"] fn hud_cb_interface_set_screen(id: i32, arg: *mut c_void);
    #[link_name = "rs_ui_core_interface_input_ready"] fn hud_cb_interface_input_ready() -> bool;
    fn hud_cb_cur_character() -> P;
    fn hud_cb_cur_summon() -> P;
    fn hud_cb_char_flags(c: P) -> u32;
    fn hud_cb_obj_flags(c: P) -> u32;
    fn hud_cb_obj_type(c: P) -> i32;
    fn hud_cb_obj_handle(c: P) -> i32;
    fn hud_cb_obj_next(c: P) -> P;
    fn hud_cb_obj_pos(c: P) -> *mut f32;
    fn hud_cb_obj_list_head() -> P;
    fn hud_cb_char_species(c: P) -> i32;
    fn hud_cb_char_hp(c: P) -> f32;
    fn hud_cb_char_ap(c: P) -> i32;
    fn hud_cb_char_step_back();
    fn hud_cb_ai_is_mode(c: P, a: i32, b: i32) -> bool;
    fn hud_cb_ai_get_mode(c: P) -> i32;
    fn hud_cb_ai_is_combat_e_or_sneak_attack(c: P) -> bool;
    fn hud_cb_party_head() -> P;
    fn hud_cb_player_next(p: P) -> P;
    fn hud_cb_player_handle(p: P) -> i32;
    fn hud_cb_player_flags(p: P) -> u32;
    fn hud_cb_player_skill_points(p: P) -> i32;
    fn hud_cb_player_mp_owner(p: P) -> P;
    fn hud_cb_mp_local_player() -> P;
    fn hud_cb_mp_player_flags(mp: P) -> u32;
    fn hud_cb_mp_player_state(mp: P) -> i32;
    fn hud_cb_mp_player_id(mp: P) -> i32;
    fn hud_cb_mp_player_name(mp: P) -> *const c_char;
    fn hud_cb_mp_netgame_state() -> i32;
    fn hud_cb_mp_remove_player(mp: P, reason: i32);
    fn hud_cb_mp_respawn_and_notify(id: i32);
    fn hud_cb_mp_player_disconnected(reason: i32, quit: bool);
    fn hud_cb_hot_button_get(kind: *mut i32, id: *mut i32, member: i32, slot: i32) -> bool;
    fn hud_cb_hot_button_set(kind: i32, id: i32, member: i32, slot: i32);
    fn hud_cb_hot_button_clear(member: i32, slot: i32);
    #[link_name = "rs_skill_spell_skill_is_usable"] fn hud_cb_skill_is_usable(id: i32, c: P) -> bool;
    #[link_name = "rs_skill_spell_skill_is_available"] fn hud_cb_skill_is_available(id: i32, c: P) -> bool;
    #[link_name = "rs_skill_spell_character_can_cast_now"] fn hud_cb_character_can_cast_now(c: P) -> bool;
    #[link_name = "rs_skill_spell_spell_is_usable"] fn hud_cb_spell_is_usable(id: i32, c: P, b: bool) -> bool;
    #[link_name = "rs_skill_spell_character_use_skill"] fn hud_cb_character_use_skill(id: i32, target: P, c: P) -> bool;
    #[link_name = "rs_skill_spell_character_cast_spell"] fn hud_cb_character_cast_spell(id: i32, c: P);
    fn hud_cb_skill_name_slot(id: i32) -> *mut *mut c_char;
    fn hud_cb_spell_name_slot(id: i32) -> *mut *mut c_char;
    #[link_name = "rs_game_sound_game_play_sound"] fn hud_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[link_name = "rs_ui_core_point_in_rect"] fn hud_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn hud_cb_mouse_was_pressed(button: i32) -> bool;
    #[link_name = "rs_input_os_mouse_is_down"] fn hud_cb_mouse_is_down(button: i32) -> bool;
    #[link_name = "rs_ui_core_ui_tooltip_set"] fn hud_cb_ui_tooltip_set(x: i32, y: i32, w: i32, h: i32, text: *const c_char);
    #[link_name = "rs_ui_core_ui_message_box_is_active"] fn hud_cb_ui_message_box_is_active() -> bool;
    #[link_name = "rs_ui_core_ui_message_box_show"] fn hud_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: i32, y: i32, num_buttons: i32,
                                  buttons: *mut *mut c_char, callback: Option<extern "C" fn(i32)>, flags: i32);
    #[link_name = "rs_ui_core_ui_choice_popup_is_active"] fn hud_cb_ui_choice_popup_is_active() -> bool;
    #[link_name = "rs_ui_core_ui_choice_popup_frame"] fn hud_cb_ui_choice_popup_frame(key: i32) -> i32;
    #[link_name = "rs_ui_core_ui_choice_popup_show"] fn hud_cb_ui_choice_popup_show(title: *const c_char, x: i32, y: i32, n: i32, items: *mut *mut c_char, a: i32,
                                   b: i32, c: i32);
    #[link_name = "rs_ui_core_ui_choice_popup_draw"] fn hud_cb_ui_choice_popup_draw();
    fn hud_cb_party_cycle(dir: i32);
    fn hud_cb_party_toggle_hold();
    fn hud_cb_solo_confirm() -> bool;
    #[link_name = "rs_gameplay_combat_mode_set"] fn hud_cb_combat_mode_set(on: bool);
    #[link_name = "rs_level_load_game_is_paused"] fn hud_cb_game_is_paused() -> bool;
    #[link_name = "rs_level_load_game_pause"] fn hud_cb_game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn hud_cb_game_unpause();
    fn hud_cb_ai_service_request(t: i32);
    #[link_name = "rs_ls_core_level_script_find"] fn hud_cb_level_script_find(trigger: *const c_char) -> i32;
    #[link_name = "rs_ls_core_level_format_display_name"] fn hud_cb_level_format_display_name(out: *mut c_char, level: i32);
    #[link_name = "rs_ls_core_level_table_find_id"] fn hud_cb_level_table_find_id(level: i32) -> i32;
    #[link_name = "rs_ls_core_level_table_display_name"] fn hud_cb_level_table_display_name(i: i32) -> *const c_char;
    fn hud_cb_sprintf_s(out: *mut c_char, fmt: *const c_char, s: *const c_char) -> i32;
    fn hud_cb_sprintf_sis(out: *mut c_char, fmt: *const c_char, a: *const c_char, i: i32, b: *const c_char) -> i32;
    fn hud_cb_sprintf_s4i(out: *mut c_char, fmt: *const c_char, s: *const c_char, a: i32, b: i32, c: i32, d: i32) -> i32;
    fn hud_cb_stricmp(a: *const c_char, b: *const c_char) -> i32;
    #[link_name = "rs_ls_core_savegame_location_allowed"] fn hud_cb_savegame_location_allowed() -> i32;
    #[link_name = "rs_ui_screens_open_saveload_screen"] fn hud_cb_open_saveload_screen();
    fn hud_cb_savegame_read_info(name: *const c_char, level_file: *mut c_char, level_name: *mut c_char, a: *mut i32,
                                 b: *mut f32, desc: *mut c_char) -> bool;
    fn hud_cb_savegame_set_pending_load(name: *const c_char, n: i32);
    fn hud_cb_quicksave_count_files() -> i32;
    #[link_name = "rs_saveload_capture_thumbnail"] fn hud_cb_saveload_capture_thumbnail();
    fn hud_cb_conversation_save_state();
    fn hud_cb_savegame_write(name: *const c_char, n: i32, desc: *const c_char) -> bool;
    #[link_name = "rs_ui_core_hud_show_message"] fn hud_cb_hud_show_message(msg: *const c_char);
    fn hud_cb_camera_cycle_mode();
    fn hud_cb_camera_mode() -> i32;
    fn hud_cb_camera_prev_mode() -> i32;
    fn hud_cb_camera_high_view_suppressed() -> bool;
    fn hud_cb_num_lobjs() -> i32;
    fn hud_cb_lobj(i: i32) -> P;
    fn hud_cb_lobj_flags(l: P) -> u32;
    fn hud_cb_lobj_centre(l: P) -> *mut f32;
    fn hud_cb_lobj_pos(l: P) -> *mut f32;
    fn hud_cb_lobj_bbox_min(l: P) -> *mut f32;
    fn hud_cb_lobj_bbox_max(l: P) -> *mut f32;
    #[link_name = "rs_goals_doors_lobj_get_bbox"] fn hud_cb_lobj_get_bbox(i: i32, mins: *mut f32, maxs: *mut f32);
    fn hud_cb_lc_entry_count() -> i32;
    fn hud_cb_lc_object(i: i32) -> P;
    fn hud_cb_lc_flags(i: i32) -> u32;
    fn hud_cb_lc_gold(i: i32) -> i32;
    #[link_name = "rs_game_misc_gameseq_set_state"] fn hud_cb_gameseq_set_state(state: i32);
    #[link_name = "rs_ui_core_clear_frame_flag_5bd77c"] fn hud_cb_clear_frame_flag_5bd77c();
    #[link_name = "rs_ui_core_clear_frame_flag_5bd504"] fn hud_cb_clear_frame_flag_5bd504();
    #[link_name = "_Z14ui_gr_get_clipPiS_S_S_"] fn hud_cb_gr_get_clip(x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32);
    #[link_name = "_ZN2gr11ui_set_clipEiiii"] fn hud_cb_gr_set_clip(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "_Z18ui_gr_screen_widthv"] fn hud_cb_gr_screen_width() -> i32;
    #[link_name = "_Z19ui_gr_screen_heightv"] fn hud_cb_gr_screen_height() -> i32;
    #[link_name = "rs_gr2d_set_color"] fn hud_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    fn hud_cb_color_ctor(c: *mut u8, r: i32, g: i32, b: i32, a: i32);
    #[link_name = "rs_ui_core_ui_bitmap_scaled"] fn hud_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"] fn hud_cb_gr_bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
    #[link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf"] fn hud_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[link_name = "_Z12ui_gr_stringiiPKciN2gr4ModeE"] fn hud_cb_gr_string(x: i32, y: i32, s: *const c_char, font: i32, mode: u32);
    #[link_name = "rs_gr2d_get_string_size"] fn hud_cb_gr_get_string_size(w: *mut i32, h: *mut i32, s: *const c_char, len: i32, font: i32);
    #[link_name = "rs_gr2d_get_font_height"] fn hud_cb_gr_get_font_height(font: i32) -> i32;
    fn hud_cb_gr_string_truncate_ellipsis(out: *mut c_char, s: *const c_char, w: i32, font: i32);
    #[link_name = "rs_ui_core_ui_draw_panel_frame"] fn hud_cb_ui_draw_panel_frame(x: i32, y: i32, w: i32, h: i32);
    #[link_name = "rs_ui_core_color_pulse_scale"] fn hud_cb_color_pulse_scale(r: *mut f32, g: *mut f32, b: *mut f32, bias: f32);
    #[link_name = "rs_ui_core_ui_apply_pulse_rgb"] fn hud_cb_ui_apply_pulse_rgb(r: *mut f32, g: *mut f32, b: *mut f32, offset: f32);
}
#[inline(always)]
unsafe fn hud_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32 { crate::bitmaps::rs_bitmaps_load(name.cast(), path_id, unk) }
#[inline(always)]
unsafe fn hud_cb_timer_valid(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_valid(t.cast_const()) }
#[inline(always)]
unsafe fn hud_cb_timer_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_gt_elapsed(t.cast_const()) }
#[inline(always)]
unsafe fn hud_cb_timer_remaining(t: *mut i32) -> i32 { crate::mem_time::rs_mem_time_gt_GetRemainingTime(t.cast_const()) }
#[inline(always)]
unsafe fn hud_cb_living_from_handle(handle: i32) -> P { crate::objects::rs_living_from_handle(handle).cast() }
#[inline(always)]
unsafe fn hud_cb_player_from_handle(handle: i32) -> P { crate::player::rs_player_from_handle(handle).cast() }
#[inline(always)]
unsafe fn hud_cb_char_get_max_stat(c: P, i: i32) -> i32 { crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), i) }
#[inline(always)]
unsafe fn hud_cb_char_get_current_move(c: P) -> P { crate::char_motion::rs_char_motion_get_current_move(c.cast()).cast() }
#[inline(always)]
unsafe fn hud_cb_char_get_display_name(c: P, out: *mut c_char) { crate::char_records::game::rs_char_records_display_name(c.cast(), out) }
#[inline(always)]
unsafe fn hud_cb_item_is_in_view(o: P) -> bool { crate::objects::rs_item_obj_is_in_view(o.cast()) }
#[inline(always)]
unsafe fn hud_cb_character_is_locally_controlled(c: P) -> bool { crate::goals_doors::rs_goals_doors_character_is_locally_controlled(c.cast()) }
#[inline(always)]
unsafe fn hud_cb_party_select_member(p: P) { crate::gameplay::rs_gameplay_party_select_member(p.cast()) }
#[inline(always)]
unsafe fn hud_cb_game_change_level(level_file: *const c_char, level_name: *mut c_char) { crate::visibility_states::rs_visibility_states_game_change_level(level_file, level_name.cast()) }
#[inline(always)]
unsafe fn hud_cb_gr_cull_bounding_box(mins: *mut f32, maxs: *mut f32) -> bool { crate::gr3d::rs_gr3d_cull_bounding_box(mins.cast_const().cast(), maxs.cast_const().cast()) }
#[inline(always)]
unsafe fn hud_cb_door_in_use_range(c: P, l: P) -> bool { crate::goals_doors::rs_goals_doors_door_in_use_range(c.cast(), l.cast()) }
#[inline(always)]
unsafe fn hud_cb_gr_set_color_ptr(c: *mut c_void) { crate::gr2d::rs_gr2d_set_color_ptr(c.cast_const().cast()) }
#[inline(always)]
unsafe fn hud_cb_localize_string_or_invalid(p: *mut *mut c_char) -> *mut c_char { crate::localize::rs_localize_string_or_invalid(p.cast()).cast() }

// ---- Helpers --------------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn button(i: usize) -> *mut ButtonState {
    (addr_of_mut!(hud_buttons) as *mut ButtonState).add(i)
}
#[inline(always)]
unsafe fn button_at(i: i32) -> *mut ButtonState {
    (addr_of_mut!(hud_buttons) as *mut ButtonState).offset(i as isize)
}
#[inline(always)]
unsafe fn def(i: usize) -> *mut ButtonDef {
    (addr_of_mut!(hud_button_defs) as *mut ButtonDef).add(i)
}
#[inline(always)]
unsafe fn slot(i: i32) -> *mut PortraitSlot {
    (addr_of_mut!(hud_portrait_slots) as *mut PortraitSlot).offset(i as isize)
}
/// hud_member(): the selected portrait's species (the record before the array when nothing is selected, as the C++).
#[inline(always)]
unsafe fn member() -> i32 {
    (*slot(hud_selected_portrait)).species
}
#[inline(always)]
unsafe fn ri() -> isize {
    resolution_index as isize
}
#[inline(always)]
unsafe fn pair(t: *const [[i32; 2]; 3]) -> [i32; 2] {
    *(t as *const [i32; 2]).offset(ri())
}
#[inline(always)]
unsafe fn one(t: *const [i32; 3]) -> i32 {
    *(t as *const i32).offset(ri())
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    hud_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
}
#[inline(always)]
unsafe fn xstr(id: usize) -> *mut c_char {
    *(addr_of!(localize_strings) as *const *mut c_char).add(id)
}
#[inline(always)]
unsafe fn hot_pos(s: i32) -> (i32, i32) {
    hot_button_pos(pair(addr_of!(hud_hot_button_origin)), pair(addr_of!(hud_hot_button_spacing)), s)
}
#[inline(always)]
unsafe fn hot_size() -> [i32; 2] {
    pair(addr_of!(hud_hot_button_size))
}
#[inline(always)]
unsafe fn in_rect(x: i32, y: i32, w: i32, h: i32) -> bool {
    hud_cb_point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h)
}
#[inline(always)]
unsafe fn in_button(b: *const ButtonState) -> bool {
    in_rect((*b).x, (*b).y, (*b).w, (*b).h)
}
#[inline(always)]
unsafe fn suffix() -> *const c_char {
    *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize)
}
unsafe fn c_len(p: *const c_char) -> usize {
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
/// strcpy(dst, src) on raw bytes (no bound beyond the C's own).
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
unsafe fn c_has(p: *const c_char, ch: u8) -> bool {
    let mut k = 0;
    loop {
        let c = *p.add(k) as u8;
        if c == ch {
            return true;
        }
        if c == 0 {
            return false;
        }
        k += 1;
    }
}
const fn cs(s: &[u8]) -> *const c_char {
    s.as_ptr() as *const c_char
}
#[inline(always)]
unsafe fn vec_at(p: *const f32) -> (f32, f32, f32) {
    (*p, *p.add(1), *p.add(2))
}
// The drag state's bit fields (struct hud_drag_state: active bit 0, slot bits 1-3, is_skill bit 4, id bits 5-31).
#[inline(always)]
unsafe fn drag_active() -> bool {
    hud_drag_flags & 1 != 0
}
#[inline(always)]
unsafe fn drag_set_active(on: bool) {
    hud_drag_flags = (hud_drag_flags & !1) | on as u32;
}
#[inline(always)]
unsafe fn drag_slot() -> i32 {
    ((hud_drag_flags >> 1) & 7) as i32
}
#[inline(always)]
unsafe fn drag_is_skill() -> i32 {
    ((hud_drag_flags >> 4) & 1) as i32
}
#[inline(always)]
unsafe fn drag_id() -> i32 {
    (hud_drag_flags >> 5) as i32
}

// ---- The screen ------------------------------------------------------------------------------------------------------

/// 0x40cc10 hud_load_bitmaps.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = hud_cb_ui_get_scale();
    for i in 0..HUD_NUM_BUTTONS {
        let b = button(i);
        let d = def(i);
        let scaled;
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        hud_cb_progress_update(0);
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            scaled = !c_has(name, b'.');
            if scaled {
                let mut filename = [0 as c_char; 128];
                let f = filename.as_mut_ptr();
                c_cpy(f, name);
                c_cpy(f.add(c_len(f)), suffix());
                (*b).bitmap = hud_cb_bm_load(f, path_interface, -1);
            } else {
                (*b).bitmap = hud_cb_bm_load(name, path_interface, -1);
            }
        } else {
            scaled = false;
            (*b).bitmap = -1;
        }
        let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(ri());
        (*b).x = (*pos)[0];
        (*b).y = (*pos)[1];
        if (*b).bitmap >= 0 {
            hud_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            if scaled {
                (*b).w = scaled_size((*b).w, scale);
                (*b).h = scaled_size((*b).h, scale);
            }
        } else {
            (*b).w = 0;
            (*b).h = 0;
        }
        match i {
            0..=5 | 30 | 40 | 47 | 50 | 53 | 56 | 59 => (*b).flags |= 1,
            _ => {}
        }
    }

    hud_cb_progress_update(0);
    hud_pause_bm = hud_cb_bm_load(addr_of!(hud_pause_name) as *const c_char, path_interface, -1);
    hud_pause_frames = if hud_pause_bm >= 0 { hud_cb_bm_get_num_frames(hud_pause_bm) } else { 0 };
    hud_cb_progress_update(0);
    let fname = *(addr_of!(hud_flash_paused_names) as *const *const c_char).offset(ui_hires as isize);
    hud_flash_paused_bm = hud_cb_bm_load(fname, path_interface, -1);
    hud_flash_paused_frames = if hud_flash_paused_bm >= 0 { hud_cb_bm_get_num_frames(hud_flash_paused_bm) } else { 0 };

    hud_shown_camera_mode = -1;
    for i in 0..HUD_NUM_PORTRAITS as i32 {
        let s = slot(i);
        (*s).character = null_mut();
        (*s).state = 0;
        hud_cb_timer_invalidate(addr_of_mut!((*s).timer));
        (*s).species = -1;
    }
    hud_portrait_count = 0;
    hud_selected_portrait = -1;
    hud_pause_anim_time = 0.0;
    hud_cb_timer_invalidate(addr_of_mut!(hud_death_timer));
}

/// 0x40cef0 hud_init.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_init() {
    count(C_INIT);
    rs_hud_drag_icon_end();
    hud_cb_timer_invalidate(addr_of_mut!(hud_camera_mode_timer));
    hud_cb_timer_invalidate(addr_of_mut!(hud_camera_forced_timer));
    hud_mouse_mode = 0;
    drag_set_active(false);
    hud_hot_button_used = -1;
    hud_cb_timer_invalidate(addr_of_mut!(hud_hot_button_timer));
    hud_cb_statscreen_refresh_anim(null_mut());
}

/// hud_leave (folded into empty_function): empty.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_leave() {
    count(C_LEAVE);
}

/// 0x40cf40 hud_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_frame(key: i32) -> i32 {
    count(C_FRAME);
    let mut key = key;
    for i in 0..HUD_NUM_BUTTONS {
        (*button(i)).flags &= !2;
    }
    // FIXED_BUILD: K1 HotButtonHighlight (elapsed only; an invalid timer never elapses).
    if hud_cb_timer_elapsed(addr_of_mut!(hud_hot_button_timer)) {
        hud_cb_timer_invalidate(addr_of_mut!(hud_hot_button_timer));
        hud_hot_button_used = -1;
    }
    world_hover_portrait_character = null_mut();
    world_pick_portrait_clicked = false;
    rs_hud_update_portraits();
    rs_hud_update_anim_time();
    rs_hud_update_combat_buttons();

    if placed(tutorial_place(), || hud_cb_tutorial_frame(key)) {
        return key;
    }
    rs_hud_confirm_level_exit();
    let i = hud_cb_interface_get_screen();
    if i == 4 || i == 9 || i == 13 {
        return key;
    }

    if game_flags & 2 != 0 {
        if hud_cb_mp_netgame_state() != 5 {
            let local = hud_cb_mp_local_player();
            if local.is_null() || hud_cb_mp_player_flags(local) & 1 == 0 || key != key::F {
                return key;
            }
            let head = hud_cb_party_head();
            let mut p = hud_cb_player_next(head);
            let mut next = hud_cb_player_next(p);
            while p != head {
                let owner = hud_cb_player_mp_owner(p);
                if owner != hud_cb_mp_local_player() && hud_cb_mp_player_state(owner) == 4 {
                    hud_cb_mp_remove_player(owner, 2);
                }
                p = next;
                next = hud_cb_player_next(next);
            }
            return 0;
        }
        if mp_trade_state == 1 {
            return key;
        }
    }

    if hud_cb_ui_message_box_is_active() {
        return key;
    }

    match hud_mouse_mode {
        0 => key = rs_hud_handle_keys(key),
        1 => rs_hud_update_buttons(),
        2 => rs_hud_portraits_handle_click(),
        3 => rs_hud_hot_buttons_handle_click(),
        4 => rs_hud_hot_buttons_drag(),
        5 => key = rs_hud_death_timer_frame(key),
        6 => key = rs_hud_confirm_quit(key),
        _ => {}
    }

    if hud_target_mode == 0 {
        let n = match hud_hover_button {
            20 => 0,
            22 => 1,
            24 => 2,
            26 => 3,
            28 => 4,
            _ => -1,
        };
        if n >= 0 {
            world_hover_portrait_character = (*slot(n)).character;
        }
    }
    key
}

/// 0x40d160 hud_update_portraits.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_update_portraits() {
    count(C_UPDATE_PORTRAITS);
    let scale = hud_cb_ui_get_scale();
    hud_portrait_count = 0;
    let head = hud_cb_party_head();
    let mut p = hud_cb_player_next(head);
    while p != head {
        let c = hud_cb_living_from_handle(hud_cb_player_handle(p));
        if c.is_null() {
            p = hud_cb_player_next(p);
            continue;
        }
        if c == hud_cb_cur_character() {
            hud_selected_portrait = hud_portrait_count;
        }
        if hud_cb_char_flags(c) & 0x100 != 0 {
            if hud_cb_ai_is_mode(c, 6, -1) || hud_cb_obj_flags(c) & 1 == 0 {
                p = hud_cb_player_next(p);
                continue;
            }
        }

        let n = hud_portrait_count;
        if (*slot(n)).character != c {
            let b = button_at(HUD_BTN_PORTRAIT as i32 + n);
            let species = hud_cb_char_species(c);
            let mut i = 0;
            while i < 16 {
                if hud_portrait_species[i] == species {
                    break;
                }
                i += 1;
            }
            if i < 16 {
                let mut filename = [0 as c_char; 64];
                hud_cb_sprintf_sis(filename.as_mut_ptr(), cs(b"%s%02d-%s\0"), addr_of!(hud_portrait_prefix) as *const c_char,
                                   i as i32 + 1, suffix());
                (*b).bitmap = hud_cb_bm_load(filename.as_ptr(), path_interface, -1);
            } else {
                (*b).bitmap = -1;
            }
            if (*b).bitmap >= 0 {
                hud_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
                (*b).w = scaled_size((*b).w, scale);
                (*b).h = scaled_size((*b).h, scale);
            } else {
                (*b).w = 0;
                (*b).h = 0;
            }
            (*b).flags |= 1;
            (*slot(n)).character = c;
            let species = hud_cb_char_species(c);
            (*slot(n)).species = if (0..=3).contains(&species) { species } else { 4 };
        }

        (*button_at(HUD_BTN_PORT_HILITE as i32 + 2 * n)).flags &= !4;
        if c == hud_cb_cur_character() {
            (*button_at(HUD_BTN_PORT_SELECTED as i32 + n)).flags |= 2;
        } else {
            (*button_at(HUD_BTN_PORT_SELECTED as i32 + n)).flags &= !2;
        }

        if n < 4 && (game_flags & 1 != 0 || hud_cb_character_is_locally_controlled(c)) {
            if hud_cb_char_flags(c) & 0x100 == 0 && hud_cb_player_skill_points(p) > 0 {
                (*button_at(HUD_BTN_LEVELUP as i32 + n)).flags |= 2;
            } else {
                (*button_at(HUD_BTN_LEVELUP as i32 + n)).flags &= !2;
            }
        }

        let state = if hud_cb_char_hp(c) <= 0.0 {
            5
        } else if game_flags & 0x100 != 0 {
            0
        } else if hud_cb_char_flags(c) & 0x4000 != 0 {
            2
        } else if hud_cb_char_hp(c) as f64 / hud_cb_char_get_max_stat(c, 0) as f64 <= 0.2f32 as f64 {
            4
        } else if hud_cb_obj_flags(c) & 2 == 0 && hud_cb_ai_get_mode(c) == 3 && !hud_cb_ai_is_combat_e_or_sneak_attack(c) {
            3
        } else if hud_cb_player_flags(p) & 4 != 0 {
            1
        } else {
            0
        };
        rs_hud_portrait_set_state(n, state);
        hud_portrait_count += 1;
        p = hud_cb_player_next(p);
    }

    let mut i = hud_portrait_count;
    while i < HUD_NUM_PORTRAITS as i32 {
        (*button_at(HUD_BTN_PORTRAIT as i32 + i)).flags &= !1;
        (*button_at(HUD_BTN_PORT_HILITE as i32 + 2 * i)).flags |= 4;
        (*slot(i)).character = null_mut();
        i += 1;
    }
}

/// 0x40d4d0 hud_portrait_set_state.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_portrait_set_state(n: i32, state: i32) {
    count(C_PORTRAIT_SET_STATE);
    let s = slot(n);
    match state {
        2 => {
            hud_cb_timer_set_timeout(addr_of_mut!((*s).timer), 250);
            (*s).state = 2;
        }
        5 => (*s).state = 5,
        _ => {
            if (*s).state != 2 {
                (*s).state = state;
            }
        }
    }
    if (*s).state == 2 && (!hud_cb_timer_valid(addr_of_mut!((*s).timer)) || hud_cb_timer_elapsed(addr_of_mut!((*s).timer))) {
        (*s).state = 0;
    }
}

/// 0x40d540 hud_update_anim_time.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_update_anim_time() {
    count(C_UPDATE_ANIM_TIME);
    if hud_cb_game_is_paused() {
        hud_flash_paused_anim_time = anim_step(hud_flash_paused_anim_time, reported_frametime, hud_flash_paused_frames);
    } else {
        hud_pause_anim_time = anim_step(hud_pause_anim_time, reported_frametime, hud_pause_frames);
        hud_flash_paused_anim_time = 0.0;
    }
}

/// 0x40d5d0 hud_update_combat_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_update_combat_buttons() {
    count(C_UPDATE_COMBAT_BUTTONS);
    if combat_mode {
        (*button(HUD_BTN_COMBAT)).flags |= 1;
        (*button(HUD_BTN_COMBAT + 1)).flags &= !4;
        (*button(HUD_BTN_NONCOMBAT)).flags &= !1;
        (*button(HUD_BTN_NONCOMBAT + 1)).flags |= 4;
    } else {
        (*button(HUD_BTN_NONCOMBAT)).flags |= 1;
        (*button(HUD_BTN_NONCOMBAT + 1)).flags &= !4;
        (*button(HUD_BTN_COMBAT)).flags &= !1;
        (*button(HUD_BTN_COMBAT + 1)).flags |= 4;
    }
}

/// 0x40d640 hud_confirm_level_exit.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_confirm_level_exit() {
    count(C_CONFIRM_LEVEL_EXIT);
    let mut buttons: [*mut c_char; 2] = [null_mut(); 2];
    let mut text = [0 as c_char; 128];
    let mut name = [0 as c_char; 256];
    let t = text.as_mut_ptr();
    let nm = name.as_mut_ptr();

    if game_flags & 0x40000 != 0 || level_exit_trigger.is_null() || game_frozen {
        return;
    }
    if game_flags & 2 != 0 {
        let local = hud_cb_mp_local_player();
        if !local.is_null() && hud_cb_mp_player_flags(local) & 1 == 0 {
            return;
        }
    }
    if hud_cb_ui_message_box_is_active() {
        return;
    }

    if level_exit_block_flags & 2 != 0 {
        buttons[0] = xstr(213);
        hud_cb_ui_message_box_show(xstr(647), xstr(648), -1, -1, 1, buttons.as_mut_ptr(),
                                   Some(hud_cb_ptr_level_exit_step_back_thunk), 1);
        return;
    }
    if level_exit_block_flags & 1 != 0 {
        buttons[0] = xstr(213);
        hud_cb_ui_message_box_show(xstr(647), xstr(649), -1, -1, 1, buttons.as_mut_ptr(),
                                   Some(hud_cb_ptr_level_exit_step_back_thunk), 1);
        return;
    }

    let level = hud_cb_level_script_find(level_exit_trigger);
    let fmt_s = cs(b"%s\0");
    if cur_level_index == 4 {
        if level < 51 {
            hud_cb_level_format_display_name(nm, level);
            hud_cb_sprintf_s(t, xstr(650), nm);
        } else {
            hud_cb_sprintf_s(t, fmt_s, xstr(651)); // MODERN_BUILD
        }
    } else if game_flags & 2 != 0 {
        let endgame = hud_cb_level_table_find_id(level);
        if endgame == -1 {
            hud_cb_sprintf_s(t, fmt_s, xstr(652)); // MODERN_BUILD
        } else {
            let fmt = xstr(653);
            hud_cb_sprintf_s(t, fmt, hud_cb_level_table_display_name(endgame));
        }
    } else if (0..51).contains(&level) {
        hud_cb_level_format_display_name(nm, level);
        hud_cb_sprintf_s(t, xstr(653), nm);
    } else {
        hud_cb_sprintf_s(t, fmt_s, xstr(652)); // MODERN_BUILD
    }

    buttons[0] = xstr(654);
    buttons[1] = xstr(655);
    hud_cb_ui_message_box_show(xstr(656), t, -1, -1, 2, buttons.as_mut_ptr(), Some(hud_cb_ptr_confirm_level_exit_cb), 1);
}

/// 0x40d840 hud_level_exit_step_back_thunk.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_level_exit_step_back_thunk(_button: i32) {
    count(C_LEVEL_EXIT_STEP_BACK_THUNK);
    rs_hud_level_exit_step_back();
}

/// 0x40d850 hud_level_exit_step_back: the field writes and the member calls on cur_character are one shim (each
/// statement reloads cur_character, as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_hud_level_exit_step_back() {
    count(C_LEVEL_EXIT_STEP_BACK);
    level_exit_trigger = null_mut();
    hud_cb_char_step_back();
}

/// 0x40d910 hud_confirm_level_exit_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_confirm_level_exit_cb(button: i32) {
    count(C_CONFIRM_LEVEL_EXIT_CB);
    if button == 0 {
        game_frozen = true;
    } else {
        rs_hud_level_exit_step_back();
    }
}

/// The keys of rs_hud_handle_keys that the script editor uses as well: its buttons' (Ctrl+S, Ctrl+L, Q, C, Space), its windows' (Enter,
/// Esc, Tab), and the letters and digits of its text boxes; and F1 to F4, whose screens (help, options, save, load) would open undrawn behind
/// the editor. Not F5-F9 (the party), F12 (the camera) and Num Lock (pause), which work beside it.
fn is_editor_key(key: i32) -> bool {
    matches!(key & !(key::CTRLED | key::SHIFTED), key::K1..=key::K6 | key::Q | key::R | key::I | key::S | key::H | key::L | key::X | key::C | key::M
        | key::TAB | key::ENTER | key::ESC | key::SPACE | key::F1..=key::F4)
}

/// 0x40d930 hud_handle_keys.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_handle_keys(key: i32) -> i32 {
    count(C_HANDLE_KEYS);
    hud_hover_button = -1;
    hud_hot_button_hover = -1;
    if game_flags & 0x1000 != 0 {
        (*button(HUD_BTN_SOLO_ACTIVE)).flags |= 2;
    }
    if drag_active() {
        hud_mouse_mode = 4;
        return key;
    }

    if player_input[0] & 0x10 == 0 {
        for i in 0..HUD_NUM_BUTTONS {
            let d = def(i);
            let b = button(i);
            if cur_level_index == 4 && (*d).flags & 0x20 != 0 {
                continue;
            }
            if game_flags & 2 != 0 && (*d).flags & 0x10 != 0 {
                continue;
            }
            if (*b).flags & 4 != 0 {
                continue;
            }
            if (*d).flags & 3 == 0 {
                continue;
            }
            if in_button(b) {
                (*b).flags |= 2;
                hud_hover_button = i as i32;
                if (*d).flags & 1 != 0 && hud_cb_mouse_was_pressed(0) {
                    hud_mouse_mode = 1;
                    return key;
                }
                if (*d).flags & 2 != 0 && hud_cb_mouse_was_pressed(1) {
                    hud_mouse_mode = 2;
                    return key;
                }
                break;
            }
        }

        if in_button(button(HUD_BTN_HOTBAR)) {
            for s in 0..HUD_NUM_HOT {
                let mut kind = 0;
                let mut id = 0;
                if hud_cb_hot_button_get(&mut kind, &mut id, member(), s) {
                    let (x, y) = hot_pos(s);
                    let sz = hot_size();
                    if in_rect(x, y, sz[0], sz[1]) {
                        hud_hot_button_hover = s;
                        if hud_cb_mouse_was_pressed(0) {
                            hud_mouse_mode = 3;
                            return key;
                        }
                        break;
                    }
                }
            }
        }

        if hud_cb_interface_input_ready() {
            if hud_hot_button_hover >= 0 {
                rs_hud_draw_tooltips(hud_hot_button_hover, true);
            } else {
                if hud_hover_button >= 0 {
                    rs_hud_draw_tooltips(hud_hover_button, false);
                }
                let mut i = 0;
                while i < HUD_NUM_BUTTONS && hud_cb_interface_input_ready() {
                    let b = button(i);
                    if (*b).flags & 3 != 0 && in_button(b) {
                        rs_hud_draw_tooltips(i as i32, false);
                    }
                    i += 1;
                }
            }
        }
    }

    if hud_cb_mouse_was_pressed(2) {
        rs_hud_interact_nearest();
        sound(0x23);
        return key;
    }

    // EDITOR_FIX: (Ctrl+S) with the script editor open its keys, and what one types into its boxes, are not the game's too
    if (is_editor_key(key) || crate::editor_undo::is_key(key)) && crate::input_os::script_editor_takes_input() {
        return 0;
    }
    match key {
        k if (key::K1..=key::K6).contains(&k) => {
            if cur_level_index == 4 {
                return key;
            }
            let s = k - key::K1;
            let mut kind = 0;
            let mut id = 0;
            if !hud_cb_hot_button_get(&mut kind, &mut id, member(), s) {
                return 0;
            }
            if kind != 0 {
                if !hud_cb_skill_is_usable(id, null_mut()) {
                    return 0;
                }
                if !hud_cb_skill_is_available(id, null_mut()) {
                    return 0;
                }
            } else {
                if !hud_cb_character_can_cast_now(null_mut()) {
                    return 0;
                }
                if !hud_cb_spell_is_usable(id, null_mut(), false) {
                    return 0;
                }
            }
            rs_hud_use_hot_button(s);
            hud_hot_button_used = s;
            hud_cb_timer_set_timeout(addr_of_mut!(hud_hot_button_timer), 100);
            0
        }
        key::C => {
            if cur_level_index == 4 {
                return key;
            }
            rs_hud_key_spells();
            sound(0x27);
            0
        }
        key::H => {
            if cur_level_index == 4 {
                return key;
            }
            rs_hud_toggle_solo_mode();
            sound(0x2a);
            0
        }
        key::I => {
            rs_hud_key_inventory();
            sound(0x23);
            0
        }
        key::M => {
            rs_hud_key_automap();
            sound(0x27);
            0
        }
        key::Q => {
            if game_flags & 1 == 0 {
                return key;
            }
            rs_hud_key_journal();
            sound(0x23);
            0
        }
        key::R => {
            rs_hud_key_status();
            sound(0x23);
            0
        }
        key::S => {
            if cur_level_index == 4 {
                return key;
            }
            rs_hud_key_skills();
            sound(0x27);
            0
        }
        key::X => {
            rs_hud_interact_nearest();
            sound(0x23);
            key
        }
        key::TAB => {
            if cur_level_index == 4 {
                return key;
            }
            hud_cb_party_cycle(1);
            0
        }
        key::ENTER => {
            if game_flags & 1 == 0 || cur_level_index == 4 {
                return key;
            }
            rs_hud_toggle_combat_mode();
            sound(0x27);
            0
        }
        key::ESC => {
            if hud_target_mode != -1 {
                hud_target_mode = -1;
                return 0;
            }
            rs_hud_key_playmenu();
            sound(0x23);
            0
        }
        key::F1 => {
            rs_hud_key_help();
            0
        }
        key::SPACE | key::NUMLOCK => {
            rs_hud_key_pause();
            sound(0x26);
            0
        }
        key::F2 => {
            hud_cb_interface_set_screen(12, null_mut());
            0
        }
        key::F3 => {
            if game_flags & 1 == 0 {
                return key;
            }
            rs_hud_key_save();
            0
        }
        key::F4 => {
            if game_flags & 1 == 0 {
                return key;
            }
            hud_cb_open_saveload_screen();
            0
        }
        k if (key::F5..=key::F9).contains(&k) => {
            rs_hud_select_party_member(k - key::F5);
            0
        }
        key::F12 => {
            rs_hud_key_camera();
            0
        }
        k if k == key::L | key::CTRLED => {
            if game_flags & 1 == 0 {
                return key;
            }
            rs_hud_quickload();
            sound(0x23);
            0
        }
        k if k == key::S | key::CTRLED => {
            if game_flags & 1 == 0 {
                return key;
            }
            rs_hud_quicksave();
            sound(0x23);
            0
        }
        k if k == key::TAB | key::SHIFTED => {
            if cur_level_index == 4 {
                return key;
            }
            hud_cb_party_cycle(0);
            0
        }
        _ => key,
    }
}

/// 0x40e0d0 hud_key_save.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_save() {
    count(C_KEY_SAVE);
    let mut buttons: [*mut c_char; 1] = [xstr(231)];
    let mut save_mode = [0u8; 4];
    let mut text = [0 as c_char; 64];
    let mut name = [0 as c_char; 128];
    let t = text.as_mut_ptr();
    match hud_cb_savegame_location_allowed() {
        0 => {
            save_mode[0] = 1;
            hud_cb_interface_set_screen(8, save_mode.as_mut_ptr() as *mut c_void);
            return;
        }
        1 => c_cpy(t, xstr(657)),
        2 => {
            hud_cb_level_format_display_name(name.as_mut_ptr(), cur_level_index);
            if hud_cb_stricmp(name.as_ptr(), cs(b"unknown\0")) == 0 {
                hud_cb_sprintf_s(t, cs(b"%s\0"), xstr(658)); // MODERN_BUILD
            } else {
                hud_cb_sprintf_s(t, xstr(659), name.as_ptr());
            }
        }
        3 => c_cpy(t, xstr(660)),
        _ => c_cpy(t, xstr(661)),
    }
    hud_cb_ui_message_box_show(xstr(645), t, -1, -1, 1, buttons.as_mut_ptr(), None, 1);
}

/// 0x40e1f0 hud_select_party_member.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_select_party_member(n: i32) {
    count(C_SELECT_PARTY_MEMBER);
    if n < 0 || n >= hud_portrait_count {
        return;
    }
    let c = (*slot(n)).character;
    if hud_cb_char_flags(c) & 0x8a != 0 {
        return;
    }
    let p = hud_cb_player_from_handle(hud_cb_obj_handle(c));
    if p.is_null() {
        return;
    }
    if game_flags & 2 != 0 && hud_cb_player_mp_owner(p) != hud_cb_mp_local_player() {
        return;
    }
    hud_cb_party_select_member(p);
}

/// 0x40e250 hud_key_playmenu.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_playmenu() {
    count(C_KEY_PLAYMENU);
    hud_cb_interface_set_screen(9, null_mut());
}

/// 0x40e260 hud_key_help.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_help() {
    count(C_KEY_HELP);
    hud_cb_interface_set_screen(22, null_mut());
}

/// 0x40e270 hud_key_pause.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_pause() {
    count(C_KEY_PAUSE);
    let client = |_: ()| -> bool {
        if game_flags & 2 == 0 {
            return false;
        }
        let local = hud_cb_mp_local_player();
        !local.is_null() && hud_cb_mp_player_flags(local) & 1 == 0
    };
    if hud_cb_game_is_paused() {
        if client(()) {
            hud_cb_ai_service_request(1);
            return;
        }
        hud_cb_game_unpause();
    } else {
        if client(()) {
            hud_cb_ai_service_request(0);
            return;
        }
        hud_cb_game_pause(0, 1);
    }
}

/// 0x40e300 hud_toggle_solo_mode.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_toggle_solo_mode() {
    count(C_TOGGLE_SOLO_MODE);
    if hud_cb_solo_confirm() {
        let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)];
        let text = if game_flags & 0x1000 != 0 { xstr(663) } else { xstr(664) };
        hud_cb_ui_message_box_show(xstr(662), text, -1, -1, 2, buttons.as_mut_ptr(), Some(hud_cb_ptr_key_h_cb), 1);
    } else {
        hud_cb_party_toggle_hold();
    }
}

/// 0x40e380 hud_key_h_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_h_cb(button: i32) {
    count(C_KEY_H_CB);
    if button == 0 {
        hud_cb_party_toggle_hold();
    }
}

/// 0x40e390 hud_key_automap.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_automap() {
    count(C_KEY_AUTOMAP);
    if hud_cb_interface_get_screen() != 3 {
        hud_cb_interface_set_screen(3, null_mut());
    } else {
        hud_cb_interface_set_screen(0, null_mut());
    }
}

/// 0x40e3c0 hud_toggle_combat_mode.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_toggle_combat_mode() {
    count(C_TOGGLE_COMBAT_MODE);
    hud_cb_combat_mode_set(!combat_mode);
}

/// 0x40e3e0 hud_key_status.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_status() {
    count(C_KEY_STATUS);
    hud_cb_interface_set_screen(2, null_mut());
}

/// 0x40e3f0 hud_key_spells.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_spells() {
    count(C_KEY_SPELLS);
    if hud_cb_interface_get_screen() != 5 {
        hud_cb_interface_set_screen(5, null_mut());
    } else {
        hud_cb_interface_set_screen(0, null_mut());
    }
}

/// 0x40e420 hud_key_journal.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_journal() {
    count(C_KEY_JOURNAL);
    hud_cb_interface_set_screen(10, null_mut());
}

/// 0x40e430 hud_key_inventory: identify = false (the first byte of a 4-byte block; the rest zero here, the C++ leaves
/// it unwritten and interface_set_screen reads only the first byte).
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_inventory() {
    count(C_KEY_INVENTORY);
    let mut identify = [0u8; 4];
    hud_cb_interface_set_screen(1, identify.as_mut_ptr() as *mut c_void);
}

/// 0x40e450 hud_key_skills.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_skills() {
    count(C_KEY_SKILLS);
    if hud_cb_interface_get_screen() != 6 {
        hud_cb_interface_set_screen(6, null_mut());
    } else {
        hud_cb_interface_set_screen(0, null_mut());
    }
}

/// 0x40e480 hud_interact_nearest.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_interact_nearest() {
    count(C_INTERACT_NEAREST);
    let mut best_obj: P = null_mut();
    let mut best_obj_dist: f32 = 999999.0;
    let mut best_door: P = null_mut();
    let mut best_door_dist: f32 = 999999.0;
    let head = hud_cb_obj_list_head();
    let mut obj = hud_cb_obj_next(head);
    while obj != head {
        let next = hud_cb_obj_next(obj);
        if hud_cb_obj_flags(obj) & 2 == 0 {
            obj = next;
            continue;
        }
        let t = hud_cb_obj_type(obj);
        if t == 3 {
            if hud_cb_item_is_in_view(obj) {
                obj = next;
                continue;
            }
        } else if t != 11 {
            obj = next;
            continue;
        }
        let cur = hud_cb_cur_character();
        let (cx, cy, cz) = vec_at(hud_cb_obj_pos(cur));
        let (ox, oy, oz) = vec_at(hud_cb_obj_pos(obj));
        let d = dist3(cx, cy, cz, ox, oy, oz);
        let dy = (cy as f64 - oy as f64) as f32;
        if d <= 3.0 && d <= best_obj_dist && fabsf(dy) <= 3.0 {
            best_obj = obj;
            best_obj_dist = d;
        }
        obj = next;
    }

    if game_flags & 1 != 0 {
        let mut i = 0;
        while i < hud_cb_num_lobjs() {
            let l = hud_cb_lobj(i);
            if hud_cb_lobj_flags(l) & 0x100 != 0 {
                let mut mins = [0f32; 3];
                let mut maxs = [0f32; 3];
                hud_cb_lobj_get_bbox(i, mins.as_mut_ptr(), maxs.as_mut_ptr());
                let cur = hud_cb_cur_character();
                if !hud_cb_gr_cull_bounding_box(mins.as_mut_ptr(), maxs.as_mut_ptr()) && hud_cb_door_in_use_range(cur, l) {
                    let (lx, ly, lz) = vec_at(hud_cb_lobj_centre(l));
                    let (cx, cy, cz) = vec_at(hud_cb_obj_pos(hud_cb_cur_character()));
                    let dist = dist3(lx, ly, lz, cx, cy, cz);
                    if dist <= best_door_dist {
                        best_door_dist = dist;
                        best_door = l;
                    }
                }
            }
            i += 1;
        }
        let mut i = 0;
        while i < hud_cb_lc_entry_count() {
            let l = hud_cb_lc_object(i);
            if hud_cb_lobj_flags(l) & 0x80 != 0 {
                i += 1;
                continue;
            }
            if hud_cb_lc_flags(i) & 1 != 0 && hud_cb_lc_gold(i) <= 0 {
                i += 1;
                continue;
            }
            if !hud_cb_gr_cull_bounding_box(hud_cb_lobj_bbox_min(l), hud_cb_lobj_bbox_max(l)) {
                let (lx, ly, lz) = vec_at(hud_cb_lobj_pos(l));
                let (cx, cy, cz) = vec_at(hud_cb_obj_pos(hud_cb_cur_character()));
                let dist = dist3(lx, ly, lz, cx, cy, cz);
                // FIXED_BUILD: [Game] InteractRange.
                if dist <= exp_interact_range && dist <= best_door_dist {
                    best_door_dist = dist;
                    best_door = l;
                }
            }
            i += 1;
        }
    }

    if !best_obj.is_null() && (best_door.is_null() || best_obj_dist < best_door_dist) {
        world_hover_object = best_obj;
        world_interact_kind = (hud_cb_obj_type(best_obj) != 3) as i32 + 1;
    } else if !best_door.is_null() {
        world_interact_object = best_door;
        world_interact_kind = if hud_cb_lobj_flags(best_door) & 0x100 != 0 { 3 } else { 4 };
    }
}

/// 0x40e740 quickload.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_quickload() {
    count(C_QUICKLOAD);
    if crate::skirmish::battle::no_quick_load() { return; } // round 19: the battle mode
    let mut b: f32 = 0.0;
    let mut a: i32 = 0;
    let mut filename = [0 as c_char; 32];
    let mut level_file = [0 as c_char; 64];
    let mut level_name = [0 as c_char; 64];
    let mut description = [0 as c_char; 256];
    // round 20: the newest of several (features/quicksave.rs)
    let slots = quicksave::setting();
    if slots > 1 {
        for s in quicksave::load_order(slots) {
            let name = quicksave::file_name(s);
            if hud_cb_savegame_read_info(name.as_ptr(), level_file.as_mut_ptr(), level_name.as_mut_ptr(), &mut a, &mut b, description.as_mut_ptr()) {
                hud_cb_savegame_set_pending_load(name.as_ptr(), 0);
                hud_cb_game_change_level(level_file.as_ptr(), level_name.as_mut_ptr());
                return;
            }
        }
        return;
    }
    hud_cb_sprintf_s(filename.as_mut_ptr(), cs(b"quicksave%s\0"), cs(b".sav\0"));
    if hud_cb_savegame_read_info(filename.as_ptr(), level_file.as_mut_ptr(), level_name.as_mut_ptr(), &mut a, &mut b,
                                 description.as_mut_ptr()) {
        hud_cb_savegame_set_pending_load(filename.as_ptr(), 0);
        hud_cb_game_change_level(level_file.as_ptr(), level_name.as_mut_ptr());
    }
}

/// 0x40e7c0 quicksave. The file count (file_find_files, count the nodes, free them) is one shim.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_quicksave() {
    count(C_QUICKSAVE);
    let mut buttons: [*mut c_char; 1] = [xstr(213)];
    let mut filename = [0 as c_char; 32];
    let mut message = [0 as c_char; 64];
    let msg = message.as_mut_ptr();
    let text = match hud_cb_savegame_location_allowed() {
        1 => xstr(657),
        2 => xstr(666),
        3 => xstr(667),
        _ => null_mut(),
    };
    if !text.is_null() {
        hud_cb_ui_message_box_show(xstr(665), text, -1, -1, 1, buttons.as_mut_ptr(), None, 1);
        return;
    }

    // round 20: several quicksaves in turn (features/quicksave.rs). The original refuses with 32 files, also when it would only replace its own.
    let slots = quicksave::setting();
    let mut slot = Some(1);
    if slots > 1 || hud_cb_quicksave_count_files() >= quicksave::FULL {
        let (times, count) = quicksave::scan();
        slot = quicksave::to_write(&times, count, slots);
    }
    let Some(slot) = slot else {
        hud_cb_ui_message_box_show(xstr(665), xstr(668), -1, -1, 1, buttons.as_mut_ptr(), None, 1);
        return;
    };

    hud_cb_sprintf_s(filename.as_mut_ptr(), cs(b"%s\0"), quicksave::file_name(slot).as_ptr());
    hud_cb_saveload_capture_thumbnail();
    hud_cb_conversation_save_state();
    if hud_cb_savegame_write(filename.as_ptr(), 0, quicksave::description(slot).as_ptr()) {
        hud_cb_sprintf_s(msg, cs(b"%s\0"), xstr(669)); // MODERN_BUILD
        hud_cb_hud_show_message(msg);
        return;
    }
    hud_cb_sprintf_s(msg, cs(b"%s\0"), xstr(670)); // MODERN_BUILD
    if game_flags & 1 != 0 {
        hud_cb_game_pause(0, 0);
    }
    hud_cb_ui_message_box_show(xstr(665), msg, -1, -1, 1, buttons.as_mut_ptr(), None, 1);
}

/// 0x40e980 hud_key_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_key_camera() {
    count(C_KEY_CAMERA);
    hud_cb_camera_cycle_mode();
    if hud_cb_camera_mode() == 3 && !hud_cb_camera_high_view_suppressed() {
        hud_cb_timer_set_timeout(addr_of_mut!(hud_camera_forced_timer), 3000);
        sound(0x27);
    }
}

/// 0x40e9d0 hud_use_hot_button.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_use_hot_button(s: i32) {
    count(C_USE_HOT_BUTTON);
    if s < 0 || s >= HUD_NUM_HOT {
        return;
    }
    let mut kind = 0;
    let mut id = 0;
    if !hud_cb_hot_button_get(&mut kind, &mut id, member(), s) {
        hud_mouse_mode = 0;
        return;
    }
    if hud_cb_interface_get_screen() != 0 {
        hud_cb_interface_set_screen(0, null_mut());
    }
    hud_target_mode = -1;

    if kind != 0 {
        match id {
            SKILL_BANISH_SUMMON => {
                if hud_cb_character_use_skill(SKILL_BANISH_SUMMON, hud_cb_cur_summon(), null_mut()) {
                    sound(0x23);
                } else {
                    sound(0x24);
                }
            }
            SKILL_APPRAISE => {
                let mut identify = [0u8; 4];
                identify[0] = 1;
                hud_cb_interface_set_screen(1, identify.as_mut_ptr() as *mut c_void);
                sound(0x23);
            }
            SKILL_PICK_LOCK => {
                hud_target_mode = 2;
                sound(0x27);
            }
            _ => {
                if hud_cb_character_use_skill(id, null_mut(), null_mut()) {
                    sound(0x23);
                } else {
                    sound(0x24);
                }
            }
        }
        return;
    }
    hud_cb_character_cast_spell(id, null_mut());
    sound(0x23);
}

/// 0x40eb30 hud_draw_tooltips.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_tooltips(n: i32, hot_button: bool) {
    count(C_DRAW_TOOLTIPS);
    let mut text = [0 as c_char; 256];
    let mut name = [0 as c_char; 64];
    let t = text.as_mut_ptr();
    let (x, y, w, h);
    if hot_button {
        let mut kind = 0;
        let mut id = 0;
        if !hud_cb_hot_button_get(&mut kind, &mut id, member(), n) {
            return;
        }
        let (px, py) = hot_pos(n);
        let sz = hot_size();
        x = px;
        y = py;
        w = sz[0];
        h = sz[1];
        if kind != 0 {
            c_cpy(t, hud_cb_localize_string_or_invalid(hud_cb_skill_name_slot(id)));
        } else {
            c_cpy(t, hud_cb_localize_string_or_invalid(hud_cb_spell_name_slot(id)));
        }
    } else {
        match n {
            1..=5 => {
                let c = (*slot(n - 1)).character;
                if c.is_null() {
                    return;
                }
                hud_cb_char_get_display_name(c, name.as_mut_ptr());
                let hp = cvtt(hud_cb_char_hp(c) as f64);
                let max_hp = hud_cb_char_get_max_stat(c, 0);
                let ap = hud_cb_char_ap(c);
                let max_ap = hud_cb_char_get_max_stat(c, 1);
                hud_cb_sprintf_s4i(t, xstr(955), name.as_ptr(), hp, max_hp, ap, max_ap);
            }
            41..=43 => c_cpy(t, xstr(671)),
            44..=46 => c_cpy(t, xstr(672)),
            47..=49 => c_cpy(t, xstr(673)),
            50..=52 => c_cpy(t, xstr(674)),
            53..=55 => c_cpy(t, xstr(675)),
            56..=58 => c_cpy(t, xstr(676)),
            59..=61 => c_cpy(t, xstr(677)),
            _ => return,
        }
        let b = button_at(n);
        x = (*b).x;
        y = (*b).y;
        w = (*b).w;
        h = (*b).h;
    }
    hud_cb_ui_tooltip_set(x, y, w, h, t);
}

/// 0x40ee20 hud_update_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let btn = hud_hover_button + 1;
    if hud_hover_button >= 0 && hud_hover_button < HUD_NUM_BUTTONS as i32 {
        let b = button_at(btn);
        if in_button(b) {
            (*b).flags |= 2;
        }
        if hud_cb_mouse_is_down(0) {
            return;
        }
        if (*b).flags & 2 != 0 {
            rs_hud_button_action(btn);
        }
        if hud_mouse_mode != 1 {
            return;
        }
    }
    hud_mouse_mode = 0;
}

/// 0x40eeb0 hud_button_action.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_button_action(btn: i32) {
    count(C_BUTTON_ACTION);
    match btn {
        21 | 23 | 25 | 27 | 29 => {
            if hud_target_mode == 0 {
                world_pick_portrait_clicked = true;
                return;
            }
            rs_hud_select_party_member((btn - 21) / 2);
        }
        34 => {
            rs_hud_key_playmenu();
            sound(0x23);
        }
        36 => {
            rs_hud_key_automap();
            sound(0x27);
        }
        39 => {
            rs_hud_toggle_solo_mode();
            sound(0x2a);
        }
        32 => {
            rs_hud_key_pause();
            sound(0x26);
        }
        43 | 46 => {
            rs_hud_toggle_combat_mode();
            sound(0x27);
        }
        49 => {
            rs_hud_key_status();
            sound(0x23);
        }
        52 => {
            rs_hud_key_spells();
            sound(0x27);
        }
        55 => {
            rs_hud_key_journal();
            sound(0x23);
        }
        58 => {
            rs_hud_key_inventory();
            sound(0x23);
        }
        61 => {
            rs_hud_key_skills();
            sound(0x27);
        }
        _ => {}
    }
    hud_target_mode = -1;
}

/// 0x40f120 hud_portraits_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_portraits_handle_click() {
    count(C_PORTRAITS_HANDLE_CLICK);
    let btn = hud_hover_button + 1;
    if hud_hover_button >= 0 && hud_hover_button < HUD_NUM_BUTTONS as i32 {
        let b = button_at(btn);
        if in_button(b) {
            (*b).flags |= 2;
        }
        if hud_cb_mouse_is_down(1) {
            return;
        }
        if (*b).flags & 2 != 0 {
            rs_hud_portrait_action(btn);
        }
        if hud_mouse_mode != 2 {
            return;
        }
    }
    hud_mouse_mode = 0;
}

/// 0x40f1b0 hud_portrait_action.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_portrait_action(btn: i32) {
    count(C_PORTRAIT_ACTION);
    hud_target_mode = -1;
    match btn {
        21 | 23 | 25 | 27 | 29 => {
            rs_hud_select_party_member((btn - 21) / 2);
            rs_hud_key_status();
            sound(0x23);
        }
        _ => {}
    }
}

/// 0x40f230 hud_hot_buttons_handle_click.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_hot_buttons_handle_click() {
    count(C_HOT_BUTTONS_HANDLE_CLICK);
    let mut id = 0;
    let mut kind = 0;
    hud_hot_button_used = -1;
    if hud_cb_hot_button_get(&mut kind, &mut id, member(), hud_hot_button_hover) {
        let (x, y) = hot_pos(hud_hot_button_hover);
        let sz = hot_size();
        if in_rect(x, y, sz[0], sz[1]) {
            hud_hot_button_used = hud_hot_button_hover;
        }
        if hud_cb_mouse_is_down(0) {
            return;
        }
        if hud_hot_button_used >= 0 {
            rs_hud_use_hot_button(hud_hot_button_hover);
            hud_hot_button_used = -1;
        }
    }
    hud_mouse_mode = 0;
}

/// 0x40f340 hud_hot_buttons_drag.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_hot_buttons_drag() {
    count(C_HOT_BUTTONS_DRAG);
    let (mut id2, mut kind2, mut id1, mut kind1) = (0, 0, 0, 0);
    hud_hot_button_hover = -1;
    let inside = in_rect(hud_drag_icon_x, hud_drag_icon_y, hud_drag_icon_w, hud_drag_icon_h);
    drag_set_active(!inside);

    if in_button(button(HUD_BTN_HOTBAR)) {
        for s in 0..HUD_NUM_HOT {
            let (x, y) = hot_pos(s);
            let sz = hot_size();
            if in_rect(x, y, sz[0], sz[1]) {
                hud_hot_button_hover = s;
                break;
            }
        }
    }

    if hud_cb_mouse_is_down(0) {
        return;
    }

    if drag_active() {
        let src = if drag_slot() == 6 { -1 } else { drag_slot() };
        let dst = hud_hot_button_hover;
        let m = member();
        if hud_hot_button_hover >= 0 {
            if src >= 0 {
                let had_dst = hud_cb_hot_button_get(&mut kind1, &mut id1, m, hud_hot_button_hover);
                if hud_cb_hot_button_get(&mut kind2, &mut id2, m, src) {
                    hud_cb_hot_button_set(kind2, id2, m, dst);
                } else {
                    hud_cb_hot_button_clear(m, dst);
                }
                if had_dst {
                    hud_cb_hot_button_set(kind1, id1, m, src);
                } else {
                    hud_cb_hot_button_clear(m, src);
                }
            } else {
                hud_cb_hot_button_set(drag_is_skill(), drag_id(), m, hud_hot_button_hover);
            }
        } else if src >= 0 {
            hud_cb_hot_button_clear(m, src);
        }
    }
    rs_hud_drag_icon_end();
    hud_mouse_mode = 0;
}

/// 0x40f570 hud_death_timer_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_death_timer_frame(key: i32) -> i32 {
    count(C_DEATH_TIMER_FRAME);
    let cur = hud_cb_cur_character();
    if !cur.is_null() && hud_cb_char_get_current_move(cur).is_null() {
        if !hud_cb_timer_valid(addr_of_mut!(hud_death_timer)) {
            hud_cb_timer_set_timeout(addr_of_mut!(hud_death_timer), 3000);
        } else if hud_cb_timer_elapsed(addr_of_mut!(hud_death_timer)) && key != 0 {
            hud_cb_gameseq_set_state(1);
            return 0;
        }
    }
    key
}

/// 0x40f5d0 hud_confirm_quit.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_confirm_quit(key: i32) -> i32 {
    count(C_CONFIRM_QUIT);
    let mut buttons: [*mut c_char; 2] = [xstr(654), xstr(655)];
    if hud_cb_ui_choice_popup_is_active() {
        match placed(Place::Middle, || hud_cb_ui_choice_popup_frame(key)) {
            0 => hud_cb_mp_respawn_and_notify(hud_cb_mp_player_id(hud_cb_mp_local_player())),
            1 => {
                hud_cb_ui_message_box_show(xstr(681), xstr(682), -1, -1, 2, buttons.as_mut_ptr(),
                                           Some(hud_cb_ptr_confirm_quit_cb), 0);
                return key;
            }
            _ => {}
        }
    }
    key
}

/// 0x40f650 hud_confirm_quit_cb.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_confirm_quit_cb(button: i32) {
    count(C_CONFIRM_QUIT_CB);
    if button == 0 {
        let local = hud_cb_mp_local_player();
        if game_flags & 2 != 0 && !local.is_null() && hud_cb_mp_player_flags(local) & 1 != 0 {
            hud_cb_mp_player_disconnected(2, false);
        } else {
            hud_cb_mp_player_disconnected(0, false);
        }
        return;
    }
    rs_hud_death_popup();
}

/// 0x40f690 death_popup.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_death_popup() {
    count(C_DEATH_POPUP);
    let mut items: [*mut c_char; 2] = [xstr(678), xstr(679)];
    hud_cb_ui_choice_popup_show(xstr(680), -1, one(addr_of!(hud_death_popup_y)), 2, items.as_mut_ptr(), 11, 0, 0);
}

// ---- Drawing (trace-only in the check build) ---------------------------------------------------------------------------

/// Where the tutorial's box goes in play's space (play_space.rs).
unsafe fn tutorial_place() -> Place {
    if !crate::features::play_space::on() {
        return Place::Bottom;
    }
    let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
    let (mut offsets, mut lengths) = ([0i32; 20], [0i32; 20]);
    crate::side_screens::rs_side_screens_tutorial_layout(&mut x, &mut y, &mut w, &mut h, offsets.as_mut_ptr(), lengths.as_mut_ptr());
    Place::Above { y, h, hud: (*button(HUD_BTN_PORTRAIT_BKG)).y }
}

/// 0x40f6e0 hud_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw() {
    count(C_DRAW);
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    hud_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    hud_cb_gr_set_clip(0, 0, hud_cb_gr_screen_width(), hud_cb_gr_screen_height());

    for i in 0..HUD_NUM_BUTTONS {
        let d = def(i);
        let b = button(i);
        if game_flags & 2 != 0 && (*d).flags & 0x10 != 0 {
            continue;
        }
        if cur_level_index == 4 && (*d).flags & 0x20 != 0 {
            continue;
        }
        if i == HUD_BTN_PAUSE_HILITE {
            rs_hud_draw_animated_icons();
        }
        if (*b).flags & 3 == 0 {
            continue;
        }
        if (*d).flags & 4 != 0 {
            let mut c = rs_hud_portrait_get_color(i as i32 - HUD_BTN_PORTRAIT as i32);
            hud_cb_gr_set_color_ptr(addr_of_mut!(c) as *mut c_void);
        } else if (*d).flags & 8 != 0 {
            hud_cb_gr_set_color(255, 255, 255, pulse_alpha(interface_pulse_time));
        } else {
            hud_cb_gr_set_color(255, 255, 255, 255);
        }
        let px = (*b).x;
        hud_cb_ui_bitmap_scaled((*b).bitmap, px, (*b).y, gr_bitmap_wrap_mode);
    }

    placed(Place::Top, || {
        rs_hud_draw_camera_mode();
        rs_hud_draw_camera_forced_icon();
    });
    rs_hud_draw_health_bars();
    if game_flags & 2 != 0 {
        let local = hud_cb_mp_local_player();
        if !local.is_null() && hud_cb_mp_player_flags(local) & 0x8000_0000 == 0 {
            rs_hud_draw_hot_buttons();
        }
    } else if cur_level_index != 4 {
        rs_hud_draw_hot_buttons();
    }
    placed(Place::Middle, || {
        rs_hud_draw_game_over();
        rs_hud_mp_draw_loading_status();
    });
    placed(tutorial_place(), || hud_cb_tutorial_draw());
    hud_cb_gr_set_clip(cx, cy, cw, ch);
}

/// 0x40f880 hud_portrait_get_color: the Color's four bytes (r, g, b, a) as one dword (little endian).
#[no_mangle]
pub unsafe extern "C" fn rs_hud_portrait_get_color(n: i32) -> u32 {
    count(C_PORTRAIT_GET_COLOR);
    let mut c = [0u8; 4];
    hud_cb_color_ctor(c.as_mut_ptr(), 255, 255, 255, 255);
    if n < 0 || n >= hud_portrait_count {
        return u32::from_le_bytes(c);
    }
    let s = slot(n);
    match (*s).state {
        1 => c = [128, 128, 255, 255],
        2 => {
            let v = hit_fade(hud_cb_timer_remaining(addr_of_mut!((*s).timer)));
            c = [255, v, v, 255];
        }
        3 => {
            let (mut r, mut g, mut b) = (1.0f32, 1.0f32, 1.0f32);
            hud_cb_color_pulse_scale(&mut r, &mut g, &mut b, 0.25);
            c = [chan255(g), chan255(g), chan255(b), 255];
        }
        4 => {
            let (mut r, mut g, mut b) = (1.0f32, 1.0f32, 1.0f32);
            hud_cb_ui_apply_pulse_rgb(&mut r, &mut g, &mut b, 0.25);
            let p = hud_cb_player_from_handle(hud_cb_obj_handle((*s).character));
            if !p.is_null() && hud_cb_player_flags(p) & 4 != 0 {
                c[0] = cvtt(255.0 - r as f64 * 128.0 + 0.5) as u8;
                c[1] = cvtt(g as f64 * 128.0 + 0.5) as u8;
            } else {
                c[0] = 255;
                c[1] = chan255(g);
            }
            c[2] = chan255(b);
            c[3] = 255;
        }
        5 => c = [0x60, 0x60, 0x60, 255],
        _ => {}
    }
    u32::from_le_bytes(c)
}

/// 0x40fa90 hud_draw_camera_mode.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_camera_mode() {
    count(C_DRAW_CAMERA_MODE);
    let (mut w, mut h) = (0, 0);
    let mut text = [0 as c_char; 16];
    let t = text.as_mut_ptr();
    if game_flags & 0x20 != 0 {
        return;
    }
    let mut mode = hud_cb_camera_mode();
    if mode == 5 {
        mode = hud_cb_camera_prev_mode();
    }
    if mode != hud_shown_camera_mode {
        hud_shown_camera_mode = mode;
        hud_cb_timer_set_timeout(addr_of_mut!(hud_camera_mode_timer), 4000);
    } else if !hud_cb_timer_valid(addr_of_mut!(hud_camera_mode_timer)) {
        return;
    }

    let fmt_s = cs(b"%s\0");
    match mode {
        2 => hud_cb_sprintf_s(t, fmt_s, xstr(683)), // MODERN_BUILD
        0 => hud_cb_sprintf_s(t, fmt_s, xstr(684)),
        1 | 3 => hud_cb_sprintf_s(t, fmt_s, xstr(685)),
        _ => return,
    };

    hud_cb_gr_get_string_size(&mut w, &mut h, t, -1, -1);
    w = w.wrapping_add(one(addr_of!(hud_camera_icon_width)));
    let pos = pair(addr_of!(hud_camera_mode_pos));
    hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text_box_bg) as *mut c_void);
    hud_cb_gr_rect(pos[0], pos[1], w, h, gr_rect_mode, 1.0);
    hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void);
    hud_cb_gr_string(pos[0], pos[1], cs(b"\xb9\0"), -1, gr_string_mode);
    hud_cb_gr_string(pos[0].wrapping_add(one(addr_of!(hud_camera_icon_width))), pos[1], t, -1, gr_string_mode);
    if hud_cb_timer_elapsed(addr_of_mut!(hud_camera_mode_timer)) {
        hud_cb_timer_invalidate(addr_of_mut!(hud_camera_mode_timer));
    }
}

/// 0x40fc20 hud_draw_camera_forced_icon.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_camera_forced_icon() {
    count(C_DRAW_CAMERA_FORCED_ICON);
    let (mut w, mut h) = (0, 0);
    if !hud_cb_timer_valid(addr_of_mut!(hud_camera_forced_timer)) {
        return;
    }
    let icon = cs(b"\xba\0");
    hud_cb_gr_get_string_size(&mut w, &mut h, icon, -1, -1);
    let pos = pair(addr_of!(hud_camera_mode_pos));
    hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text_box_bg) as *mut c_void);
    hud_cb_gr_rect(pos[0].wrapping_sub(w), pos[1], w, h, gr_rect_mode, 1.0);
    let t = 3000i32.wrapping_sub(hud_cb_timer_remaining(addr_of_mut!(hud_camera_forced_timer))).wrapping_rem(500);
    let tc = ui_color_text;
    let mut c = [tc[0], tc[1], tc[2], blink_alpha(t)];
    hud_cb_gr_set_color_ptr(c.as_mut_ptr() as *mut c_void);
    hud_cb_gr_string(pos[0].wrapping_sub(w), pos[1], icon, -1, gr_string_mode);
    if hud_cb_timer_elapsed(addr_of_mut!(hud_camera_forced_timer)) {
        hud_cb_timer_invalidate(addr_of_mut!(hud_camera_forced_timer));
    }
}

/// 0x40fd40 hud_draw_health_bars.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_health_bars() {
    count(C_DRAW_HEALTH_BARS);
    let mut i = 0;
    while i < hud_portrait_count {
        let b = button_at(HUD_BTN_PORTRAIT_BKG as i32 + i);
        let c = (*slot(i)).character;
        let hp_pos = pair(addr_of!(hud_hp_bar_pos));
        let size = pair(addr_of!(hud_bar_size));

        let x = hp_pos[0].wrapping_add((*b).x);
        let y = hp_pos[1].wrapping_add((*b).y);
        let w = cvtt(size[0] as f64 * hud_cb_char_hp(c) as f64 / hud_cb_char_get_max_stat(c, 0) as f64 + 0.5);
        let h = size[1];
        if w > 0 {
            hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_dark_red) as *mut c_void);
            hud_cb_gr_rect(x, y, w, h, gr_rect_mode, 1.0);
        }

        let size = pair(addr_of!(hud_bar_size));
        let hp_pos = pair(addr_of!(hud_hp_bar_pos));
        let x = hp_pos[0].wrapping_add((*b).x);
        let y = size[1].wrapping_add(hp_pos[1]).wrapping_add((*b).y);
        let w = cvtt(size[0] as f32 as f64 * hud_cb_char_ap(c) as f64 / hud_cb_char_get_max_stat(c, 1) as f64 + 0.5);
        let h = size[1];
        if w > 0 {
            hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_dark_blue) as *mut c_void);
            hud_cb_gr_rect(x, y, w, h, gr_rect_mode, 1.0);
        }
        i += 1;
    }
}

/// 0x40fed0 hud_draw_animated_icons.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_animated_icons() {
    count(C_DRAW_ANIMATED_ICONS);
    let (mut h, mut w) = (0, 0);
    hud_cb_gr_set_color(255, 255, 255, 255);
    if hud_pause_bm >= 0 {
        let bm = hud_pause_bm.wrapping_add(cvtt(hud_pause_anim_time as f64)).wrapping_add(1);
        let ip = pair(addr_of!(hud_pause_icon_pos));
        let x = ip[0].wrapping_add((*button(HUD_BTN_PAUSE)).x);
        let y = ip[1].wrapping_add((*button(HUD_BTN_PAUSE)).y);
        let scale: f32 = match resolution_index {
            0 => 1.0,
            1 => 1.25,
            2 => 1.6,
            _ => 1.0,
        };
        hud_cb_bm_get_dimensions(bm, &mut w, &mut h);
        hud_cb_gr_bitmap_stretched(bm, x, y, scaled_size(w, scale), scaled_size(h, scale), 0, 0, w, h, gr_bitmap_wrap_mode);
    }
    if hud_flash_paused_bm >= 0 && hud_cb_game_is_paused() {
        let fp = pair(addr_of!(hud_flash_paused_pos));
        hud_cb_ui_bitmap_scaled(hud_flash_paused_bm.wrapping_add(cvtt(hud_flash_paused_anim_time as f64)).wrapping_add(1),
                                fp[0].wrapping_add((*button(HUD_BTN_PAUSE)).x), fp[1].wrapping_add((*button(HUD_BTN_PAUSE)).y),
                                gr_bitmap_wrap_mode);
    }
}

#[inline(always)]
unsafe fn skill_icon(id: i32, frame: i32) -> i32 {
    *(addr_of!(skills_icon_bms) as *const i32).offset(id as isize * 4 + frame as isize)
}
#[inline(always)]
unsafe fn spell_icon(id: i32, frame: i32) -> i32 {
    *(addr_of!(spells_icon_bms) as *const i32).offset(id as isize * 4 + frame as isize)
}

/// 0x410020 hud_draw_hot_buttons.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_hot_buttons() {
    count(C_DRAW_HOT_BUTTONS);
    if hud_selected_portrait < 0 {
        return;
    }
    hud_cb_gr_set_color(255, 255, 255, 255);
    for s in 0..HUD_NUM_HOT {
        let mut id = 0;
        let mut kind = 0;
        if !hud_cb_hot_button_get(&mut kind, &mut id, member(), s) {
            continue;
        }
        let (x, y) = hot_pos(s);
        let bm;
        if kind != 0 {
            let frame = if hud_cb_skill_is_usable(id, null_mut()) && hud_cb_skill_is_available(id, null_mut()) {
                if s == hud_hot_button_used {
                    2
                } else if s == hud_hot_button_hover {
                    (hud_mouse_mode != 3) as i32
                } else {
                    0
                }
            } else {
                3
            };
            bm = skill_icon(id, frame);
        } else {
            let frame = if hud_cb_character_can_cast_now(null_mut()) && hud_cb_spell_is_usable(id, null_mut(), false) {
                if s == hud_hot_button_used {
                    2
                } else {
                    (s == hud_hot_button_hover) as i32
                }
            } else {
                3
            };
            bm = spell_icon(id, frame);
        }
        hud_cb_ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode);
    }
}

/// 0x4101e0 draw_game_over.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_draw_game_over() {
    count(C_DRAW_GAME_OVER);
    let (mut w, mut h) = (0, 0);
    let mut text = [0 as c_char; 256];
    let t = text.as_mut_ptr();
    if !hud_cb_timer_valid(addr_of_mut!(hud_death_timer)) || !hud_cb_timer_elapsed(addr_of_mut!(hud_death_timer)) {
        return;
    }
    let screen_w = hud_cb_gr_screen_width();
    let screen_h = hud_cb_gr_screen_height();
    if game_flags & 1 == 0 {
        return;
    }
    hud_cb_sprintf_s(t, cs(b"%s\0"), xstr(686)); // MODERN_BUILD
    hud_cb_gr_get_string_size(&mut w, &mut h, t, -1, -1);
    hud_cb_gr_set_color(255, 255, 255, 255);
    hud_cb_gr_string(screen_w.wrapping_sub(w) / 2, screen_h / 3, t, -1, gr_string_mode);
}

/// 0x4102a0 mp_draw_loading_status.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_mp_draw_loading_status() {
    count(C_MP_DRAW_LOADING_STATUS);
    let (mut w, mut h);
    let mut name = [0 as c_char; 32];
    if game_flags & 1 != 0 {
        return;
    }
    if hud_cb_mp_local_player().is_null() {
        return;
    }
    let font_h = hud_cb_gr_get_font_height(-1);
    if hud_cb_mp_netgame_state() < 5 && hud_cb_mp_player_state(hud_cb_mp_local_player()) > 4 {
        let local = hud_cb_mp_local_player();
        let head = hud_cb_party_head();
        let mut cnt = 0i32;
        let mut p = hud_cb_player_next(head);
        while p != head {
            cnt += 1;
            p = hud_cb_player_next(p);
        }
        let margin_y = one(addr_of!(ui_choice_popup_margin_y));
        w = one(addr_of!(mp_loading_panel_width));
        h = cnt.wrapping_mul(font_h).wrapping_add(2i32.wrapping_mul(margin_y));
        if game_flags & 2 != 0 && !local.is_null() && hud_cb_mp_player_flags(local) & 1 != 0 {
            h = h.wrapping_add(font_h).wrapping_add(5);
        }
        let x = hud_cb_gr_screen_width().wrapping_sub(w) / 2;
        let mut y = hud_cb_gr_screen_height().wrapping_sub(h) / 3;
        hud_cb_ui_draw_panel_frame(x, y, w, h);
        y = y.wrapping_add(one(addr_of!(ui_choice_popup_margin_y)));
        hud_cb_gr_set_color_ptr(addr_of_mut!(ui_color_text) as *mut c_void);

        let mut p = hud_cb_player_next(head);
        while p != head {
            let owner = hud_cb_player_mp_owner(p);
            hud_cb_gr_string_truncate_ellipsis(name.as_mut_ptr(), hud_cb_mp_player_name(owner),
                                               one(addr_of!(mp_loading_name_width)), -1);
            hud_cb_gr_string(x.wrapping_add(one(addr_of!(ui_choice_popup_margin))), y, name.as_ptr(), -1, gr_string_mode);
            let status = match hud_cb_mp_player_state(hud_cb_player_mp_owner(p)) {
                6 => xstr(687),
                7 | 8 => xstr(688),
                9 => xstr(689),
                _ => xstr(690),
            };
            hud_cb_gr_get_string_size(&mut w, &mut h, status, -1, -1);
            hud_cb_gr_string(x.wrapping_add(one(addr_of!(mp_loading_panel_width)))
                                 .wrapping_sub(one(addr_of!(ui_choice_popup_margin))).wrapping_sub(w),
                             y, status, -1, gr_string_mode);
            y = y.wrapping_add(font_h);
            p = hud_cb_player_next(p);
        }

        let local = hud_cb_mp_local_player();
        if game_flags & 2 != 0 && !local.is_null() && hud_cb_mp_player_flags(local) & 1 != 0 {
            let s = xstr(691);
            hud_cb_gr_get_string_size(&mut w, &mut h, s, -1, -1);
            y = y.wrapping_add(5);
            hud_cb_gr_string(one(addr_of!(mp_loading_panel_width)).wrapping_sub(w) / 2 + x, y, s, -1, gr_string_mode);
        }
    }
    if hud_mouse_mode == 6 {
        hud_cb_ui_choice_popup_draw();
    }
}

/// 0x410510 hud_get_panel_height.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_get_panel_height() -> i32 {
    count(C_GET_PANEL_HEIGHT);
    (*button(HUD_BTN_PORTRAIT_BKG)).h
}

/// 0x410520 hud_mouse_in_panel.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_mouse_in_panel(x: i32, y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    for i in 0..HUD_NUM_BUTTONS {
        let b = button(i);
        if (*b).flags & 3 != 0 && hud_cb_point_in_rect(x, y, (*b).x, (*b).y, (*b).w, (*b).h) {
            return true;
        }
    }
    false
}

/// 0x410570 hud_drag_icon_begin: every field of the drag word is written (active 1, slot 6, is_skill, the 27-bit id).
#[no_mangle]
pub unsafe extern "C" fn rs_hud_drag_icon_begin(x: i32, y: i32, w: i32, h: i32, kind: i32, id: i32) {
    count(C_DRAG_ICON_BEGIN);
    hud_drag_icon_x = x;
    hud_drag_icon_y = y;
    hud_drag_icon_w = w;
    hud_drag_icon_h = h;
    hud_drag_flags = 1 | (6 << 1) | (((kind != 0) as u32) << 4) | ((id as u32) << 5);
}

/// 0x4105d0 hud_drag_icon_end.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_drag_icon_end() {
    count(C_DRAG_ICON_END);
    drag_set_active(false);
}

/// 0x4105e0 hud_drag_icon_draw.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_drag_icon_draw() {
    count(C_DRAG_ICON_DRAW);
    if !drag_active() {
        return;
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    hud_cb_gr_get_clip(&mut cx, &mut cy, &mut cw, &mut ch);
    hud_cb_gr_set_clip(0, 0, hud_cb_gr_screen_width(), hud_cb_gr_screen_height());
    let sz = hot_size();
    let x = game_mouse_x.wrapping_sub(sz[0] / 2);
    let y = game_mouse_y.wrapping_sub(sz[1] / 2);
    let bm = if drag_is_skill() != 0 { skill_icon(drag_id(), 0) } else { spell_icon(drag_id(), 0) };
    hud_cb_gr_set_color(255, 255, 255, 128);
    hud_cb_ui_bitmap_scaled(bm, x, y, gr_bitmap_wrap_mode);
    hud_cb_gr_set_clip(cx, cy, cw, ch);
}

/// 0x4106d0 hud_mode_set_5.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_mode_set_5() {
    count(C_MODE_SET_5);
    hud_mouse_mode = 5;
}

/// 0x4106e0 hud_party_dead.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_party_dead() {
    count(C_PARTY_DEAD);
    let screen = hud_cb_interface_get_screen();
    if screen != 0 && screen != 9 {
        hud_cb_interface_set_screen(0, null_mut());
    }
    if hud_mouse_mode == 6 {
        return;
    }
    hud_mouse_mode = 6;
    hud_target_mode = -1;
    rs_hud_drag_icon_end();
    drag_set_active(false);
    rs_hud_death_popup();
}

/// 0x410730 hud_dead_clear_popups.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_dead_clear_popups() {
    count(C_DEAD_CLEAR_POPUPS);
    if hud_mouse_mode == 6 {
        hud_cb_clear_frame_flag_5bd77c();
        hud_cb_clear_frame_flag_5bd504();
    }
}

/// 0x410750 hud_mode_reset.
#[no_mangle]
pub unsafe extern "C" fn rs_hud_mode_reset() {
    count(C_MODE_RESET);
    hud_mouse_mode = 0;
}

} // mod game
