//! Round 12 of the parallel Rust port (2026-12-20): the main loop and the crash handler. Notes: src/rust/notes/main_loop.md.
//!
//! The functions of game/summoner.cpp (WinMain, MainLoop, LoadSettings, GameInit, setup_data_paths, cmdline_read_params,
//! game_cleanup, game_shutdown_systems, summoner.cfg, launch_updater, the console commands gamma / play_sound / stop_sound),
//! three of game/gameplay.cpp (state_game_frame, game_render_frame, level_load), frametime_wait_us of vsdk/frametime.cpp
//! (FIXED_BUILD code, not original) and vsdk/unnamed_exceptionhandler_0x5419a0.cpp (RecordExceptionInfo, hprintf and the
//! static helpers clang inlines into RecordExceptionInfo).
//!
//! Each `rs_main_loop_<name>` export behaves as the C++ function of the 64-bit experimental build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD, EXPERIMENTAL_BUILD, REBUILT_OPENGL, MODERN_BUILD), as read in the clang x64
//! assembly of the units (2026-12-20). Details that clang's code decides and the Rust keeps:
//! - Arguments are evaluated left to right (snd_init: os_get_main_wnd before the -dsinit test; gr_init: exp_ini_int,
//!   then os_get_main_wnd).
//! - Summoner_options is read raw from summoner.cfg, so its bools can hold any byte: gr_init's `cfg_34 ? true : false` is
//!   the sign-extended byte converted to float (movsbl / cvtsi2ss), `if (eax)` in summoner_cfg_load is `byte == 1`, the
//!   pxo flags are `(flags & ~3) - cfg_3c + 2` with the byte value; "loaded" is the unsigned test `size > 0x3f` (a
//!   negative size from File::size counts as loaded).
//! - GameInit's "SYSTEM INIT TIME" is `(double)(t1 - t0) * (double)0.001f`, not rounded to float.
//! - The camera shake adds are single float adds; the matrix product is the C++ `matrix::operator*` through a shim.
//!
//! Data stays C++'s and is reached through the table `main_loop_d` (engine/rust/main_loop_rust.h: several names are
//! macros into structures). Three function-local statics and the wait timer's file statics are the Rust's own (the C++
//! keeps its copies for the reference bodies): `fog_text_timer` (game_render_frame), `listener_velocity`
//! (state_game_frame), `been_here` (RecordExceptionInfo), and frametime_wait_us' timer handle. Every call out of the units
//! goes through an `extern "C"` shim `rs_main_loop_cb_*` (modern/rust_main_loop.cpp), except the C runtime (sprintf,
//! printf, _stricmp, strstr, strcpy, strcat, strrchr) and the read-only Win32 calls of the crash handler; the crash
//! handler's log file (create, seek, write, close) and its clock go through shims so the check mode can record them.
//! Calls between the module's own functions are plain Rust calls (counted).

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, static_mut_refs)]

/// The decisions of the module worth a host test (cargo test builds only these: the game part refers to C++ globals and
/// shims that a host test does not link).
pub mod maths {
    /// summoner_cfg_load's "loaded": the unsigned test `size > 0x3f` (clang: cmpl $0x3f / ja), so a negative size counts.
    pub fn cfg_loaded(size: i32) -> bool {
        (size as u32) > 0x3f
    }
    /// summoner_cfg_load's pxo flags from the raw cfg_3c byte: `(flags & ~3) - b + 2`.
    pub fn pxo_flags(flags: u32, b: u8) -> u32 {
        (flags & !3u32).wrapping_sub(b as u32).wrapping_add(2)
    }
    /// LoadSettings' gr_init argument `cfg_34 ? true : false` as clang passes it: the sign-extended byte as a float.
    pub fn cfg34_arg(b: u8) -> f32 {
        b as i8 as i32 as f32
    }
}

#[cfg(test)]
mod tests {
    use super::maths::*;
    #[test]
    fn cfg_decisions() {
        assert!(cfg_loaded(0x40) && !cfg_loaded(0x3f) && !cfg_loaded(0) && cfg_loaded(-1));
        assert_eq!(pxo_flags(0xf0, 1), 0xf1);
        assert_eq!(pxo_flags(0xf3, 0), 0xf2);
        assert_eq!(pxo_flags(0xf3, 2), 0xf0);
        assert_eq!(cfg34_arg(1), 1.0);
        assert_eq!(cfg34_arg(0), 0.0);
        assert_eq!(cfg34_arg(0xff), -1.0);
        assert_eq!(cfg34_arg(2), 2.0);
    }
}

#[cfg(not(test))]
pub use game::*;

/// The game part (not built by cargo test).
#[cfg(not(test))]
mod game {
use super::maths;
use core::ffi::{c_char, c_int, c_void, VaList};
use core::ptr::{addr_of_mut, null, null_mut};

pub const C_STATE_GAME_FRAME: usize = 0;
pub const C_GAME_RENDER_FRAME: usize = 1;
pub const C_LEVEL_LOAD: usize = 2;
pub const C_LOAD_SETTINGS: usize = 3;
pub const C_GAME_INIT: usize = 4;
pub const C_SETUP_DATA_PATHS: usize = 5;
pub const C_GAME_CLEANUP: usize = 6;
pub const C_CMD_PLAY_SOUND: usize = 7;
pub const C_SUMMONER_CFG_LOAD: usize = 8;
pub const C_LAUNCH_UPDATER: usize = 9;
pub const C_CMD_GAMMA: usize = 10;
pub const C_CMDLINE_READ_PARAMS: usize = 11;
pub const C_SUMMONER_CFG_SAVE: usize = 12;
pub const C_CMD_STOP_SOUND: usize = 13;
pub const C_MAIN_LOOP: usize = 14;
pub const C_CONSOLE_SOUND_STOP: usize = 15;
pub const C_WIN_MAIN: usize = 16;
pub const C_GAME_SHUTDOWN_SYSTEMS: usize = 17;
pub const C_MODERN_CRASH_FILTER: usize = 18;
pub const C_FRAMETIME_WAIT_US: usize = 19;
pub const C_MEM_TIME_FRAMETIME_WAIT_US: usize = 20;
pub const C_RECORD_EXCEPTION_INFO: usize = 21;
pub const C_HPRINTF: usize = 22;
pub const C_COUNT: usize = 23;

rs_counters!(rs_main_loop_counters, MainLoopCounters, C_COUNT);

/// SummonerOptions (summoner.h), 0x40 bytes; bools as bytes (the struct is read raw from summoner.cfg).
#[repr(C)]
pub struct SummonerOptions {
    pub sfx_volume: f32,      // 0x00
    pub music_volume: f32,    // 0x04
    pub eax: u8,              // 0x08
    pub invert_camera: u8,    // 0x09
    pub unk_0a: u8,
    pub unk_0b: u8,
    pub combat_flag: u8,      // 0x0c
    pub solo_confirm: u8,     // 0x0d
    pub _pad0: [u8; 2],
    pub dialogue_camera: i32, // 0x10
    pub detail_14: i32,       // 0x14
    pub detail_18: i32,       // 0x18
    pub texture_quality: i32, // 0x1c
    pub lightmaps_off: u8,    // 0x20
    pub cfg_21: u8,
    pub _pad1: [u8; 2],
    pub detail_24: i32,       // 0x24
    pub fog_quality: i32,     // 0x28
    pub antialias: u8,        // 0x2c
    pub _pad2: [u8; 3],
    pub gamma_correction: f32, // 0x30
    pub cfg_34: u8,           // 0x34
    pub _pad3: [u8; 3],
    pub camera_speed: f32,    // 0x38
    pub cfg_3c: u8,           // 0x3c
    pub _pad4: [u8; 3],
}
const _: () = assert!(core::mem::size_of::<SummonerOptions>() == 0x40);

/// The C++ data table (engine/rust/main_loop_rust.h, struct main_loop_data; the glue asserts its size).
#[repr(C)]
pub struct MainLoopData {
    pub game_flags: *mut i32,
    pub mp_netgame_state: *mut i32,
    pub d3d_use_vertex_buffer: *mut u8,
    pub d3d_vertex_buffer_pos: *mut i32,
    pub levelrender_d3d_vertex_buffer_pos: *mut i32,
    pub level_session_time: *mut f32,
    pub level_time: *mut f32,
    pub reported_frametime: *mut f32,
    pub camera_view_pos: *mut f32,
    pub camera_view_orient: *mut f32,
    pub camera_fov: *mut f32,
    pub cutscene_active_count: *mut i32,
    pub cutscene_frametime: *mut f32,
    pub player_input: *mut u32,
    pub gameplay_no_render_60a630: *mut i32,
    pub move_target_decal_visible: *mut u8,
    pub Render_3d_obstacles: *mut u8,
    pub cursor_visible: *mut u8,
    pub font_small: *mut i32,
    pub font_main: *mut i32,
    pub font_bones_small: *mut i32,
    pub level_mem: [*mut i32; 8],
    pub level_filename: *mut c_char,
    pub level_script_name: *mut c_char,
    pub level_prev_filename: *mut c_char,
    pub level_is_town: *mut u8,
    pub level_load_num_steps: *mut i32,
    pub level_load_start_time: *mut i32,
    pub paths: [*mut i32; 19],
    pub resolution_index: *mut i32,
    pub cmdline_directsound3d: *mut u8,
    pub cmdline_flag_60ad6d: *mut u8,
    pub cmdline_flag_60ad6e: *mut u8,
    pub cmdline_eax: *mut u8,
    pub cmdline_pack: *mut u8,
    pub console_sound_handle: *mut i32,
    pub console_sound_buffer: *mut i32,
    pub options: *mut SummonerOptions,
    pub resolution_table: *mut u32,
    pub mp_net_port: *mut u16,
    pub ci_root_to_position: *mut u8,
    pub S3d_load_lightmaps: *mut u8,
    pub gr_antialias_enabled: *mut u8,
    pub pxo_cfg_flags: *mut u32,
    pub pxo_run_updater_on_exit: *mut i32,
    pub calling_a_command_function: *mut i32,
    pub doing_help_for_comand: *mut i32,
    pub checking_status_for_command: *mut i32,
    pub command_argument_float: *mut f32,
    pub string_buffer: *mut c_char,
    pub next_arg: *mut c_char,
    pub cmdline: [*mut c_void; 9],
}

// paths[] order (the glue's table)
const P_ROOT: usize = 0;
const P_DATA: usize = 1;
const P_MULTICACHE: usize = 2;
const P_INTERFACE: usize = 3;
const P_MAPS_CHARACTERS: usize = 4;
const P_MAPS_EFFECTS: usize = 5;
const P_MAPS_ITEMS: usize = 6;
const P_MAPS_LEVELS: usize = 7;
const P_TABLES: usize = 8;
const P_MODELS_LEVELS: usize = 9;
const P_MODELS_LEVELS_COPY: usize = 10;
const P_SCRIPTS: usize = 11;
const P_TABLES_CHARACTERINFO: usize = 12;
const P_INTERNAL: usize = 13;
const P_INTERNAL_COPY: usize = 14;
const P_PLAYERS: usize = 15;
const P_SAVEGAME: usize = 16;
const P_TABLES_LEVELS: usize = 17;
const P_MOVIES: usize = 18;

// cmdline[] order
const CL_PORT: usize = 0;
const CL_DIRECTSOUND3D: usize = 1;
const CL_EAX: usize = 2;
const CL_PACK: usize = 3;
const CL_DIRECT3D: usize = 5;
const CL_800: usize = 6;
const CL_1024: usize = 7;
const CL_DSINIT: usize = 8;

const GF_SINGLE_PLAYER: i32 = 0x1;
const GF_MULTIPLAYER: i32 = 0x2;
const GF_CUTSCENE: i32 = 0x20;
const GF_CONVERSATION: i32 = 0x100;
const GF_NO_RENDER: i32 = 0x400;
const GF_NO_CLEAR: i32 = 0x4000;

const GR_GLIDE: i32 = 0x67;
const GR_DIRECT3D: i32 = 0x66;
const GR_OPENGL: i32 = 0x68;

const ARG_FLOAT: i32 = 0x10;
const ARG_STRING: i32 = 0x02;
const PATH_ANY: i32 = 0x98967f;

/// File, 0x118 bytes, align 8 (helper_a's device 1: file_objects_File_ctor / _dtor; its members through our shims).
#[repr(C, align(8))]
pub struct FileStore(pub [u8; 0x118]);

macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *const c_char
    };
}

