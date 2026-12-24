// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_world (the world map,
// random-level and Khosani level scripts: game/level_script_worldmap.cpp, _rand_forest01, _rand_hills01,
// _rand_forestnite1, _rand_desert, _khosanistrng, _khosanilab2) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_LS_WORLD. Not original code. Notes: src/rust/notes/ls_world.md.
//
// The public names defined here (the units' own are cpp_<name> under RUST_LS_WORLD, include/engine/rust/ls_world_rust.h):
// - the 16 level_script_table hooks and the two console commands (iw, random_encounters). --rust: the Rust export.
//   Check build: the C++ only. They set triggers, doors, NPCs, cutscenes, music, save flags and change the level, so
//   they must not run twice (trace-only; their test is the frame-by-frame comparison of the --rust build against
//   plain, and the out-of-game trace test);
// - the world map's nine compared entries (the five navpoint searches, the encounter roll, the early, stage 4 and
//   stage 9 pickers), which the C++ bodies call by these names. --rust: the Rust. Check build: compared, the outermost
//   call only (the depth guard; the C++ pickers' own searches run C++ alone inside it), Rust first:
//     the snapshot is the CRT rand state (all four draw frand), the encounter timer (the roll sets it) and the three
//     level names of level_info (the pickers write them); the searches write only their out parameter, compared
//     with the result. Everything else they reach is read only: savegame::get_flag, game_stage_get,
//     party_count_item_by_name, Character::get_698 (ai_suspended), Ai_paused, the navpoint table, the leader's
//     position. The early picker's printf ("Korel active." / "Zane active.") is not repeated: the Rust's prints are
//     dropped while the Rust side of a comparison runs (not compared).
//   The stage 15 picker is trace-only: it sets save flags, and savegame::set_flag(true) runs quest_evaluate and the
//   object and character refreshes, which a snapshot cannot hold.
// Differences go to experimental.log ("rust ls_world: <name> differs ..."; the first 10 per function, then every
// 1000th), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#if defined(RUST_LS_WORLD) && !defined(RUST_LS_WORLD_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_world.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include "vsdk/os/console.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/unnamed_phoenix_0x497ac0.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/rust/ls_world_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The units' globals the glue touches (no header, D1400).
extern GameTimer ls_worldmap1_encounter_timer;

// The constants and layouts the Rust assumes (src/rust/pathfinding/src/ls_world/ffi.rs).
static_assert(CF_HIDDEN == 0x8 && PHOENIX_F_REBORN == 0x10 && ARG_NONE == 0x01 && ARG_TRUE == 0x40 && ARG_FALSE == 0x80
              && GF_CUTSCENE == 0x20 && GF_CONVERSATION == 0x100, "ls_world_rust: constants");
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(navpoint) == 0x30 && offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14
              && offsetof(navpoint, layer) == 0x20, "ls_world_rust: navpoint");
#pragma clang diagnostic pop
static_assert(sizeof(bool) == 1 && sizeof(GameTimer) == 4, "ls_world_rust: bool / GameTimer");

