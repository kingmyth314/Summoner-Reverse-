// engine/rust/console_saves_rust.h - the Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the module
// console_saves (the console's machinery and its commands, the savegame file functions, the save slots, the automap
// labels) also written in Rust (src/rust/pathfinding/src/console_saves.rs), for the 64-bit player build only. Not
// original source. Used only with RUST_CONSOLE_SAVES (tools/link-build.mjs --rust / --rust-check, clang x64). Notes:
// src/rust/notes/console_saves.md.
//
// The window device (src/rust/notes/README.md, "Shared helpers"): with RUST_CONSOLE_SAVES each unit #defines the
// function name to its cpp_ name around each ported definition, so the unchanged body becomes the C++ reference body;
// the public names are defined by modern/rust_console_saves.cpp.
//
// execute_command_line keeps its setjmp in the glue (Rust cannot return twice): the Rust does the part before the
// setjmp (rs_console_saves_ecl_begin) and the part after it (rs_console_saves_ecl_run); process_command's error jump
// goes through the glue's console_saves_cb_error_jump (longjmp over Rust frames that own nothing to drop).
#ifndef ENGINE_RUST_CONSOLE_SAVES_RUST_H
#define ENGINE_RUST_CONSOLE_SAVES_RUST_H

#include <setjmp.h>

// The addresses of console.cpp's tokenizer statics and of its error jump buffer (the data stays there).
struct console_saves_console_vars {
    const char **command_line_cursor;
    char *token;                 // [128]
    char **token_write_ptr;
    int *token_type;
    int *char_types;             // [256]
    char *current_char;
    char *lowercase_token;       // [128]
    jmp_buf *error_jmp;
};
extern "C" void console_saves_console_statics(console_saves_console_vars *v);
// The unit's tokenizer under C names (get_token: engine_misc's public one with RUST_ENGINE_MISC, else the static).
extern "C" void console_saves_get_token();
extern "C" void console_saves_set_command_line(char *line);

// The functions, in the order of the counters (rs_console_saves_counters).
enum {
    CS_PROCESS_COMMAND, CS_EXECUTE_COMMAND_LINE, CS_CONSOLE_COMMAND_CTOR, CS_CMD_PRINT_TO_FILE, CS_CONSOLE_PRINTF,
    CS_CMD_SCRIPT, CS_CMDLINEPARAM_CTOR, CS_CMDLINEPARAM_DTOR,
    CS_CMD_AI_STATE, CS_CMD_PAUSE_AI, CS_CMD_AI_WANDER, CS_CMD_AI_FRAME_UPDATE_RATE, CS_CMD_SLOWDOWN_SCALER,
    CS_CMD_ATTACK_POINT, CS_CMD_OFFENSE_POINT, CS_CMD_LEVELCHARS, CS_CMD_BLOODSPOTS, CS_CMD_DEATH, CS_CMD_SUPER_POWER,
    CS_CMD_PRECALC_VIS_METHOD, CS_CMD_TURN_ANIMS, CS_CMD_TURN_SCALER, CS_CMD_GEOM_AVOID, CS_CMD_MLOOK_SENSITIVITY,
    CS_CMD_ZOOM_LIMIT, CS_CMD_PLAY_CUTSCENE, CS_CMD_PLAY_AND_LOAD_CUTSCENE, CS_CMD_HIGH_LOD, CS_CMD_FAR_MIN,
    CS_CMD_FAR_MAX, CS_CMD_ZMULT, CS_CMD_ZMAX, CS_CMD_MOVEMENT_VEL_CHANGE, CS_CMD_SYSINFO,
    CS_SAVEGAME_READ, CS_SAVEGAME_WRITE, CS_SAVEGAME_BUILD_LAYOUT, CS_SAVEGAME_READ_INFO,
    CS_SAVEGAME_READ_THUMBNAIL_FILE, CS_SAVEGAME_ALLOC, CS_LEVEL_CREATE_WORLD_EFFECTS, CS_SAVEGAME_CTOR,
    CS_SAVELOAD_SAVE_TO_SLOT, CS_SAVELOAD_DELETE_SAVE, CS_AUTOMAP_LABELS_SAVE,
    RS_CONSOLE_SAVES_COUNT
};

// ---- The C++ reference bodies (the units under RUST_CONSOLE_SAVES) ---------------------------------------------------
void cpp_process_command(int arg_types);
int cpp_execute_command_line(const char *line);
void cpp_cmd_script();
void cpp_cmd_ai_state();
void cpp_cmd_pause_ai();
void cpp_cmd_ai_wander();
void cpp_cmd_ai_frame_update_rate();
void cpp_cmd_slowdown_scaler();
void cpp_cmd_attack_point();
void cpp_cmd_offense_point();
void cpp_cmd_levelchars();
void cpp_cmd_bloodspots();
void cpp_cmd_death();
void cpp_cmd_Super_power();
void cpp_cmd_precalc_vis_method();
void cpp_cmd_Turn_anims();
void cpp_cmd_turn_scaler();
void cpp_cmd_geom_avoid();
void cpp_cmd_mlook_sensitivity();
void cpp_cmd_zoom_limit();
void cpp_cmd_play_cutscene();
void cpp_cmd_play_and_load_cutscene();
void cpp_cmd_high_lod();
void cpp_cmd_far_min();
void cpp_cmd_far_max();
void cpp_cmd_zmult();
void cpp_cmd_zmax();
void cpp_cmd_movement_vel_change();
void cpp_level_create_world_effects();

// ---- The Rust exports ------------------------------------------------------------------------------------------------
extern "C" {
extern unsigned long long rs_console_saves_counters[RS_CONSOLE_SAVES_COUNT];
void rs_console_saves_process_command(int arg_types);
int rs_console_saves_ecl_begin(const char *line, char *buf);
int rs_console_saves_ecl_run();
void rs_console_saves_cmd_script();
void rs_console_saves_cmd_ai_state();
void rs_console_saves_cmd_pause_ai();
void rs_console_saves_cmd_ai_wander();
void rs_console_saves_cmd_ai_frame_update_rate();
void rs_console_saves_cmd_slowdown_scaler();
void rs_console_saves_cmd_attack_point();
void rs_console_saves_cmd_offense_point();
void rs_console_saves_cmd_levelchars();
void rs_console_saves_cmd_bloodspots();
void rs_console_saves_cmd_death();
void rs_console_saves_cmd_Super_power();
void rs_console_saves_cmd_precalc_vis_method();
void rs_console_saves_cmd_Turn_anims();
void rs_console_saves_cmd_turn_scaler();
void rs_console_saves_cmd_geom_avoid();
void rs_console_saves_cmd_mlook_sensitivity();
void rs_console_saves_cmd_zoom_limit();
void rs_console_saves_cmd_play_cutscene();
void rs_console_saves_cmd_play_and_load_cutscene();
void rs_console_saves_cmd_high_lod();
void rs_console_saves_cmd_far_min();
void rs_console_saves_cmd_far_max();
void rs_console_saves_cmd_zmult();
void rs_console_saves_cmd_zmax();
void rs_console_saves_cmd_movement_vel_change();
void rs_console_saves_level_create_world_effects();
}

#endif // ENGINE_RUST_CONSOLE_SAVES_RUST_H