extern "C" {
    static main_loop_d: MainLoopData;

    // The File frame object: helper_a's device 1 (file_objects_File_ctor / _dtor, modern/rust_file_objects.cpp).
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_file_objects_File_ctor")] fn file_objects_File_ctor(p: *mut FileStore);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_file_objects_File_dtor")] fn file_objects_File_dtor(p: *mut FileStore);

    // The C runtime
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strstr(a: *const c_char, b: *const c_char) -> *mut c_char;
    fn strcpy(a: *mut c_char, b: *const c_char) -> *mut c_char;
    fn strcat(a: *mut c_char, b: *const c_char) -> *mut c_char;
    fn strrchr(a: *const c_char, c: c_int) -> *mut c_char;
    fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;

    // ---- the shims (modern/rust_main_loop.cpp) ----
    // MainLoop / WinMain
    fn rs_main_loop_cb_atexit_nop();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_os_poll")] fn rs_main_loop_cb_os_poll();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_game_tick")] fn rs_main_loop_cb_GameTick() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_host_display_init")] fn rs_main_loop_cb_modern_host_init();
    fn rs_main_loop_cb_modern_host() -> bool;
    fn rs_main_loop_cb_cd_select_drive();
    fn rs_main_loop_cb_set_crash_filter(f: unsafe extern "system" fn(*mut c_void) -> i32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_main_loop_RecordExceptionInfo")] fn rs_main_loop_cb_RecordExceptionInfo(data: *mut c_void, message: *const c_char) -> c_int;
    // LoadSettings
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_os_init")] fn rs_main_loop_cb_os_init(a: *const c_char, b: *const c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_harness_agent_init")] fn rs_main_loop_cb_modern_agent_init();
    fn rs_main_loop_cb_modern_repro_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z23modern_plant_crash_initv")] fn rs_main_loop_cb_modern_plant_crash_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_host_keys_init")] fn rs_main_loop_cb_modern_keys_init();
    fn rs_main_loop_cb_os_registry_set_app_key(a: *const c_char, b: *const c_char);
    fn rs_main_loop_cb_os_registry_write_dword(sec: *const c_char, key: *const c_char, v: u32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_reg_read_dword")] fn rs_main_loop_cb_os_registry_read_dword(sec: *const c_char, key: *const c_char, out: *mut u32, def: u32) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_reg_read_string")] fn rs_main_loop_cb_os_registry_read_string(sec: *const c_char, key: *const c_char, out: *mut c_char, def: *const c_char);
    fn rs_main_loop_cb_os_registry_write_string(sec: *const c_char, key: *const c_char, v: *const c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_clp_found")] fn rs_main_loop_cb_cmdline_found(p: *mut c_void) -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_clp_get_arg_int")] fn rs_main_loop_cb_cmdline_get_arg_int(p: *mut c_void) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_cmdline_init")] fn rs_main_loop_cb_cmdline_init(a: bool, b: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_timer_init")] fn rs_main_loop_cb_timer_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_file_init")] fn rs_main_loop_cb_file_init(a: *const c_char, b: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_localize_init")] fn rs_main_loop_cb_localize_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_cd_check")] fn rs_main_loop_cb_CdCheck();
    fn rs_main_loop_cb_effects_load_bases();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z18nw_init_networkingt")] fn rs_main_loop_cb_nw_init_networking(port: u16);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_key_init")] fn rs_main_loop_cb_key_init(a: c_int, b: bool);
    fn rs_main_loop_cb_bm_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_mouse_init")] fn rs_main_loop_cb_mouse_init(w: c_int, h: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_os_get_main_wnd")] fn rs_main_loop_cb_os_get_main_wnd() -> *mut c_void;
    fn rs_main_loop_cb_snd_init(wnd: *mut c_void, rate: c_int, bits: c_int, ch: c_int, ds3d: bool, eax: bool, nosnd: bool, dsinit: bool);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_game_frame_sounds_parse_table")] fn rs_main_loop_cb_sounds_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ci_ca_system_init")] fn rs_main_loop_cb_ca_system_init(n: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_engine_misc_init_char_types")] fn rs_main_loop_cb_init_char_types(n: c_int);
    fn rs_main_loop_cb_log_direct3d();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z11exp_ini_intPKcS0_i")] fn rs_main_loop_cb_exp_ini_int(sec: *const c_char, key: *const c_char, def: c_int) -> c_int;
    fn rs_main_loop_cb_gr_init(w: c_int, h: c_int, renderer: c_int, mode: c_int, wnd: *mut c_void, cfg34: f32, b: bool);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_widgets_ui_init")] fn rs_main_loop_cb_ui_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ca_mesh_load_reflection_map")] fn rs_main_loop_cb_gr_load_reflection_map();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_mouse_move_to")] fn rs_main_loop_cb_mouse_move_to(x: c_int, y: c_int);
    fn rs_main_loop_cb_ui_button_color_set(i: c_int, r: c_int, g: c_int, b: c_int, a: c_int);
    fn rs_main_loop_cb_ui_window_color_set(i: c_int, r: c_int, g: c_int, b: c_int, a: c_int);
    fn rs_main_loop_cb_file_make_path(id: c_int, name: *const c_char, out: *mut c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_engine_misc_vif_records_reset")] fn rs_main_loop_cb_vif_records_reset();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfx_lines_set_buffered")] fn rs_main_loop_cb_gr_set_use_buffered_alpha_polys(on: bool);
    // setup_data_paths
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_file_add_path")] fn rs_main_loop_cb_file_add_path(dir: *const c_char, exts: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_host_display_save_folder")] fn rs_main_loop_cb_modern_save_folder() -> *const c_char;
    // GameInit
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z21exp_game_options_initv")] fn rs_main_loop_cb_exp_game_options_init();
    fn rs_main_loop_cb_exp_repro_game_seed() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_os_seed_random")] fn rs_main_loop_cb_os_seed_random(seed: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_load_font")] fn rs_main_loop_cb_gr_load_font(name: *const c_char, n: c_int) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_engine_misc_console_set_font")] fn rs_main_loop_cb_console_set_font(f: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_fade_in")] fn rs_main_loop_cb_gr_fade_in(n: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_level_load_gameplay_load_cursors")] fn rs_main_loop_cb_gameplay_load_cursors();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_effect_stream_init")] fn rs_main_loop_cb_effect_stream_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_handle_slots_reset_thunk")] fn rs_main_loop_cb_handle_slots_reset_thunk();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_editor_files_editor_dialog_init")] fn rs_main_loop_cb_editor_dialog_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_timer_get")] fn rs_main_loop_cb_timer_get(scale: c_int) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_game_frame_spells_parse_table")] fn rs_main_loop_cb_spells_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_items_init")] fn rs_main_loop_cb_items_init();
    fn rs_main_loop_cb_alt_textures_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_characterinfo_characterinfo_load_party")] fn rs_main_loop_cb_characterinfo_load_party(path: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_game_frame_experience_parse_table")] fn rs_main_loop_cb_experience_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_fx_shadows_init")] fn rs_main_loop_cb_shadows_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_levels_cutscene_parse_table")] fn rs_main_loop_cb_cutscene_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_objects_init")] fn rs_main_loop_cb_objects_init();
    fn rs_main_loop_cb_shadows_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_party_lists_init")] fn rs_main_loop_cb_party_lists_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ai_global_init")] fn rs_main_loop_cb_ai_global_init();
    fn rs_main_loop_cb_conversation_db_alloc_storage();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_levels_script_filenames_parse_table")] fn rs_main_loop_cb_script_filenames_parse_table();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_console_saves_savegame_alloc")] fn rs_main_loop_cb_savegame_alloc();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z21pxo_read_config_thunkv")] fn rs_main_loop_cb_pxo_read_config_thunk();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_gameseq_init")] fn rs_main_loop_cb_gameseq_init();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_gameseq_set_state")] fn rs_main_loop_cb_gameseq_set_state(s: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_level_load_game_pause_count_inc")] fn rs_main_loop_cb_game_pause_count_inc();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_game_frame_music_feedback_parse_tables")] fn rs_main_loop_cb_music_feedback_parse_tables();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_init_global")] fn rs_main_loop_cb_interface_init_global();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_automap_clear_all")] fn rs_main_loop_cb_automap_clear_all();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_set_gamma")] fn rs_main_loop_cb_gr_set_gamma(g: f32);
    fn rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_options_apply_detail")] fn rs_main_loop_cb_options_apply_detail();
    fn rs_main_loop_cb_set_current_mempool_hero(k: c_int);
    fn rs_main_loop_cb_character_load_hero(k: c_int, lods: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_characterinfo_chain_config_reset_defaults")] fn rs_main_loop_cb_chain_config_reset_defaults();
    // game_cleanup / game_shutdown_systems
    fn rs_main_loop_cb_conversation_db_free();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_object_life_empty_function")] fn rs_main_loop_cb_empty_function();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_cutscene_shutdown_stub")] fn rs_main_loop_cb_cutscene_shutdown_stub();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_fx_fx_shutdown")] fn rs_main_loop_cb_fx_shutdown();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_item_types_free")] fn rs_main_loop_cb_item_types_free();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_spells_spells_free_strings")] fn rs_main_loop_cb_spells_free_strings();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_objects_free_all_thunk")] fn rs_main_loop_cb_objects_free_all_thunk();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_debug_noop_cleanup")] fn rs_main_loop_cb_debug_noop_cleanup();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_reset_state")] fn rs_main_loop_cb_interface_reset_state();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_level_load_alt_textures_free")] fn rs_main_loop_cb_alt_textures_free();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ci_ca_system_close")] fn rs_main_loop_cb_ca_system_close();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_bitmaps_close")] fn rs_main_loop_cb_bm_close();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_close")] fn rs_main_loop_cb_gr_close();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_sound_lib_snd_close")] fn rs_main_loop_cb_snd_close();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_os_close_main_window")] fn rs_main_loop_cb_os_close_main_window();
    // summoner.cfg and the File members
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_File_open")] fn rs_main_loop_cb_file_open(f: *mut FileStore, name: *const c_char, mode: c_int, path: c_int) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_File_size")] fn rs_main_loop_cb_file_size(f: *mut FileStore, name: *const c_char, path: c_int) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_File_read")] fn rs_main_loop_cb_file_read(f: *mut FileStore, buf: *mut c_void, n: c_int, a: c_int, b: c_int) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_File_write")] fn rs_main_loop_cb_file_write(f: *mut FileStore, buf: *const c_void, n: c_int);
    fn rs_main_loop_cb_file_close(f: *mut FileStore);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_File_find")] fn rs_main_loop_cb_file_find(f: *mut FileStore, name: *const c_char, path: c_int) -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_get_video_memory_mb")] fn rs_main_loop_cb_gr_get_video_memory_mb() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z20snd_set_group_volumeif")] fn rs_main_loop_cb_snd_set_group_volume(g: c_int, v: f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_sound_music_set_volume")] fn rs_main_loop_cb_music_set_volume(v: f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z18snd_is_eax_enabledv")] fn rs_main_loop_cb_snd_is_eax_enabled() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z18eax_restore_reverbv")] fn rs_main_loop_cb_eax_restore_reverb();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z15eax_mute_reverbv")] fn rs_main_loop_cb_eax_mute_reverb();
    // launch_updater
    fn rs_main_loop_cb_file_get_full_dir(path: c_int, out: *mut c_char);
    fn rs_main_loop_cb_create_process(cmd: *mut c_char, si: *mut c_void, pi: *mut c_void) -> c_int;
    // the console commands
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_console_saves_process_command")] fn rs_main_loop_cb_process_command(types: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_engine_misc_print_to_console")] fn rs_main_loop_cb_print_to_console(text: *const c_char, flags: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfile_file_change_ext")] fn rs_main_loop_cb_file_change_ext(out: *mut c_char, name: *const c_char, ext: *const c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z14snd_get_handlePKcfffib")] fn rs_main_loop_cb_snd_get_handle(name: *const c_char, a: f32, b: f32, c: f32, d: c_int, e: bool) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z17snd_play_streamediff")] fn rs_main_loop_cb_snd_play_streamed(h: c_int, v: f32, p: f32) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z14snd_is_playingi")] fn rs_main_loop_cb_snd_is_playing(h: c_int) -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z8snd_stopi")] fn rs_main_loop_cb_snd_stop(h: c_int);
    // state_game_frame
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_level_load_game_is_paused")] fn rs_main_loop_cb_game_is_paused() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gameplay_party_check_all_dead")] fn rs_main_loop_cb_party_check_all_dead();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_player_input_frame")] fn rs_main_loop_cb_player_input_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_cutscene_sequence_update")] fn rs_main_loop_cb_cutscene_sequence_update();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_automap_reveal_around_party")] fn rs_main_loop_cb_automap_reveal_around_party();
    fn rs_main_loop_cb_cur_character_layer() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_level_set_current_layer")] fn rs_main_loop_cb_level_set_current_layer(layer: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z19snd_change_listenerP7vector3S0_P6matrix")] fn rs_main_loop_cb_snd_change_listener(pos: *mut f32, vel: *mut f32, orient: *mut f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_reset_clip")] fn rs_main_loop_cb_gr_reset_clip();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_clear")] fn rs_main_loop_cb_gr_clear();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vfx_get_camera")] fn rs_main_loop_cb_vfx_get_camera(pos: *mut f32, rot: *mut f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_vq_q_to_matrix_b")] fn rs_main_loop_cb_quaternion_to_matrix_b(q: *const f32, out: *mut f32);
    fn rs_main_loop_cb_matrix_mul(out: *mut f32, a: *const f32, b: *const f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_scene_effects_shadow_list_clear")] fn rs_main_loop_cb_shadow_list_clear();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_set_view_clip")] fn rs_main_loop_cb_interface_set_view_clip();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr3d_setup_3d")] fn rs_main_loop_cb_gr_setup_3d(orient: *mut f32, pos: *mut f32, fov: f32, a: bool, b: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_fx_fx_frame")] fn rs_main_loop_cb_fx_frame(ft: f32, paused: bool);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ls_common_level_script_frame")] fn rs_main_loop_cb_level_script_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_cutscene_events_frame")] fn rs_main_loop_cb_cutscene_events_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_objects_do_frame")] fn rs_main_loop_cb_objects_do_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_game_misc_cutscene_script_entries_frame")] fn rs_main_loop_cb_cutscene_script_entries_frame();
    fn rs_main_loop_cb_conversation_active_frame() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z13mp_game_framev")] fn rs_main_loop_cb_mp_game_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gameplay_update_cursor")] fn rs_main_loop_cb_gameplay_update_cursor();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_hover_tint_set_object")] fn rs_main_loop_cb_hover_tint_set_object(o: *mut c_void, r: f32, g: f32, b: f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_hover_tint_set_character")] fn rs_main_loop_cb_hover_tint_set_character(o: *mut c_void, r: f32, g: f32, b: f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_get_screen")] fn rs_main_loop_cb_interface_get_screen() -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_world_mouse_frame")] fn rs_main_loop_cb_world_mouse_frame(input: *mut u32, pos: *mut f32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_game_draw_leader_marker")] fn rs_main_loop_cb_game_draw_leader_marker();
    fn rs_main_loop_cb_frame_sleep_when_inactive(a: c_int, b: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ls_common_level_apply_pending_change")] fn rs_main_loop_cb_level_apply_pending_change();
    // game_render_frame
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_scene_effects_move_target_draw_decal")] fn rs_main_loop_cb_move_target_draw_decal();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_screen_is_fullscreen")] fn rs_main_loop_cb_interface_screen_is_fullscreen() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_levelrender_render_scene")] fn rs_main_loop_cb_levelrender_render_scene();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_scene_effects_obstacles_debug_render")] fn rs_main_loop_cb_obstacles_debug_render();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z24gr_d3d_invert_depth_testv")] fn rs_main_loop_cb_gr_d3d_invert_depth_test();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_interface_draw")] fn rs_main_loop_cb_interface_draw();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z25gr_d3d_restore_depth_testv")] fn rs_main_loop_cb_gr_d3d_restore_depth_test();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_editor_world_frame")] fn rs_main_loop_cb_script_editor_frame();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z23empty_frame_hook_40acc0v")] fn rs_main_loop_cb_empty_frame_hook_40acc0();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_gt_valid")] fn rs_main_loop_cb_gametimer_valid(t: *mut i32) -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_gt_GetElapsedTime")] fn rs_main_loop_cb_gametimer_elapsed_time(t: *mut i32) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_gt_SetTimeout")] fn rs_main_loop_cb_gametimer_set_timeout(t: *mut i32, ms: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_mem_time_gt_invalidate")] fn rs_main_loop_cb_gametimer_invalidate(t: *mut i32);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_levelrender_get_flag_22fb6f7")] fn rs_main_loop_cb_levelrender_get_flag_22fb6f7() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_fog_get_near_current")] fn rs_main_loop_cb_fog_get_near_current() -> f32;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_render_scene_fog_get_far_current")] fn rs_main_loop_cb_fog_get_far_current() -> f32;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gr2d_set_color")] fn rs_main_loop_cb_gr_set_color(r: c_int, g: c_int, b: c_int, a: c_int);
    fn rs_main_loop_cb_gr_string(x: c_int, y: c_int, text: *const c_char, font: c_int);
    // level_load
    fn rs_main_loop_cb_cd_has_level_data() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_files_cd_prompt_disc2")] fn rs_main_loop_cb_cd_prompt_disc2();
    fn rs_main_loop_cb_packfile_add(name: *const c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_bitmaps_set_mark")] fn rs_main_loop_cb_bm_set_mark();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_engine_misc_vif_reset_all")] fn rs_main_loop_cb_vif_reset_all();
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z17snd_level_page_inv")] fn rs_main_loop_cb_snd_level_page_in();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_world_pick_reset")] fn rs_main_loop_cb_world_pick_reset();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ui_core_ui_model_lights_reset")] fn rs_main_loop_cb_ui_model_lights_reset();
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_tables_levels_level_script_read_town_characters")] fn rs_main_loop_cb_level_script_read_town_characters(script: *const c_char, is_town: *mut u8, nc: *mut c_int, nm: *mut c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_ls_core_level_script_load_steps")] fn rs_main_loop_cb_level_script_load_steps(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gameplay_loading_screen_load_bitmap")] fn rs_main_loop_cb_loading_screen_load_bitmap(models: c_int, b: c_int);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_localize_level_init")] fn rs_main_loop_cb_localize_level_init(name: *const c_char);
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_gameplay_level_load_files")] fn rs_main_loop_cb_level_load_files() -> bool;
    #[cfg_attr(feature = "retired_main_loop", link_name = "_Z16exp_level_loadedb")] fn rs_main_loop_cb_exp_level_loaded(ok: bool);
    // frametime_wait_us
    #[cfg_attr(feature = "retired_main_loop", link_name = "rs_input_os_timer_wait")] fn rs_main_loop_cb_timer_wait(ms: c_int);
    // the crash handler's log file and clock (recorded in check mode)
    fn rs_main_loop_cb_log_create(path: *const c_char) -> *mut c_void;
    fn rs_main_loop_cb_log_seek_end(h: *mut c_void);
    fn rs_main_loop_cb_log_write(h: *mut c_void, buf: *const c_char, n: u32);
    fn rs_main_loop_cb_log_close(h: *mut c_void);
    fn rs_main_loop_cb_system_time(ft: *mut u64);
}
use crate::glue::cfmt::{printf, sprintf};