// The Rust counters' order (src/rust/pathfinding/src/ls_world.rs, C_*).
static const char *const fn_names[RS_LW_FUNCTIONS] = {
    "wm_init", "wm_setup_lenele", "wm_setup_masad", "wm_setup_iona", "wm_setup_ikaemos", "wm_setup_khosani",
    "wm_setup_jadetemple", "wm_setup_wolong", "wm_setup_liangshan", "wm_frame", "wm_roll_encounter",
    "wm_pick_early", "wm_nearest_hills", "wm_nearest_forest", "wm_nearest_grass", "wm_pick_stage4", "wm_pick_stage9",
    "wm_nearest_desert", "wm_nearest_orenian", "wm_pick_stage15", "wm_leave", "cmd_iw", "cmd_random_encounters",
    "f01_init", "f01_frame", "f01_intro_cs_end", "f01_dismount_cs_end", "f01_escape_cs_end", "f01_action",
    "h01_init", "h01_frame", "h01_intro_cs_end", "h01_dismount_cs_end", "h01_escape_cs_end", "h01_goto_khosani",
    "h01_action", "fn1_init", "fn1_frame", "fn1_intro_cs_end", "fn1_dismount_cs_end", "fn1_escape_cs_end",
    "desert_init", "ks_init", "ks_frame", "ks_talked_to_portal", "ks_action", "kl2_init", "kl2_frame",
    "kl2_pyrulstart", "kl2_intro_cs_end", "kl2_death_cs_end",
};
enum {
    K_WM_INIT = 0, K_WM_FRAME = 9, K_ROLL = 10, K_EARLY = 11, K_HILLS = 12, K_FOREST = 13, K_GRASS = 14, K_STAGE4 = 15,
    K_STAGE9 = 16, K_DESERT = 17, K_ORENIAN = 18, K_WM_LEAVE = 20, K_CMD_IW = 21, K_CMD_RE = 22, K_F01_INIT = 23,
    K_F01_FRAME = 24, K_F01_ACTION = 28, K_H01_INIT = 29, K_H01_FRAME = 30, K_H01_ACTION = 35, K_FN1_INIT = 36,
    K_FN1_FRAME = 37, K_DESERT_INIT = 41, K_KS_INIT = 42, K_KS_FRAME = 43, K_KS_ACTION = 45, K_KL2_INIT = 46,
    K_KL2_FRAME = 47,
};
static const unsigned char fn_checked[RS_LW_FUNCTIONS] = {
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0,   // the world map
};
RG_COUNTERS(RS_LW_FUNCTIONS);
RG_MODULE(M, "ls_world", RS_LW_FUNCTIONS, fn_names, rs_ls_world_counters, fn_checked);

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------

#ifdef RUST_LS_WORLD_CHECK
static bool rust_side_quiet;   // the Rust side of a comparison runs: its prints are dropped
#endif

