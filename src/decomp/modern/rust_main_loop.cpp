// The Rust port, round 12 (docs/future/rust-port.md, src/rust/notes/main_loop.md, 2026-12-20): the glue of the module
// main_loop (the main loop and the crash handler: game/summoner.cpp, state_game_frame / game_render_frame / level_load of
// game/gameplay.cpp, frametime_wait_us of vsdk/frametime.cpp, vsdk/unnamed_exceptionhandler_0x5419a0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MAIN_LOOP. Not original code.
//
// --rust (RUST_MAIN_LOOP): each of the 20 public names below forwards to the Rust export rs_main_loop_<name>
// (src/rust/pathfinding/src/main_loop.rs); the C++ bodies, renamed cpp_<name> in the units (engine/rust/main_loop_rust.h),
// are linked but not called. console_command objects keep the public cmd_* names, so they reach the Rust through these
// wrappers. modern_crash_filter, hprintf and frametime_wait_us are internal to the Rust (no public C++ name).
//
// --rust-check (RUST_MAIN_LOOP_CHECK as well): two functions are compared, C++ first: RecordExceptionInfo (the C++ writes
// the report for real; its WriteFile calls and the clock it reads are recorded; then the Rust runs dry with that clock,
// its log file shims writing into memory, and the two texts are compared byte by byte) and launch_updater (the C++ starts
// the process through a recorder; the Rust runs dry, its CreateProcess shim records; the command lines and STARTUPINFO
// are compared). The other 18 are trace-only (the C++ alone): they are the sequencers of the game (start-up, the frame,
// the level load, shutdown), the console's sound commands and summoner.cfg; they change every subsystem and cannot run
// twice. Their check is the state trace / GrTrace / GlTrace / PixTrace of --rust against the settled build, helper_b's
// table and globals images, and the difftest (tools/rust-main_loop-difftest.mjs: an ordered call log with arguments).
#ifdef RUST_MAIN_LOOP

#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <windows.h>
#include "vsdk/os/os.h"
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/os/registry.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/exceptionhandler.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/localize/localize.h"
#include "vsdk/net/net.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/snd/snd.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/window.h"
#include "engine/effects/effect_stream.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/automap.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multisave.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "summoner/interface/new_pxochat.h"
#include "experimental/experimental.h"
#include "modern/modern.h"
#include "engine/rust/main_loop_rust.h"
#include "engine/rust/rust_glue.h"

// Declarations of the units' globals and helpers that no header has (they are defined in the units).
extern int path_root, path_data, path_multicache, path_interface, path_maps_characters, path_maps_effects, path_maps_items,
    path_maps_levels, path_tables, path_scripts, path_tables_characterinfo, path_players, path_savegame, path_tables_levels,
    path_movies;
extern int font_small, font_main, font_bones_small;
extern bool cmdline_directsound3d, cmdline_flag_60ad6d, cmdline_flag_60ad6e, cmdline_eax, cmdline_pack;
extern int console_sound_handle, console_sound_buffer;
extern CmdLineParam cmdline_param_port, cmdline_param_directsound3d, cmdline_param_eax, cmdline_param_pack,
    cmdline_param_glide, cmdline_param_direct3d, cmdline_param_800, cmdline_param_1024, cmdline_param_dsinit;
#ifdef FIXED_BUILD
extern uint resolution_table[3][2];
#endif
extern float level_time;
extern int level_load_num_steps, level_load_start_time;
extern int gameplay_no_render_60a630;
extern bool move_target_decal_visible, Render_3d_obstacles;
extern int levelrender_d3d_vertex_buffer_pos;
void modern_plant_crash_init();

enum {
    F_STATE_GAME_FRAME, F_GAME_RENDER_FRAME, F_LEVEL_LOAD, F_LOAD_SETTINGS, F_GAME_INIT, F_SETUP_DATA_PATHS, F_GAME_CLEANUP,
    F_CMD_PLAY_SOUND, F_SUMMONER_CFG_LOAD, F_LAUNCH_UPDATER, F_CMD_GAMMA, F_CMDLINE_READ_PARAMS, F_SUMMONER_CFG_SAVE,
    F_CMD_STOP_SOUND, F_MAIN_LOOP, F_CONSOLE_SOUND_STOP, F_WIN_MAIN, F_GAME_SHUTDOWN_SYSTEMS, F_MODERN_CRASH_FILTER,
    F_FRAMETIME_WAIT_US, F_MEM_TIME_FRAMETIME_WAIT_US, F_RECORD_EXCEPTION_INFO, F_HPRINTF, F_COUNT
};
static_assert(F_COUNT == RS_MAIN_LOOP_COUNT, "rust_main_loop: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "state_game_frame", "game_render_frame", "level_load", "LoadSettings", "GameInit", "setup_data_paths", "game_cleanup",
    "cmd_play_sound", "summoner_cfg_load", "launch_updater", "cmd_gamma", "cmdline_read_params", "summoner_cfg_save",
    "cmd_stop_sound", "MainLoop", "console_sound_stop", "WinMain", "game_shutdown_systems", "modern_crash_filter",
    "frametime_wait_us", "mem_time_frametime_wait_us", "RecordExceptionInfo", "hprintf",
};
// 1: compared in check mode (C++ first, the Rust dry); 0: trace-only.
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
};

