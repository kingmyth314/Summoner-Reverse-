//! Round 9 of the parallel Rust port, module options (2026-12-17; src/rust/notes/options.md): the options screen
//! (screen 12: game/new_options.cpp, Sum.exe 0x41ee90-0x4205ae) in Rust. Not original code.
//!
//! All 35 addressed functions and the folded options_mouse_in_panel (36). The dynamic initialiser pair of options_edit
//! (0x41ee90 / 0x41eea0, the inline SummonerOptions constructor) stays C++ (a static initialiser).
//!
//! The data stays C++'s: the button table, the nine .rdata layout tables (extern declarations under RUST_OPTIONS), the
//! .bss (options_mouse_mode, options_flags, options_edit, options_pressed_button, options_buttons) and the other units'
//! Summoner_options, gr_antialias_enabled, resolution_index ... are read and written here by their plain names. Only
//! the unit's own records (the button definition and state) and SummonerOptions (no pointers: the same 0x40 bytes in
//! both builds) are mirrored, each with size and offset asserts here and in options_rust.h. pxo_cfg_flags (a field of
//! the multiplayer config) is reached through a glue shim. Every call into other C++ goes through the glue's extern "C"
//! shims options_cb_* (modern/rust_options.cpp); in the check build the glue's world shims only record (dry mode).
//! Exports: rs_options_<name>.
//!
//! Float semantics (-ffp-eval-method=double): float expressions evaluate in f64 and round to f32 at stores, arguments,
//! casts and returns; a float literal is the f32 value widened (0.05f, 0.1f, 0.7f, 2.2f). Every float to int conversion
//! is cvttsd2si (glue::cvtt). Bool fields are read as bytes (`!= 0`), written as 0 / 1.
//!
//! Index notes (the C++'s unbounded indexes, kept as raw pointer arithmetic, no checked index and no panic): every
//! layout table and button position [resolution_index], the bitmap suffix [ui_hires], and options_button_defs
//! [options_pressed_button] in options_update_buttons, read before the range test (pressed -1 reads the record before
//! the table, as the original).

use crate::glue::cvtt;

pub const C_LOAD_BITMAPS: usize = 0;
pub const C_INIT: usize = 1;
pub const C_SET_SFX_VOLUME: usize = 2;
pub const C_SET_MUSIC_VOLUME: usize = 3;
pub const C_SET_CAMERA_SPEED: usize = 4;
pub const C_APPLY_GAMMA: usize = 5;
pub const C_SET_EAX: usize = 6;
pub const C_SET_SOLO_CONFIRM: usize = 7;
pub const C_SET_INVERT_CAMERA: usize = 8;
pub const C_SET_DIALOGUE_CAMERA: usize = 9;
pub const C_SET_CFG_3C: usize = 10;
pub const C_SET_COMBAT_FLAG: usize = 11;
pub const C_SET_PARTY_MODEL_DETAIL: usize = 12;
pub const C_SET_MODEL_DETAIL: usize = 13;
pub const C_SET_TEXTURE_QUALITY: usize = 14;
pub const C_SET_LIGHTMAPS_OFF: usize = 15;
pub const C_SET_CFG_21: usize = 16;
pub const C_SET_DETAIL_24: usize = 17;
pub const C_SET_FOG_QUALITY: usize = 18;
pub const C_SET_ANTIALIAS: usize = 19;
pub const C_SET_CFG_34: usize = 20;
pub const C_LEAVE: usize = 21;
pub const C_MOUSE_IN_PANEL: usize = 22;
pub const C_APPLY_AND_SAVE: usize = 23;
pub const C_RESTORE_VOLUMES: usize = 24;
pub const C_FRAME: usize = 25;
pub const C_HANDLE_CLICK: usize = 26;
pub const C_CLOSE: usize = 27;
pub const C_UPDATE_BUTTONS: usize = 28;
pub const C_BUTTON_ACTION: usize = 29;
pub const C_DRAG_SLIDERS: usize = 30;
pub const C_DRAW: usize = 31;
pub const C_DRAW_SFX_SLIDER: usize = 32;
pub const C_DRAW_MUSIC_SLIDER: usize = 33;
pub const C_DRAW_CAMERA_SPEED_SLIDER: usize = 34;
pub const C_DRAW_GAMMA_SLIDER: usize = 35;
pub const C_COUNT: usize = 36;
rs_counters!(rs_options_counters, OptionsCounters, C_COUNT);

pub const OPTIONS_NUM_BUTTONS: usize = 75;
pub const KEY_ESC: i32 = 0x01;

