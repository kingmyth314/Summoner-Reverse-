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
#ifndef RUST_CONSOLE_SAVES_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/console_saves.rs, the alias rows in tools/retire-aliases-screens.mjs)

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
// The snapshot of read_thumbnail_file holds the header and thumbnail part of savegame_state's buffer (0xef16 bytes).
#define RG_SNAP_BYTES 0x20000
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
    0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0,        // the saves (read_info and read_thumbnail_file compared)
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
    if (r == 1) {
        rs_console_saves_fault = exp_ini_int("Debug", "RustConsoleSavesFault", 0);
        if (rs_console_saves_fault)
            exp_log("rust console_saves: PLANTED FAULT %d ([Debug] RustConsoleSavesFault): a test run, not a game",
                    rs_console_saves_fault);
        exp_log("rust console_saves: %s", check ? "check mode (--rust-check)" : "--rust");
    }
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
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void console_saves_cb_process_command(int arg_types) { process_command(arg_types); }
void console_saves_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
__attribute__((noreturn)) void console_saves_cb_error_jump()
{
    need_cv();
    longjmp(*cv.error_jmp, 1);
}
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void console_saves_cb_load_script(const char *name) { load_script(name); }
void *console_saves_cb_living_from_handle(int h) { return living_from_handle(h); }
#endif
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int console_saves_cb_num_target_points(void *c) { return ((Character *)c)->info->num_target_points; }
#endif
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int console_saves_cb_set_mode(void *c, int mode, int sub) { return ((Character *)c)->ai.set_mode(mode, sub); }
void console_saves_cb_cutscene_play(const char *name) { cutscene_play(name); }
void console_saves_cb_cutscene_change_level_for(const char *name) { cutscene_change_level_for(name); }
char *console_saves_cb_file_get_full_dir(int path_id, char *out) { return file_get_full_dir(path_id, out); }
#endif
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *console_saves_cb_level_filename() { return level_filename; }
const char *console_saves_cb_level_script_name() { return level_script_name; }
#endif
// levelchars' date line: time, localtime, asctime in the C++'s order.
const char *console_saves_cb_date_text()
{
    time_t t = time(NULL);
    struct tm *tm = localtime(&t);
    return asctime(tm);
}
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *console_saves_cb_living_head() { return &living_list; }
void *console_saves_cb_living_next(void *c) { return ((Character *)c)->live_next; }
int console_saves_cb_char_species(void *c) { return ((Character *)c)->info->species; }
#endif
int console_saves_cb_species_entry(int i, const char **name)
{
    *name = species_table[i].name;
    return species_table[i].species;
}
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int console_saves_cb_fx_create_world(const char *name, bool flag) { return fx_create_world(name, flag); }
#endif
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

#ifndef CONSOLE_SAVES_DIFFTEST   // the difftest defines the public names itself (its shims must reach those)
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
#endif // CONSOLE_SAVES_DIFFTEST

// ---- The functions with frame objects (helper_a's device 1) and console_printf (device 3) ---------------------------
#include "vsdk/parse/parse.h"
#include "vsdk/os/vstring.h"
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/automap.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_saveload.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/file_objects_rust.h"

#ifdef _WIN64
static_assert(sizeof(File) == 0x118 && sizeof(TextFile) == 0x58 && sizeof(TextBuffer) == 0x20, "rust_console_saves: frame objects");
static_assert(offsetof(savegame, buffer) == 0 && offsetof(savegame, used) == 0xc && offsetof(savegame, header) == 0x10 &&
                  offsetof(savegame, thumbnail) == 0x20 && sizeof(savegame_section) == 0x10,
              "rust_console_saves: savegame");
static_assert(sizeof(automap_label) == 0x30, "rust_console_saves: automap_label");
#endif
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram);   // vsdk/unnamed_os_0x530b90.cpp