extern "C" {
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_world_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
void ls_world_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
int ls_world_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }
void ls_world_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }
float ls_world_cb_get_float(int level, const char *name) { return savegame_state.get_float(level, name); }
#endif
void ls_world_cb_set_float(int level, const char *name, float value) { savegame_state.set_float(level, name, value); }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_world_cb_game_stage_get() { return game_stage_get(); }
void ls_world_cb_game_stage_set(int stage) { game_stage_set(stage); }
void ls_world_cb_trigger_set_exit(const char *name, const char *script) { level_trigger_set_exit(name, script); }
void ls_world_cb_trigger_set_script_use(const char *name, const char *script) { level_trigger_set_script_use(name, script); }
void ls_world_cb_lobjs_hide_by_prefix(const char *prefix) { lobjs_hide_by_prefix(prefix); }
int ls_world_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
void ls_world_cb_music_play(int index, bool loop) { music_play(index, loop); }
void ls_world_cb_wm_timer_set_timeout(int ms) { ls_worldmap1_encounter_timer.SetTimeout(ms); }
bool ls_world_cb_wm_timer_elapsed() { return ls_worldmap1_encounter_timer.elapsed(); }
#endif
Character *ls_world_cb_cur_character() { return cur_character; }
Character *ls_world_cb_living_sentinel() { return &living_list; }
Character *ls_world_cb_char_live_next(Character *c) { return c->live_next; }
int ls_world_cb_char_type(Character *c) { return c->type; }
unsigned ls_world_cb_char_flags(Character *c) { return c->flags; }
void ls_world_cb_char_set_flags(Character *c, unsigned flags) { c->flags = flags; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_char_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
#endif
float ls_world_cb_char_walk_speed(Character *c) { return c->walk_speed; }
float ls_world_cb_char_run_speed(Character *c) { return c->run_speed; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_char_set_speed_scale(Character *c, float speed, bool now) { c->set_speed_scale(speed, now); }
#endif
void ls_world_cb_char_pos(Character *c, vector3 *out) { *out = c->pos; }
int ls_world_cb_char_layer(Character *c) { return c->layer; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float ls_world_cb_char_get_698(Character *c) { return c->get_698(); }
void ls_world_cb_char_extract_angles(Character *c, float *p, float *b, float *h) { c->orient.extract_angles(p, b, h); }
#endif
float ls_world_cb_char_hp(Character *c) { return c->hp; }   // NULL faults here, as the original's unchecked read
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float ls_world_cb_frand() { return frand(); }
#endif
bool ls_world_cb_ai_paused() { return Ai_paused; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_hud_show_message(const char *text) { hud_show_message(text); }
#endif
const char *ls_world_cb_xstr(int id) { return localize_strings[id]; }
void ls_world_cb_print(const char *text)
{
#ifdef RUST_LS_WORLD_CHECK
    if (rust_side_quiet)
        return;
#endif
    printf("%s", text);
}
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
#endif
char *ls_world_cb_level_filename() { return level_filename; }
char *ls_world_cb_level_script_name() { return level_script_name; }
char *ls_world_cb_level_prev_filename() { return level_prev_filename; }
void ls_world_cb_set_player_start(int slot, navpoint *nav) { level_player_starts[slot] = nav; }
void ls_world_cb_set_level_entry_point(int entry) { level_entry_point = entry; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ls_world_cb_party_count_item_by_name(const char *name) { return party_count_item_by_name(name); }
void ls_world_cb_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
void ls_world_cb_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
void ls_world_cb_door_apply_saved_state(const char *name, bool open) { door_apply_saved_state(name, open); }
void ls_world_cb_npc_talk(const char *name) { script_npc_talk(name); }
bool ls_world_cb_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
bool ls_world_cb_check_navpoint(int index, const char *nav, float dist) { return script_check_navpoint(index, nav, dist); }
int ls_world_cb_object_find(const char *name) { return script_object_find(name); }
bool ls_world_cb_player_near_navpoint(const char *nav, float dist) { return script_player_near_navpoint(nav, dist); }
bool ls_world_cb_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
void ls_world_cb_npc_drop_loot(const char *name) { script_npc_drop_loot(name); }
void ls_world_cb_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
bool ls_world_cb_conv_is_idle() { return conversation_active.is_idle(); }
void ls_world_cb_set_topic_available(const char *speaker, const char *topic, bool available)
{
    conversation_db.set_topic_available(speaker, topic, available);
}
#endif
// The boss fields (ls_world/ffi.rs, B_*).
int ls_world_cb_boss_get(int field)
{
    switch (field) {
    case 0: return serpent_combat;
    case 1: return serpent_stage_trigger;
    case 2: return serpent_dismount_stage_reached;
    case 3: return phoenix_combat;
    case 4: return phoenix_stage_trigger;
    case 5: return phoenix_dismount_stage_reached;
    case 6: return (int)phoenix_flags;
    case 7: return ghost_combat_enabled;
    case 8: return ghost_dismount_done;
    case 9: return ghost_dismount_requested;
    case 10: return pyrul_combat_enabled;
    }
    return 0;
}
void ls_world_cb_boss_set(int field, int value)
{
    switch (field) {
    case 0: serpent_combat = value; break;
    case 1: serpent_stage_trigger = value; break;
    case 2: serpent_dismount_stage_reached = value; break;
    case 3: phoenix_combat = value; break;
    case 4: phoenix_stage_trigger = value; break;
    case 5: phoenix_dismount_stage_reached = value; break;
    case 6: phoenix_flags = (unsigned)value; break;
    case 7: ghost_combat_enabled = value; break;
    case 8: ghost_dismount_done = value; break;
    case 9: ghost_dismount_requested = value; break;
    case 10: pyrul_combat_enabled = value; break;
    }
}
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *ls_world_cb_serpent_get_rider() { return serpent_get_rider(); }
Character *ls_world_cb_phoenix_find_rider() { return phoenix_find_rider(); }
Character *ls_world_cb_ghost_find_rider() { return ghost_find_rider(); }
void ls_world_cb_ghost_minions_deactivate() { ghost_minions_deactivate(); }
#endif
const char *ls_world_cb_action_name(dialogue_action *action) { return action->name; }
int ls_world_cb_console_calling() { return calling_a_command_function; }
int ls_world_cb_console_help() { return doing_help_for_comand; }
int ls_world_cb_console_status() { return checking_status_for_command; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_process_command(int arg_types) { process_command(arg_types); }
#endif
unsigned ls_world_cb_arg_type() { return arg_type; }
#ifndef RUST_LS_WORLD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ls_world_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
#endif
char *ls_world_cb_string_buffer() { return string_buffer; }
bool ls_world_cb_fixed_build()
{
#ifdef FIXED_BUILD
    return true;
#else
    return false;
#endif
}
}

// ---- The public names ------------------------------------------------------------------------------------------------

#ifndef RUST_LS_WORLD_CHECK

void ls_worldmap1_init() { rs_ls_world_worldmap1_init(); }
void ls_worldmap1_frame() { rs_ls_world_worldmap1_frame(); }
void ls_worldmap1_leave() { rs_ls_world_worldmap1_leave(); }
void cmd_iw() { rs_ls_world_cmd_iw(); }
void cmd_random_encounters() { rs_ls_world_cmd_random_encounters(); }
void ls_rand_forest01_init() { rs_ls_world_rand_forest01_init(); }
void ls_rand_forest01_frame() { rs_ls_world_rand_forest01_frame(); }
void ls_rand_forest01_action(dialogue_action *action) { rs_ls_world_rand_forest01_action(action); }
void ls_rand_hills01_init() { rs_ls_world_rand_hills01_init(); }
void ls_rand_hills01_frame() { rs_ls_world_rand_hills01_frame(); }
void ls_rand_hills01_action(dialogue_action *action) { rs_ls_world_rand_hills01_action(action); }
void ls_rand_forestnite1_init() { rs_ls_world_rand_forestnite1_init(); }
void ls_rand_forestnite1_frame() { rs_ls_world_rand_forestnite1_frame(); }
void ls_rand_desert_init() { rs_ls_world_rand_desert_init(); }
void ls_khosanistrng_init() { rs_ls_world_khosanistrng_init(); }
void ls_khosanistrng_frame() { rs_ls_world_khosanistrng_frame(); }
void ls_khosanistrng_action(dialogue_action *action) { rs_ls_world_khosanistrng_action(action); }
void ls_khosanilab2_init() { rs_ls_world_khosanilab2_init(); }
void ls_khosanilab2_frame() { rs_ls_world_khosanilab2_frame(); }

bool ls_worldmap1_roll_encounter() { return rs_ls_world_worldmap1_roll_encounter(); }
void ls_worldmap1_pick_encounter_early() { rs_ls_world_worldmap1_pick_encounter_early(); }
void ls_worldmap1_pick_encounter_stage4() { rs_ls_world_worldmap1_pick_encounter_stage4(); }
void ls_worldmap1_pick_encounter_stage9() { rs_ls_world_worldmap1_pick_encounter_stage9(); }
navpoint *ls_worldmap1_nearest_hills_nav(float *d) { return rs_ls_world_worldmap1_nearest_hills_nav(d); }
navpoint *ls_worldmap1_nearest_forest_nav(float *d) { return rs_ls_world_worldmap1_nearest_forest_nav(d); }
navpoint *ls_worldmap1_nearest_grass_nav(float *d) { return rs_ls_world_worldmap1_nearest_grass_nav(d); }
navpoint *ls_worldmap1_nearest_desert_nav(float *d) { return rs_ls_world_worldmap1_nearest_desert_nav(d); }
navpoint *ls_worldmap1_nearest_orenian_nav(float *d) { return rs_ls_world_worldmap1_nearest_orenian_nav(d); }

#else // RUST_LS_WORLD_CHECK

// Trace-only: the C++ alone.
void ls_worldmap1_init() { RG_TRACE_ONLY(&M, K_WM_INIT, cpp_ls_worldmap1_init()); }
void ls_worldmap1_frame() { RG_TRACE_ONLY(&M, K_WM_FRAME, cpp_ls_worldmap1_frame()); }
void ls_worldmap1_leave() { RG_TRACE_ONLY(&M, K_WM_LEAVE, cpp_ls_worldmap1_leave()); }
void cmd_iw() { RG_TRACE_ONLY(&M, K_CMD_IW, cpp_cmd_iw()); }
void cmd_random_encounters() { RG_TRACE_ONLY(&M, K_CMD_RE, cpp_cmd_random_encounters()); }
void ls_rand_forest01_init() { RG_TRACE_ONLY(&M, K_F01_INIT, cpp_ls_rand_forest01_init()); }
void ls_rand_forest01_frame() { RG_TRACE_ONLY(&M, K_F01_FRAME, cpp_ls_rand_forest01_frame()); }
void ls_rand_forest01_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_F01_ACTION, cpp_ls_rand_forest01_action(action)); }
void ls_rand_hills01_init() { RG_TRACE_ONLY(&M, K_H01_INIT, cpp_ls_rand_hills01_init()); }
void ls_rand_hills01_frame() { RG_TRACE_ONLY(&M, K_H01_FRAME, cpp_ls_rand_hills01_frame()); }
void ls_rand_hills01_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_H01_ACTION, cpp_ls_rand_hills01_action(action)); }
void ls_rand_forestnite1_init() { RG_TRACE_ONLY(&M, K_FN1_INIT, cpp_ls_rand_forestnite1_init()); }
void ls_rand_forestnite1_frame() { RG_TRACE_ONLY(&M, K_FN1_FRAME, cpp_ls_rand_forestnite1_frame()); }
void ls_rand_desert_init() { RG_TRACE_ONLY(&M, K_DESERT_INIT, cpp_ls_rand_desert_init()); }
void ls_khosanistrng_init() { RG_TRACE_ONLY(&M, K_KS_INIT, cpp_ls_khosanistrng_init()); }
void ls_khosanistrng_frame() { RG_TRACE_ONLY(&M, K_KS_FRAME, cpp_ls_khosanistrng_frame()); }
void ls_khosanistrng_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_KS_ACTION, cpp_ls_khosanistrng_action(action)); }
void ls_khosanilab2_init() { RG_TRACE_ONLY(&M, K_KL2_INIT, cpp_ls_khosanilab2_init()); }
void ls_khosanilab2_frame() { RG_TRACE_ONLY(&M, K_KL2_FRAME, cpp_ls_khosanilab2_frame()); }