// ---- the data table ----------------------------------------------------------------------------------------------
static_assert(sizeof(SummonerOptions) == 0x40 && offsetof(SummonerOptions, gamma_correction) == 0x30 &&
              offsetof(SummonerOptions, cfg_34) == 0x34 && offsetof(SummonerOptions, cfg_3c) == 0x3c &&
              offsetof(SummonerOptions, lightmaps_off) == 0x20 && offsetof(SummonerOptions, antialias) == 0x2c &&
              offsetof(SummonerOptions, texture_quality) == 0x1c && offsetof(SummonerOptions, fog_quality) == 0x28,
              "main_loop.rs mirrors SummonerOptions");
static_assert(sizeof(camera_view_pos) == 12 && sizeof(camera_view_orient) == 36, "main_loop.rs: vector3 and matrix");
static_assert(sizeof(main_loop_data) == 8 * (21 + 8 + 6 + 19 + 22 + 9), "main_loop.rs mirrors main_loop_data");
static_assert(sizeof(File) == 0x118, "main_loop.rs: FileStore");
static_assert(sizeof(pxo_cfg_flags) == 4 && sizeof(mp_net_port) == 2, "main_loop.rs: widths");

extern "C" const main_loop_data main_loop_d = {
    &game_flags, &mp_netgame_state, &d3d_use_vertex_buffer, &d3d_vertex_buffer_pos, &levelrender_d3d_vertex_buffer_pos,
    &level_session_time, &level_time, &reported_frametime, (float *)&camera_view_pos, (float *)&camera_view_orient,
    &camera_fov, &cutscene_active_count, &cutscene_frametime, player_input, &gameplay_no_render_60a630,
    &move_target_decal_visible, &Render_3d_obstacles, &cursor_visible, &font_small, &font_main, &font_bones_small,
    { &level_mem_2693020, &level_s3d_mem, &level_mem_269301c, &level_mem_2693008, &level_mem_2693018, &level_mem_2693010,
      &level_mem_2693014, &level_texture_mem },
    level_filename, level_script_name, level_prev_filename, &level_is_town, &level_load_num_steps, &level_load_start_time,
    { &path_root, &path_data, &path_multicache, &path_interface, &path_maps_characters, &path_maps_effects, &path_maps_items,
      &path_maps_levels, &path_tables, &path_models_levels, &path_models_levels_copy, &path_scripts,
      &path_tables_characterinfo, &path_internal, &path_internal_copy, &path_players, &path_savegame, &path_tables_levels,
      &path_movies },
    &resolution_index, &cmdline_directsound3d, &cmdline_flag_60ad6d, &cmdline_flag_60ad6e, &cmdline_eax, &cmdline_pack,
    &console_sound_handle, &console_sound_buffer, &Summoner_options, &resolution_table[0][0], &mp_net_port,
    &ci_root_to_position, &S3d_load_lightmaps, &gr_antialias_enabled, (unsigned int *)&pxo_cfg_flags,
    &pxo_run_updater_on_exit, &calling_a_command_function, &doing_help_for_comand, &checking_status_for_command,
    &command_argument_float, string_buffer, next_arg,
    { &cmdline_param_port, &cmdline_param_directsound3d, &cmdline_param_eax, &cmdline_param_pack, &cmdline_param_glide,
      &cmdline_param_direct3d, &cmdline_param_800, &cmdline_param_1024, &cmdline_param_dsinit },
};

// ---- check-mode state (the dry runs) -----------------------------------------------------------------------------
// While dry_on is set the Rust's outside-world shims (the crash log, CreateProcess, the clock) record instead of acting.
static int dry_on;
static char dry_log[1 << 16];   // the text the Rust's dry run wrote
static size_t dry_len;
static bool dry_overflow;
static char cpp_log[1 << 16];   // the text the C++ wrote (recorded in check mode)
static size_t cpp_len;
static bool cpp_overflow;
static int cpp_rec_on;          // the C++ reference is running under the recorders
static unsigned long long rec_time;   // the clock the C++ read (replayed for the Rust)
static bool rec_time_set;
static char dry_cmd[2048], cpp_cmd[2048];
static unsigned char dry_si[sizeof(STARTUPINFOA)], cpp_si[sizeof(STARTUPINFOA)];
static int dry_cp_calls, cpp_cp_calls;

static void log_append(char *buf, size_t cap, size_t *len, bool *over, const void *p, size_t n)
{
    if (*len + n > cap) {
        n = cap - *len;
        *over = true;
    }
    memcpy(buf + *len, p, n);
    *len += n;
}