extern "C" {
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int console_saves_cb_File_open(File *f, const char *name, int mode, int path_id) { return f->open(name, mode, path_id); }
int console_saves_cb_File_read(File *f, void *buf, int len, int a, int b) { return f->read(buf, len, a, b); }
void console_saves_cb_File_write(File *f, const void *buf, int len) { f->write(buf, len); }
void console_saves_cb_File_write_line(File *f, const char *text, int len) { f->write_line(text, len); }
int console_saves_cb_File_close(File *f) { return f->close(); }
bool console_saves_cb_File_find(File *f, const char *name, int path_id) { return f->find(name, path_id); }
int console_saves_cb_File_Delete(File *f, const char *name, int path_id) { return f->Delete(name, path_id); }
int console_saves_cb_File_make_backup(File *f, const char *n, const char *o, int path_id) { return f->make_backup(n, o, path_id); }
bool console_saves_cb_TextFile_ReadLine(TextFile *t, char *d, int n) { return t->ReadLine(d, n); }
bool console_saves_cb_TextFile_SkipTo(TextFile *t, const char *s, const char *stop) { return t->SkipTo(s, stop); }
bool console_saves_cb_TextFile_SkipPast(TextFile *t, const char *s, const char *stop) { return t->SkipPast(s, stop); }
void console_saves_cb_TextFile_Expect(TextFile *t, const char *s) { t->Expect(s); }
int console_saves_cb_TextFile_ParseString(TextFile *t, char *d, int n, char o, char c) { return t->ParseString(d, n, o, c); }
void console_saves_cb_TextFile_Close(TextFile *t) { t->Close(); }
char *console_saves_cb_TextBuffer_get_text(TextBuffer *t) { return t->get_text(); }
void console_saves_cb_PrintSystemInfo(TextBuffer *t, int u, bool r) { PrintSystemInfo(t, u, r); }
int console_saves_cb_sg_read_header(savegame *sg, char *l, char *s, int *u, float *t, char *d, int *v)
{
    return sg->read_header(l, s, u, t, d, v);
}
#endif
int console_saves_cb_sg_member(savegame *sg, int which)
{
    switch (which) {
    case 0: return sg->chunk_stub();
    case 1: return sg->read_items();
    case 2: return sg->read_inventory();
    case 3: return sg->read_living();
    case 4: return sg->read_camera();
    case 5: return sg->read_item_objects();
    case 6: return sg->read_level_items();
    case 7: return sg->read_two_stage();
    case 8: return sg->read_automap_labels();
    case 9: return sg->write_thumbnail();
    case 10: return sg->write_items();
    case 11: return sg->write_inventory();
    case 12: return sg->write_living();
    case 13: return sg->write_camera();
    case 14: return sg->write_item_objects();
    case 15: sg->clear_buffer(); return 0;
    case 16: sg->layout_header(); return 0;
    case 17: sg->layout_thumbnail(); return 0;
    case 18: sg->layout_level_data(); return 0;
    case 19: sg->layout_inventory(); return 0;
    case 20: sg->layout_conversation(); return 0;
    case 21: sg->layout_items(); return 0;
    case 22: sg->layout_living(); return 0;
    case 23: sg->layout_camera(); return 0;
    case 24: sg->layout_item_objects(); return 0;
    case 25: sg->layout_quest_flags(); return 0;
    case 26: sg->layout_level_items(); return 0;
    case 27: sg->layout_two_stage(); return 0;
    case 28: sg->layout_automap_labels(); return 0;
    case 29: sg->layout_hot_buttons(); return 0;
    }
    return 0;
}
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int console_saves_cb_sg_write_header(savegame *sg, const char *d) { return sg->write_header(d); }
void console_saves_cb_sg_init_buffer(savegame *sg, ubyte *b, int n) { sg->init_buffer(b, n); }
int console_saves_cb_sg_level_item_add(savegame *sg, const char *n) { return sg->level_item_add(n); }
int console_saves_cb_sg_write(savegame *sg, const char *f, int u, const char *d) { return sg->write(f, u, d); }
int console_saves_cb_file_make_path_dirs(int p) { return file_make_path_dirs(p); }
void console_saves_cb_gr_mark_texture_dirty(int bm) { gr_mark_texture_dirty(bm); }
void console_saves_cb_events_parse_table() { events_parse_table(); }
void console_saves_cb_level_parse_automap_table() { level_parse_automap_table(); }
void console_saves_cb_savegame_build_layout() { savegame_build_layout(); }
void console_saves_cb_chain_config_reset_defaults() { chain_config_reset_defaults(); }
int console_saves_cb_bm_create(int f, int w, int h, void *d, void *p, int a) { return bm_create(f, w, h, d, p, a); }
void console_saves_cb_conversation_save_state() { conversation_db.save_state(); }
void console_saves_cb_ui_message_box_show(const char *t, const char *x, int a, int b, int n, char **bt, void (*cb)(int), int fl)
{
    ui_message_box_show(t, x, a, b, n, bt, cb, fl);
}
void console_saves_cb_saveload_refresh(bool m) { saveload_refresh(m); }
#endif
#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *console_saves_cb_xstr(int id) { return localize_strings[id]; }
const char *console_saves_cb_level_script_name_buf() { return level_script_name; }
#endif
}

