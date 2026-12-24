//! Round 15 stage 2 (2026-12-23): the last data objects of the game's units and of the link support, for the retired build. Not original
//! code. Compiled only with `retired_data` (link-build --retire data) and, for main_loop's table, `retired_main_loop`; every other build
//! takes them from C++ (the units under `#ifndef RUST_DATA_RETIRED`, modern/rust_main_loop.cpp). Notes: src/rust/notes/data-move.md,
//! "The retired build".
//!
//! Most are tables of pointers that once told the Rust where the C++'s file statics lie. The Rust owns those since round 13, so each
//! entry here is that object's own symbol. The entries were written from the relocations of the C++ object files, not by hand
//! (offsets into a structure are the machine code's).
#![allow(non_upper_case_globals, non_snake_case, dead_code)]
use crate::data::{Al16, S};
use core::ffi::{c_char, c_int, c_void};

/// modern/rust_main_loop.cpp's `main_loop_d`: `mp_netgame + 84` is mp_netgame_state, `level_info + 96` level_session_time, `game_camera + 648`,
/// `+ 660`, `+ 412` camera_view_pos, camera_view_orient, camera_fov (macros into structures in C++).
#[cfg(feature = "retired_main_loop")]
#[rustfmt::skip]
pub mod main_loop {
    use super::*;
    use crate::main_loop::MainLoopData;
    extern "C" {
        static mut game_flags: u8;
        static mut mp_netgame: u8;
        static mut d3d_use_vertex_buffer: u8;
        static mut d3d_vertex_buffer_pos: u8;
        static mut levelrender_d3d_vertex_buffer_pos: u8;
        static mut level_info: u8;
        static mut level_time: u8;
        static mut reported_frametime: u8;
        static mut game_camera: u8;
        static mut cutscene_active_count: u8;
        static mut cutscene_frametime: u8;
        static mut player_input: u8;
        static mut gameplay_no_render_60a630: u8;
        static mut move_target_decal_visible: u8;
        static mut Render_3d_obstacles: u8;
        static mut cursor_visible: u8;
        static mut font_small: u8;
        static mut font_main: u8;
        static mut font_bones_small: u8;
        static mut level_mem_2693020: u8;
        static mut level_s3d_mem: u8;
        static mut level_mem_269301c: u8;
        static mut level_mem_2693008: u8;
        static mut level_mem_2693018: u8;
        static mut level_mem_2693010: u8;
        static mut level_mem_2693014: u8;
        static mut level_texture_mem: u8;
        static mut level_is_town: u8;
        static mut level_load_num_steps: u8;
        static mut level_load_start_time: u8;
        static mut path_root: u8;
        static mut path_data: u8;
        static mut path_multicache: u8;
        static mut path_interface: u8;
        static mut path_maps_characters: u8;
        static mut path_maps_effects: u8;
        static mut path_maps_items: u8;
        static mut path_maps_levels: u8;
        static mut path_tables: u8;
        static mut path_models_levels: u8;
        static mut path_models_levels_copy: u8;
        static mut path_scripts: u8;
        static mut path_tables_characterinfo: u8;
        static mut path_internal: u8;
        static mut path_internal_copy: u8;
        static mut path_players: u8;
        static mut path_savegame: u8;
        static mut path_tables_levels: u8;
        static mut path_movies: u8;
        static mut resolution_index: u8;
        static mut cmdline_directsound3d: u8;
        static mut cmdline_flag_60ad6d: u8;
        static mut cmdline_flag_60ad6e: u8;
        static mut cmdline_eax: u8;
        static mut cmdline_pack: u8;
        static mut console_sound_handle: u8;
        static mut console_sound_buffer: u8;
        static mut Summoner_options: u8;
        static mut resolution_table: u8;
        static mut mp_net_port: u8;
        static mut ci_root_to_position: u8;
        static mut S3d_load_lightmaps: u8;
        static mut gr_antialias_enabled: u8;
        static mut pxo_cfg: u8;
        static mut pxo_run_updater_on_exit: u8;
        static mut calling_a_command_function: u8;
        static mut doing_help_for_comand: u8;
        static mut checking_status_for_command: u8;
        static mut command_argument_float: u8;
        static mut string_buffer: u8;
        static mut next_arg: u8;
        static mut cmdline_param_port: u8;
        static mut cmdline_param_directsound3d: u8;
        static mut cmdline_param_eax: u8;
        static mut cmdline_param_pack: u8;
        static mut cmdline_param_glide: u8;
        static mut cmdline_param_direct3d: u8;
        static mut cmdline_param_800: u8;
        static mut cmdline_param_1024: u8;
        static mut cmdline_param_dsinit: u8;
    }
    #[no_mangle]
    pub static main_loop_d: S<MainLoopData> = S(MainLoopData {
        game_flags: &raw mut game_flags as _,
        mp_netgame_state: (&raw mut mp_netgame).wrapping_add(84) as _,
        d3d_use_vertex_buffer: &raw mut d3d_use_vertex_buffer as _,
        d3d_vertex_buffer_pos: &raw mut d3d_vertex_buffer_pos as _,
        levelrender_d3d_vertex_buffer_pos: &raw mut levelrender_d3d_vertex_buffer_pos as _,
        level_session_time: (&raw mut level_info).wrapping_add(96) as _,
        level_time: &raw mut level_time as _,
        reported_frametime: &raw mut reported_frametime as _,
        camera_view_pos: (&raw mut game_camera).wrapping_add(648) as _,
        camera_view_orient: (&raw mut game_camera).wrapping_add(660) as _,
        camera_fov: (&raw mut game_camera).wrapping_add(412) as _,
        cutscene_active_count: &raw mut cutscene_active_count as _,
        cutscene_frametime: &raw mut cutscene_frametime as _,
        player_input: &raw mut player_input as _,
        gameplay_no_render_60a630: &raw mut gameplay_no_render_60a630 as _,
        move_target_decal_visible: &raw mut move_target_decal_visible as _,
        Render_3d_obstacles: &raw mut Render_3d_obstacles as _,
        cursor_visible: &raw mut cursor_visible as _,
        font_small: &raw mut font_small as _,
        font_main: &raw mut font_main as _,
        font_bones_small: &raw mut font_bones_small as _,
        level_mem: [&raw mut level_mem_2693020 as _, &raw mut level_s3d_mem as _, &raw mut level_mem_269301c as _, &raw mut level_mem_2693008 as _, &raw mut level_mem_2693018 as _, &raw mut level_mem_2693010 as _, &raw mut level_mem_2693014 as _, &raw mut level_texture_mem as _],
        level_filename: &raw mut level_info as _,
        level_script_name: (&raw mut level_info).wrapping_add(32) as _,
        level_prev_filename: (&raw mut level_info).wrapping_add(64) as _,
        level_is_town: &raw mut level_is_town as _,
        level_load_num_steps: &raw mut level_load_num_steps as _,
        level_load_start_time: &raw mut level_load_start_time as _,
        paths: [&raw mut path_root as _, &raw mut path_data as _, &raw mut path_multicache as _, &raw mut path_interface as _, &raw mut path_maps_characters as _, &raw mut path_maps_effects as _, &raw mut path_maps_items as _, &raw mut path_maps_levels as _, &raw mut path_tables as _, &raw mut path_models_levels as _, &raw mut path_models_levels_copy as _, &raw mut path_scripts as _, &raw mut path_tables_characterinfo as _, &raw mut path_internal as _, &raw mut path_internal_copy as _, &raw mut path_players as _, &raw mut path_savegame as _, &raw mut path_tables_levels as _, &raw mut path_movies as _],
        resolution_index: &raw mut resolution_index as _,
        cmdline_directsound3d: &raw mut cmdline_directsound3d as _,
        cmdline_flag_60ad6d: &raw mut cmdline_flag_60ad6d as _,
        cmdline_flag_60ad6e: &raw mut cmdline_flag_60ad6e as _,
        cmdline_eax: &raw mut cmdline_eax as _,
        cmdline_pack: &raw mut cmdline_pack as _,
        console_sound_handle: &raw mut console_sound_handle as _,
        console_sound_buffer: &raw mut console_sound_buffer as _,
        options: &raw mut Summoner_options as _,
        resolution_table: &raw mut resolution_table as _,
        mp_net_port: &raw mut mp_net_port as _,
        ci_root_to_position: &raw mut ci_root_to_position as _,
        S3d_load_lightmaps: &raw mut S3d_load_lightmaps as _,
        gr_antialias_enabled: &raw mut gr_antialias_enabled as _,
        pxo_cfg_flags: &raw mut pxo_cfg as _,
        pxo_run_updater_on_exit: &raw mut pxo_run_updater_on_exit as _,
        calling_a_command_function: &raw mut calling_a_command_function as _,
        doing_help_for_comand: &raw mut doing_help_for_comand as _,
        checking_status_for_command: &raw mut checking_status_for_command as _,
        command_argument_float: &raw mut command_argument_float as _,
        string_buffer: &raw mut string_buffer as _,
        next_arg: &raw mut next_arg as _,
        cmdline: [&raw mut cmdline_param_port as _, &raw mut cmdline_param_directsound3d as _, &raw mut cmdline_param_eax as _, &raw mut cmdline_param_pack as _, &raw mut cmdline_param_glide as _, &raw mut cmdline_param_direct3d as _, &raw mut cmdline_param_800 as _, &raw mut cmdline_param_1024 as _, &raw mut cmdline_param_dsinit as _],
    });
}

