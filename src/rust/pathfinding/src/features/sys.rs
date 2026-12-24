//! The features' calls out: the C runtime (the same functions the C++ calls: sscanf, sprintf, _snprintf, atof, fopen ...), Win32,
//! the game's functions by their C++ names, and the glue (src/decomp/modern/rust_features.cpp): the table of the C++ reference
//! (`ft_cpp`), the constants (`ft_consts`) and the game's values that need C++ types.
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

pub const MAX_PATH: usize = 260;

#[repr(C)]
pub struct CFile {
    _opaque: [u8; 0],
}

/// The C runtime's struct tm (nine ints).
#[repr(C)]
pub struct Tm {
    pub tm_sec: c_int,
    pub tm_min: c_int,
    pub tm_hour: c_int,
    pub tm_mday: c_int,
    pub tm_mon: c_int,
    pub tm_year: c_int,
    pub tm_wday: c_int,
    pub tm_yday: c_int,
    pub tm_isdst: c_int,
}

extern "C" {
    pub fn fopen(name: *const c_char, mode: *const c_char) -> *mut CFile;
    pub fn fclose(f: *mut CFile) -> c_int;
    pub fn atan(x: f64) -> f64;
    pub fn tan(x: f64) -> f64;
    pub fn strlen(s: *const c_char) -> usize;
    pub fn strrchr(s: *const c_char, c: c_int) -> *mut c_char;
    pub fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    pub fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    pub fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    pub fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    pub fn _time64(t: *mut i64) -> i64;
    pub fn _localtime64(t: *const i64) -> *mut Tm;
    /// modern/repro.cpp: time(), or the fixed clock of the repeatable runs (modern/repro_time.h).
    pub fn modern_repro_time(t: *mut i64) -> i64;
}
pub(crate) use crate::glue::cfmt::{atof, fprintf, snprintf_ms, sprintf, sscanf};

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleFileNameA(module: *mut c_void, out: *mut c_char, n: u32) -> u32;
    pub fn GetPrivateProfileIntA(sec: *const c_char, key: *const c_char, def: c_int, file: *const c_char) -> u32;
    pub fn GetPrivateProfileStringA(sec: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: u32,
                                    file: *const c_char) -> u32;
    pub fn GetTickCount() -> u32;
}

#[link(name = "opengl32")]
extern "system" {
    pub fn wglGetCurrentContext() -> *mut c_void;
    pub fn wglGetCurrentDC() -> *mut c_void;
    pub fn wglGetProcAddress(name: *const c_char) -> *mut c_void;
}

/// exp_log with its text formatted here (glue::cfmt, at most 1,023 bytes as exp_log) and handed over with "%s".
macro_rules! exp_log {
    ($fmt:expr $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 1024];
        $crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, $fmt $(, $a)*);
        $crate::features::sys::exp_log_text(c"%s".as_ptr(), b.as_ptr());
    }};
}
pub(crate) use exp_log;