/// ui_button_def (summoner/interface/interface.h): 0x40 bytes.
#[repr(C)]
pub struct ButtonDef {
    pub name: [core::ffi::c_char; 0x24],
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

/// SummonerOptions (summoner/summoner.h): the 0x40-byte options block. The bools are bytes here.
#[repr(C)]
pub struct Options {
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub eax: u8,
    pub invert_camera: u8,
    pub unk_0a: u8,
    pub unk_0b: u8,
    pub combat_flag: u8,
    pub solo_confirm: u8,
    pub dialogue_camera: i32,
    pub detail_14: i32,
    pub detail_18: i32,
    pub texture_quality: i32,
    pub lightmaps_off: u8,
    pub cfg_21: u8,
    pub detail_24: i32,
    pub fog_quality: i32,
    pub antialias: u8,
    pub gamma_correction: f32,
    pub cfg_34: u8,
    pub camera_speed: f32,
    pub cfg_3c: u8,
}
const _: () = assert!(core::mem::size_of::<Options>() == 0x40);
const _: () = assert!(
    core::mem::offset_of!(Options, eax) == 8
        && core::mem::offset_of!(Options, solo_confirm) == 0x0d
        && core::mem::offset_of!(Options, dialogue_camera) == 0x10
        && core::mem::offset_of!(Options, texture_quality) == 0x1c
        && core::mem::offset_of!(Options, lightmaps_off) == 0x20
        && core::mem::offset_of!(Options, cfg_21) == 0x21
        && core::mem::offset_of!(Options, detail_24) == 0x24
        && core::mem::offset_of!(Options, fog_quality) == 0x28
        && core::mem::offset_of!(Options, antialias) == 0x2c
        && core::mem::offset_of!(Options, gamma_correction) == 0x30
        && core::mem::offset_of!(Options, cfg_34) == 0x34
        && core::mem::offset_of!(Options, camera_speed) == 0x38
        && core::mem::offset_of!(Options, cfg_3c) == 0x3c
);

// ---- The float forms (pure; cargo test checks them) -------------------------------------------------------------------

/// A float widened (the 64-bit build evaluates float expressions in double).
#[inline(always)]
pub fn w(x: f32) -> f64 {
    x as f64
}

/// The knob position of the volume sliders: pos + (int)(size * volume + 0.5f) - knob_w / 2.
#[inline(always)]
pub fn knob_x_volume(pos: i32, size: i32, volume: f32, knob_w: i32) -> i32 {
    pos.wrapping_add(cvtt(size as f64 * w(volume) + 0.5)).wrapping_sub(knob_w / 2)
}

/// The camera speed knob: pos + (int)(size * (speed - 1.0f) + 0.5f) - knob_w / 2 (speed - 1 in double).
#[inline(always)]
pub fn knob_x_camera(pos: i32, size: i32, speed: f32, knob_w: i32) -> i32 {
    pos.wrapping_add(cvtt(size as f64 * (w(speed) - 1.0) + 0.5)).wrapping_sub(knob_w / 2)
}

/// The gamma knob: `float t = (gamma - 0.7f) / 1.5f;` (rounded to f32 at the store), then pos + (int)(t * size + 0.5f)
/// - knob_w / 2.
#[inline(always)]
pub fn knob_x_gamma(pos: i32, size: i32, gamma: f32, knob_w: i32) -> i32 {
    let t = ((w(gamma) - w(0.7f32)) / 1.5) as f32;
    pos.wrapping_add(cvtt(w(t) * size as f64 + 0.5)).wrapping_sub(knob_w / 2)
}

/// The clamp of options_set_camera_speed (1.0..2.0) and options_apply_gamma (0.7..2.2): `<=` low first, then `>=`
/// high; a NaN passes.
#[inline(always)]
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v <= lo {
        lo
    } else if v >= hi {
        hi
    } else {
        v
    }
}

/// options_drag_sliders' cursor position on a slider: `(float)(mouse - pos)` clamped to 0..(float)size.
#[inline(always)]
pub fn drag_x(mouse: i32, pos: i32, size: i32) -> f32 {
    let mut x = mouse.wrapping_sub(pos) as f32;
    if x <= 0.0 {
        x = 0.0;
    }
    let wd = size as f32;
    if x >= wd {
        x = wd;
    }
    x
}

/// The step count: (int)((x / (float)size + 0.05f) * 10.0f).
#[inline(always)]
pub fn drag_steps(x: f32, size: i32) -> i32 {
    cvtt((w(x) / w(size as f32) + w(0.05f32)) * 10.0)
}

/// The volume value: steps * 0.1f, rounded at the store.
#[inline(always)]
pub fn drag_volume(steps: i32) -> f32 {
    (steps as f64 * w(0.1f32)) as f32
}

/// The camera speed value: steps * 0.1f + 1.0f.
#[inline(always)]
pub fn drag_camera(steps: i32) -> f32 {
    (steps as f64 * w(0.1f32) + 1.0) as f32
}

/// The gamma value, two statements in the C++: v = steps * 0.1f; v = v * 1.5f + 0.7f.
#[inline(always)]
pub fn drag_gamma(steps: i32) -> f32 {
    let v = (steps as f64 * w(0.1f32)) as f32;
    (w(v) * 1.5 + w(0.7f32)) as f32
}