/// game/gamesound.cpp's `tables_game_gs_d`.
#[cfg(feature = "retired_data")]
#[rustfmt::skip]
pub mod tables_game_gs {
    use super::*;
    use crate::tables_game::GsData;
    extern "C" {
        #[link_name = "game_gamesound$_ZL18surface_type_names"] static mut surface_type_names: u8;
        #[link_name = "game_gamesound$_ZL13surface_types"] static mut surface_types: u8;
        #[link_name = "game_gamesound$_ZL17num_surface_types"] static mut num_surface_types: u8;
        #[link_name = "game_gamesound$_ZL20feedback_event_names"] static mut feedback_event_names: u8;
        #[link_name = "game_gamesound$_ZL20feedback_first_sound"] static mut feedback_first_sound: u8;
        #[link_name = "game_gamesound$_ZL20feedback_sound_count"] static mut feedback_sound_count: u8;
        #[link_name = "game_gamesound$_ZL15feedback_chance"] static mut feedback_chance: u8;
        #[link_name = "game_gamesound$_ZL19num_feedback_sounds"] static mut num_feedback_sounds: u8;
        #[link_name = "game_gamesound$_ZL15feedback_sounds"] static mut feedback_sounds: u8;
    }
    #[no_mangle]
    pub static tables_game_gs_d: S<GsData> = S(GsData {
        surface_type_names: &raw mut surface_type_names as _,
        surface_types: &raw mut surface_types as _,
        num_surface_types: &raw mut num_surface_types as _,
        feedback_event_names: &raw mut feedback_event_names as _,
        feedback_first_sound: &raw mut feedback_first_sound as _,
        feedback_sound_count: &raw mut feedback_sound_count as _,
        feedback_chance: &raw mut feedback_chance as _,
        num_feedback_sounds: &raw mut num_feedback_sounds as _,
        feedback_sounds: &raw mut feedback_sounds as _,
    });
}