#[inline(always)]
unsafe fn d() -> &'static MainLoopData {
    &main_loop_d
}
#[inline(always)]
unsafe fn opts() -> *mut SummonerOptions {
    d().options
}
#[inline(always)]
unsafe fn path(i: usize) -> i32 {
    *d().paths[i]
}
#[inline(always)]
unsafe fn cmdline_found(i: usize) -> bool {
    rs_main_loop_cb_cmdline_found(d().cmdline[i])
}
#[inline(always)]
unsafe fn res(i: i32, k: usize) -> u32 {
    *d().resolution_table.add(i as usize * 2 + k)
}

// =====================================================================================================================
// game/summoner.cpp
// =====================================================================================================================

/// 0x43d520 cmd_gamma: only stores the value.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cmd_gamma() {
    count(C_CMD_GAMMA);
    let d = d();
    if *d.calling_a_command_function != 0 {
        rs_main_loop_cb_process_command(ARG_FLOAT); console_stop!();
        (*opts()).gamma_correction = *d.command_argument_float;
    }
    if *d.doing_help_for_comand != 0 {
        sprintf!(d.string_buffer, cs!("Usage: %s [float]\nSets %s to the specified value.\n"), cs!("gamma"),
                cs!("Summoner_options.gamma_correction"));
        rs_main_loop_cb_print_to_console(d.string_buffer, 0);
    }
    if *d.checking_status_for_command != 0 {
        sprintf!(d.string_buffer, cs!("%s is %f\n"), cs!("gamma"), (*opts()).gamma_correction as f64);
        rs_main_loop_cb_print_to_console(d.string_buffer, 0);
    }
}

