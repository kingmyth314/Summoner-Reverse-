// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module console_saves (the console and
// the saves: process_command, execute_command_line, the console commands, savegame read and write, the save slots, the
// automap labels) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_CONSOLE_SAVES. Not original code.
// Notes: src/rust/notes/console_saves.md.
//
// The public names of the ported functions are defined here (the units' bodies are cpp_<name> under
// RUST_CONSOLE_SAVES, include/engine/rust/console_saves_rust.h). --rust: each forwards to the Rust export
// rs_console_saves_<name>. execute_command_line keeps its setjmp here: the Rust's part before it, the setjmp into
// console.cpp's console_error_jmp, the Rust's part after it.
//
// Check build (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first on a snapshot, written back, then the C++; the game keeps the C++'s state): process_command
//   and the console commands that write only the console's parse state and their own variable (the bool and float
//   commands, ai_frame_update_rate, attack_point, offense_point, ai_state, zoom_limit). The snapshot holds the
//   tokenizer's statics, the parsed argument globals, string_buffer, the command flags and the variable. An argument
//   error jumps (longjmp) out of either side: each side runs under a setjmp of its own in console_error_jmp, which is
//   written back afterwards; the jump is compared and, when the C++ jumped, repeated to the caller's setjmp.
// - trace-only (they run other commands, start cutscenes, write files or create effects): execute_command_line,
//   cmd_script, cmd_levelchars, cmd_play_cutscene, cmd_play_and_load_cutscene, level_create_world_effects.
// No function here draws a random number. Differences go to experimental.log ("rust console_saves: <name> differs ..."),
// with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#ifdef RUST_CONSOLE_SAVES

#include <stdio.h>
#include <string.h>
#include <setjmp.h>
#include <time.h>
#include "vsdk/os/console.h"
#include "vsdk/vfile/file.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/level_info.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/console_saves_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