/// vsdk/frametime.cpp's `mem_time_ft_d`.
#[cfg(feature = "retired_data")]
#[rustfmt::skip]
pub mod mem_time_ft {
    use super::*;
    use crate::mem_time::FtData;
    extern "C" {
        static mut actual_frametime: u8;
        static mut reported_frametime: u8;
        static mut fps: u8;
        static mut frametime_divisor: u8;
        static mut min_reported_frametime: u8;
        static mut max_reported_frametime: u8;
        #[link_name = "vsdk_frametime$_ZL23frametime_history_index"] static mut frametime_history_index: u8;
        #[link_name = "vsdk_frametime$_ZL17frametime_history"] static mut frametime_history: u8;
        #[link_name = "vsdk_frametime$_ZL19frametime_saved_min"] static mut frametime_saved_min: u8;
        #[link_name = "vsdk_frametime$_ZL19frametime_saved_max"] static mut frametime_saved_max: u8;
        #[link_name = "vsdk_frametime$_ZL15frames_rendered"] static mut frames_rendered: u8;
        static mut milliseconds_unpaused: u8;
        #[link_name = "vsdk_frametime$_ZL18previous_done_time"] static mut previous_done_time: u8;
        #[link_name = "vsdk_frametime$_ZL23total_history_frametime"] static mut total_history_frametime: u8;
        #[link_name = "vsdk_frametime$_ZL21Frametime_initialized"] static mut Frametime_initialized: u8;
        #[link_name = "vsdk_frametime$_ZL16Frametime_paused"] static mut Frametime_paused: u8;
        #[link_name = "vsdk_frametime$_ZL22Animation_timer_paused"] static mut Animation_timer_paused: u8;
        #[link_name = "vsdk_frametime$_ZL18frametime_ms_carry"] static mut frametime_ms_carry: u8;
        static mut exp_repro_virtual: u8;
        static mut exp_repro_dt: u8;
        static mut exp_display_exact_ms: u8;
    }
    #[no_mangle]
    pub static mem_time_ft_d: S<FtData> = S(FtData {
        actual: &raw mut actual_frametime as _,
        reported: &raw mut reported_frametime as _,
        fps: &raw mut fps as _,
        divisor: &raw mut frametime_divisor as _,
        min: &raw mut min_reported_frametime as _,
        max: &raw mut max_reported_frametime as _,
        history_index: &raw mut frametime_history_index as _,
        history: &raw mut frametime_history as _,
        saved_min: &raw mut frametime_saved_min as _,
        saved_max: &raw mut frametime_saved_max as _,
        frames_rendered: &raw mut frames_rendered as _,
        ms_unpaused: &raw mut milliseconds_unpaused as _,
        previous_done_time: &raw mut previous_done_time as _,
        total_history: &raw mut total_history_frametime as _,
        initialized: &raw mut Frametime_initialized as _,
        paused: &raw mut Frametime_paused as _,
        anim_paused: &raw mut Animation_timer_paused as _,
        ms_carry: &raw mut frametime_ms_carry as _,
        repro_virtual: &raw mut exp_repro_virtual as _,
        repro_dt: &raw mut exp_repro_dt as _,
        display_exact_ms: &raw mut exp_display_exact_ms as _,
    });
}