/// 0x43d5e0 cmd_play_sound: the File is built before process_command and destroyed at the end of the block.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cmd_play_sound() {
    count(C_CMD_PLAY_SOUND);
    let d = d();
    if *d.calling_a_command_function != 0 {
        let mut name = [0 as c_char; 64];
        let mut slot = core::mem::MaybeUninit::<FileStore>::uninit();
        let f = slot.as_mut_ptr();
        file_objects_File_ctor(f);
        rs_main_loop_cb_process_command(ARG_STRING); console_stop!();
        rs_main_loop_cb_file_change_ext(name.as_mut_ptr(), d.next_arg, cs!(".wav"));
        if !rs_main_loop_cb_file_find(f, name.as_ptr(), PATH_ANY) {
            let mut msg = [0 as c_char; 256];
            sprintf!(msg.as_mut_ptr(), cs!("Unable to locate sound %s\n"), name.as_ptr());
            rs_main_loop_cb_print_to_console(msg.as_ptr(), 0);
            *d.doing_help_for_comand = 1;
        } else {
            console_sound_stop();
            *d.console_sound_buffer = rs_main_loop_cb_snd_get_handle(name.as_ptr(), 5.0, 1.0, 1.0, 0, false);
            *d.console_sound_handle = rs_main_loop_cb_snd_play_streamed(*d.console_sound_buffer, 1.0, 0.0);
        }
        file_objects_File_dtor(f);
    }
    if *d.doing_help_for_comand != 0 {
        rs_main_loop_cb_print_to_console(cs!("Usage: play_sound <sound file>"), 0);
    }
}

unsafe fn console_sound_stop() {
    count(C_CONSOLE_SOUND_STOP);
    let d = d();
    if rs_main_loop_cb_snd_is_playing(*d.console_sound_handle) {
        rs_main_loop_cb_snd_stop(*d.console_sound_handle);
    }
    if *d.console_sound_buffer != 0 {
        *d.console_sound_buffer = 0;
    }
}

/// 0x43d710 console_sound_stop: the sound from snd_get_handle is forgotten, not released.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_console_sound_stop() {
    console_sound_stop();
}

/// 0x43d780 cmd_stop_sound: stops only the play_sound stream.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cmd_stop_sound() {
    count(C_CMD_STOP_SOUND);
    let d = d();
    if *d.calling_a_command_function != 0 {
        console_sound_stop();
    }
    if *d.doing_help_for_comand != 0 {
        rs_main_loop_cb_print_to_console(cs!("Usage: stop_sound"), 0);
    }
}

/// 0x43d7b0 MainLoop.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_MainLoop() -> c_int {
    main_loop()
}
unsafe fn main_loop() -> c_int {
    count(C_MAIN_LOOP);
    rs_main_loop_cb_atexit_nop();
    load_settings();
    game_init();
    loop {
        rs_main_loop_cb_os_poll();
        if rs_main_loop_cb_GameTick() == 3 {
            break;
        }
    }
    game_cleanup();
    game_shutdown_systems();
    0
}

/// 0x43d7f0 LoadSettings (FIXED_BUILD, REBUILT_OPENGL, MODERN_BUILD).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_LoadSettings() {
    load_settings();
}
unsafe fn load_settings() {
    count(C_LOAD_SETTINGS);
    let d = d();
    let mut height: u32 = 0;
    let mut width: u32 = 0;
    let mut card: u32 = 0;
    let mut card_key = [0 as c_char; 128];
    let mut install_path = [0 as c_char; 260];
    let mut soundcard = [0 as c_char; 1024];
    let mut card_name = [0 as c_char; 1024];

    rs_main_loop_cb_os_init(cs!("Volition"), cs!("Summoner"));
    rs_main_loop_cb_modern_agent_init();
    rs_main_loop_cb_modern_repro_init();
    rs_main_loop_cb_modern_plant_crash_init();
    rs_main_loop_cb_modern_keys_init();
    rs_main_loop_cb_os_registry_set_app_key(cs!("Volition"), cs!("Summoner"));
    cmdline_read_params();
    rs_main_loop_cb_os_registry_write_dword(cs!("Version"), cs!("Major"), 1);
    rs_main_loop_cb_os_registry_write_dword(cs!("Version"), cs!("Minor"), 40);
    rs_main_loop_cb_os_registry_write_dword(cs!("Version"), cs!("Build"), 0);

    // FIXED_BUILD: launcher ResolutionDefault (1024x768 when the registry holds nothing).
    rs_main_loop_cb_os_registry_read_dword(null(), cs!("Resolution Width"), &mut width, 1024);
    rs_main_loop_cb_os_registry_read_dword(null(), cs!("Resolution Height"), &mut height, 768);
    if cmdline_found(CL_800) {
        width = 800;
        height = 600;
    } else if cmdline_found(CL_1024) {
        width = 1024;
        height = 768;
    }
    let mut i: i32 = 0;
    while i < 3 {
        if width == res(i, 0) && height == res(i, 1) {
            *d.resolution_index = i;
            break;
        }
        i += 1;
    }
    // FIXED_BUILD: launcher CustomResolution: a size the table lacks goes into the 1024x768 slot.
    if i == 3 && width >= 640 && height >= 480 {
        *d.resolution_table.add(4) = width;
        *d.resolution_table.add(5) = height;
        *d.resolution_index = 2;
    }

    rs_main_loop_cb_timer_init();
    rs_main_loop_cb_file_init(null(), 1);
    setup_data_paths();
    rs_main_loop_cb_localize_init();
    rs_main_loop_cb_CdCheck();
    rs_main_loop_cb_effects_load_bases();
    rs_main_loop_cb_nw_init_networking(*d.mp_net_port);
    rs_main_loop_cb_key_init(0, true);
    rs_main_loop_cb_bm_init();
    let ri = *d.resolution_index;
    rs_main_loop_cb_mouse_init(res(ri, 0) as i32, res(ri, 1) as i32);

    let mut no_sound = false;
    if *d.cmdline_directsound3d == 0 && *d.cmdline_flag_60ad6d == 0 && *d.cmdline_flag_60ad6e == 0 && *d.cmdline_eax == 0 {
        rs_main_loop_cb_os_registry_read_string(null(), cs!("Soundcard"), soundcard.as_mut_ptr(), cs!("DirectSound"));
        if _stricmp(soundcard.as_ptr(), cs!("DirectSound")) == 0 {
        } else if _stricmp(soundcard.as_ptr(), cs!("EAX")) == 0 {
            *d.cmdline_eax = 1;
        } else if _stricmp(soundcard.as_ptr(), cs!("No Sound")) == 0 {
            no_sound = true;
        } else {
            _stricmp(soundcard.as_ptr(), cs!(""));
        }
    }
    let wnd = rs_main_loop_cb_os_get_main_wnd();
    let ds3d = *d.cmdline_directsound3d != 0;
    let eax = *d.cmdline_eax != 0;
    let dsinit = cmdline_found(CL_DSINIT);
    rs_main_loop_cb_snd_init(wnd, 44100, 16, 2, ds3d, eax, no_sound, dsinit);
    rs_main_loop_cb_sounds_parse_table();
    rs_main_loop_cb_ca_system_init(-1);
    *d.ci_root_to_position = 0;
    rs_main_loop_cb_init_char_types(0);

    let mut renderer = GR_OPENGL; // REBUILT_OPENGL
    rs_main_loop_cb_os_registry_read_dword(null(), cs!("Selected Video Card"), &mut card, u32::MAX);
    if card as i32 != -1 {
        sprintf!(card_key.as_mut_ptr(), cs!("Video Card %d"), card as i32);
        rs_main_loop_cb_os_registry_read_string(null(), card_key.as_ptr(), card_name.as_mut_ptr(), cs!("None"));
        if _stricmp(card_name.as_ptr(), cs!("None")) != 0 {
            if !strstr(card_name.as_ptr(), cs!("3DFX")).is_null() {
                renderer = GR_GLIDE;
            } else if !strstr(card_name.as_ptr(), cs!("Direct 3D")).is_null() {
                renderer = GR_DIRECT3D;
            }
        }
    }
    // Round 15 (owner, 2026-12-23): the 64-bit game has no Direct3D and no Glide; [Display] Renderer answers OpenGL (registry.rs).
    if cmdline_found(CL_DIRECT3D) {
        rs_main_loop_cb_log_direct3d();
    }
    // REBUILT_OPENGL && FIXED_BUILD: OpenGL in a window; Direct3D / Glide fullscreen unless [Display] Windowed=1.
    let ri = *d.resolution_index;
    let (w, h) = (res(ri, 0) as i32, res(ri, 1) as i32);
    let mode = if renderer == GR_OPENGL || rs_main_loop_cb_exp_ini_int(cs!("Display"), cs!("Windowed"), 0) != 0 { 200 } else { 201 };
    let wnd = rs_main_loop_cb_os_get_main_wnd();
    let cfg34 = maths::cfg34_arg((*opts()).cfg_34); // movsbl / cvtsi2ss
    rs_main_loop_cb_gr_init(w, h, renderer, mode, wnd, cfg34, false);
    rs_main_loop_cb_ui_init();
    rs_main_loop_cb_gr_load_reflection_map();
    let ri = *d.resolution_index;
    rs_main_loop_cb_mouse_move_to((res(ri, 0) / 2) as i32, (res(ri, 1) / 2) as i32);

    rs_main_loop_cb_ui_button_color_set(7, 255, 176, 0, 48);
    rs_main_loop_cb_ui_window_color_set(2, 96, 92, 88, 176);
    rs_main_loop_cb_ui_window_color_set(0, 128, 128, 128, 176);
    rs_main_loop_cb_ui_window_color_set(3, 96, 92, 88, 176);
    rs_main_loop_cb_ui_window_color_set(1, 48, 48, 48, 176);

    rs_main_loop_cb_file_make_path(0, null(), install_path.as_mut_ptr());
    rs_main_loop_cb_os_registry_write_string(null(), cs!("InstallPath"), install_path.as_ptr());
    rs_main_loop_cb_vif_records_reset();
    rs_main_loop_cb_gr_set_use_buffered_alpha_polys(true);
}

/// 0x43dc30 cmdline_read_params.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_cmdline_read_params() {
    cmdline_read_params();
}
unsafe fn cmdline_read_params() {
    count(C_CMDLINE_READ_PARAMS);
    let d = d();
    rs_main_loop_cb_cmdline_init(false, 0);
    *d.mp_net_port = 10234;
    if cmdline_found(CL_PORT) {
        *d.mp_net_port = rs_main_loop_cb_cmdline_get_arg_int(d.cmdline[CL_PORT]) as u16;
    }
    *d.cmdline_directsound3d = cmdline_found(CL_DIRECTSOUND3D) as u8;
    *d.cmdline_eax = cmdline_found(CL_EAX) as u8;
    *d.cmdline_pack = cmdline_found(CL_PACK) as u8;
}