#ifndef RUST_CONSOLE_SAVES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void console_saves_cb_CmdLineParam_free_arg(CmdLineParam *p) { p->free_arg(); }
#endif

#ifndef CONSOLE_SAVES_DIFFTEST
// ---- The constructors and the destructor (device 1). Static initialisers call the constructors: no check state
// needed. Check build: the C++ reference (trace-only, counted).
console_command::console_command(const char *name, const char *help, void (*func)())
{
#ifdef RUST_CONSOLE_SAVES_CHECK
    M.cpp[CS_CONSOLE_COMMAND_CTOR]++;
    FO_CPP_CONSTRUCT(console_command, console_command_cs_cpp, this, name, help, func);
#else
    rs_console_saves_console_command_ctor(this, name, help, func);
#endif
}
CmdLineParam::CmdLineParam(const char *name, const char *help, bool has_argument)
{
#ifdef RUST_CONSOLE_SAVES_CHECK
    M.cpp[CS_CMDLINEPARAM_CTOR]++;
    FO_CPP_CONSTRUCT(CmdLineParam, CmdLineParam_cs_cpp, this, name, help, has_argument);
#else
    rs_console_saves_cmdlineparam_ctor(this, name, help, has_argument);
#endif
}
CmdLineParam::~CmdLineParam()
{
    FO_REF_SKIP(this, CmdLineParam);
#ifdef RUST_CONSOLE_SAVES_CHECK
    M.cpp[CS_CMDLINEPARAM_DTOR]++;
    FO_CPP_DESTRUCT(CmdLineParam, CmdLineParam_cs_cpp, this);
#else
    rs_console_saves_cmdlineparam_dtor(this);
#endif
}
savegame::savegame()
{
    FO_REF_SKIP(this, savegame);
#ifdef RUST_CONSOLE_SAVES_CHECK
    M.cpp[CS_SAVEGAME_CTOR]++;
    FO_CPP_CONSTRUCT(savegame, savegame_cs_cpp, this);
#else
    rs_console_saves_savegame_ctor(this);
#endif
}

#endif // CONSOLE_SAVES_DIFFTEST

// ---- console_printf (device 3): the public variadic name is a jump. The check build jumps to the C++ reference
// (a `...` cannot be passed on to compare; not counted there).
#ifdef RUST_CONSOLE_SAVES_CHECK
FO_VARIADIC_JMP(void console_printf(const char *fmt, ...), _Z18cpp_console_printfPKcz)
#else
FO_VARIADIC_JMP(void console_printf(const char *fmt, ...), rs_console_saves_console_printf)
#endif