/// vsdk/timer.cpp's `mem_time_timer_d`.
#[cfg(feature = "retired_data")]
#[rustfmt::skip]
pub mod mem_time_timer {
    use super::*;
    use crate::mem_time::TimerData;
    extern "C" {
        static mut timer_qpc_last: u8;
        static mut timer_tsc_ticks: u8;
        static mut timer_qpc_base: u8;
        static mut timer_initialized: u8;
        static mut timer_qpc_freq_low32: u8;
        #[link_name = "vsdk_timer$_ZL15timer_qpc_shift"] static mut timer_qpc_shift: u8;
        static mut timer_lock: u8;
    }
    #[no_mangle]
    pub static mem_time_timer_d: S<TimerData> = S(TimerData {
        qpc_last: &raw mut timer_qpc_last as _,
        tsc_ticks: &raw mut timer_tsc_ticks as _,
        qpc_base: &raw mut timer_qpc_base as _,
        initialized: &raw mut timer_initialized as _,
        freq_low32: &raw mut timer_qpc_freq_low32 as _,
        qpc_shift: &raw mut timer_qpc_shift as _,
        lock: &raw mut timer_lock as _,
    });
}

/// vsdk/timestamp.cpp's `mem_time_ts_d`.
#[cfg(feature = "retired_data")]
#[rustfmt::skip]
pub mod mem_time_ts {
    use super::*;
    use crate::mem_time::TsData;
    extern "C" {
        static mut Timestamp_ticker: u8;
        static mut Timestamp_realtime_ticker: u8;
        #[link_name = "vsdk_timestamp$_ZL16Timestamp_paused"] static mut Timestamp_paused: u8;
    }
    #[no_mangle]
    pub static mem_time_ts_d: S<TsData> = S(TsData {
        ticker: &raw mut Timestamp_ticker as _,
        realtime: &raw mut Timestamp_realtime_ticker as _,
        paused: &raw mut Timestamp_paused as _,
    });
}