/// 0x43dca0 setup_data_paths (MODERN_BUILD: the save folder of [Debug] TestSaves).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_setup_data_paths() {
    setup_data_paths();
}
unsafe fn setup_data_paths() {
    count(C_SETUP_DATA_PATHS);
    let p = &d().paths;
    let add = |dir: *const c_char, ext: *const c_char| rs_main_loop_cb_file_add_path(dir, ext);
    *p[P_ROOT] = add(cs!(""), cs!(".cfg .vpp .vcs .brw .arr .ico .sys .pre"));
    *p[P_DATA] = add(cs!("data"), cs!(".cfg"));
    add(cs!("data\\ca"), cs!(".mvf"));
    add(cs!("data\\fonts"), cs!(".vf .tga .vbm"));
    add(cs!("data\\pack\\svfs"), cs!(".svf"));
    *p[P_MULTICACHE] = add(cs!("multicache"), cs!(".cfg .pcx"));
    *p[P_INTERFACE] = add(cs!("data\\interface\\pc"), cs!(".vbm .tga .m2v .vaf "));
    add(cs!("data\\sounds\\pc"), cs!(".wav"));
    add(cs!("data\\sounds\\pc\\cutscenes"), cs!(".wav"));
    add(cs!("data\\sounds\\pc\\music"), cs!(".wav"));
    *p[P_MAPS_CHARACTERS] = add(cs!("data\\maps\\characters"), cs!(".vbm .tga .m2v"));
    *p[P_MAPS_EFFECTS] = add(cs!("data\\maps\\effects"), cs!(".vbm .tga .m2v"));
    *p[P_MAPS_ITEMS] = add(cs!("data\\maps\\items"), cs!(".vbm .tga .m2v"));
    *p[P_MAPS_LEVELS] = add(cs!("data\\maps\\levels"), cs!(".vbm .tga .m2v"));
    add(cs!("data\\maps\\cutscenes"), cs!(".vbm .tga .m2v"));
    add(cs!("data\\tables\\ui\\worldmap"), cs!(".ui"));
    add(cs!("data\\effects\\characters"), cs!(".tga .m2v .vfx .vbm"));
    add(cs!("data\\effects\\cutscenes"), cs!(".tga .m2v .vfx .vbm"));
    add(cs!("data\\effects\\items"), cs!(".tga .m2v .vfx .vbm"));
    add(cs!("data\\effects\\levels"), cs!(".tga .m2v .vfx .vbm"));
    add(cs!("data\\effects\\spells"), cs!(".tga .m2v .vfx .vbm"));
    add(cs!("data\\effects"), cs!(".vfx .rfx"));
    add(cs!("data\\tables\\boss"), cs!(".tbl"));
    *p[P_TABLES] = add(cs!("data\\tables"), cs!(".tbl"));
    add(cs!("data\\v3d"), cs!(".v3d .s3d .vfx"));
    let v = add(cs!("data\\models\\levels"), cs!(".v3d .s3d .vfx .vlm"));
    *p[P_MODELS_LEVELS_COPY] = v;
    *p[P_MODELS_LEVELS] = v;
    add(cs!("data\\models\\characters"), cs!(".v3d .vfx .vim"));
    add(cs!("data\\models\\items"), cs!(".v3d .vfx .vim"));
    *p[P_SCRIPTS] = add(cs!("data\\scripts"), cs!(".scr .tbl"));
    *p[P_TABLES_CHARACTERINFO] = add(cs!("data\\tables\\characterinfo"), cs!(".tbl"));
    let v = add(cs!("data\\internal"), cs!(".pfg .mlo .vis .vex .bsp .lkf .eax"));
    *p[P_INTERNAL_COPY] = v;
    *p[P_INTERNAL] = v;
    *p[P_PLAYERS] = add(cs!("players"), cs!(".plr"));
    // modern_save_folder() is called twice when it is set (the ?: of the C++)
    let folder = if !rs_main_loop_cb_modern_save_folder().is_null() { rs_main_loop_cb_modern_save_folder() } else { cs!("savegame") };
    *p[P_SAVEGAME] = add(folder, cs!(".sav"));
    *p[P_TABLES_LEVELS] = add(cs!("data\\tables\\levels"), cs!(".tbl"));
    *p[P_MOVIES] = add(cs!("data\\movies"), cs!("*.bik"));
}

/// 0x43df20 game_shutdown_systems.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_game_shutdown_systems() {
    game_shutdown_systems();
}
unsafe fn game_shutdown_systems() {
    count(C_GAME_SHUTDOWN_SYSTEMS);
    rs_main_loop_cb_ca_system_close();
    rs_main_loop_cb_bm_close();
    rs_main_loop_cb_gr_close();
    rs_main_loop_cb_snd_close();
    rs_main_loop_cb_os_close_main_window();
}

/// 0x43df40 GameInit (FIXED_BUILD: SummonerFix's [Game] options, [Debug] FixedSeed).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_GameInit() {
    game_init();
}
unsafe fn game_init() {
    count(C_GAME_INIT);
    let d = d();
    rs_main_loop_cb_exp_game_options_init();
    let seed = rs_main_loop_cb_exp_repro_game_seed();
    rs_main_loop_cb_os_seed_random(seed);
    let font_name = match *d.resolution_index {
        2 => cs!("sumbones1024.vf"),
        1 => cs!("sumbones800.vf"),
        _ => cs!("sumbones640.vf"),
    };
    *d.font_main = rs_main_loop_cb_gr_load_font(font_name, -1);
    *d.font_small = rs_main_loop_cb_gr_load_font(cs!("font-small.vf"), 9);
    rs_main_loop_cb_console_set_font(*d.font_small);
    *d.font_bones_small = rs_main_loop_cb_gr_load_font(cs!("SumBones-small.vf"), -1);
    rs_main_loop_cb_gr_fade_in(0);
    rs_main_loop_cb_gameplay_load_cursors();
    rs_main_loop_cb_effect_stream_init();
    rs_main_loop_cb_handle_slots_reset_thunk();
    rs_main_loop_cb_editor_dialog_init();

    let start = rs_main_loop_cb_timer_get(1000);
    rs_main_loop_cb_spells_parse_table();
    rs_main_loop_cb_items_init();
    rs_main_loop_cb_alt_textures_parse_table();
    rs_main_loop_cb_characterinfo_load_party(path(P_TABLES_CHARACTERINFO));
    rs_main_loop_cb_experience_parse_table();
    rs_main_loop_cb_shadows_init();
    rs_main_loop_cb_cutscene_parse_table();
    rs_main_loop_cb_objects_init();
    rs_main_loop_cb_shadows_parse_table();
    rs_main_loop_cb_party_lists_init();
    rs_main_loop_cb_ai_global_init();
    rs_main_loop_cb_conversation_db_alloc_storage();
    rs_main_loop_cb_script_filenames_parse_table();
    rs_main_loop_cb_savegame_alloc();
    rs_main_loop_cb_pxo_read_config_thunk();
    let t = rs_main_loop_cb_timer_get(1000).wrapping_sub(start);
    printf!(cs!("SYSTEM INIT TIME : %.2f\n"), t as f64 * (0.001f32 as f64));

    rs_main_loop_cb_gameseq_init();
    rs_main_loop_cb_gameseq_set_state(1);
    rs_main_loop_cb_game_pause_count_inc();
    rs_main_loop_cb_music_feedback_parse_tables();
    rs_main_loop_cb_interface_init_global();
    rs_main_loop_cb_automap_clear_all();

    let mut speed: u32 = 0;
    if rs_main_loop_cb_os_registry_read_dword(null(), cs!("ComputerSpeed"), &mut speed, 2) == 0 {
        let mut s = speed as i32;
        if s < 0 {
            s = 0;
        } else if s > 2 {
            s = 2;
        }
        let o = &mut *opts();
        match s {
            0 => {
                o.fog_quality = 0;
                o.detail_14 = 0;
                o.detail_18 = 2;
                o.detail_24 = 0;
            }
            1 => {
                o.fog_quality = 1;
                o.detail_14 = 2;
                o.detail_18 = 2;
                o.detail_24 = 1;
            }
            _ => {
                o.fog_quality = 2;
                o.detail_14 = 1;
                o.detail_18 = 2;
                o.detail_24 = 2;
            }
        }
    }

    summoner_cfg_load();
    rs_main_loop_cb_gr_set_gamma((*opts()).gamma_correction);
    if !rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() {
        (*opts()).lightmaps_off = 1;
        *d.S3d_load_lightmaps = 0;
    }
    if *d.gr_antialias_enabled == 0 {
        (*opts()).antialias = 0;
    }
    rs_main_loop_cb_options_apply_detail();

    rs_main_loop_cb_set_current_mempool_hero(0);
    rs_main_loop_cb_character_load_hero(0, 2);
    rs_main_loop_cb_set_current_mempool_hero(1);
    rs_main_loop_cb_character_load_hero(1, 2);
    rs_main_loop_cb_set_current_mempool_hero(2);
    rs_main_loop_cb_character_load_hero(2, 2);
    rs_main_loop_cb_set_current_mempool_hero(3);
    rs_main_loop_cb_character_load_hero(3, 1);
    rs_main_loop_cb_set_current_mempool_hero(-1);
    rs_main_loop_cb_chain_config_reset_defaults();
}

/// 0x43e1f0 game_cleanup.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_game_cleanup() {
    game_cleanup();
}
unsafe fn game_cleanup() {
    count(C_GAME_CLEANUP);
    let d = d();
    rs_main_loop_cb_conversation_db_free();
    *d.level_filename = 0;
    *d.level_script_name = 0;
    *d.level_prev_filename = 0;
    rs_main_loop_cb_empty_function();
    rs_main_loop_cb_cutscene_shutdown_stub();
    rs_main_loop_cb_fx_shutdown();
    rs_main_loop_cb_item_types_free();
    rs_main_loop_cb_spells_free_strings();
    rs_main_loop_cb_objects_free_all_thunk();
    rs_main_loop_cb_debug_noop_cleanup();
    rs_main_loop_cb_interface_reset_state();
    rs_main_loop_cb_alt_textures_free();
    if *d.pxo_run_updater_on_exit != 0 {
        launch_updater();
    }
}