static rg_snapshot snap;
// For the out-of-game trace test only (tracetest.cpp): told when a comparison's Rust side starts (1), its C++ side
// starts (2) and it ends (0). NULL in the game.
void (*ls_world_check_phase_hook)(int phase);
static void phase(int p)
{
    if (ls_world_check_phase_hook)
        ls_world_check_phase_hook(p);
}

// The five searches: they write only *out_dist (compared with the result) and return a navpoint of the table.
static navpoint *check_nearest(int f, navpoint *(*cpp)(float *), navpoint *(*rs)(float *), float *out_dist)
{
    RG_NESTED(&M, f, cpp(out_dist));
    rg_check k;
    rg_begin(&k, &M, f);
    float d_rs = -1.0f;
    phase(1);
    navpoint *r = rs(&d_rs);
    phase(2);
    M.cpp[f]++;
    navpoint *v = cpp(out_dist);
    phase(0);
    rg_ck_p(&k, "result", r, v);
    rg_ck_f(&k, "dist", d_rs, *out_dist);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s; navpoints %d", k.why, navpoint_count);
    return v;
}
navpoint *ls_worldmap1_nearest_hills_nav(float *d)
{
    return check_nearest(K_HILLS, cpp_ls_worldmap1_nearest_hills_nav, rs_ls_world_worldmap1_nearest_hills_nav, d);
}
navpoint *ls_worldmap1_nearest_forest_nav(float *d)
{
    return check_nearest(K_FOREST, cpp_ls_worldmap1_nearest_forest_nav, rs_ls_world_worldmap1_nearest_forest_nav, d);
}
navpoint *ls_worldmap1_nearest_grass_nav(float *d)
{
    return check_nearest(K_GRASS, cpp_ls_worldmap1_nearest_grass_nav, rs_ls_world_worldmap1_nearest_grass_nav, d);
}
navpoint *ls_worldmap1_nearest_desert_nav(float *d)
{
    return check_nearest(K_DESERT, cpp_ls_worldmap1_nearest_desert_nav, rs_ls_world_worldmap1_nearest_desert_nav, d);
}
navpoint *ls_worldmap1_nearest_orenian_nav(float *d)
{
    return check_nearest(K_ORENIAN, cpp_ls_worldmap1_nearest_orenian_nav, rs_ls_world_worldmap1_nearest_orenian_nav, d);
}