// ---- The save functions and the file commands -----------------------------------------------------------------------
#ifdef CONSOLE_SAVES_DIFFTEST
#elif !defined(RUST_CONSOLE_SAVES_CHECK)
void cmd_print_to_file() { rs_console_saves_cmd_print_to_file(); }
void cmd_sysinfo() { rs_console_saves_cmd_sysinfo(); }
int savegame::write(const char *filename, int unk, const char *description)
{
    return rs_console_saves_savegame_write(this, filename, unk, description);
}
int savegame::read(const char *filename, int unk) { return rs_console_saves_savegame_read(this, filename, unk); }
int savegame::read_info(const char *filename, char *level_name, char *script_name, int *unk_a8, float *level_time,
                        char *description, int *version)
{
    return rs_console_saves_savegame_read_info(this, filename, level_name, script_name, unk_a8, level_time, description,
                                               version);
}
int savegame::read_thumbnail_file(const char *filename, int unk)
{
    return rs_console_saves_savegame_read_thumbnail_file(this, filename, unk);
}
void savegame_build_layout() { rs_console_saves_savegame_build_layout(); }
void savegame_alloc() { rs_console_saves_savegame_alloc(); }
int saveload_save_to_slot() { return rs_console_saves_saveload_save_to_slot(); }
void saveload_delete_save(int button) { rs_console_saves_saveload_delete_save(button); }
int automap_labels_save() { return rs_console_saves_automap_labels_save(); }
#else
void cmd_print_to_file() { RG_TRACE_ONLY(&M, CS_CMD_PRINT_TO_FILE, cpp_cmd_print_to_file()); }
void cmd_sysinfo() { RG_TRACE_ONLY(&M, CS_CMD_SYSINFO, cpp_cmd_sysinfo()); }
int savegame::write(const char *filename, int unk, const char *description)
{
    RG_TRACE_ONLY(&M, CS_SAVEGAME_WRITE, RG_CPP_REF(savegame_cs_cpp, this)->write(filename, unk, description));
}
int savegame::read(const char *filename, int unk)
{
    RG_TRACE_ONLY(&M, CS_SAVEGAME_READ, RG_CPP_REF(savegame_cs_cpp, this)->read(filename, unk));
}
// The two header readers only read a file into savegame_state's buffer and the caller's out buffers (read_header's
// fixed sizes), and set savegame_file_version (read_info's header test) or mark the thumbnail texture dirty (a flag:
// twice is once): compared, the file read twice (FileTrace of a check build shows both reads).
int savegame::read_info(const char *filename, char *level_name, char *script_name, int *unk_a8, float *level_time,
                        char *description, int *version)
{
    RG_NESTED(&M, CS_SAVEGAME_READ_INFO,
              RG_CPP_REF(savegame_cs_cpp, this)->read_info(filename, level_name, script_name, unk_a8, level_time,
                                                           description, version));
    rg_check k;
    rg_begin(&k, &M, CS_SAVEGAME_READ_INFO);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "savegame buffer (header)", buffer, header.size > 0 ? (size_t)header.size : 0);
    RG_SNAP_VAR(&snap, savegame_file_version);
    rg_snap_add(&snap, "level_name", level_name, 0x80);
    rg_snap_add(&snap, "script_name", script_name, 0x20);
    rg_snap_add(&snap, "unk_a8", unk_a8, sizeof(int));
    rg_snap_add(&snap, "level_time", level_time, sizeof(float));
    rg_snap_add(&snap, "description", description, 0x100);
    if (version)
        rg_snap_add(&snap, "version", version, sizeof(int));
    rg_snap_save(&snap);
    int r = rs_console_saves_savegame_read_info(this, filename, level_name, script_name, unk_a8, level_time, description,
                                                version);
    rg_snap_mid(&snap);
    M.cpp[CS_SAVEGAME_READ_INFO]++;
    int c = RG_CPP_REF(savegame_cs_cpp, this)->read_info(filename, level_name, script_name, unk_a8, level_time,
                                                         description, version);
    rg_ck_i(&k, "result", r, c);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
int savegame::read_thumbnail_file(const char *filename, int unk)
{
    RG_NESTED(&M, CS_SAVEGAME_READ_THUMBNAIL_FILE, RG_CPP_REF(savegame_cs_cpp, this)->read_thumbnail_file(filename, unk));
    rg_check k;
    rg_begin(&k, &M, CS_SAVEGAME_READ_THUMBNAIL_FILE);
    rg_snap_clear(&snap);
    int n = header.size + thumbnail.size;
    rg_snap_add(&snap, "savegame buffer (header, thumbnail)", buffer, n > 0 ? (size_t)n : 0);
    rg_snap_save(&snap);
    int r = rs_console_saves_savegame_read_thumbnail_file(this, filename, unk);
    rg_snap_mid(&snap);
    M.cpp[CS_SAVEGAME_READ_THUMBNAIL_FILE]++;
    int c = RG_CPP_REF(savegame_cs_cpp, this)->read_thumbnail_file(filename, unk);
    rg_ck_i(&k, "result", r, c);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
void savegame_build_layout() { RG_TRACE_ONLY(&M, CS_SAVEGAME_BUILD_LAYOUT, cpp_savegame_build_layout()); }
void savegame_alloc() { RG_TRACE_ONLY(&M, CS_SAVEGAME_ALLOC, cpp_savegame_alloc()); }
int saveload_save_to_slot() { RG_TRACE_ONLY(&M, CS_SAVELOAD_SAVE_TO_SLOT, cpp_saveload_save_to_slot()); }
void saveload_delete_save(int button) { RG_TRACE_ONLY(&M, CS_SAVELOAD_DELETE_SAVE, cpp_saveload_delete_save(button)); }
int automap_labels_save() { RG_TRACE_ONLY(&M, CS_AUTOMAP_LABELS_SAVE, cpp_automap_labels_save()); }
#endif

#endif // RUST_CONSOLE_SAVES_RETIRED
#endif // RUST_CONSOLE_SAVES