/// 0x43e250 summoner_cfg_load (FIXED_BUILD K19: no defaults again here).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_summoner_cfg_load() {
    summoner_cfg_load();
}
unsafe fn summoner_cfg_load() {
    count(C_SUMMONER_CFG_LOAD);
    let d = d();
    let mut slot = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = slot.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut loaded = false;
    if rs_main_loop_cb_file_open(f, cs!("summoner.cfg"), 1, path(P_ROOT)) == 0 {
        let n = rs_main_loop_cb_file_size(f, null(), PATH_ANY);
        let size = if n < 0x40 { n } else { 0x40 };
        rs_main_loop_cb_file_read(f, opts() as *mut c_void, size, 0, 0);
        rs_main_loop_cb_file_close(f);
        loaded = maths::cfg_loaded(size); // the unsigned test (a negative size counts as loaded)
    }
    if !loaded && rs_main_loop_cb_gr_get_video_memory_mb() <= 8 {
        (*opts()).texture_quality = 0;
    }
    rs_main_loop_cb_snd_set_group_volume(0, (*opts()).sfx_volume);
    rs_main_loop_cb_music_set_volume((*opts()).music_volume);
    if rs_main_loop_cb_snd_is_eax_enabled() {
        if (*opts()).eax == 1 {
            rs_main_loop_cb_eax_restore_reverb();
        } else {
            rs_main_loop_cb_eax_mute_reverb();
        }
    }
    *d.pxo_cfg_flags = maths::pxo_flags(*d.pxo_cfg_flags, (*opts()).cfg_3c);
    file_objects_File_dtor(f);
}

/// 0x43e410 summoner_cfg_save.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_summoner_cfg_save() {
    count(C_SUMMONER_CFG_SAVE);
    let mut slot = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = slot.as_mut_ptr();
    file_objects_File_ctor(f);
    if rs_main_loop_cb_file_open(f, cs!("summoner.cfg"), 2, path(P_ROOT)) == 0 {
        rs_main_loop_cb_file_write(f, opts() as *const c_void, 0x40);
        rs_main_loop_cb_file_close(f);
    }
    file_objects_File_dtor(f);
}

/// STARTUPINFOA (x64: 104 bytes) and PROCESS_INFORMATION (24).
const STARTUPINFO_SIZE: usize = 104;
const PROCESS_INFORMATION_SIZE: usize = 24;

/// 0x43e4a0 launch_updater: never run in a test; its command line is compared in the difftest.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_launch_updater() {
    launch_updater();
}
unsafe fn launch_updater() {
    count(C_LAUNCH_UPDATER);
    #[repr(C, align(8))]
    struct Si([u8; STARTUPINFO_SIZE]);
    #[repr(C, align(8))]
    struct Pi([u8; PROCESS_INFORMATION_SIZE]);
    let mut pi = core::mem::MaybeUninit::<Pi>::uninit();
    let mut si = Si([0; STARTUPINFO_SIZE]);
    let mut dir = [0 as c_char; 1024];
    let mut cmd = [0 as c_char; 2048];
    memset(si.0.as_mut_ptr() as *mut c_void, 0, STARTUPINFO_SIZE);
    *(si.0.as_mut_ptr() as *mut u32) = STARTUPINFO_SIZE as u32; // si.cb
    rs_main_loop_cb_file_get_full_dir(path(P_ROOT), dir.as_mut_ptr());
    strcpy(cmd.as_mut_ptr(), dir.as_ptr());
    strcat(cmd.as_mut_ptr(), cs!("\\"));
    strcat(cmd.as_mut_ptr(), cs!("Summoner.exe"));
    strcat(cmd.as_mut_ptr(), cs!(" -straight_to_update"));
    rs_main_loop_cb_create_process(cmd.as_mut_ptr(), si.0.as_mut_ptr() as *mut c_void, pi.as_mut_ptr() as *mut c_void);
}

/// modern_crash_filter (MODERN_BUILD, not original): WinMain's filter as an unhandled-exception filter.
unsafe extern "system" fn modern_crash_filter(data: *mut c_void) -> i32 {
    count(C_MODERN_CRASH_FILTER);
    rs_main_loop_cb_RecordExceptionInfo(data, cs!("Summoner Main Thread"));
    0 // EXCEPTION_CONTINUE_SEARCH
}

/// 0x43e5e0 WinMain (MODERN_BUILD with clang: no __try; the filter is installed when the host runs).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_WinMain(_h: *mut c_void, _p: *mut c_void, _cmd: *mut c_char, _show: c_int) -> c_int {
    #[cfg(feature = "retired_startup")] crate::startup::order::run(); count(C_WIN_MAIN);
    rs_main_loop_cb_modern_host_init();
    rs_main_loop_cb_cd_select_drive();
    if rs_main_loop_cb_modern_host() {
        rs_main_loop_cb_set_crash_filter(modern_crash_filter);
    }
    main_loop()
}

// =====================================================================================================================
// game/gameplay.cpp
// =====================================================================================================================

/// state_game_frame's function-local static (0x60a008 in the original): the Rust's own copy, always zero.
static mut listener_velocity: [f32; 3] = [0.0; 3];

/// 0x438f30 state_game_frame (the profile_label scopes are empty objects: nothing to do).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_state_game_frame() {
    count(C_STATE_GAME_FRAME);
    let d = d();
    if *d.d3d_use_vertex_buffer == 0 {
        *d.d3d_vertex_buffer_pos = 0;
        *d.levelrender_d3d_vertex_buffer_pos = 0;
    }
    if !rs_main_loop_cb_game_is_paused() {
        *d.level_session_time += *d.reported_frametime;
        *d.level_time += *d.reported_frametime;
    }
    if (*d.game_flags & GF_SINGLE_PLAYER) != 0 || *d.mp_netgame_state >= 5 {
        rs_main_loop_cb_party_check_all_dead();
    }
    rs_main_loop_cb_player_input_frame();
    rs_main_loop_cb_empty_function();
    if (*d.game_flags & GF_CUTSCENE) != 0 {
        rs_main_loop_cb_cutscene_sequence_update();
    } else {
        rs_main_loop_cb_automap_reveal_around_party();
    }
    rs_main_loop_cb_level_set_current_layer(rs_main_loop_cb_cur_character_layer());

    let pos = d.camera_view_pos;
    let orient = d.camera_view_orient;
    rs_main_loop_cb_snd_change_listener(pos, addr_of_mut!(listener_velocity) as *mut f32, orient);
    rs_main_loop_cb_gr_reset_clip();
    if (*d.game_flags & GF_NO_CLEAR) == 0 {
        rs_main_loop_cb_gr_clear();
    }
    if !rs_main_loop_cb_game_is_paused() {
        let mut shake_pos = [0.0f32; 3];
        let mut shake_rot = [0.0f32; 4];
        let mut shake = [0.0f32; 9];
        let mut prod = [0.0f32; 9];
        rs_main_loop_cb_vfx_get_camera(shake_pos.as_mut_ptr(), shake_rot.as_mut_ptr());
        rs_main_loop_cb_quaternion_to_matrix_b(shake_rot.as_ptr(), shake.as_mut_ptr());
        *pos.add(0) += shake_pos[0];
        *pos.add(1) += shake_pos[1];
        *pos.add(2) += shake_pos[2];
        rs_main_loop_cb_matrix_mul(prod.as_mut_ptr(), shake.as_ptr(), orient);
        core::ptr::copy_nonoverlapping(prod.as_ptr(), orient, 9);
    }
    rs_main_loop_cb_shadow_list_clear();
    rs_main_loop_cb_interface_set_view_clip();
    rs_main_loop_cb_gr_setup_3d(orient, pos, *d.camera_fov, true, 1);

    let frametime: f32;
    if rs_main_loop_cb_game_is_paused() {
        frametime = if *d.cutscene_active_count != 0 { *d.cutscene_frametime } else { *d.reported_frametime };
        rs_main_loop_cb_fx_frame(frametime, true);
    } else if (*d.game_flags & GF_CUTSCENE) != 0 {
        rs_main_loop_cb_level_script_frame();
        rs_main_loop_cb_cutscene_events_frame();
        rs_main_loop_cb_objects_do_frame();
        frametime = if *d.cutscene_active_count != 0 { *d.cutscene_frametime } else { *d.reported_frametime };
        rs_main_loop_cb_fx_frame(frametime, false);
    } else {
        rs_main_loop_cb_cutscene_script_entries_frame();
        rs_main_loop_cb_level_script_frame();
        rs_main_loop_cb_objects_do_frame();
        frametime = if *d.cutscene_active_count != 0 { *d.cutscene_frametime } else { *d.reported_frametime };
        rs_main_loop_cb_fx_frame(frametime, false);
        if (*d.game_flags & GF_CONVERSATION) != 0 && rs_main_loop_cb_conversation_active_frame() != 0 {
            *d.game_flags &= !GF_CONVERSATION;
        }
        rs_main_loop_cb_mp_game_frame();
    }
    rs_main_loop_cb_gameplay_update_cursor();
    rs_main_loop_cb_hover_tint_set_object(null_mut(), 0.0, 0.0, 0.0);
    rs_main_loop_cb_hover_tint_set_character(null_mut(), 0.0, 0.0, 0.0);
    let gf = *d.game_flags;
    if (gf & (GF_CUTSCENE | 0x80)) == 0
        && ((gf & GF_MULTIPLAYER) == 0 || *d.mp_netgame_state == 5 || *d.mp_netgame_state == 6)
    {
        match rs_main_loop_cb_interface_get_screen() {
            4 | 9 | 13 | 20 => {}
            _ => rs_main_loop_cb_world_mouse_frame(d.player_input, pos),
        }
    }
    let gf = *d.game_flags;
    if (gf & GF_CUTSCENE) == 0 && ((gf & GF_MULTIPLAYER) == 0 || *d.mp_netgame_state >= 5) {
        rs_main_loop_cb_game_draw_leader_marker();
    }
    if (*d.game_flags & GF_NO_RENDER) == 0 {
        if *d.gameplay_no_render_60a630 == 1 {
            rs_main_loop_cb_frame_sleep_when_inactive(0, 1);
        } else {
            game_render_frame();
        }
    }
    rs_main_loop_cb_level_apply_pending_change();
}

/// game_render_frame's function-local static GameTimer (0x60a2c0): the Rust's own, built invalid (-1) as the C++
/// constructor does on the first call.
static mut fog_text_timer: i32 = -1;

/// 0x438dc0 game_render_frame.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_game_render_frame() {
    game_render_frame();
}
unsafe fn game_render_frame() {
    count(C_GAME_RENDER_FRAME);
    let d = d();
    let mut text = [0 as c_char; 256];
    if *d.move_target_decal_visible != 0 && (*d.game_flags & GF_CUTSCENE) == 0 {
        rs_main_loop_cb_move_target_draw_decal();
    }
    if !rs_main_loop_cb_interface_screen_is_fullscreen() {
        rs_main_loop_cb_levelrender_render_scene();
    }
    if *d.Render_3d_obstacles != 0 {
        rs_main_loop_cb_obstacles_debug_render();
    }
    *d.cursor_visible = ((core::ptr::read_volatile(d.game_flags) >> 5) & 1 == 0) as u8;
    if rs_main_loop_cb_interface_screen_is_fullscreen() {
        rs_main_loop_cb_gr_d3d_invert_depth_test();
    }
    rs_main_loop_cb_interface_draw();
    if rs_main_loop_cb_interface_screen_is_fullscreen() {
        rs_main_loop_cb_gr_d3d_restore_depth_test();
    }
    rs_main_loop_cb_script_editor_frame();
    rs_main_loop_cb_empty_frame_hook_40acc0();
    let t = addr_of_mut!(fog_text_timer);
    if rs_main_loop_cb_gametimer_valid(t) && rs_main_loop_cb_gametimer_elapsed_time(t) < 10000 {
        if rs_main_loop_cb_levelrender_get_flag_22fb6f7() {
            rs_main_loop_cb_gametimer_set_timeout(t, 0);
        }
        let fog_near = rs_main_loop_cb_fog_get_near_current();
        let fog_far = rs_main_loop_cb_fog_get_far_current();
        sprintf!(text.as_mut_ptr(), cs!("Fog_near = %.2f, Fog_far = %.2f"), fog_near as f64, fog_far as f64);
        rs_main_loop_cb_gr_set_color(250, 190, 190, 255);
        rs_main_loop_cb_gr_string(10, 50, text.as_ptr(), *d.font_small);
    } else {
        rs_main_loop_cb_gametimer_invalidate(t);
    }
}