static const char *const fn_names[RS_CONSOLE_SAVES_COUNT] = {
    "process_command", "execute_command_line", "console_command::console_command", "cmd_print_to_file",
    "console_printf", "cmd_script", "CmdLineParam::CmdLineParam", "CmdLineParam::~CmdLineParam",
    "cmd_ai_state", "cmd_pause_ai", "cmd_ai_wander", "cmd_ai_frame_update_rate", "cmd_slowdown_scaler",
    "cmd_attack_point", "cmd_offense_point", "cmd_levelchars", "cmd_bloodspots", "cmd_death", "cmd_Super_power",
    "cmd_precalc_vis_method", "cmd_Turn_anims", "cmd_turn_scaler", "cmd_geom_avoid", "cmd_mlook_sensitivity",
    "cmd_zoom_limit", "cmd_play_cutscene", "cmd_play_and_load_cutscene", "cmd_high_lod", "cmd_far_min",
    "cmd_far_max", "cmd_zmult", "cmd_zmax", "cmd_movement_vel_change", "cmd_sysinfo",
    "savegame::read", "savegame::write", "savegame_build_layout", "savegame::read_info",
    "savegame::read_thumbnail_file", "savegame_alloc", "level_create_world_effects", "savegame::savegame",
    "saveload_save_to_slot", "saveload_delete_save", "automap_labels_save",
};
// 1 = compared in the check build, 0 = trace-only (the functions not yet ported count as trace-only).
static const unsigned char fn_checked[RS_CONSOLE_SAVES_COUNT] = {
    1, 0, 0, 0, 0, 0, 0, 0,                 // process_command .. ~CmdLineParam
    1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1,        // cmd_ai_state .. cmd_Super_power
    1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0,   // cmd_precalc_vis_method .. cmd_sysinfo
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,        // the saves
};
RG_COUNTERS(RS_CONSOLE_SAVES_COUNT);
RG_MODULE(M, "console_saves", RS_CONSOLE_SAVES_COUNT, fn_names, rs_console_saves_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_CONSOLE_SAVES_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_console_saves_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust console_saves: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_console_saves_level_loaded() {}

// ---- console.cpp's statics ---------------------------------------------------------------------------------------
static console_saves_console_vars cv;
static void need_cv()
{
    if (!cv.token)
        console_saves_console_statics(&cv);
}

// ---- The shims (the Rust's calls out of the module) ------------------------------------------------------------------
extern "C" {
void console_saves_cb_process_command(int arg_types) { process_command(arg_types); }
void console_saves_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
__attribute__((noreturn)) void console_saves_cb_error_jump()
{
    need_cv();
    longjmp(*cv.error_jmp, 1);
}
void console_saves_cb_load_script(const char *name) { load_script(name); }
void *console_saves_cb_living_from_handle(int h) { return living_from_handle(h); }
int console_saves_cb_num_target_points(void *c) { return ((Character *)c)->info->num_target_points; }
int console_saves_cb_set_mode(void *c, int mode, int sub) { return ((Character *)c)->ai.set_mode(mode, sub); }
void console_saves_cb_cutscene_play(const char *name) { cutscene_play(name); }
void console_saves_cb_cutscene_change_level_for(const char *name) { cutscene_change_level_for(name); }
char *console_saves_cb_file_get_full_dir(int path_id, char *out) { return file_get_full_dir(path_id, out); }
const char *console_saves_cb_level_filename() { return level_filename; }
const char *console_saves_cb_level_script_name() { return level_script_name; }
// levelchars' date line: time, localtime, asctime in the C++'s order.
const char *console_saves_cb_date_text()
{
    time_t t = time(NULL);
    struct tm *tm = localtime(&t);
    return asctime(tm);
}
void *console_saves_cb_living_head() { return &living_list; }
void *console_saves_cb_living_next(void *c) { return ((Character *)c)->live_next; }
int console_saves_cb_char_species(void *c) { return ((Character *)c)->info->species; }
int console_saves_cb_species_entry(int i, const char **name)
{
    *name = species_table[i].name;
    return species_table[i].species;
}
int console_saves_cb_fx_create_world(const char *name, bool flag) { return fx_create_world(name, flag); }
}

// ---- execute_command_line: the setjmp stays here -------------------------------------------------------------------
int execute_command_line(const char *line)
{
#ifdef RUST_CONSOLE_SAVES_CHECK
    RG_TRACE_ONLY(&M, CS_EXECUTE_COMMAND_LINE, cpp_execute_command_line(line));
#else
    char buf[256];

    if (rs_console_saves_ecl_begin(line, buf) != 0)
        return -1;
    need_cv();
    if (setjmp(*cv.error_jmp) != 0)
        return -1;
    return rs_console_saves_ecl_run();
#endif
}

#ifndef RUST_CONSOLE_SAVES_CHECK
// ---- --rust: the public names forward to the Rust --------------------------------------------------------------------
void process_command(int arg_types) { rs_console_saves_process_command(arg_types); }
#define FWD(name) void name() { rs_console_saves_##name(); }
#else
// ---- --rust-check -----------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// The console's parse state and the command flags (everything process_command and the commands write but their own
// variable).
static void console_snap()
{
    need_cv();
    rg_snap_add(&snap, "command_line_cursor", cv.command_line_cursor, sizeof(*cv.command_line_cursor));
    rg_snap_add(&snap, "token", cv.token, 128);
    rg_snap_add(&snap, "token_write_ptr", cv.token_write_ptr, sizeof(*cv.token_write_ptr));
    rg_snap_add(&snap, "token_type", cv.token_type, sizeof(int));
    rg_snap_add(&snap, "current_char", cv.current_char, 1);
    rg_snap_add(&snap, "lowercase_token", cv.lowercase_token, 128);
    RG_SNAP_VAR(&snap, rest_of_command_line);
    rg_snap_add(&snap, "original_arg", original_arg, sizeof(original_arg));
    rg_snap_add(&snap, "next_arg", next_arg, sizeof(next_arg));
    RG_SNAP_VAR(&snap, arg_type);
    RG_SNAP_VAR(&snap, command_argument_int);
    RG_SNAP_VAR(&snap, command_argument_float);
    RG_SNAP_VAR(&snap, calling_a_command_function);
    RG_SNAP_VAR(&snap, doing_help_for_comand);
    RG_SNAP_VAR(&snap, checking_status_for_command);
    rg_snap_add(&snap, "string_buffer", string_buffer, 0x200);
}

// One comparison of a function of no arguments that may leave by the console's error jump. var / n: its own variable.
static void compare_cmd(int f, void (*rs)(), void (*cpp)(), void *var, size_t n, const char *var_name)
{
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    console_snap();
    rg_snap_add(&snap, var_name, var, n);
    rg_snap_save(&snap);
    jmp_buf saved;
    memcpy(&saved, cv.error_jmp, sizeof(jmp_buf));
    volatile int rs_jumped = 0, cpp_jumped = 0;
    if (setjmp(*cv.error_jmp) == 0)
        rs();
    else
        rs_jumped = 1;
    rg_snap_mid(&snap);
    M.cpp[f]++;
    if (setjmp(*cv.error_jmp) == 0)
        cpp();
    else
        cpp_jumped = 1;
    memcpy(cv.error_jmp, &saved, sizeof(jmp_buf));
    rg_ck_i(&k, "error jump", rs_jumped, cpp_jumped);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    if (cpp_jumped)
        longjmp(*cv.error_jmp, 1);
}

static int pc_arg;
static void rs_pc() { rs_console_saves_process_command(pc_arg); }
static void cpp_pc() { cpp_process_command(pc_arg); }
void process_command(int arg_types)
{
    RG_NESTED(&M, CS_PROCESS_COMMAND, cpp_process_command(arg_types));
    pc_arg = arg_types;
    compare_cmd(CS_PROCESS_COMMAND, rs_pc, cpp_pc, NULL, 0, NULL);
}
#define CMP(name, F, var)                                                                                              \
    void name()                                                                                                        \
    {                                                                                                                  \
        RG_NESTED(&M, F, cpp_##name());                                                                                \
        compare_cmd(F, rs_console_saves_##name, cpp_##name, (void *)&(var), sizeof(var), #var);                        \
    }
#define TRACE(name, F) void name() { RG_TRACE_ONLY(&M, F, cpp_##name()); }
#endif

#ifndef RUST_CONSOLE_SAVES_CHECK
FWD(cmd_script)
FWD(cmd_ai_state)
FWD(cmd_pause_ai)
FWD(cmd_ai_wander)
FWD(cmd_ai_frame_update_rate)
FWD(cmd_slowdown_scaler)
FWD(cmd_attack_point)
FWD(cmd_offense_point)
FWD(cmd_levelchars)
FWD(cmd_bloodspots)
FWD(cmd_death)
FWD(cmd_Super_power)
FWD(cmd_precalc_vis_method)
FWD(cmd_Turn_anims)
FWD(cmd_turn_scaler)
FWD(cmd_geom_avoid)
FWD(cmd_mlook_sensitivity)
FWD(cmd_zoom_limit)
FWD(cmd_play_cutscene)
FWD(cmd_play_and_load_cutscene)
FWD(cmd_high_lod)
FWD(cmd_far_min)
FWD(cmd_far_max)
FWD(cmd_zmult)
FWD(cmd_zmax)
FWD(cmd_movement_vel_change)
FWD(level_create_world_effects)
#else
extern int ai_frame_update_rate, Ai_attack_point, Ai_offense_point;
extern float slowdown_scaler, turn_scaler, camera_zoom_max, mlook_sensitivity;
extern float Gr_far_min, Gr_far_max, Gr_3d_zmult, Gr_3d_zmax;
extern bool Ai_paused, Ai_path_wandering_enabled, Bloodspots, Debug_death, Super_power, Precalc_vis_method;
extern bool Use_turn_anims, Camera_geometry_avoidance, High_lod, Allow_movement_vel_change;
TRACE(cmd_script, CS_CMD_SCRIPT)
static int no_variable;   // ai_state writes no variable of its own (set_mode is never reached: the name test)
CMP(cmd_ai_state, CS_CMD_AI_STATE, no_variable)
CMP(cmd_pause_ai, CS_CMD_PAUSE_AI, Ai_paused)
CMP(cmd_ai_wander, CS_CMD_AI_WANDER, Ai_path_wandering_enabled)
CMP(cmd_ai_frame_update_rate, CS_CMD_AI_FRAME_UPDATE_RATE, ai_frame_update_rate)
CMP(cmd_slowdown_scaler, CS_CMD_SLOWDOWN_SCALER, slowdown_scaler)
CMP(cmd_attack_point, CS_CMD_ATTACK_POINT, Ai_attack_point)
CMP(cmd_offense_point, CS_CMD_OFFENSE_POINT, Ai_offense_point)
TRACE(cmd_levelchars, CS_CMD_LEVELCHARS)
CMP(cmd_bloodspots, CS_CMD_BLOODSPOTS, Bloodspots)
CMP(cmd_death, CS_CMD_DEATH, Debug_death)
CMP(cmd_Super_power, CS_CMD_SUPER_POWER, Super_power)
CMP(cmd_precalc_vis_method, CS_CMD_PRECALC_VIS_METHOD, Precalc_vis_method)
CMP(cmd_Turn_anims, CS_CMD_TURN_ANIMS, Use_turn_anims)
CMP(cmd_turn_scaler, CS_CMD_TURN_SCALER, turn_scaler)
CMP(cmd_geom_avoid, CS_CMD_GEOM_AVOID, Camera_geometry_avoidance)
CMP(cmd_mlook_sensitivity, CS_CMD_MLOOK_SENSITIVITY, mlook_sensitivity)
CMP(cmd_zoom_limit, CS_CMD_ZOOM_LIMIT, camera_zoom_max)
TRACE(cmd_play_cutscene, CS_CMD_PLAY_CUTSCENE)
TRACE(cmd_play_and_load_cutscene, CS_CMD_PLAY_AND_LOAD_CUTSCENE)
CMP(cmd_high_lod, CS_CMD_HIGH_LOD, High_lod)
CMP(cmd_far_min, CS_CMD_FAR_MIN, Gr_far_min)
CMP(cmd_far_max, CS_CMD_FAR_MAX, Gr_far_max)
CMP(cmd_zmult, CS_CMD_ZMULT, Gr_3d_zmult)
CMP(cmd_zmax, CS_CMD_ZMAX, Gr_3d_zmax)
CMP(cmd_movement_vel_change, CS_CMD_MOVEMENT_VEL_CHANGE, Allow_movement_vel_change)
TRACE(level_create_world_effects, CS_LEVEL_CREATE_WORLD_EFFECTS)
#endif

#endif // RUST_CONSOLE_SAVES