/// The scaled bitmap size: (int)(size * scale + 0.5f).
#[inline(always)]
pub fn scaled_size(size: i32, scale: f32) -> i32 {
    cvtt(size as f64 * w(scale) + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knobs() {
        // 1024 layout: effects at 94, width 187, a 20-pixel knob.
        assert_eq!(knob_x_volume(94, 187, 0.5, 20), 94 + 94 - 10);
        assert_eq!(knob_x_camera(323, 161, 1.5, 20), 323 + 81 - 10);
        assert_eq!(knob_x_gamma(726, 238, 1.0, 20), 726 + 48 - 10);
        assert_eq!(knob_x_volume(94, 187, f32::NAN, 21), i32::MIN.wrapping_add(94).wrapping_sub(10));
    }
    #[test]
    fn clamps() {
        assert_eq!(clamp(0.5, 1.0, 2.0), 1.0);
        assert_eq!(clamp(3.0, 0.7, 2.2), 2.2);
        assert!(clamp(f32::NAN, 1.0, 2.0).is_nan());
    }
    #[test]
    fn drag() {
        assert_eq!(drag_x(50, 94, 187), 0.0);
        assert_eq!(drag_x(400, 94, 187), 187.0);
        assert_eq!(drag_steps(93.5, 187), 5);
        assert_eq!(drag_volume(5), 0.5);
        assert_eq!(drag_camera(10), 2.0);
        // 0.1f widened is not 0.1: 3 * 0.1f = 0.30000000447 rounds to 0.3f.
        assert_eq!(drag_volume(3), 0.3f32);
        assert_eq!(drag_gamma(0), 0.7f32);
        assert_eq!(scaled_size(100, 1.40625), 141);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
use super::*;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut};

extern "C" {
    // The unit's data (game/new_options.cpp).
    static options_slider_hit_margin: [i32; 3];
    static options_sfx_slider_pos: [[i32; 2]; 3];
    static options_sfx_slider_size: [[i32; 2]; 3];
    static options_music_slider_pos: [[i32; 2]; 3];
    static options_music_slider_size: [[i32; 2]; 3];
    static options_camera_slider_pos: [[i32; 2]; 3];
    static options_camera_slider_size: [[i32; 2]; 3];
    static options_gamma_slider_pos: [[i32; 2]; 3];
    static options_gamma_slider_size: [[i32; 2]; 3];
    static mut options_button_defs: [ButtonDef; OPTIONS_NUM_BUTTONS];
    static mut options_mouse_mode: i32;
    static mut options_flags: u32;
    static mut options_edit: Options;
    static mut options_pressed_button: i32;
    static mut options_buttons: [ButtonState; OPTIONS_NUM_BUTTONS];
    // Other units' data read by the unit.
    static mut Summoner_options: Options;
    static game_flags: i32;
    static game_mouse_x: i32;
    static game_mouse_y: i32;
    static resolution_index: i32;
    static ui_hires: i32;
    static ui_bitmap_suffix_tga: [*const c_char; 2];
    static path_interface: i32;
    static gr_antialias_enabled: bool;
    static gr_bitmap_wrap_mode: u32; // gr::Mode, one dword
    static gr_rect_mode: u32;
    static mut ui_color_dark_green: [u8; 4];

    // The glue's shims (modern/rust_options.cpp). Queries:
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_ui_get_scale")] fn options_cb_ui_get_scale() -> f32;
    #[cfg_attr(feature = "retired_options", link_name = "rs_bitmaps_load")] fn options_cb_bm_load(name: *const c_char, path_id: i32, unk: i32) -> i32;
    #[cfg_attr(feature = "retired_options", link_name = "rs_bitmaps_get_dimensions")] fn options_cb_bm_get_dimensions(bm: i32, w: *mut i32, h: *mut i32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_level_load_game_is_paused")] fn options_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_options", link_name = "_Z18snd_is_eax_enabledv")] fn options_cb_snd_is_eax_enabled() -> bool;
    fn options_cb_lightmap_multitexture_supported() -> bool;
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_point_in_rect")] fn options_cb_point_in_rect(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32) -> bool;
    #[cfg_attr(feature = "retired_options", link_name = "rs_input_os_mouse_was_pressed")] fn options_cb_mouse_was_pressed(button: i32) -> bool;
    #[cfg_attr(feature = "retired_options", link_name = "rs_input_os_mouse_is_down")] fn options_cb_mouse_is_down(button: i32) -> bool;
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_ui_choice_popup_is_active")] fn options_cb_ui_choice_popup_is_active() -> bool;
    fn options_cb_pxo_cfg_flags_ptr() -> *mut u32;
    // The world (recorded, not made, while a check runs the Rust side):
    #[cfg_attr(feature = "retired_options", link_name = "_Z20snd_set_group_volumeif")] fn options_cb_snd_set_group_volume(group: i32, volume: f32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_game_sound_music_set_volume")] fn options_cb_music_set_volume(volume: f32);
    #[cfg_attr(feature = "retired_options", link_name = "_Z18eax_restore_reverbv")] fn options_cb_eax_restore_reverb();
    #[cfg_attr(feature = "retired_options", link_name = "_Z15eax_mute_reverbv")] fn options_cb_eax_mute_reverb();
    #[cfg_attr(feature = "retired_options", link_name = "rs_gr2d_set_gamma")] fn options_cb_gr_set_gamma(gamma: f32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_level_load_game_pause")] fn options_cb_game_pause(a: i32, b: i32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_level_load_game_unpause")] fn options_cb_game_unpause();
    #[cfg_attr(feature = "retired_options", link_name = "rs_main_loop_summoner_cfg_save")] fn options_cb_summoner_cfg_save();
    #[cfg_attr(feature = "retired_options", link_name = "rs_render_scene_options_apply_detail")] fn options_cb_options_apply_detail();
    #[cfg_attr(feature = "retired_options", link_name = "rs_game_sound_game_play_sound")] fn options_cb_game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_interface_set_screen")] fn options_cb_interface_set_screen(id: i32, arg: *mut c_void);
    // Draws (the check build runs no Rust draw):
    #[cfg_attr(feature = "retired_options", link_name = "rs_gr2d_set_color")] fn options_cb_gr_set_color(r: i32, g: i32, b: i32, a: i32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_gr2d_set_color_ptr")] fn options_cb_gr_set_color_ptr(c: *mut c_void);
    #[cfg_attr(feature = "retired_options", link_name = "_Z10ui_gr_rectiiiiN2gr4ModeEf")] fn options_cb_gr_rect(x: i32, y: i32, w: i32, h: i32, mode: u32, z: f32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_ui_bitmap_scaled")] fn options_cb_ui_bitmap_scaled(bm: i32, x: i32, y: i32, mode: u32);
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_ui_choice_popup_draw")] fn options_cb_ui_choice_popup_draw();
    #[cfg_attr(feature = "retired_options", link_name = "rs_ui_core_options_draw_version")] fn options_cb_options_draw_version();
}

/// The planted fault of the acceptance runs ([Debug] RustOptionsFault, read by the glue at the first frame): 1 a state
/// fault (options_set_sfx_volume puts the effects knob one pixel right), 2 a draw fault (options_draw_sfx_slider draws
/// the filled part one pixel wider). 0 in every normal run.
#[no_mangle]
pub static mut rs_options_fault: i32 = 0;

// ---- Small helpers ------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn ri() -> isize {
    resolution_index as isize
}
/// table[resolution_index][k] of a [[i32; 2]; 3] table (unbounded, as the C++).
#[inline(always)]
unsafe fn t2(t: *const [[i32; 2]; 3], k: usize) -> i32 {
    (*(t as *const [i32; 2]).offset(ri()))[k]
}
#[inline(always)]
unsafe fn btn(i: isize) -> *mut ButtonState {
    (addr_of_mut!(options_buttons) as *mut ButtonState).offset(i)
}
#[inline(always)]
unsafe fn def(i: isize) -> *mut ButtonDef {
    (addr_of_mut!(options_button_defs) as *mut ButtonDef).offset(i)
}
#[inline(always)]
unsafe fn ed() -> *mut Options {
    addr_of_mut!(options_edit)
}
#[inline(always)]
unsafe fn set1(i: isize) {
    (*btn(i)).flags |= 1;
}
#[inline(always)]
unsafe fn clr1(i: isize) {
    (*btn(i)).flags &= !1;
}
#[inline(always)]
unsafe fn sound(handle: i32) {
    options_cb_game_play_sound(handle, 1.0, 0.0, 0, 0);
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
/// The struct assignment of SummonerOptions as clang compiles it: the first 0x3d bytes (up to and including cfg_3c,
/// the inner padding included), not the 3 bytes of tail padding (clang's trivial copy assignment copies the data
/// size, which leaves tail padding alone; the original's rep movsd copies all 0x40). Found by the difftest
/// (2026-12-17: differences at +0x3d only).
#[inline(always)]
unsafe fn copy_options(dst: *mut Options, src: *const Options) {
    core::ptr::copy_nonoverlapping(src as *const u8, dst as *mut u8, core::mem::offset_of!(Options, cfg_3c) + 1);
}

/// A pair of boxes: `on` ticks `a` and unticks `b`, else the reverse (the order of the C++'s two stores).
#[inline(always)]
unsafe fn pair(on: bool, a: isize, b: isize) {
    if on {
        set1(a);
        clr1(b);
    } else {
        set1(b);
        clr1(a);
    }
}
/// Three boxes a, b, c for the values 0, 1, 2 (other values change nothing).
#[inline(always)]
unsafe fn triple(v: i32, a: isize, b: isize, c: isize) {
    match v {
        0 => {
            set1(a);
            clr1(b);
            clr1(c);
        }
        1 => {
            set1(b);
            clr1(a);
            clr1(c);
        }
        2 => {
            set1(c);
            clr1(a);
            clr1(b);
        }
        _ => {}
    }
}

// ---- Loading, opening, leaving --------------------------------------------------------------------------------------

/// 0x41ef30 options_load_bitmaps: the 75 records; the background and the four knobs are always drawn (flag 1).
#[no_mangle]
pub unsafe extern "C" fn rs_options_load_bitmaps() {
    count(C_LOAD_BITMAPS);
    let scale = options_cb_ui_get_scale();
    for i in 0..OPTIONS_NUM_BUTTONS as isize {
        let d = def(i);
        let b = btn(i);
        (*b).flags = 0;
        (*b).bitmap = -1;
        (*b).x = 0;
        (*b).y = 0;
        (*b).w = 0;
        (*b).h = 0;
        let name = addr_of!((*d).name) as *const c_char;
        if c_len(name) != 0 {
            let mut filename = [0 as c_char; 128];
            let f = filename.as_mut_ptr();
            c_cpy(f, name);
            c_cpy(f.add(c_len(f)), *(addr_of!(ui_bitmap_suffix_tga) as *const *const c_char).offset(ui_hires as isize));
            (*b).bitmap = options_cb_bm_load(f, path_interface, -1);
            let pos = (addr_of!((*d).pos) as *const [i32; 2]).offset(ri());
            (*b).x = (*pos)[0];
            (*b).y = (*pos)[1];
            options_cb_bm_get_dimensions((*b).bitmap, addr_of_mut!((*b).w), addr_of_mut!((*b).h));
            (*b).w = scaled_size((*b).w, scale);
            (*b).h = scaled_size((*b).h, scale);
            if matches!(i, 0 | 1 | 2 | 19 | 70) {
                (*b).flags |= 1;
            }
        }
    }
}

/// 0x41f0f0 options_init: pauses the game when opened in play (not paused yet, single player), or marks "from the main
/// menu"; the working copy from Summoner_options; every control set from it (the volumes and gamma applied live).
#[no_mangle]
pub unsafe extern "C" fn rs_options_init(in_game: bool) {
    count(C_INIT);
    options_flags = 0;
    if in_game {
        if !options_cb_game_is_paused() && (game_flags & 1) != 0 {
            options_flags |= 1;
            options_cb_game_pause(0, 0);
        }
    } else {
        options_flags = 2;
    }
    options_mouse_mode = 0;
    copy_options(ed(), addr_of!(Summoner_options));
    let e = ed();
    rs_options_set_sfx_volume((*e).sfx_volume);
    rs_options_set_music_volume((*e).music_volume);
    rs_options_set_eax((*e).eax != 0);
    rs_options_set_solo_confirm((*e).solo_confirm != 0);
    rs_options_set_invert_camera((*e).invert_camera != 0);
    rs_options_set_camera_speed((*e).camera_speed);
    rs_options_set_dialogue_camera((*e).dialogue_camera);
    rs_options_set_cfg_3c((*e).cfg_3c != 0);
    rs_options_set_combat_flag((*e).combat_flag != 0);
    rs_options_set_party_model_detail((*e).detail_14);
    rs_options_set_model_detail((*e).detail_18);
    rs_options_set_texture_quality((*e).texture_quality);
    rs_options_set_lightmaps_off((*e).lightmaps_off != 0);
    rs_options_set_cfg_21((*e).cfg_21 != 0);
    rs_options_set_detail_24((*e).detail_24);
    rs_options_set_fog_quality((*e).fog_quality);
    rs_options_set_antialias((*e).antialias != 0);
    rs_options_set_cfg_34((*e).cfg_34 != 0);
    rs_options_apply_gamma((*e).gamma_correction);
}

// ---- The setters --------------------------------------------------------------------------------------------------

/// 0x41f250 options_set_sfx_volume: stored, applied to sound group 0, the knob (record 1) centred on the value.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_sfx_volume(volume: f32) {
    count(C_SET_SFX_VOLUME);
    (*ed()).sfx_volume = volume;
    options_cb_snd_set_group_volume(0, volume);
    let b = btn(1);
    let mut x = knob_x_volume(t2(addr_of!(options_sfx_slider_pos), 0), t2(addr_of!(options_sfx_slider_size), 0), volume, (*b).w);
    if rs_options_fault == 1 {
        x = x.wrapping_add(1); // the planted state fault
    }
    (*b).x = x;
}

/// 0x41f2b0 options_set_music_volume.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_music_volume(volume: f32) {
    count(C_SET_MUSIC_VOLUME);
    (*ed()).music_volume = volume;
    options_cb_music_set_volume(volume);
    let b = btn(2);
    (*b).x = knob_x_volume(t2(addr_of!(options_music_slider_pos), 0), t2(addr_of!(options_music_slider_size), 0), volume, (*b).w);
}