// ---- the shims (the Rust's calls out of the units) -------------------------------------------------------------
extern "C" {
// MainLoop / WinMain
void rs_main_loop_cb_atexit_nop() { atexit(atexit_nop_512590); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_os_poll() { os_poll(); }
int rs_main_loop_cb_GameTick() { return GameTick(); }
#endif
void rs_main_loop_cb_modern_host_init() { modern_host_init(); }
bool rs_main_loop_cb_modern_host() { return modern_host(); }
void rs_main_loop_cb_cd_select_drive() { cd_select_drive(); }
void rs_main_loop_cb_set_crash_filter(LONG(WINAPI *f)(PEXCEPTION_POINTERS)) { SetUnhandledExceptionFilter(f); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_main_loop_cb_RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message) { return RecordExceptionInfo(data, message); }
#endif
// LoadSettings
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_os_init(const char *a, const char *b) { os_init(a, b); }
#endif
void rs_main_loop_cb_modern_agent_init() { modern_agent_init(); }
void rs_main_loop_cb_modern_repro_init() { modern_repro_init(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_modern_plant_crash_init() { modern_plant_crash_init(); }
#endif
void rs_main_loop_cb_modern_keys_init() { modern_keys_init(); }
void rs_main_loop_cb_os_registry_set_app_key(const char *a, const char *b) { os_registry_set_app_key(a, b); }
void rs_main_loop_cb_os_registry_write_dword(const char *s, const char *k, DWORD v) { os_registry_write_dword(s, k, v); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_main_loop_cb_os_registry_read_dword(const char *s, const char *k, DWORD *out, DWORD def)
{
    return os_registry_read_dword(s, k, out, def);
}
void rs_main_loop_cb_os_registry_read_string(const char *s, const char *k, char *out, const char *def)
{
    os_registry_read_string(s, k, out, def);
}
#endif
void rs_main_loop_cb_os_registry_write_string(const char *s, const char *k, const char *v) { os_registry_write_string(s, k, v); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_main_loop_cb_cmdline_found(CmdLineParam *p) { return p->found(); }
int rs_main_loop_cb_cmdline_get_arg_int(CmdLineParam *p) { return p->get_arg_int(); }
void rs_main_loop_cb_cmdline_init(bool a, int b) { cmdline_init(a, b); }
void rs_main_loop_cb_timer_init() { timer_init(); }
void rs_main_loop_cb_file_init(const char *a, int b) { file_init(a, b); }
#endif
void rs_main_loop_cb_localize_init() { localize_init(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_CdCheck() { CdCheck(); }
#endif
void rs_main_loop_cb_effects_load_bases() { effects_load_bases(); }
void rs_main_loop_cb_nw_init_networking(unsigned short port) { nw_init_networking(port); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_key_init(int a, bool b) { key_init(a, b); }
#endif
void rs_main_loop_cb_bm_init() { bm_init(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_mouse_init(int w, int h) { mouse_init(w, h); }
HWND rs_main_loop_cb_os_get_main_wnd() { return os_get_main_wnd(); }
#endif
void rs_main_loop_cb_snd_init(HWND wnd, int rate, int bits, int ch, bool ds3d, bool eax, bool nosnd, bool dsinit)
{
    snd_init(wnd, rate, bits, ch, ds3d, eax, nosnd, dsinit);
}
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_sounds_parse_table() { sounds_parse_table(); }
void rs_main_loop_cb_ca_system_init(int n) { ca_system_init(n); }
void rs_main_loop_cb_init_char_types(int n) { init_char_types(n); }
#endif
// The line is a literal here as in LoadSettings, so that the difftest compares its text.
void rs_main_loop_cb_log_direct3d(void) { modern_log("display: -direct3d: the 64-bit game has no Direct3D or Glide; OpenGL is used"); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_main_loop_cb_exp_ini_int(const char *s, const char *k, int def) { return exp_ini_int(s, k, def); }
#endif
void rs_main_loop_cb_gr_init(int w, int h, int renderer, int mode, HWND wnd, float cfg34, bool b)
{
    gr_init(w, h, renderer, mode, wnd, cfg34, b);
}
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_ui_init() { ui_init(); }
void rs_main_loop_cb_gr_load_reflection_map() { gr_load_reflection_map(); }
void rs_main_loop_cb_mouse_move_to(int x, int y) { mouse_move_to(x, y); }
#endif
void rs_main_loop_cb_ui_button_color_set(int i, int r, int g, int b, int a) { ui_button_colors[i].set(r, g, b, a); }
void rs_main_loop_cb_ui_window_color_set(int i, int r, int g, int b, int a) { ui_window_colors[i].set(r, g, b, a); }
void rs_main_loop_cb_file_make_path(int id, const char *name, char *out) { file_make_path(id, name, out); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_vif_records_reset() { vif_records_reset(); }
void rs_main_loop_cb_gr_set_use_buffered_alpha_polys(bool on) { gr_set_use_buffered_alpha_polys(on); }
#endif
// setup_data_paths
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_main_loop_cb_file_add_path(const char *dir, const char *exts) { return file_add_path(dir, exts); }
#endif
const char *rs_main_loop_cb_modern_save_folder() { return modern_save_folder(); }
// GameInit
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_exp_game_options_init() { exp_game_options_init(); }
#endif
int rs_main_loop_cb_exp_repro_game_seed() { return exp_repro_game_seed(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_os_seed_random(int seed) { os_seed_random(seed); }
int rs_main_loop_cb_gr_load_font(const char *name, int n) { return gr_load_font(name, n); }
void rs_main_loop_cb_console_set_font(int f) { console_set_font(f); }
void rs_main_loop_cb_gr_fade_in(int n) { gr_fade_in(n); }
void rs_main_loop_cb_gameplay_load_cursors() { gameplay_load_cursors(); }
void rs_main_loop_cb_effect_stream_init() { effect_stream_init(); }
void rs_main_loop_cb_handle_slots_reset_thunk() { handle_slots_reset_thunk(); }
void rs_main_loop_cb_editor_dialog_init() { editor_dialog_init(); }
int rs_main_loop_cb_timer_get(int scale) { return timer_get(scale); }
void rs_main_loop_cb_spells_parse_table() { spells_parse_table(); }
void rs_main_loop_cb_items_init() { items_init(); }
#endif
void rs_main_loop_cb_alt_textures_parse_table() { alt_textures_parse_table(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_characterinfo_load_party(int path) { characterinfo_load_party(path); }
void rs_main_loop_cb_experience_parse_table() { experience_parse_table(); }
void rs_main_loop_cb_shadows_init() { shadows_init(); }
void rs_main_loop_cb_cutscene_parse_table() { cutscene_parse_table(); }
void rs_main_loop_cb_objects_init() { objects_init(); }
#endif
void rs_main_loop_cb_shadows_parse_table() { shadows_parse_table(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_party_lists_init() { party_lists_init(); }
void rs_main_loop_cb_ai_global_init() { ai_global_init(); }
void rs_main_loop_cb_conversation_db_alloc_storage() { conversation_db.alloc_storage(); }
void rs_main_loop_cb_script_filenames_parse_table() { script_filenames_parse_table(); }
void rs_main_loop_cb_savegame_alloc() { savegame_alloc(); }
#endif
void rs_main_loop_cb_pxo_read_config_thunk() { pxo_read_config_thunk(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_gameseq_init() { gameseq_init(); }
void rs_main_loop_cb_gameseq_set_state(int s) { gameseq_set_state(s); }
void rs_main_loop_cb_game_pause_count_inc() { game_pause_count_inc(); }
void rs_main_loop_cb_music_feedback_parse_tables() { music_feedback_parse_tables(); }
void rs_main_loop_cb_interface_init_global() { interface_init_global(); }
void rs_main_loop_cb_automap_clear_all() { automap_clear_all(); }
void rs_main_loop_cb_gr_set_gamma(float g) { gr_set_gamma(g); }
bool rs_main_loop_cb_gr_is_mode_supported_lightmap_multitexture() { return gr_is_mode_supported(&gr_mode_lightmap_multitexture); }
void rs_main_loop_cb_options_apply_detail() { options_apply_detail(); }
#endif
// k = 0 Joseph, 1 Jekhar, 2 Flece, 3 Rosalind, -1 none (set_current_mempool(NULL)).
static Mempool *const hero_char_pools[4] = { &joseph_char_mempool, &jekhar_char_mempool, &flece_char_mempool, &rosalind_char_mempool };
static Mempool *const hero_model_pools[4] = { &joseph_model_mempool, &jekhar_model_mempool, &flece_model_mempool, &rosalind_model_mempool };
void rs_main_loop_cb_set_current_mempool_hero(int k) { set_current_mempool(k < 0 ? NULL : hero_char_pools[k]); }
void rs_main_loop_cb_character_load_hero(int k, int lods)
{
    character_load(&hero_model_names[2 * k], lods, 1, 0, hero_model_pools[k], hero_char_pools[k]);
}
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_chain_config_reset_defaults() { chain_config_reset_defaults(); }
#endif
// game_cleanup / game_shutdown_systems
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_conversation_db_free() { conversation_db.free(); }
void rs_main_loop_cb_empty_function() { empty_function(); }
void rs_main_loop_cb_cutscene_shutdown_stub() { cutscene_shutdown_stub(); }
void rs_main_loop_cb_fx_shutdown() { fx_shutdown(); }
void rs_main_loop_cb_item_types_free() { item_types_free(); }
void rs_main_loop_cb_spells_free_strings() { spells_free_strings(); }
void rs_main_loop_cb_objects_free_all_thunk() { objects_free_all_thunk(); }
void rs_main_loop_cb_debug_noop_cleanup() { debug_noop_cleanup(); }
void rs_main_loop_cb_interface_reset_state() { interface_reset_state(); }
void rs_main_loop_cb_alt_textures_free() { alt_textures_free(); }
void rs_main_loop_cb_ca_system_close() { ca_system_close(); }
void rs_main_loop_cb_bm_close() { bm_close(); }
void rs_main_loop_cb_gr_close() { gr_close(); }
void rs_main_loop_cb_snd_close() { snd_close(); }
void rs_main_loop_cb_os_close_main_window() { os_close_main_window(); }
#endif
// summoner.cfg and the File members
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_main_loop_cb_file_open(File *f, const char *name, int mode, int path) { return f->open(name, mode, path); }
int rs_main_loop_cb_file_size(File *f, const char *name, int path) { return f->size(name, path); }
int rs_main_loop_cb_file_read(File *f, void *buf, int n, int a, int b) { return f->read(buf, n, a, b); }
void rs_main_loop_cb_file_write(File *f, const void *buf, int n) { f->write(buf, n); }
#endif
void rs_main_loop_cb_file_close(File *f) { f->close(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_main_loop_cb_file_find(File *f, const char *name, int path) { return f->find(name, path); }
int rs_main_loop_cb_gr_get_video_memory_mb() { return gr_get_video_memory_mb(); }
void rs_main_loop_cb_snd_set_group_volume(int g, float v) { snd_set_group_volume(g, v); }
void rs_main_loop_cb_music_set_volume(float v) { music_set_volume(v); }
bool rs_main_loop_cb_snd_is_eax_enabled() { return snd_is_eax_enabled(); }
void rs_main_loop_cb_eax_restore_reverb() { eax_restore_reverb(); }
void rs_main_loop_cb_eax_mute_reverb() { eax_mute_reverb(); }
#endif
// launch_updater
void rs_main_loop_cb_file_get_full_dir(int path, char *out) { file_get_full_dir(path, out); }
int rs_main_loop_cb_create_process(char *cmd, STARTUPINFOA *si, PROCESS_INFORMATION *pi)
{
    if (dry_on) {
        dry_cp_calls++;
        snprintf(dry_cmd, sizeof dry_cmd, "%s", cmd);
        memcpy(dry_si, si, sizeof dry_si);
        return 0;
    }
    return CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_DEFAULT_ERROR_MODE, NULL, NULL, si, pi);
}
// the console commands
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_process_command(int types) { process_command(types); }
void rs_main_loop_cb_print_to_console(const char *text, int flags) { print_to_console((char *)text, flags); }
void rs_main_loop_cb_file_change_ext(char *out, const char *name, const char *ext) { file_change_ext(out, name, ext); }
int rs_main_loop_cb_snd_get_handle(const char *name, float a, float b, float c, int d, bool e)
{
    return snd_get_handle(name, a, b, c, d, e);
}
int rs_main_loop_cb_snd_play_streamed(int h, float v, float p) { return snd_play_streamed(h, v, p); }
bool rs_main_loop_cb_snd_is_playing(int h) { return snd_is_playing(h); }
void rs_main_loop_cb_snd_stop(int h) { snd_stop(h); }
#endif
// state_game_frame
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_main_loop_cb_game_is_paused() { return game_is_paused(); }
void rs_main_loop_cb_party_check_all_dead() { party_check_all_dead(); }
void rs_main_loop_cb_player_input_frame() { player_input_frame(); }
void rs_main_loop_cb_cutscene_sequence_update() { cutscene_sequence_update(); }
void rs_main_loop_cb_automap_reveal_around_party() { automap_reveal_around_party(); }
#endif
int rs_main_loop_cb_cur_character_layer() { return cur_character->layer; }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_level_set_current_layer(int layer) { level_set_current_layer(layer); }
void rs_main_loop_cb_snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient) { snd_change_listener(pos, vel, orient); }
void rs_main_loop_cb_gr_reset_clip() { gr::reset_clip(); }
void rs_main_loop_cb_gr_clear() { gr_clear(); }
void rs_main_loop_cb_vfx_get_camera(vector3 *pos, quaternion *rot) { vfx_get_camera(pos, rot); }
void rs_main_loop_cb_quaternion_to_matrix_b(const quaternion *q, matrix *out) { q->to_matrix_b(out); }
#endif
void rs_main_loop_cb_matrix_mul(matrix *out, const matrix *a, const matrix *b) { *out = *a * *b; }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_shadow_list_clear() { shadow_list_clear(); }
void rs_main_loop_cb_interface_set_view_clip() { interface_set_view_clip(); }
void rs_main_loop_cb_gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool a, int b) { gr_setup_3d(orient, pos, fov, a, b); }
void rs_main_loop_cb_fx_frame(float ft, bool paused) { fx_frame(ft, paused); }
void rs_main_loop_cb_level_script_frame() { level_script_frame(); }
void rs_main_loop_cb_cutscene_events_frame() { cutscene_events_frame(); }
void rs_main_loop_cb_objects_do_frame() { objects_do_frame(); }
void rs_main_loop_cb_cutscene_script_entries_frame() { cutscene_script_entries_frame(); }
int rs_main_loop_cb_conversation_active_frame() { return conversation_active.frame(); }
#endif
void rs_main_loop_cb_mp_game_frame() { mp_game_frame(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_gameplay_update_cursor() { gameplay_update_cursor(); }
void rs_main_loop_cb_hover_tint_set_object(obj *o, float r, float g, float b) { hover_tint_set_object(o, r, g, b); }
void rs_main_loop_cb_hover_tint_set_character(lobj *o, float r, float g, float b) { hover_tint_set_character(o, r, g, b); }
int rs_main_loop_cb_interface_get_screen() { return interface_get_screen(); }
void rs_main_loop_cb_world_mouse_frame(unsigned int *input, vector3 *pos) { world_mouse_frame(input, pos); }
void rs_main_loop_cb_game_draw_leader_marker() { game_draw_leader_marker(); }
#endif
void rs_main_loop_cb_frame_sleep_when_inactive(int a, int b) { frame_sleep_when_inactive(a, b); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_level_apply_pending_change() { level_apply_pending_change(); }
#endif
// game_render_frame
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_move_target_draw_decal() { move_target_draw_decal(); }
bool rs_main_loop_cb_interface_screen_is_fullscreen() { return interface_screen_is_fullscreen(); }
void rs_main_loop_cb_levelrender_render_scene() { levelrender_render_scene(); }
void rs_main_loop_cb_obstacles_debug_render() { obstacles_debug_render(); }
#endif
void rs_main_loop_cb_gr_d3d_invert_depth_test() { gr_d3d_invert_depth_test(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_interface_draw() { interface_draw(); }
#endif
void rs_main_loop_cb_gr_d3d_restore_depth_test() { gr_d3d_restore_depth_test(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_script_editor_frame() { script_editor_frame(); }
#endif
void rs_main_loop_cb_empty_frame_hook_40acc0() { empty_frame_hook_40acc0(); }
static_assert(sizeof(GameTimer) == 4, "main_loop.rs: the fog timer is one int");
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_main_loop_cb_gametimer_valid(GameTimer *t) { return t->valid(); }
int rs_main_loop_cb_gametimer_elapsed_time(GameTimer *t) { return t->GetElapsedTime(); }
void rs_main_loop_cb_gametimer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
void rs_main_loop_cb_gametimer_invalidate(GameTimer *t) { t->invalidate(); }
bool rs_main_loop_cb_levelrender_get_flag_22fb6f7() { return levelrender_get_flag_22fb6f7(); }
float rs_main_loop_cb_fog_get_near_current() { return fog_get_near_current(); }
float rs_main_loop_cb_fog_get_far_current() { return fog_get_far_current(); }
void rs_main_loop_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
#endif
// gr_string_mode (a gr::Mode passed by value) is read here, at the call, as the C++ reads it.
void rs_main_loop_cb_gr_string(int x, int y, const char *text, int font) { gr_string(x, y, text, font, gr_string_mode); }
// level_load
bool rs_main_loop_cb_cd_has_level_data() { return cd_has_level_data(); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_cd_prompt_disc2() { cd_prompt_disc2(); }
#endif
void rs_main_loop_cb_packfile_add(const char *name) { packfile_add(name); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_bm_set_mark() { bm_set_mark(); }
void rs_main_loop_cb_vif_reset_all() { vif_reset_all(); }
void rs_main_loop_cb_snd_level_page_in() { snd_level_page_in(); }
void rs_main_loop_cb_world_pick_reset() { world_pick_reset(); }
void rs_main_loop_cb_ui_model_lights_reset() { ui_model_lights_reset(); }
void rs_main_loop_cb_level_script_read_town_characters(const char *script, bool *is_town, int *nc, int *nm)
{
    level_script_read_town_characters(script, is_town, nc, nm);
}
int rs_main_loop_cb_level_script_load_steps(const char *name) { return level_script_load_steps(name); }
void rs_main_loop_cb_loading_screen_load_bitmap(int models, int b) { loading_screen_load_bitmap(models, b); }
#endif
void rs_main_loop_cb_localize_level_init(const char *name) { localize_level_init(name); }
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_main_loop_cb_level_load_files() { return level_load_files() == true; }
void rs_main_loop_cb_exp_level_loaded(bool ok) { exp_level_loaded(ok); }
#endif
// frametime_wait_us
#ifndef RUST_MAIN_LOOP_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_main_loop_cb_timer_wait(int ms) { timer_wait(ms); }
#endif
// the crash handler's log file and clock
HANDLE rs_main_loop_cb_log_create(const char *path)
{
    if (dry_on)
        return (HANDLE)(intptr_t)0x10;   // a stand-in handle: the dry run writes into memory
    return CreateFileA(path, GENERIC_WRITE, 0, NULL, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_WRITE_THROUGH, NULL);
}
void rs_main_loop_cb_log_seek_end(HANDLE h)
{
    if (!dry_on)
        SetFilePointer(h, 0, NULL, FILE_END);
}
void rs_main_loop_cb_log_write(HANDLE h, const char *buf, DWORD n)
{
    if (dry_on) {
        log_append(dry_log, sizeof dry_log, &dry_len, &dry_overflow, buf, n);
        return;
    }
    DWORD written;
    WriteFile(h, buf, n, &written, NULL);
}
void rs_main_loop_cb_log_close(HANDLE h)
{
    if (!dry_on)
        CloseHandle(h);
}
void rs_main_loop_cb_system_time(unsigned long long *ft)
{
    if (dry_on && rec_time_set) {
        *ft = rec_time;
        return;
    }
    GetSystemTimeAsFileTime((FILETIME *)ft);
}

// The C++ reference's recorders (the units' windows name them under RUST_MAIN_LOOP_CHECK). They act, and record.
BOOL main_loop_cpp_WriteFile(HANDLE file, LPCVOID buf, DWORD n, LPDWORD written, LPOVERLAPPED ov)
{
    if (cpp_rec_on)
        log_append(cpp_log, sizeof cpp_log, &cpp_len, &cpp_overflow, buf, n);
    return WriteFile(file, buf, n, written, ov);
}
void main_loop_cpp_GetSystemTimeAsFileTime(LPFILETIME ft)
{
    GetSystemTimeAsFileTime(ft);
    if (cpp_rec_on) {
        memcpy(&rec_time, ft, 8);
        rec_time_set = true;
    }
}
BOOL main_loop_cpp_CreateProcess(LPCSTR app, LPSTR cmd, LPSECURITY_ATTRIBUTES pa, LPSECURITY_ATTRIBUTES ta, BOOL inherit,
                                 DWORD flags, LPVOID env, LPCSTR dir, LPSTARTUPINFOA si, LPPROCESS_INFORMATION pi)
{
    if (cpp_rec_on) {
        cpp_cp_calls++;
        snprintf(cpp_cmd, sizeof cpp_cmd, "%s", cmd);
        memcpy(cpp_si, si, sizeof cpp_si);
    }
    return CreateProcessA(app, cmd, pa, ta, inherit, flags, env, dir, si, pi);
}
} // extern "C"

// ---- the module record, the report -----------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "main_loop", F_COUNT, fn_names, rs_main_loop_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_MAIN_LOOP_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_main_loop_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust main_loop: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_main_loop_level_loaded() {}

// ---- the public names ----------------------------------------------------------------------------------------------
// MAIN_LOOP_DIFFTEST (tools/rust-main_loop-difftest.mjs only): the test defines the public names itself.
#if defined(MAIN_LOOP_DIFFTEST)
#elif !defined(RUST_MAIN_LOOP_CHECK)
void state_game_frame() { rs_main_loop_state_game_frame(); }
void game_render_frame() { rs_main_loop_game_render_frame(); }
bool level_load() { return rs_main_loop_level_load(); }
void LoadSettings() { rs_main_loop_LoadSettings(); }
void GameInit() { rs_main_loop_GameInit(); }
void setup_data_paths() { rs_main_loop_setup_data_paths(); }
void game_cleanup() { rs_main_loop_game_cleanup(); }
void cmd_play_sound() { rs_main_loop_cmd_play_sound(); }
void summoner_cfg_load() { rs_main_loop_summoner_cfg_load(); }
void launch_updater() { rs_main_loop_launch_updater(); }
void cmd_gamma() { rs_main_loop_cmd_gamma(); }
void cmdline_read_params() { rs_main_loop_cmdline_read_params(); }
void summoner_cfg_save() { rs_main_loop_summoner_cfg_save(); }
void cmd_stop_sound() { rs_main_loop_cmd_stop_sound(); }
int MainLoop() { return rs_main_loop_MainLoop(); }
void console_sound_stop() { rs_main_loop_console_sound_stop(); }
int WINAPI WinMain(HINSTANCE h, HINSTANCE p, LPSTR cmd, int show) { return rs_main_loop_WinMain(h, p, cmd, show); }
void game_shutdown_systems() { rs_main_loop_game_shutdown_systems(); }
void mem_time_frametime_wait_us(int us) { rs_main_loop_mem_time_frametime_wait_us(us); }
int RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message) { return rs_main_loop_RecordExceptionInfo(data, message); }
#else
// Trace-only: the C++ alone (counted).
void state_game_frame() { RG_TRACE_ONLY(&M, F_STATE_GAME_FRAME, cpp_state_game_frame()); }
void game_render_frame() { RG_TRACE_ONLY(&M, F_GAME_RENDER_FRAME, cpp_game_render_frame()); }
bool level_load() { RG_TRACE_ONLY(&M, F_LEVEL_LOAD, cpp_level_load()); }
void LoadSettings() { RG_TRACE_ONLY(&M, F_LOAD_SETTINGS, cpp_LoadSettings()); }
void GameInit() { RG_TRACE_ONLY(&M, F_GAME_INIT, cpp_GameInit()); }
void setup_data_paths() { RG_TRACE_ONLY(&M, F_SETUP_DATA_PATHS, cpp_setup_data_paths()); }
void game_cleanup() { RG_TRACE_ONLY(&M, F_GAME_CLEANUP, cpp_game_cleanup()); }
void cmd_play_sound() { RG_TRACE_ONLY(&M, F_CMD_PLAY_SOUND, cpp_cmd_play_sound()); }
void summoner_cfg_load() { RG_TRACE_ONLY(&M, F_SUMMONER_CFG_LOAD, cpp_summoner_cfg_load()); }
void cmd_gamma() { RG_TRACE_ONLY(&M, F_CMD_GAMMA, cpp_cmd_gamma()); }
void cmdline_read_params() { RG_TRACE_ONLY(&M, F_CMDLINE_READ_PARAMS, cpp_cmdline_read_params()); }
void summoner_cfg_save() { RG_TRACE_ONLY(&M, F_SUMMONER_CFG_SAVE, cpp_summoner_cfg_save()); }
void cmd_stop_sound() { RG_TRACE_ONLY(&M, F_CMD_STOP_SOUND, cpp_cmd_stop_sound()); }
int MainLoop() { RG_TRACE_ONLY(&M, F_MAIN_LOOP, cpp_MainLoop()); }
void console_sound_stop() { RG_TRACE_ONLY(&M, F_CONSOLE_SOUND_STOP, cpp_console_sound_stop()); }
int WINAPI WinMain(HINSTANCE h, HINSTANCE p, LPSTR cmd, int show) { RG_TRACE_ONLY(&M, F_WIN_MAIN, cpp_WinMain(h, p, cmd, show)); }
void game_shutdown_systems() { RG_TRACE_ONLY(&M, F_GAME_SHUTDOWN_SYSTEMS, cpp_game_shutdown_systems()); }
void mem_time_frametime_wait_us(int us) { RG_TRACE_ONLY(&M, F_MEM_TIME_FRAMETIME_WAIT_US, cpp_mem_time_frametime_wait_us(us)); }

// Compared, C++ first: the C++ acts for real under the recorders, then the Rust runs dry and its record is compared.
void launch_updater()
{
    RG_NESTED(&M, F_LAUNCH_UPDATER, cpp_launch_updater());
    rg_check k;
    rg_begin(&k, &M, F_LAUNCH_UPDATER);
    M.cpp[F_LAUNCH_UPDATER]++;
    cpp_cp_calls = dry_cp_calls = 0;
    cpp_cmd[0] = dry_cmd[0] = 0;
    cpp_rec_on = 1;
    cpp_launch_updater();
    cpp_rec_on = 0;
    dry_on = 1;
    rs_main_loop_launch_updater();
    dry_on = 0;
    rg_ck_i(&k, "CreateProcess calls", dry_cp_calls, cpp_cp_calls);
    if (strcmp(dry_cmd, cpp_cmd))
        rg_note(&k, " command line: rust \"%s\" c++ \"%s\"", dry_cmd, cpp_cmd);
    if (memcmp(dry_si, cpp_si, sizeof dry_si))
        rg_note(&k, " STARTUPINFO differs");
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

int RecordExceptionInfo(PEXCEPTION_POINTERS data, const char *message)
{
    RG_NESTED(&M, F_RECORD_EXCEPTION_INFO, cpp_RecordExceptionInfo(data, message));
    rg_check k;
    rg_begin(&k, &M, F_RECORD_EXCEPTION_INFO);
    M.cpp[F_RECORD_EXCEPTION_INFO]++;
    cpp_len = dry_len = 0;
    cpp_overflow = dry_overflow = false;
    rec_time_set = false;
    cpp_rec_on = 1;
    int v = cpp_RecordExceptionInfo(data, message);
    cpp_rec_on = 0;
    dry_on = 1;
    int r = rs_main_loop_RecordExceptionInfo(data, message);
    dry_on = 0;
    rg_ck_i(&k, "result", r, v);
    // A C++ report that wrote nothing (its log could not be created, or its been-here flag was set) has no text to
    // compare; the Rust's dry run cannot fail to create its log, so only the result is compared then.
    if (cpp_len && (cpp_len != dry_len || memcmp(cpp_log, dry_log, cpp_len) || cpp_overflow != dry_overflow)) {
        size_t i = 0;
        while (i < cpp_len && i < dry_len && cpp_log[i] == dry_log[i])
            i++;
        rg_note(&k, " report text: %zu bytes (c++) vs %zu (rust), first difference at byte %zu", cpp_len, dry_len, i);
    }
    // A crash ends the process without the at-exit report: say the result now (exp_log opens and closes its file per line).
    bool same = !k.why[0];
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    if (same)
        exp_log("rust main_loop: RecordExceptionInfo compared: result %d, report text identical (%zu bytes c++, %zu rust)", v, cpp_len,
                dry_len);
    return v;
}
#endif

#endif // RUST_MAIN_LOOP