// The roll: the encounter timer and rand.
bool ls_worldmap1_roll_encounter()
{
    RG_NESTED(&M, K_ROLL, cpp_ls_worldmap1_roll_encounter());
    rg_check k;
    rg_begin(&k, &M, K_ROLL);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, ls_worldmap1_encounter_timer);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    phase(1);
    bool r = rs_ls_world_worldmap1_roll_encounter();
    phase(2);
    rg_snap_mid(&snap);
    M.cpp[K_ROLL]++;
    bool v = cpp_ls_worldmap1_roll_encounter();
    phase(0);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

// The pickers: the three level names and rand.
static void check_picker(int f, void (*cpp)(), void (*rs)())
{
    RG_NESTED(&M, f, cpp());
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "level_filename", level_filename, sizeof level_filename);
    rg_snap_add(&snap, "level_script_name", level_script_name, sizeof level_script_name);
    rg_snap_add(&snap, "level_prev_filename", level_prev_filename, sizeof level_prev_filename);
    rg_snap_rand(&snap);
    rg_snap_save(&snap);
    rust_side_quiet = true;
    phase(1);
    rs();
    phase(2);
    rust_side_quiet = false;
    rg_snap_mid(&snap);
    M.cpp[f]++;
    cpp();
    phase(0);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s; stage %d", k.why, game_stage_get());
}
void ls_worldmap1_pick_encounter_early()
{
    check_picker(K_EARLY, cpp_ls_worldmap1_pick_encounter_early, rs_ls_world_worldmap1_pick_encounter_early);
}
void ls_worldmap1_pick_encounter_stage4()
{
    check_picker(K_STAGE4, cpp_ls_worldmap1_pick_encounter_stage4, rs_ls_world_worldmap1_pick_encounter_stage4);
}
void ls_worldmap1_pick_encounter_stage9()
{
    check_picker(K_STAGE9, cpp_ls_worldmap1_pick_encounter_stage9, rs_ls_world_worldmap1_pick_encounter_stage9);
}