/// 0x41f300 options_set_camera_speed: clamped to 1.0..2.0.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_camera_speed(speed: f32) {
    count(C_SET_CAMERA_SPEED);
    let speed = clamp(speed, 1.0, 2.0);
    (*ed()).camera_speed = speed;
    let b = btn(19);
    (*b).x = knob_x_camera(t2(addr_of!(options_camera_slider_pos), 0), t2(addr_of!(options_camera_slider_size), 0), speed, (*b).w);
}

/// 0x41f380 options_apply_gamma: clamped to 0.7..2.2, applied (gr_set_gamma), the knob (record 70).
#[no_mangle]
pub unsafe extern "C" fn rs_options_apply_gamma(gamma: f32) {
    count(C_APPLY_GAMMA);
    let gamma = clamp(gamma, 0.7, 2.2);
    (*ed()).gamma_correction = gamma;
    options_cb_gr_set_gamma(gamma);
    let b = btn(70);
    (*b).x = knob_x_gamma(t2(addr_of!(options_gamma_slider_pos), 0), t2(addr_of!(options_gamma_slider_size), 0), gamma, (*b).w);
}

/// 0x41f410 options_set_eax: with EAX the pair 3 / 5 and the reverb; without, both unticked and disabled (flag 4).
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_eax(on: bool) {
    count(C_SET_EAX);
    (*ed()).eax = on as u8;
    if options_cb_snd_is_eax_enabled() {
        if on {
            set1(3);
            clr1(5);
            options_cb_eax_restore_reverb();
        } else {
            set1(5);
            clr1(3);
            options_cb_eax_mute_reverb();
        }
    } else {
        (*btn(5)).flags = ((*btn(5)).flags & !1) | 4;
        (*btn(3)).flags = ((*btn(3)).flags & !1) | 4;
    }
}