/// The single objects.
#[cfg(feature = "retired_data")]
pub mod single {
    use super::*;
    extern "C" {
        #[link_name = "vsdk_cmdline$_ZL14cmdline_params"]
        static mut cmdline_params: u8;
        static credits_text_width: c_int;
    }

    /// vsdk/cmdline.cpp: `extern "C" CmdLineParam *const files_cmdline_head = &cmdline_params;`
    #[no_mangle]
    pub static files_cmdline_head: S<*mut c_void> = S(&raw mut cmdline_params as _);

    /// game/new_credits.cpp: `extern "C" const int *const tables_game_credits_text_width = credits_text_width;`
    #[no_mangle]
    pub static tables_game_credits_text_width: S<*const c_int> = S(&raw const credits_text_width);

    /// game/unnamed_dialogue_table_0x4feb50.cpp: the five action names the dialogue parser stores by address.
    #[no_mangle]
    pub static tables_game_dlg_names: S<[*const c_char; 5]> =
        S([c"AdjustXP".as_ptr(), c"AdjustSP".as_ptr(), c"AdjustGP".as_ptr(), c"Gain Item".as_ptr(), c"Lose Item".as_ptr()]);

    /// 0x59db70 (game/unnamed_lamp_glow_0x4c0a40.cpp): -1 until lamp_glow_load.
    #[no_mangle]
    pub static mut lamp_glow_bitmap: c_int = -1;
    /// 0x24893e8: 300 records of 0x18 bytes (scene_effects/layout.rs, LampGlow).
    #[no_mangle]
    pub static mut lamp_glows: Al16<[u8; 300 * 0x18]> = Al16([0; 300 * 0x18]);
    const _: () = assert!(core::mem::size_of::<crate::scene_effects::layout::LampGlow>() == 0x18);
    /// 0x248b008
    #[no_mangle]
    pub static mut lamp_glow_count: c_int = 0;

    /// 0x5a9604 (vsdk/unnamed_build_stamp_0x52f450.cpp): the placeholders of the retail exe.
    #[no_mangle]
    pub static mut build_stamp_checksum: c_int = 0x0101_0101;
    /// 0x5a9608
    #[no_mangle]
    pub static mut build_stamp_expiry: c_int = 0x0202_0202;
    /// 0x5a960c: 72 bytes, the rest zero.
    #[no_mangle]
    pub static mut build_stamp_name: Al16<[u8; 72]> = {
        let text = b"Read the Foundation Novels from Asimov.  I liked them.";
        let mut a = [0u8; 72];
        let mut i = 0;
        while i < text.len() {
            a[i] = text[i];
            i += 1;
        }
        Al16(a)
    };

    /// src/link/x64_stubs.c: EAX.DLL ordinal 5 has no 64-bit DLL; plain DirectSound instead, so the game finds no EAX property set.
    #[no_mangle]
    pub unsafe extern "system" fn EAXDirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> i32 {
        extern "system" {
            fn DirectSoundCreate(guid: *const c_void, out: *mut *mut c_void, outer: *mut c_void) -> i32;
        }
        DirectSoundCreate(guid, out, outer)
    }
}