// For tools/rust-ls_world-difftest.mjs: the totals of the comparisons, and per function.
extern "C" void rs_ls_world_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < RS_LW_FUNCTIONS; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}
extern "C" void rs_ls_world_check_function(int f, unsigned long long *checks, unsigned long long *diffs)
{
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
}

#endif // RUST_LS_WORLD_CHECK

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LS_WORLD_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static void rust_ls_world_report(const char *when)
{
    const unsigned long long *ev = rs_ls_world_counters + RS_LW_FUNCTIONS;
    char extra[200];
    snprintf(extra, sizeof extra, "; events: stage 4 nearest navpoint NULL %llu, rider NULL (unchecked) %llu, serpent rider "
             "NULL %llu", ev[0], ev[1], ev[2]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void rust_ls_world_atexit() { rust_ls_world_report("at exit"); }

void rust_ls_world_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ls_world_atexit)) {
    case 1:
        exp_log(check_build ? "rust ls_world: check mode (--rust-check): the world map's encounter entries (the roll, the "
                              "early / stage 4 / stage 9 pickers, the five navpoint searches) run the C++ and the Rust and "
                              "compare; the hooks of the seven level scripts and the two console commands run the C++ only"
                            : "rust ls_world: --rust: the world map, random-level and Khosani level scripts (51 functions) "
                              "run in Rust");
        break;
    case 2:
        rust_ls_world_report("5 s");
        break;
    }
}
#else
void rust_ls_world_frame() {}
#endif // FIXED_BUILD

void rust_ls_world_level_loaded() {}

#endif // RUST_LS_WORLD