/// 0x41f490 options_set_solo_confirm.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_solo_confirm(on: bool) {
    count(C_SET_SOLO_CONFIRM);
    (*ed()).solo_confirm = on as u8;
    pair(on, 7, 9);
}

/// 0x41f4d0 options_set_invert_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_invert_camera(on: bool) {
    count(C_SET_INVERT_CAMERA);
    (*ed()).invert_camera = on as u8;
    pair(on, 15, 17);
}

/// 0x41f510 options_set_dialogue_camera.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_dialogue_camera(mode: i32) {
    count(C_SET_DIALOGUE_CAMERA);
    (*ed()).dialogue_camera = mode;
    triple(mode, 20, 22, 24);
}

/// 0x41f5c0 options_set_cfg_3c: "on" is the right-hand box (28).
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_cfg_3c(on: bool) {
    count(C_SET_CFG_3C);
    (*ed()).cfg_3c = on as u8;
    pair(on, 28, 26);
}

/// 0x41f600 options_set_combat_flag.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_combat_flag(on: bool) {
    count(C_SET_COMBAT_FLAG);
    (*ed()).combat_flag = on as u8;
    pair(on, 11, 13);
}

/// 0x41f640 options_set_party_model_detail.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_party_model_detail(level: i32) {
    count(C_SET_PARTY_MODEL_DETAIL);
    (*ed()).detail_14 = level;
    triple(level, 30, 32, 34);
}