/// 0x438570 level_load (FIXED_BUILD: exp_level_loaded).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_level_load() -> bool {
    count(C_LEVEL_LOAD);
    let d = d();
    let mut slot = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = slot.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut num_characters: c_int = 0;
    let mut num_models: c_int = 0;
    for p in d.level_mem.iter() {
        **p = 0;
    }
    if !rs_main_loop_cb_cd_has_level_data() {
        if !rs_main_loop_cb_file_find(f, cs!("levelm.vpp"), path(P_ROOT)) {
            rs_main_loop_cb_cd_prompt_disc2();
        }
        rs_main_loop_cb_packfile_add(cs!("levelm.vpp"));
        rs_main_loop_cb_packfile_add(cs!("levele.vpp"));
        rs_main_loop_cb_packfile_add(cs!("levelt.vpp"));
    }
    rs_main_loop_cb_bm_set_mark();
    rs_main_loop_cb_vif_reset_all();
    rs_main_loop_cb_snd_level_page_in();
    rs_main_loop_cb_world_pick_reset();
    rs_main_loop_cb_ui_model_lights_reset();
    rs_main_loop_cb_level_script_read_town_characters(d.level_script_name, d.level_is_town, &mut num_characters, &mut num_models);
    *d.level_load_num_steps = rs_main_loop_cb_level_script_load_steps(d.level_filename);
    *d.level_load_start_time = rs_main_loop_cb_timer_get(1000);
    rs_main_loop_cb_loading_screen_load_bitmap(num_models, 0);
    rs_main_loop_cb_localize_level_init(d.level_script_name);
    let ok = rs_main_loop_cb_level_load_files();
    rs_main_loop_cb_exp_level_loaded(ok);
    file_objects_File_dtor(f);
    ok
}

// =====================================================================================================================
// vsdk/frametime.cpp: frametime_wait_us (FIXED_BUILD G1, not original code)
// =====================================================================================================================

type CreateTimerFn = unsafe extern "system" fn(*mut c_void, *const u16, u32, u32) -> *mut c_void;
type SetTimerFn = unsafe extern "system" fn(*mut c_void, *const i64, i32, *mut c_void, *mut c_void, i32) -> i32;
static mut frametime_wait_timer: *mut c_void = null_mut();
static mut frametime_set_timer: Option<SetTimerFn> = None;
static mut frametime_wait_timer_tried: bool = false;

extern "system" {
    fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, name: *const c_char) -> *mut c_void;
    fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
}

unsafe fn frametime_wait_us(us: i32) {
    count(C_FRAMETIME_WAIT_US);
    if !frametime_wait_timer_tried {
        let k = GetModuleHandleA(cs!("kernel32.dll"));
        let create = GetProcAddress(k, cs!("CreateWaitableTimerExW"));
        let set = GetProcAddress(k, cs!("SetWaitableTimer"));
        frametime_set_timer = if set.is_null() { None } else { Some(core::mem::transmute::<*mut c_void, SetTimerFn>(set)) };
        if !create.is_null() && frametime_set_timer.is_some() {
            let create: CreateTimerFn = core::mem::transmute::<*mut c_void, CreateTimerFn>(create);
            frametime_wait_timer = create(null_mut(), null(), 0x2, 0x1F0003);
        }
        frametime_wait_timer_tried = true;
    }
    if !frametime_wait_timer.is_null() {
        let due: i64 = -(us as i64) * 10;
        if let Some(set) = frametime_set_timer {
            if set(frametime_wait_timer, &due, 0, null_mut(), null_mut(), 0) != 0 {
                WaitForSingleObject(frametime_wait_timer, 0xFFFF_FFFF);
                return;
            }
        }
    }
    rs_main_loop_cb_timer_wait(us / 1000);
}

/// mem_time_frametime_wait_us (frametime.cpp under RUST_MEM_TIME): the mem_time module's way to frametime_wait_us.
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_mem_time_frametime_wait_us(us: c_int) {
    count(C_MEM_TIME_FRAMETIME_WAIT_US);
    frametime_wait_us(us);
}

// =====================================================================================================================
// vsdk/unnamed_exceptionhandler_0x5419a0.cpp: the crash handler (64-bit forms: Rip / Rsp, %016I64x)
// =====================================================================================================================

const MAX_PATH: usize = 260;
const NUM_CODE_BYTES: usize = 16;
const MAX_STACK_DUMP: usize = 2048;

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    type_: u32,
}
const _: () = assert!(core::mem::size_of::<MemoryBasicInformation>() == 48);

#[repr(C)]
struct SystemInfo {
    oem_id: u32,
    page_size: u32,
    min_app: *mut c_void,
    max_app: *mut c_void,
    active_mask: usize,
    num_processors: u32,
    processor_type: u32,
    alloc_granularity: u32,
    level: u16,
    revision: u16,
}
const _: () = assert!(core::mem::size_of::<SystemInfo>() == 48);

#[repr(C)]
struct MemoryStatus {
    length: u32,
    memory_load: u32,
    total_phys: usize,
    avail_phys: usize,
    total_page_file: usize,
    avail_page_file: usize,
    total_virtual: usize,
    avail_virtual: usize,
}