// The game, by its C++ names (gr::Mode is its 32 bits, passed as a 4-byte value).
extern "C" {
    #[link_name = "_Z7exp_logPKcz"]
    pub fn exp_log_text(fmt: *const c_char, ...);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z9gr_bitmapiiiN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_bitmap")] pub fn gr_bitmap(bm: c_int, x: c_int, y: c_int, mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z12gr_bitmap_exiiiiiiiN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_bitmap_ex")] pub fn gr_bitmap_ex(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z19gr_bitmap_stretchediiiiiiiiiN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_bitmap_stretched")] pub fn gr_bitmap_stretched(bm: c_int, x: c_int, y: c_int, w: c_int, h: c_int, sx: c_int, sy: c_int, sw: c_int, sh: c_int,
                               mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z15gr_bitmap_floatiffffN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_bitmap_float")] pub fn gr_bitmap_float(bm: c_int, x: f32, y: f32, scale: f32, angle: f32, mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z9gr_stringiiPKciN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_string")] pub fn gr_string(x: c_int, y: c_int, s: *const c_char, font: c_int, mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z7gr_rectiiiiN2gr4ModeEf")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_rect")] pub fn gr_rect(x: c_int, y: c_int, w: c_int, h: c_int, mode: u32, z: f32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z7gr_lineffffN2gr4ModeE")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_line")] pub fn gr_line(x1: f32, y1: f32, x2: f32, y2: f32, mode: u32);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_ZN2gr8set_clipEiiii")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_set_clip")] pub fn gr_set_clip(x: c_int, y: c_int, w: c_int, h: c_int);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z11gr_get_clipPiS_S_S_")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_get_clip")] pub fn gr_get_clip(x: *mut c_int, y: *mut c_int, w: *mut c_int, h: *mut c_int);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z15gr_screen_widthv")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_screen_width")] pub fn gr_screen_width() -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z16gr_screen_heightv")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_gr2d_screen_height")] pub fn gr_screen_height() -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z13mouse_get_posPiS_S_")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_input_os_mouse_get_pos")] pub fn mouse_get_pos(x: *mut c_int, y: *mut c_int, z: *mut c_int) -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z17gameseq_get_statev")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_game_misc_gameseq_get_state")] pub fn gameseq_get_state() -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z16hud_show_messagePKc")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_ui_core_hud_show_message")] pub fn hud_show_message(s: *const c_char);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z20bm_get_current_framei")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_bitmaps_get_current_frame")] pub fn bm_get_current_frame(bm: c_int) -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z7bm_loadPKcii")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_bitmaps_load")] pub fn bm_load(name: *const c_char, a: c_int, b: c_int) -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z18bm_get_mipmap_infoiPiS_S_S_")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_bitmaps_get_mipmap_info")] pub fn bm_get_mipmap_info(bm: c_int, w: *mut c_int, h: *mut c_int, pixels: *mut c_int, levels: *mut c_int);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z14game_is_pausedv")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_level_load_game_is_paused")] pub fn game_is_paused() -> bool;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z24ui_message_box_is_activev")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_ui_core_ui_message_box_is_active")] pub fn ui_message_box_is_active() -> bool;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z25savegame_location_allowedv")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_ls_core_savegame_location_allowed")] pub fn savegame_location_allowed() -> c_int;
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z25level_format_display_namePci")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_ls_core_level_format_display_name")] pub fn level_format_display_name(out: *mut c_char, level: c_int);
    #[cfg_attr(not(feature = "retired_host_features"), link_name = "_Z26saveload_capture_thumbnailv")]
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_saveload_capture_thumbnail")] pub fn saveload_capture_thumbnail();
    #[link_name = "_Z19exp_controller_initv"]
    pub fn exp_controller_init();
    #[link_name = "_Z20exp_controller_framev"]
    pub fn exp_controller_frame();

    /// The screen trace's recorder of the interface's draws (modern/rust_traces_a.cpp); NULL unless [Debug] ScreenTraceDraws.
    pub static mut exp_ui_draw_hook: Option<unsafe extern "C" fn(kind: c_char, bm: c_int, text: *const c_char, iv: *const c_int, ni: c_int,
                                                             fv: *const f32, nf: c_int, mode: *const u32)>;
}