/// 0x41f6f0 options_set_model_detail.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_model_detail(level: i32) {
    count(C_SET_MODEL_DETAIL);
    (*ed()).detail_18 = level;
    triple(level, 36, 38, 40);
}

/// 0x41f7a0 options_set_texture_quality: two boxes, 0 and 1 both tick the first.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_texture_quality(quality: i32) {
    count(C_SET_TEXTURE_QUALITY);
    (*ed()).texture_quality = quality;
    match quality {
        0 | 1 => {
            set1(42);
            clr1(44);
        }
        2 => {
            set1(44);
            clr1(42);
        }
        _ => {}
    }
}

/// 0x41f7f0 options_set_lightmaps_off: without lightmap multitexturing forced on.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_lightmaps_off(off: bool) {
    count(C_SET_LIGHTMAPS_OFF);
    if options_cb_lightmap_multitexture_supported() {
        (*ed()).lightmaps_off = off as u8;
        if off {
            set1(46);
        } else {
            clr1(46);
        }
    } else {
        (*ed()).lightmaps_off = 1;
        set1(46);
    }
}

/// 0x41f840 options_set_cfg_21.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_cfg_21(on: bool) {
    count(C_SET_CFG_21);
    (*ed()).cfg_21 = on as u8;
    if on {
        set1(48);
    } else {
        clr1(48);
    }
}

/// 0x41f870 options_set_detail_24.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_detail_24(level: i32) {
    count(C_SET_DETAIL_24);
    (*ed()).detail_24 = level;
    triple(level, 50, 52, 54);
}

/// 0x41f920 options_set_fog_quality.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_fog_quality(quality: i32) {
    count(C_SET_FOG_QUALITY);
    (*ed()).fog_quality = quality;
    triple(quality, 56, 58, 60);
}

/// 0x41f9d0 options_set_antialias: off when the card has none; the boxes follow the stored value.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_antialias(on: bool) {
    count(C_SET_ANTIALIAS);
    (*ed()).antialias = if gr_antialias_enabled { on as u8 } else { 0 };
    pair((*ed()).antialias != 0, 62, 64);
}

/// 0x41fa20 options_set_cfg_34.
#[no_mangle]
pub unsafe extern "C" fn rs_options_set_cfg_34(on: bool) {
    count(C_SET_CFG_34);
    (*ed()).cfg_34 = on as u8;
    pair(on, 66, 68);
}

/// 0x41fa60 options_leave: unpauses (when this screen paused), then saves (accepted) or puts the volumes back.
#[no_mangle]
pub unsafe extern "C" fn rs_options_leave() {
    count(C_LEAVE);
    if (options_flags & 1) != 0 {
        options_cb_game_unpause();
    }
    if (options_flags & 4) != 0 {
        rs_options_apply_and_save();
    } else {
        rs_options_restore_volumes();
    }
}

/// options_mouse_in_panel (folded into ui_return_true, 0x4063a0): the screen has no panel of its own.
#[no_mangle]
pub unsafe extern "C" fn rs_options_mouse_in_panel(_x: i32, _y: i32) -> bool {
    count(C_MOUSE_IN_PANEL);
    true
}

/// 0x41fa90 options_apply_and_save: the working copy becomes Summoner_options and summoner.cfg, the detail applied,
/// the multiplayer config's flag pair from cfg_3c.
#[no_mangle]
pub unsafe extern "C" fn rs_options_apply_and_save() {
    count(C_APPLY_AND_SAVE);
    copy_options(addr_of_mut!(Summoner_options), ed());
    options_cb_summoner_cfg_save();
    options_cb_options_apply_detail();
    let f = options_cb_pxo_cfg_flags_ptr();
    if Summoner_options.cfg_3c != 0 {
        *f = (*f & !2) | 1;
    } else {
        *f = (*f & !1) | 2;
    }
}

/// 0x41fae0 options_restore_volumes: Cancel; the sliders changed the volumes live.
#[no_mangle]
pub unsafe extern "C" fn rs_options_restore_volumes() {
    count(C_RESTORE_VOLUMES);
    options_cb_snd_set_group_volume(0, Summoner_options.sfx_volume);
    options_cb_music_set_volume(Summoner_options.music_volume);
}

// ---- The frame -------------------------------------------------------------------------------------------------------

/// 0x41fb00 options_frame: the hover flags cleared, then the mode's handler.
#[no_mangle]
pub unsafe extern "C" fn rs_options_frame(key: i32) -> i32 {
    count(C_FRAME);
    let mut key = key;
    for i in 0..OPTIONS_NUM_BUTTONS as isize {
        (*btn(i)).flags &= !2;
    }
    match options_mouse_mode {
        0 => key = rs_options_handle_click(key),
        1 => rs_options_update_buttons(),
        2 => rs_options_drag_sliders(),
        _ => {}
    }
    key
}

