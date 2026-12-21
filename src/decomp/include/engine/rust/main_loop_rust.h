// main_loop_rust.h - the Rust port, round 12 (src/rust/notes/main_loop.md, 2026-12-20): the module main_loop (the main
// loop and the crash handler: game/summoner.cpp, three functions of game/gameplay.cpp, frametime_wait_us of
// vsdk/frametime.cpp, vsdk/unnamed_exceptionhandler_0x5419a0.cpp). The C++ references (cpp_<name>, renamed by windows in
// the units under RUST_MAIN_LOOP), the Rust exports (rs_main_loop_<name>, src/rust/pathfinding/src/main_loop.rs) and the
// data table the Rust reads the C++'s globals through (several of them are macros into structures: camera_view_pos,
// level_filename, mp_netgame_state, pxo_cfg_flags). Not original code.
#ifndef ENGINE_RUST_MAIN_LOOP_RUST_H
#define ENGINE_RUST_MAIN_LOOP_RUST_H

#include <windows.h>

class CmdLineParam;
struct SummonerOptions;

// The C++ references (the unit bodies under RUST_MAIN_LOOP).
void cpp_state_game_frame();
void cpp_game_render_frame();
bool cpp_level_load();
void cpp_LoadSettings();
void cpp_GameInit();
void cpp_setup_data_paths();
void cpp_game_cleanup();
void cpp_cmd_play_sound();
void cpp_summoner_cfg_load();
void cpp_launch_updater();
void cpp_cmd_gamma();
void cpp_cmdline_read_params();
void cpp_summoner_cfg_save();
void cpp_cmd_stop_sound();
int cpp_MainLoop();
void cpp_console_sound_stop();
int WINAPI cpp_WinMain(HINSTANCE, HINSTANCE, LPSTR, int);
void cpp_game_shutdown_systems();
void cpp_mem_time_frametime_wait_us(int us);
int cpp_RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message);

// The data the Rust reads and writes (the C++ keeps it; pointers resolved by the compiler, so macros work).
struct main_loop_data {
    int *m_game_flags;
    int *m_mp_netgame_state;
    bool *m_d3d_use_vertex_buffer;
    int *m_d3d_vertex_buffer_pos;
    int *m_levelrender_d3d_vertex_buffer_pos;
    float *m_level_session_time;
    float *m_level_time;
    float *m_reported_frametime;
    float *m_camera_view_pos;      // vector3
    float *m_camera_view_orient;   // matrix (9 floats)
    float *m_camera_fov;
    int *m_cutscene_active_count;
    float *m_cutscene_frametime;
    unsigned int *m_player_input;
    int *m_gameplay_no_render_60a630;
    bool *m_move_target_decal_visible;
    bool *m_Render_3d_obstacles;
    bool *m_cursor_visible;
    int *m_font_small;
    int *m_font_main;
    int *m_font_bones_small;
    int *m_level_mem[8];           // level_load's stores, in its order
    char *m_level_filename;
    char *m_level_script_name;
    char *m_level_prev_filename;
    bool *m_level_is_town;
    int *m_level_load_num_steps;
    int *m_level_load_start_time;
    int *m_paths[19];              // setup_data_paths' ids (see the glue for the order)
    int *m_resolution_index;
    bool *m_cmdline_directsound3d;
    bool *m_cmdline_flag_60ad6d;
    bool *m_cmdline_flag_60ad6e;
    bool *m_cmdline_eax;
    bool *m_cmdline_pack;
    int *m_console_sound_handle;
    int *m_console_sound_buffer;
    SummonerOptions *m_options;
    unsigned int *m_resolution_table;   // [3][2]
    unsigned short *m_mp_net_port;
    bool *m_ci_root_to_position;
    bool *m_S3d_load_lightmaps;
    bool *m_gr_antialias_enabled;
    unsigned int *m_pxo_cfg_flags;
    int *m_pxo_run_updater_on_exit;
    int *m_calling_a_command_function;
    int *m_doing_help_for_comand;
    int *m_checking_status_for_command;
    float *m_command_argument_float;
    char *m_string_buffer;
    char *m_next_arg;
    CmdLineParam *m_cmdline[9];    // port, directsound3d, eax, pack, glide, direct3d, 800, 1024, dsinit
};

extern "C" {
extern const main_loop_data main_loop_d;
extern unsigned long long rs_main_loop_counters[];
void rs_main_loop_state_game_frame();
void rs_main_loop_game_render_frame();
bool rs_main_loop_level_load();
void rs_main_loop_LoadSettings();
void rs_main_loop_GameInit();
void rs_main_loop_setup_data_paths();
void rs_main_loop_game_cleanup();
void rs_main_loop_cmd_play_sound();
void rs_main_loop_summoner_cfg_load();
void rs_main_loop_launch_updater();
void rs_main_loop_cmd_gamma();
void rs_main_loop_cmdline_read_params();
void rs_main_loop_summoner_cfg_save();
void rs_main_loop_cmd_stop_sound();
int rs_main_loop_MainLoop();
void rs_main_loop_console_sound_stop();
int rs_main_loop_WinMain(HINSTANCE, HINSTANCE, LPSTR, int);
void rs_main_loop_game_shutdown_systems();
void rs_main_loop_mem_time_frametime_wait_us(int us);
int rs_main_loop_RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message);
}

#define RS_MAIN_LOOP_COUNT 23

#endif