/// The C++ reference's entry points (rust_features.cpp's ft_cpp; the same field order). All NULL when retired.
#[repr(C)]
pub struct FtCpp {
    pub count: i64,
    pub exp_ini_int: Option<unsafe extern "C" fn(*const c_char, *const c_char, c_int) -> c_int>,
    pub exp_ini_string: Option<unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *mut c_char, c_int) -> c_int>,
    pub exp_fix_opt_in: Option<unsafe extern "C" fn(*const c_char) -> c_int>,
    pub exp_game_options_init: Option<unsafe extern "C" fn()>,
    pub exp_level_reverb: Option<unsafe extern "C" fn(*const c_char)>,
    pub exp_cheats_load_keys: Option<unsafe extern "C" fn()>,
    pub exp_cheats_init: Option<unsafe extern "C" fn()>,
    pub exp_cheat_scale_xp: Option<unsafe extern "C" fn(c_int) -> c_int>,
    pub exp_cheat_key: Option<unsafe extern "C" fn(c_int)>,
    pub exp_ws_full_panel: Option<unsafe extern "C" fn() -> bool>,
    pub ui_gr_bitmap: Option<unsafe extern "C" fn(c_int, c_int, c_int, u32)>,
    pub ui_gr_bitmap_ex: Option<unsafe extern "C" fn(c_int, c_int, c_int, c_int, c_int, c_int, c_int, u32)>,
    pub ui_gr_bitmap_stretched: Option<unsafe extern "C" fn(c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, u32)>,
    pub ui_gr_bitmap_float: Option<unsafe extern "C" fn(c_int, f32, f32, f32, f32, u32)>,
    pub ui_gr_string: Option<unsafe extern "C" fn(c_int, c_int, *const c_char, c_int, u32)>,
    pub ui_gr_rect: Option<unsafe extern "C" fn(c_int, c_int, c_int, c_int, u32, f32)>,
    pub ui_gr_line: Option<unsafe extern "C" fn(f32, f32, f32, f32, u32)>,
    pub ui_set_clip: Option<unsafe extern "C" fn(c_int, c_int, c_int, c_int)>,
    pub ui_gr_get_clip: Option<unsafe extern "C" fn(*mut c_int, *mut c_int, *mut c_int, *mut c_int)>,
    pub ui_gr_screen_width: Option<unsafe extern "C" fn() -> c_int>,
    pub ui_gr_screen_height: Option<unsafe extern "C" fn() -> c_int>,
    pub exp_ws_real_screen_height: Option<unsafe extern "C" fn() -> c_int>,
    pub ui_mouse_get_pos: Option<unsafe extern "C" fn(*mut c_int, *mut c_int, *mut c_int) -> c_int>,
    pub exp_ws_mouse_tick: Option<unsafe extern "C" fn(*mut c_int, *mut c_int, *mut c_int) -> c_int>,
    pub exp_ws_side_panel_begin: Option<unsafe extern "C" fn(bool) -> c_int>,
    pub exp_ws_side_panel_end: Option<unsafe extern "C" fn(c_int)>,
    pub exp_ws_view_width: Option<unsafe extern "C" fn() -> c_int>,
    pub exp_ws_view_height: Option<unsafe extern "C" fn() -> c_int>,
    pub exp_ws_panel_width: Option<unsafe extern "C" fn(c_int) -> c_int>,
    pub exp_bm_entries_allocated: Option<unsafe extern "C" fn(c_int, c_int)>,
    pub exp_bm_loaded: Option<unsafe extern "C" fn(c_int, c_int, *const c_char, c_int, c_int, bool)>,
    pub exp_bm_nominal_size: Option<unsafe extern "C" fn(c_int, *mut c_int, *mut c_int) -> bool>,
    pub exp_font_hires: Option<unsafe extern "C" fn(*mut c_void)>,
    pub exp_bm_real_point: Option<unsafe extern "C" fn(c_int, *mut c_int, *mut c_int, c_int) -> c_int>,
    pub exp_autosave_init: Option<unsafe extern "C" fn()>,
    pub exp_autosave_frame: Option<unsafe extern "C" fn()>,
    pub exp_autosave_level_loaded: Option<unsafe extern "C" fn(bool)>,
    pub exp_autosave_enabled: Option<unsafe extern "C" fn() -> bool>,
    pub exp_display_init: Option<unsafe extern "C" fn()>,
    pub exp_display_frame: Option<unsafe extern "C" fn()>,
    pub exp_frame_begin: Option<unsafe extern "C" fn()>,
    pub exp_frame_end: Option<unsafe extern "C" fn()>,
    pub exp_level_loaded: Option<unsafe extern "C" fn(bool)>,
}
/// The entry points in FtCpp (its count field says the C++'s).
pub const FT_CPP_COUNT: i64 = 43;
const _: () = assert!(core::mem::size_of::<FtCpp>() == 8 * (1 + FT_CPP_COUNT as usize));

// ft_consts' indices (rust_features.cpp, the same order).
pub const K_GF_SINGLE_PLAYER: usize = 0;
pub const K_GF_MULTIPLAYER: usize = 1;
pub const K_GF_CUTSCENE: usize = 2;
pub const K_GF_CONVERSATION: usize = 3;
pub const K_GF_NO_INPUT: usize = 4;
pub const K_GF_PARTY_DEAD: usize = 5;
pub const K_GF_ESCAPE_CUTSCENE: usize = 6;
pub const K_GF_NO_RENDER: usize = 7;
pub const K_GF_NO_CLEAR: usize = 8;
pub const K_GF_NO_FLIP: usize = 9;
pub const K_GF_SCREENSHOT: usize = 10;
pub const K_MAX_BITMAPS: usize = 11;
pub const K_GR_OPENGL: usize = 12;
pub const K_GR_DIRECT3D: usize = 13;
pub const K_GR_GLIDE: usize = 14;
pub const K_MAX_TIME: usize = 15;
pub const K_SIZEOF_EAX: usize = 16;
pub const K_GR_CENTER_X: usize = 17;
pub const K_END: usize = 18;
pub const K_END_MARK: i64 = 0x7f7f7f7f;