/// 0x41fb50 options_handle_click: the first enabled control under the cursor (the knobs' hit area widened) is lit; a
/// press starts mode 1 (buttons) or 2 (knobs). Esc closes.
#[no_mangle]
pub unsafe extern "C" fn rs_options_handle_click(key: i32) -> i32 {
    count(C_HANDLE_CLICK);
    options_pressed_button = -1;
    for i in 0..OPTIONS_NUM_BUTTONS as isize {
        let d = def(i);
        let b = btn(i);
        if ((*b).flags & 4) == 0 && ((*d).flags & 7) != 0 {
            let mut margin = 0;
            if ((*d).flags & 4) != 0 {
                margin = *(addr_of!(options_slider_hit_margin) as *const i32).offset(ri());
            }
            if options_cb_point_in_rect(
                game_mouse_x,
                game_mouse_y,
                (*b).x.wrapping_sub(margin / 2),
                (*b).y,
                (*b).w.wrapping_add(margin),
                (*b).h,
            ) {
                options_pressed_button = i as i32;
                (*b).flags |= 2;
                if ((*d).flags & 3) != 0 {
                    if options_cb_mouse_was_pressed(0) {
                        options_mouse_mode = 1;
                        return key;
                    }
                } else if ((*d).flags & 4) != 0 && options_cb_mouse_was_pressed(0) {
                    options_mouse_mode = 2;
                    return key;
                }
                break;
            }
        }
    }
    if key == KEY_ESC {
        rs_options_close();
        sound(0x24);
        return 0;
    }
    key
}

/// 0x41fc50 options_close: back to the main menu (14) when opened from there, else to the game (0).
#[no_mangle]
pub unsafe extern "C" fn rs_options_close() {
    count(C_CLOSE);
    if (options_flags & 2) != 0 {
        options_cb_interface_set_screen(14, core::ptr::null_mut());
    } else {
        options_cb_interface_set_screen(0, core::ptr::null_mut());
    }
}

/// 0x41fc80 options_update_buttons: mode 1; a HiLite record (flag 1) acts through the Press record after it, on the
/// release over it. The table flags are read before the range test, as in the binary.
#[no_mangle]
pub unsafe extern "C" fn rs_options_update_buttons() {
    count(C_UPDATE_BUTTONS);
    let pressed = options_pressed_button;
    let mut button = pressed.wrapping_add(1);
    if ((*def(pressed as isize)).flags & 1) == 0 {
        button = pressed;
    }
    if pressed >= 0 && pressed < OPTIONS_NUM_BUTTONS as i32 {
        let b = btn(button as isize);
        if options_cb_point_in_rect(game_mouse_x, game_mouse_y, (*b).x, (*b).y, (*b).w, (*b).h) {
            (*b).flags |= 2;
        }
        if options_cb_mouse_is_down(0) {
            return;
        }
        if ((*b).flags & 2) != 0 {
            rs_options_button_action(button);
        }
        if options_cb_ui_choice_popup_is_active() {
            return;
        }
    }
    options_mouse_mode = 0;
}

/// 0x41fd20 options_button_action: the box hot spots (sound 0x28), Accept (0x23) and Cancel (0x24).
#[no_mangle]
pub unsafe extern "C" fn rs_options_button_action(button: i32) {
    count(C_BUTTON_ACTION);
    let e = ed();
    match button {
        4 => rs_options_set_eax(true),
        6 => rs_options_set_eax(false),
        8 => rs_options_set_solo_confirm(true),
        10 => rs_options_set_solo_confirm(false),
        16 => rs_options_set_invert_camera(true),
        18 => rs_options_set_invert_camera(false),
        21 => rs_options_set_dialogue_camera(0),
        23 => rs_options_set_dialogue_camera(1),
        25 => rs_options_set_dialogue_camera(2),
        27 => rs_options_set_cfg_3c(false),
        29 => rs_options_set_cfg_3c(true),
        12 => rs_options_set_combat_flag(true),
        14 => rs_options_set_combat_flag(false),
        31 => rs_options_set_party_model_detail(0),
        33 => rs_options_set_party_model_detail(1),
        35 => rs_options_set_party_model_detail(2),
        37 => rs_options_set_model_detail(0),
        39 => rs_options_set_model_detail(1),
        41 => rs_options_set_model_detail(2),
        43 => rs_options_set_texture_quality(0),
        45 => rs_options_set_texture_quality(2),
        47 => rs_options_set_lightmaps_off((*e).lightmaps_off == 0),
        49 => rs_options_set_cfg_21((*e).cfg_21 == 0),
        51 => rs_options_set_detail_24(0),
        53 => rs_options_set_detail_24(1),
        55 => rs_options_set_detail_24(2),
        57 => rs_options_set_fog_quality(0),
        59 => rs_options_set_fog_quality(1),
        61 => rs_options_set_fog_quality(2),
        63 => rs_options_set_antialias(true),
        65 => rs_options_set_antialias(false),
        67 => rs_options_set_cfg_34(true),
        69 => rs_options_set_cfg_34(false),
        72 => {
            options_flags |= 4;
            rs_options_close();
            sound(0x23);
            return;
        }
        74 => {
            rs_options_close();
            sound(0x24);
            return;
        }
        _ => return,
    }
    sound(0x28);
}