extern "system" {
    fn GetModuleFileNameA(m: *mut c_void, out: *mut c_char, n: u32) -> u32;
    fn lstrcpyA(a: *mut c_char, b: *const c_char) -> *mut c_char;
    fn lstrlenA(a: *const c_char) -> c_int;
    fn OutputDebugStringA(s: *const c_char);
    fn VirtualQuery(p: *const c_void, info: *mut MemoryBasicInformation, n: usize) -> usize;
    fn GetSystemInfo(info: *mut SystemInfo);
    fn GlobalMemoryStatus(info: *mut MemoryStatus);
    fn GetUserNameA(out: *mut c_char, n: *mut u32) -> i32;
    fn CreateFileA(name: *const c_char, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, t: *mut c_void) -> *mut c_void;
    fn GetFileSize(h: *mut c_void, hi: *mut u32) -> u32;
    fn GetFileTime(h: *mut c_void, c: *mut u64, a: *mut u64, w: *mut u64) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn FileTimeToLocalFileTime(a: *const u64, b: *mut u64) -> i32;
    fn FileTimeToDosDateTime(t: *const u64, date: *mut u16, time: *mut u16) -> i32;
    fn wvsprintfA(buf: *mut c_char, fmt: *const c_char, args: VaList) -> c_int;
}
extern "C" {
    fn wsprintfA(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
}

const INVALID_HANDLE_VALUE: *mut c_void = usize::MAX as *mut c_void;

/// 0x541ec0 hprintf: wvsprintfA into a 2000-byte buffer, then WriteFile (through the log shim).
unsafe extern "C" fn hprintf(file: *mut c_void, format: *const c_char, args: ...) {
    count(C_HPRINTF);
    let mut buffer = [0 as c_char; 2000];
    wvsprintfA(buffer.as_mut_ptr(), format, args);
    rs_main_loop_cb_log_write(file, buffer.as_ptr(), lstrlenA(buffer.as_ptr()) as u32);
}

unsafe fn get_file_part(path: *mut c_char) -> *mut c_char {
    let r = strrchr(path, b'\\' as c_int);
    if !r.is_null() {
        r.add(1)
    } else {
        path
    }
}

unsafe fn get_exception_description(code: u32) -> *const c_char {
    let names: [(u32, *const c_char); 24] = [
        (0x40010005, cs!("a Control-C")),
        (0x40010008, cs!("a Control-Break")),
        (0x80000002, cs!("a Datatype Misalignment")),
        (0x80000003, cs!("a Breakpoint")),
        (0xc0000005, cs!("an Access Violation")),
        (0xc0000006, cs!("an In Page Error")),
        (0xc0000017, cs!("a No Memory")),
        (0xc000001d, cs!("an Illegal Instruction")),
        (0xc0000025, cs!("a Noncontinuable Exception")),
        (0xc0000026, cs!("an Invalid Disposition")),
        (0xc000008c, cs!("a Array Bounds Exceeded")),
        (0xc000008d, cs!("a Float Denormal Operand")),
        (0xc000008e, cs!("a Float Divide by Zero")),
        (0xc000008f, cs!("a Float Inexact Result")),
        (0xc0000090, cs!("a Float Invalid Operation")),
        (0xc0000091, cs!("a Float Overflow")),
        (0xc0000092, cs!("a Float Stack Check")),
        (0xc0000093, cs!("a Float Underflow")),
        (0xc0000094, cs!("an Integer Divide by Zero")),
        (0xc0000095, cs!("an Integer Overflow")),
        (0xc0000096, cs!("a Privileged Instruction")),
        (0xc00000fd, cs!("a Stack Overflow")),
        (0xc0000142, cs!("a DLL Initialization Failed")),
        (0xe06d7363, cs!("a Microsoft C++ Exception")),
    ];
    for (c, n) in names.iter() {
        if code == *c {
            return *n;
        }
    }
    cs!("Unknown exception type")
}

/// PrintTime: converts in place; month/day/year hour:minute:second, empty on failure.
unsafe fn print_time(output: *mut c_char, mut time: u64) {
    let mut date: u16 = 0;
    let mut clock: u16 = 0;
    let t = addr_of_mut!(time);
    if FileTimeToLocalFileTime(t, t) != 0 && FileTimeToDosDateTime(t, &mut date, &mut clock) != 0 {
        let (date, clock) = (date as c_int, clock as c_int);
        wsprintfA(output, cs!("%d/%d/%d %02d:%02d:%02d"), (date / 32) & 15, date & 31, (date / 512) + 1980, clock >> 11,
                  (clock >> 5) & 0x3f, (clock & 0x1f) * 2);
    } else {
        *output = 0;
    }
}

unsafe fn record_system_information(file: *mut c_void) {
    let mut current_time: u64 = 0;
    let mut time_buffer = [0 as c_char; 100];
    let mut module_name = [0 as c_char; MAX_PATH];
    let mut user_name = [0 as c_char; 200];
    let mut user_name_size: u32;
    let mut system_info = core::mem::zeroed::<SystemInfo>();
    let mut mem_info = core::mem::zeroed::<MemoryStatus>();

    rs_main_loop_cb_system_time(&mut current_time);
    print_time(time_buffer.as_mut_ptr(), current_time);
    hprintf(file, cs!("Error occurred at %s.\r\n"), time_buffer.as_ptr());
    if GetModuleFileNameA(null_mut(), module_name.as_mut_ptr(), MAX_PATH as u32) == 0 {
        lstrcpyA(module_name.as_mut_ptr(), cs!("Unknown"));
    }
    user_name_size = 200;
    if GetUserNameA(user_name.as_mut_ptr(), &mut user_name_size) == 0 {
        lstrcpyA(user_name.as_mut_ptr(), cs!("Unknown"));
    }
    hprintf(file, cs!("%s, run by %s.\r\n"), module_name.as_ptr(), user_name.as_ptr());
    GetSystemInfo(&mut system_info);
    hprintf(file, cs!("%d processor(s), type %d.\r\n"), system_info.num_processors, system_info.processor_type);
    mem_info.length = core::mem::size_of::<MemoryStatus>() as u32;
    GlobalMemoryStatus(&mut mem_info);
    hprintf(file, cs!("%d MBytes physical memory.\r\n"), (mem_info.total_phys + (1 << 20) - 1) / (1 << 20));
}

#[repr(C)]
struct ImageDosHeader {
    e_magic: u16,
    _rest: [u16; 29],
    e_lfanew: i32,
}

unsafe fn show_module_info(file: *mut c_void, module: *mut c_void) {
    let mut mod_name = [0 as c_char; MAX_PATH];
    if GetModuleFileNameA(module, mod_name.as_mut_ptr(), MAX_PATH as u32) > 0 {
        let dos = module as *const ImageDosHeader;
        if (*dos).e_magic != 0x5A4D {
            return;
        }
        let nt = (module as *const u8).offset((*dos).e_lfanew as isize);
        if *(nt as *const u32) != 0x0000_4550 {
            return;
        }
        let module_file = CreateFileA(mod_name.as_ptr(), 0x8000_0000, 1, null_mut(), 3, 0x80, null_mut());
        let mut time_buffer = [0 as c_char; 100];
        let mut file_size: u32 = 0;
        if module_file != INVALID_HANDLE_VALUE {
            let mut last_write: u64 = 0;
            file_size = GetFileSize(module_file, null_mut());
            if GetFileTime(module_file, null_mut(), null_mut(), &mut last_write) != 0 {
                wsprintfA(time_buffer.as_mut_ptr(), cs!(" - file date is "));
                print_time(time_buffer.as_mut_ptr().add(lstrlenA(time_buffer.as_ptr()) as usize), last_write);
            }
            CloseHandle(module_file);
        }
        let stamp = *(nt.add(8) as *const u32); // FileHeader.TimeDateStamp
        hprintf(file, cs!("%s, loaded at 0x%08x - %d bytes - %08x%s\r\n"), mod_name.as_ptr(), module, file_size, stamp,
                time_buffer.as_ptr());
    }
}

unsafe fn record_module_list(file: *mut c_void) {
    let mut system_info = core::mem::zeroed::<SystemInfo>();
    let mut mem_info = core::mem::zeroed::<MemoryBasicInformation>();
    hprintf(file, cs!("\r\n\tModule list: names, addresses, sizes, time stamps and file times:\r\n"));
    GetSystemInfo(&mut system_info);
    let page_size = system_info.page_size as usize;
    let num_pages = 4 * ((1usize << 30) / page_size);
    let mut page_num: usize = 0;
    let mut last_base: *mut c_void = null_mut();
    while page_num < num_pages {
        if VirtualQuery((page_num * page_size) as *const c_void, &mut mem_info, 48) != 0 && mem_info.region_size > 0 {
            page_num += mem_info.region_size / page_size;
            if mem_info.state == 0x1000 && (mem_info.allocation_base as usize) > (last_base as usize) {
                last_base = mem_info.allocation_base;
                show_module_info(file, last_base);
            }
        } else {
            page_num += (64 * 1024) / page_size;
        }
    }
}

/// RecordExceptionInfo's been-here flag (a function-local static of the C++): the Rust's own.
static mut been_here: bool = false;

// CONTEXT (x64) offsets read: SegCs 0x38, SegSs 0x42, EFlags 0x44, Rax 0x78, Rcx 0x80, Rdx 0x88, Rbx 0x90, Rsp 0x98,
// Rbp 0xa0, Rsi 0xa8, Rdi 0xb0, Rip 0xf8. EXCEPTION_RECORD: ExceptionCode 0, NumberParameters 0x18, Information 0x20.
unsafe fn ctx16(c: *const u8, off: usize) -> u32 {
    *(c.add(off) as *const u16) as u32
}
unsafe fn ctx32(c: *const u8, off: usize) -> u32 {
    *(c.add(off) as *const u32)
}
unsafe fn ctx64(c: *const u8, off: usize) -> u64 {
    *(c.add(off) as *const u64)
}

/// 0x5419a0 RecordExceptionInfo (64-bit forms; clang has no SEH, so a fault while writing the report is not caught).
#[no_mangle]
pub unsafe extern "C" fn rs_main_loop_RecordExceptionInfo(data: *mut c_void, message: *const c_char) -> c_int {
    count(C_RECORD_EXCEPTION_INFO);
    if been_here {
        return 0;
    }
    been_here = true;

    let mut module_name = [0 as c_char; MAX_PATH];
    let mut file_name = [0 as c_char; MAX_PATH];
    lstrcpyA(file_name.as_mut_ptr(), cs!("Unknown")); // char FileName[MAX_PATH] = "Unknown" (rest zero)
    if GetModuleFileNameA(null_mut(), module_name.as_mut_ptr(), MAX_PATH as u32) == 0 {
        module_name[0] = 0;
    }
    let file_part = get_file_part(module_name.as_mut_ptr());
    lstrcpyA(file_name.as_mut_ptr(), file_part);
    let lastperiod = strrchr(file_name.as_mut_ptr(), b'.' as c_int);
    if !lastperiod.is_null() {
        *lastperiod = 0;
    }
    lstrcpyA(file_part, cs!("errorlog.txt"));

    let log = rs_main_loop_cb_log_create(module_name.as_ptr());
    if log == INVALID_HANDLE_VALUE {
        OutputDebugStringA(cs!("Error creating exception report"));
        return 0;
    }
    rs_main_loop_cb_log_seek_end(log);
    hprintf(log, cs!("\r\n\r\n\r\n\r\n"));

    let exception = *(data as *const *const u8);
    let context = *(data as *const *const u8).add(1);
    let rip = ctx64(context, 0xf8);

    let mut crash_module_path = [0 as c_char; MAX_PATH];
    let mut crash_module_file_name: *const c_char = cs!("Unknown");
    let mut mem_info = core::mem::zeroed::<MemoryBasicInformation>();
    if VirtualQuery(rip as *const c_void, &mut mem_info, 48) != 0
        && GetModuleFileNameA(mem_info.allocation_base, crash_module_path.as_mut_ptr(), MAX_PATH as u32) > 0
    {
        crash_module_file_name = get_file_part(crash_module_path.as_mut_ptr());
    }
    let code = ctx32(exception, 0);
    hprintf(log, cs!("%s caused %s in module %s at %04x:%016I64x.\r\n"), file_name.as_ptr(), get_exception_description(code),
            crash_module_file_name, ctx16(context, 0x38), rip);
    hprintf(log, cs!("Exception handler called in %s.\r\n"), message);
    record_system_information(log);

    if code == 0xc0000005 && ctx32(exception, 0x18) >= 2 {
        let mut debug_message = [0 as c_char; 1000];
        let readwrite = if ctx64(exception, 0x20) != 0 { cs!("Write to") } else { cs!("Read from") };
        wsprintfA(debug_message.as_mut_ptr(), cs!("%s location %016I64x caused an access violation.\r\n"), readwrite,
                  ctx64(exception, 0x28));
        hprintf(log, cs!("%s"), debug_message.as_ptr());
    }

    hprintf(log, cs!("\r\n"));
    hprintf(log, cs!("Registers:\r\n"));
    hprintf(log, cs!("RAX=%016I64x RBX=%016I64x RCX=%016I64x RDX=%016I64x\r\n"), ctx64(context, 0x78), ctx64(context, 0x90),
            ctx64(context, 0x80), ctx64(context, 0x88));
    hprintf(log, cs!("RSI=%016I64x RDI=%016I64x RBP=%016I64x RSP=%016I64x\r\n"), ctx64(context, 0xa8), ctx64(context, 0xb0),
            ctx64(context, 0xa0), ctx64(context, 0x98));
    hprintf(log, cs!("RIP=%016I64x EFLGS=%08x CS=%04x SS=%04x\r\n"), rip, ctx32(context, 0x44), ctx16(context, 0x38),
            ctx16(context, 0x42));

    hprintf(log, cs!("Bytes at CS:EIP:\r\n"));
    let code_ptr = rip as *const u8;
    for codebyte in 0..NUM_CODE_BYTES {
        hprintf(log, cs!("%02x "), *code_ptr.add(codebyte) as c_int);
    }

    hprintf(log, cs!("\r\nStack dump:\r\n"));
    {
        let mut p_stack = ctx64(context, 0x98) as *const u32;
        let mut stack_info = core::mem::zeroed::<MemoryBasicInformation>();
        let mut p_stack_top = p_stack;
        if VirtualQuery(p_stack as *const c_void, &mut stack_info, 48) != 0 {
            p_stack_top = (stack_info.base_address as *const u8).wrapping_add(stack_info.region_size) as *const u32;
        }
        if (p_stack_top as usize) > (p_stack.wrapping_add(MAX_STACK_DUMP) as usize) {
            p_stack_top = p_stack.wrapping_add(MAX_STACK_DUMP);
        }
        let mut count_: c_int = 0;
        let mut buffer = [0 as c_char; 1000];
        let nearend = buffer.as_mut_ptr().wrapping_add(1000 - 50);
        let mut output = buffer.as_mut_ptr();
        while (p_stack.wrapping_add(1) as usize) <= (p_stack_top as usize) {
            if count_ % 8 == 0 {
                output = output.offset(wsprintfA(output, cs!("%08x: "), p_stack) as isize);
            }
            let mut suffix = cs!(" ");
            count_ += 1;
            if count_ % 8 == 0 || (p_stack.wrapping_add(2) as usize) > (p_stack_top as usize) {
                suffix = cs!("\r\n");
            }
            output = output.offset(wsprintfA(output, cs!("%08x%s"), *p_stack, suffix) as isize);
            p_stack = p_stack.add(1);
            if (output as usize) > (nearend as usize) {
                hprintf(log, cs!("%s"), buffer.as_ptr());
                buffer[0] = 0;
                output = buffer.as_mut_ptr();
            }
        }
        hprintf(log, cs!("%s"), buffer.as_ptr());
    }

    record_module_list(log);
    rs_main_loop_cb_log_close(log);
    0
}
} // mod game