/// EAXLISTENERPROPERTIES (vsdk/snd/ds.h), 0x38 bytes; checked against the C++'s sizeof at the first use.
#[repr(C)]
pub struct EaxListenerProps {
    pub l_room: c_int,
    pub l_room_hf: c_int,
    pub fl_room_rolloff_factor: f32,
    pub fl_decay_time: f32,
    pub fl_decay_hf_ratio: f32,
    pub l_reflections: c_int,
    pub fl_reflections_delay: f32,
    pub l_reverb: c_int,
    pub fl_reverb_delay: f32,
    pub dw_environment: u32,
    pub fl_environment_size: f32,
    pub fl_environment_diffusion: f32,
    pub fl_air_absorption_hf: f32,
    pub dw_flags: u32,
}
const _: () = assert!(core::mem::size_of::<EaxListenerProps>() == 0x38);

extern "C" {
    pub static ft_cpp: FtCpp;
    pub static ft_consts: [i64; K_END + 1];
    pub fn ft_host() -> c_int;
    pub fn ft_experimental() -> c_int;
    // gameopts
    pub fn ft_set_camera_zoom_max(v: f32);
    pub fn ft_skip_intro_movies();
    pub fn ft_resolution_height() -> c_int;
    pub fn ft_set_print_screen_targa();
    // levelreverb
    pub fn ft_reverb_read(name: *const c_char, text: *mut c_char, max: c_int, n: *mut c_int) -> c_int;
    pub fn ft_snd_is_eax_enabled() -> c_int;
    #[cfg_attr(feature = "retired_host_features", link_name = "_Z22eax_set_listener_propsP21EAXLISTENERPROPERTIES")] pub fn ft_eax_set_listener_props(p: *mut c_void);
    // cheats
    pub fn ft_key_parse(name: *const c_char) -> c_int;
    pub fn ft_gameseq_state_cur() -> c_int;
    pub fn ft_party_gold() -> *mut c_int;
    pub fn ft_cur_player_skill_points() -> *mut c_int;
    pub fn ft_has_cur_character() -> c_int;
    // widescreen
    pub fn ft_interface_cur_screen() -> c_int;
    pub fn ft_game_mouse_x() -> *mut c_int;
    pub fn ft_gr_aspect() -> *mut f32;
    pub fn ft_gr_mode() -> c_int;
    // hires
    #[cfg_attr(feature = "retired_host_features", link_name = "rs_files_packfile_find")] pub fn ft_packfile_find(filename: *const c_char) -> *mut c_void;
    pub fn ft_packfile_read_header(entry: *mut c_void, hdr: *mut u8, n: c_int) -> c_int;
    pub fn ft_bm_real_size(index: c_int, w: *mut c_int, h: *mut c_int);
    pub fn ft_file_find_any(name: *const c_char) -> c_int;
    pub fn ft_font_filename(f: *mut c_void) -> *const c_char;
    pub fn ft_font_atlas(f: *mut c_void, w: *mut c_int, h: *mut c_int);
    pub fn ft_font_set_bm(f: *mut c_void, bm: c_int);
    // autosave
    pub fn ft_game_flags() -> c_int;
    pub fn ft_game_flags_or(bits: c_int);
    pub fn ft_gameseq_state_pending() -> c_int;
    pub fn ft_game_frozen() -> c_int;
    pub fn ft_savegame_pending_load() -> c_int;
    pub fn ft_ui_input_locked() -> c_int;
    pub fn ft_ui_using_item() -> c_int;
    pub fn ft_cur_level_index() -> c_int;
    pub fn ft_level_filename() -> *const c_char;
    pub fn ft_level_time() -> f32;
    pub fn ft_reported_frametime() -> f32;
    pub fn ft_conversation_save_state();
    pub fn ft_savegame_write(filename: *const c_char, description: *const c_char) -> c_int;
    pub fn ft_hud_message_free() -> c_int;
    pub fn ft_find_saves(each: unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, time: i64), ctx: *mut c_void) -> c_int;
    // display
    pub fn ft_interface_view_fov() -> *mut f32;
    pub fn ft_min_reported_frametime() -> *mut f32;
    pub fn ft_max_reported_frametime() -> f32;
    pub fn ft_realtime_ticker() -> c_int;
    pub fn ft_fps() -> f32;
    pub fn ft_levelrender_list_cap() -> c_int;
    pub fn ft_levelrender_counts(sorted: *mut c_int, opaque: *mut c_int, attach: *mut c_int);
    // exp_hooks
    pub fn ft_module_frames();
    pub fn ft_instrument_frames();
    pub fn ft_module_level_loaded(ok: c_int);
    pub fn ft_instrument_level_loaded(ok: c_int);
}

/// A C string literal.
macro_rules! cs {
    ($s:literal) => {
        concat!($s, "\0").as_ptr() as *const core::ffi::c_char
    };
}

/// ft_consts[i].
#[inline]
pub unsafe fn k(i: usize) -> i64 {
    ft_consts[i]
}