/// 0x41fff0 options_drag_sliders: mode 2; the value at the cursor in steps of 0.1, applied when it changed; the
/// release ends the drag. Any other pressed record ends it at once.
#[no_mangle]
pub unsafe extern "C" fn rs_options_drag_sliders() {
    count(C_DRAG_SLIDERS);
    let e = ed();
    match options_pressed_button {
        1 => {
            let size = t2(addr_of!(options_sfx_slider_size), 0);
            let x = drag_x(game_mouse_x, t2(addr_of!(options_sfx_slider_pos), 0), size);
            let v = drag_volume(drag_steps(x, size));
            if (*e).sfx_volume != v {
                rs_options_set_sfx_volume(v);
            }
        }
        2 => {
            let size = t2(addr_of!(options_music_slider_size), 0);
            let x = drag_x(game_mouse_x, t2(addr_of!(options_music_slider_pos), 0), size);
            let v = drag_volume(drag_steps(x, size));
            if (*e).music_volume != v {
                rs_options_set_music_volume(v);
            }
        }
        19 => {
            let size = t2(addr_of!(options_camera_slider_size), 0);
            let x = drag_x(game_mouse_x, t2(addr_of!(options_camera_slider_pos), 0), size);
            let v = drag_camera(drag_steps(x, size));
            if (*e).camera_speed != v {
                rs_options_set_camera_speed(v);
            }
        }
        70 => {
            let size = t2(addr_of!(options_gamma_slider_size), 0);
            let x = drag_x(game_mouse_x, t2(addr_of!(options_gamma_slider_pos), 0), size);
            let v = drag_gamma(drag_steps(x, size));
            if (*e).gamma_correction != v {
                rs_options_apply_gamma(v);
            }
        }
        _ => {
            options_mouse_mode = 0;
            return;
        }
    }
    if !options_cb_mouse_is_down(0) {
        options_mouse_mode = 0;
    }
}

// ---- Drawing ---------------------------------------------------------------------------------------------------------

/// 0x420320 options_draw: the four slider fills before their knobs, every lit or ticked record; without card support
/// the "antialias on" box (62) and its hot spot (63) are left out. Mode 3 (the popup) is never set by this unit.
#[no_mangle]
pub unsafe extern "C" fn rs_options_draw() {
    count(C_DRAW);
    for i in 0..OPTIONS_NUM_BUTTONS as isize {
        if !gr_antialias_enabled && (i == 63 || i == 62) {
            continue;
        }
        match i {
            1 => rs_options_draw_sfx_slider(),
            2 => rs_options_draw_music_slider(),
            19 => rs_options_draw_camera_speed_slider(),
            70 => rs_options_draw_gamma_slider(),
            _ => {}
        }
        let b = btn(i);
        if ((*b).flags & 3) != 0 {
            options_cb_gr_set_color(255, 255, 255, 255);
            options_cb_ui_bitmap_scaled((*b).bitmap, (*b).x, (*b).y, gr_bitmap_wrap_mode);
        }
    }
    if options_mouse_mode == 3 {
        options_cb_ui_choice_popup_draw();
    }
    options_cb_options_draw_version();
}

/// The filled part of a slider: from the slider's start to under the knob centre.
#[inline(always)]
unsafe fn draw_fill(knob: isize, pos: *const [[i32; 2]; 3], size: *const [[i32; 2]; 3], extra: i32) {
    let b = btn(knob);
    let wd = ((*b).w / 2).wrapping_sub(t2(pos, 0)).wrapping_add((*b).x).wrapping_add(extra);
    let x = t2(pos, 0);
    let y = t2(pos, 1);
    let h = t2(size, 1);
    if wd > 0 {
        options_cb_gr_set_color_ptr(addr_of_mut!(ui_color_dark_green) as *mut c_void);
        options_cb_gr_rect(x, y, wd, h, gr_rect_mode, 1.0);
    }
}

/// 0x420430 options_draw_sfx_slider.
#[no_mangle]
pub unsafe extern "C" fn rs_options_draw_sfx_slider() {
    count(C_DRAW_SFX_SLIDER);
    let extra = if rs_options_fault == 2 { 1 } else { 0 }; // the planted draw fault
    draw_fill(1, addr_of!(options_sfx_slider_pos), addr_of!(options_sfx_slider_size), extra);
}

/// 0x420490 options_draw_music_slider.
#[no_mangle]
pub unsafe extern "C" fn rs_options_draw_music_slider() {
    count(C_DRAW_MUSIC_SLIDER);
    draw_fill(2, addr_of!(options_music_slider_pos), addr_of!(options_music_slider_size), 0);
}

/// 0x4204f0 options_draw_camera_speed_slider.
#[no_mangle]
pub unsafe extern "C" fn rs_options_draw_camera_speed_slider() {
    count(C_DRAW_CAMERA_SPEED_SLIDER);
    draw_fill(19, addr_of!(options_camera_slider_pos), addr_of!(options_camera_slider_size), 0);
}

/// 0x420550 options_draw_gamma_slider.
#[no_mangle]
pub unsafe extern "C" fn rs_options_draw_gamma_slider() {
    count(C_DRAW_GAMMA_SLIDER);
    draw_fill(70, addr_of!(options_gamma_slider_pos), addr_of!(options_gamma_slider_size), 0);
}

} // mod game
