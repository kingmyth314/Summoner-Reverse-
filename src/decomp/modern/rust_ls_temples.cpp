// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module ls_temples (the palace and
// temple interior level scripts: game/level_script_lpalaceint.cpp, _lpalaceint02.cpp, _templeint2.cpp,
// _temple_inside.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_TEMPLES. Not original code.
// Notes: src/rust/notes/ls_temples.md.
//
// The public names defined here (the units' own are cpp_<name> under RUST_LS_TEMPLES, include/engine/rust/
// ls_temples_rust.h):
// - the level_script_table hooks of the rows LPalaceInt (init, frame, use, action), LPalaceInt02 (init, frame, leave,
//   use), TempleInt2 (init, frame, use) and TempleInt (init, frame, use, action), and goto_credits (the end of both
//   montages; new_mainmenu.cpp also calls it). --rust: the Rust export. Check build: the C++ only, except
//   ls_templeint_action. They start cutscenes and conversations, move characters, change the party, the music, the
//   doors and the story flags, so they must not run twice (trace-only; their test is the frame-by-frame comparison of
//   the --rust build against the plain build with [Debug] StateTraceScripts=1, and the out-of-game trace test);
// - ls_templeint_action: writes only the unit's eight story bools; check build: compared (Rust first, the bools
//   snapshotted, then the C++; the C++'s state is kept);
// - ls_lpalaceint_guard_in_group, called by the C++ sneak_frame: reads only (the character's type, species and name);
//   check build: compared, the outermost call only.
// The Rust's cutscene continuations are its own extern "C" functions (StateTraceScripts records only whether a
// continuation is set, never which: scripts-check.md).
// Differences go to experimental.log ("rust ls_temples: <name> differs ..."), with counters every 5 s and at exit
// ([Debug] ExperimentalLog=1).
#if defined(RUST_LS_TEMPLES) && !defined(RUST_LS_TEMPLES_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_temples.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/localize/localize.h"
#include "vsdk/gr/gr.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_tiger_0x499e50.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/gameplay.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_temples_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// The units' globals the glue touches (no header, D1400).
extern GameTimer ls_lpalaceint_sneak_frame_timer;
extern bool ls_templeint_play_urathmyth1a, ls_templeint_play_urathmyth1b, ls_templeint_play_urathmyth1c,
    ls_templeint_play_urathmyth1d, ls_templeint_play_urathmyth2a, ls_templeint_play_urathmyth2b,
    ls_templeint_play_urathmyth2c, ls_templeint_play_urathmyth2d;

// The Rust counters' order (src/rust/pathfinding/src/ls_temples.rs, C_*): the four units in address order.
static const char *const fn_names[RS_LT_FUNCTIONS] = {
    "ti2_init", "ti2_frame", "ti2_act4_cs_end", "ti2_machival_intro_cs_end", "lsf_urath_killed",
    "ti2_machival_trans1_cs_end", "lsf_joseph_killed", "ti2_machival_trans2_cs_end", "lsf_mach_killed",
    "ti2_machival_death_cs_end", "ti2_enter_forge", "ti2_enter_forge_cs_end", "goto_credits", "ti2_black_knight_revive",
    "ti2_use", "ti2_leave_temple_cs_end", "lp2_init", "lp2_frame", "lp2_sg_intro_cs_end", "lp2_leave", "lp2_use",
    "lp_init", "lp_frame", "lp_sneak_frame", "lp_guard_in_group", "lp_sneak_remark", "lsf_lpalaceint_talked_to_joe",
    "lp_king_meeting_aoqi_cs_end", "lp_meeting_with_yago_cs_end", "lp_king_audience_b_cs_end", "lp_talk_to_king",
    "lp_action", "lp_use", "ti_init", "ti_frame", "ti_urathmyth_cs_end", "ti_tiger_intro_cs_end",
    "ti_tiger_dismount_cs_end", "ti_tiger_escape_cs_end", "ti_act2_outro_cs_end", "ti_eavesdropping_cs_end",
    "ti_action", "ti_use",
};
enum {
    K_TI2_INIT = 0, K_TI2_FRAME = 1, K_GOTO_CREDITS = 12, K_TI2_USE = 14, K_LP2_INIT = 16, K_LP2_FRAME = 17,
    K_LP2_LEAVE = 19, K_LP2_USE = 20, K_LP_INIT = 21, K_LP_FRAME = 22, K_LP_GUARD = 24, K_LP_ACTION = 31,
    K_LP_USE = 32, K_TI_INIT = 33, K_TI_FRAME = 34, K_TI_ACTION = 41, K_TI_USE = 42,
};
// 1 = compared in the check build, 0 = trace-only.
static const unsigned char fn_checked[RS_LT_FUNCTIONS] = {
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
};
RG_COUNTERS(RS_LT_FUNCTIONS);
RG_MODULE(M, "ls_temples", RS_LT_FUNCTIONS, fn_names, rs_ls_temples_counters, fn_checked);

// ---- The shims (the Rust's calls out of the units; src/rust/pathfinding/src/ls_temples.rs, V_* / S_* / CAM_* /
// ANIM_* ids) ----------------------------------------------------------------------------------------------------------

extern "C" int ls_temples_cb_get_var(int id)
{
    switch (id) {
    case 0: return level_music;
    case 1: return cur_level_index;
    case 2: return game_flags;
    case 3: return level_entry_point;
    case 4: return level_script_event_active;
    case 5: return jekhar_joined;
    case 6: return evil_urath_combat_enabled;
    case 7: return evil_joseph_combat_enabled;
    case 8: return machival_combat_enabled;
    case 9: return tiger_combat;
    case 10: return tiger_stage_trigger;
    case 11: return tiger_dismount_stage_reached;
    }
    return 0;
}
extern "C" void ls_temples_cb_set_var(int id, int value)
{
    switch (id) {
    case 0: level_music = value; break;
    case 3: level_entry_point = value; break;
    case 4: level_script_event_active = value != 0; break;
    case 5: jekhar_joined = value != 0; break;
    case 6: evil_urath_combat_enabled = value != 0; break;
    case 7: evil_joseph_combat_enabled = value != 0; break;
    case 8: machival_combat_enabled = value != 0; break;
    case 9: tiger_combat = value != 0; break;
    case 10: tiger_stage_trigger = value != 0; break;
    }
}
extern "C" char *ls_temples_cb_level_str(int id)
{
    return id == 0 ? level_filename : id == 1 ? level_script_name : level_prev_filename;
}
extern "C" float ls_temples_cb_frametime() { return reported_frametime; }
extern "C" char *ls_temples_cb_xstr(int id) { return localize_strings[id]; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" char *ls_temples_cb_localize_or_invalid(char **p) { return localize_string_or_invalid(p); }
extern "C" int ls_temples_cb_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
extern "C" void ls_temples_cb_set_flag(int level, const char *name, bool value) { savegame_state.set_flag(level, name, value); }
extern "C" int ls_temples_cb_get_int(int level, const char *name) { return savegame_state.get_int(level, name); }
extern "C" void ls_temples_cb_set_int(int level, const char *name, int value) { savegame_state.set_int(level, name, value); }
extern "C" int ls_temples_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
extern "C" void ls_temples_cb_music_play(int index, bool loop) { music_play(index, loop); }
extern "C" void ls_temples_cb_game_stage_set(int stage) { game_stage_set(stage); }
extern "C" int ls_temples_cb_game_stage_get() { return game_stage_get(); }
extern "C" void ls_temples_cb_npc_set_disabled(const char *name, bool disabled) { script_npc_set_disabled(name, disabled); }
extern "C" void ls_temples_cb_npc_send_go(const char *name) { script_npc_send_go(name); }
extern "C" void ls_temples_cb_npc_goto_label(const char *name, int label) { script_npc_goto_label(name, label); }
extern "C" void ls_temples_cb_npc_talk(const char *name) { script_npc_talk(name); }
extern "C" bool ls_temples_cb_npc_near_player(const char *name, float dist) { return script_npc_near_player(name, dist); }
extern "C" bool ls_temples_cb_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
extern "C" void ls_temples_cb_npc_drop_loot(const char *name) { script_npc_drop_loot(name); }
extern "C" void ls_temples_cb_set_topic_available(const char *speaker, const char *topic, bool available)
{
    conversation_db.set_topic_available(speaker, topic, available);
}
extern "C" bool ls_temples_cb_conversation_is_idle() { return conversation_active.is_idle(); }
extern "C" void ls_temples_cb_trigger_set_exit(const char *name, const char *script) { level_trigger_set_exit(name, script); }
extern "C" void ls_temples_cb_trigger_set_script_use(const char *name, const char *script) { level_trigger_set_script_use(name, script); }
extern "C" bool ls_temples_cb_party_remove_member(const char *name) { return party_remove_member(name); }
extern "C" Player *ls_temples_cb_party_add_member(const char *name) { return party_add_member(name); }
extern "C" void ls_temples_cb_party_set_leader(Player *p) { party_set_leader(p); }
#endif
extern "C" void ls_temples_cb_party_member_join(const char *name, int level, bool leader, bool place, int index)
{
    party_member_join(name, level, leader, place, index);
}
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" int ls_temples_cb_party_count_item_by_name(const char *name) { return party_count_item_by_name(name); }
#endif
extern "C" void ls_temples_cb_camera(int op)
{
    switch (op) {
    case 0: game_camera.reset_default(); break;
    case 1: game_camera.snap_to_target(1, 1); break;
    case 2: game_camera.set_mode(2); break;
    }
}
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_temples_cb_camera_set_target(Character *c) { game_camera.set_target(c); }
extern "C" void ls_temples_cb_play_cutscene(const char *name, void (*done)()) { script_play_cutscene(name, done); }
extern "C" bool ls_temples_cb_player_near_navpoint(const char *name, float dist) { return script_player_near_navpoint(name, dist); }
extern "C" void ls_temples_cb_party_member_say(const char *name, const char *text, float time) { script_party_member_say(name, text, time); }
extern "C" int ls_temples_cb_object_find(const char *name) { return script_object_find(name); }
extern "C" void ls_temples_cb_object_say(int index, const char *text, float time) { script_object_say(index, text, time); }
#endif
extern "C" int ls_temples_cb_object_handle(int index) { return script_objects[index].handle; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_temples_cb_object_suspend(int index) { script_object_suspend(index); }
extern "C" void ls_temples_cb_object_resume_index(int index) { script_object_resume_index(index); }
extern "C" void ls_temples_cb_place_party_at_starts() { script_place_party_at_starts(); }
extern "C" void ls_temples_cb_hud_show_message(const char *text) { hud_show_message(text); }
extern "C" void ls_temples_cb_dialogue_show_line(const char *text) { dialogue_show_line(text, 1, NULL); }
extern "C" void ls_temples_cb_door_apply_saved_state(const char *name, bool open) { door_apply_saved_state(name, open); }
extern "C" void ls_temples_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
extern "C" void ls_temples_cb_evil_joseph_destroy_effects() { evil_joseph_destroy_effects(); }
extern "C" void ls_temples_cb_fx_end_owned(int handle, int destroy) { fx_end_owned(handle, destroy); }
extern "C" bool ls_temples_cb_wearing_servant_disguise(Character *c) { return character_wearing_servant_disguise(c); }
extern "C" bool ls_temples_cb_avoid_spline_in_use(int key) { return script_avoid_spline_in_use(key); }
extern "C" void ls_temples_cb_free_avoid_spline(int handle) { script_free_avoid_spline(handle); }
extern "C" void ls_temples_cb_alloc_avoid_spline(int handle, int target) { script_alloc_avoid_spline(handle, target); }
extern "C" bool ls_temples_cb_guard_sees_player(Character *c, float cone) { return script_guard_sees_player(c, cone); }
extern "C" void ls_temples_cb_disable_player_input() { script_disable_player_input(); }
extern "C" void ls_temples_cb_enable_player_input() { script_enable_player_input(); }
extern "C" void ls_temples_cb_gr_fade_out(int ms) { gr_fade_out(ms); }
extern "C" void ls_temples_cb_gr_fade_in(int ms) { gr_fade_in(ms); }
extern "C" float ls_temples_cb_gr_get_fade_level() { return gr_get_fade_level(); }
extern "C" navpoint *ls_temples_cb_navpoint_find(const char *name) { return navpoint_find(name); }
#endif
// The original reads the navpoint without a NULL test (a missing one faults here, as in the C++).
extern "C" void ls_temples_cb_navpoint_get(navpoint *np, vector3 *pos, float *heading, int *layer)
{
    *pos = np->pos;
    *heading = np->heading;
    *layer = np->layer;
}
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" Character *ls_temples_cb_living_from_handle(int handle) { return living_from_handle(handle); }
extern "C" void ls_temples_cb_eleh_strip_party_gear(bool strip) { script_eleh_strip_party_gear(strip); }
#endif
// tiger_find_rider() can be NULL (boss_ai.h); the original reads ->hp without a test, so does this.
extern "C" float ls_temples_cb_tiger_rider_hp() { return tiger_find_rider()->hp; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" float ls_temples_cb_frand() { return frand(); }
extern "C" void ls_temples_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
extern "C" bool ls_temples_cb_timer_valid(GameTimer *t) { return t->valid(); }
extern "C" void ls_temples_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
extern "C" bool ls_temples_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#endif
extern "C" const char *ls_temples_cb_action_name(dialogue_action *a) { return a->name; }
extern "C" Character *ls_temples_cb_living_sentinel() { return &living_list; }
extern "C" Character *ls_temples_cb_inactive_sentinel() { return &living_list_inactive; }
extern "C" Character *ls_temples_cb_live_next(Character *c) { return c->live_next; }
extern "C" Player *ls_temples_cb_party_sentinel() { return &party_list; }
extern "C" Player *ls_temples_cb_player_next(Player *p) { return p->next; }
extern "C" int ls_temples_cb_player_handle(Player *p) { return p->handle; }
extern "C" Character *ls_temples_cb_cur_character() { return cur_character; }
extern "C" int ls_temples_cb_char_type(Character *c) { return c->type; }
extern "C" int ls_temples_cb_char_species(Character *c) { return c->info->species; }
extern "C" int ls_temples_cb_char_handle(Character *c) { return c->handle; }
extern "C" int ls_temples_cb_char_script_object(Character *c) { return c->script_object; }
extern "C" int ls_temples_cb_char_layer(Character *c) { return c->layer; }
extern "C" void ls_temples_cb_char_set_layer(Character *c, int layer) { c->layer = layer; }
extern "C" void ls_temples_cb_char_set_pos(Character *c, const vector3 *pos) { c->pos = *pos; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_temples_cb_char_orient_from_angles(Character *c, float p, float b, float h) { c->orient.set_from_angles(p, b, h); }
#endif
extern "C" navpoint *ls_temples_cb_char_start_navpoint(Character *c) { return (navpoint *)c->start_navpoint; }
extern "C" const char *ls_temples_cb_char_name_field(Character *c) { return c->name; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" const char *ls_temples_cb_char_get_name(Character *c) { return c->get_name(); }
#endif
extern "C" int ls_temples_cb_char_flags(Character *c) { return (int)c->flags; }
extern "C" void ls_temples_cb_char_set_flags(Character *c, int flags) { c->flags = (unsigned)flags; }
extern "C" int ls_temples_cb_char_ai_flags(Character *c) { return (int)c->ai.flags; }
extern "C" void ls_temples_cb_char_set_ai_flags(Character *c, int flags) { c->ai.flags = (unsigned)flags; }
extern "C" void ls_temples_cb_char_set_hp(Character *c, float hp) { c->hp = hp; }
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_temples_cb_char_say(Character *c, const char *text, float time) { c->say(text, time); }
extern "C" void ls_temples_cb_char_predict_owner_position(Character *c, vector3 *out, float seconds)
{
    c->ai.predict_owner_position(out, seconds);
}
extern "C" void ls_temples_cb_char_ai_add_goal9(Character *c, vector3 *pos, int layer, int priority, bool a)
{
    c->ai_add_goal9(pos, layer, priority, a);
}
extern "C" void ls_temples_cb_char_place_at_party_start(Character *c, int slot) { c->place_at_party_start(slot); }
extern "C" void ls_temples_cb_char_add_xp(Character *c, int xp, bool quiet, bool from_net) { c->add_xp(xp, quiet, from_net); }
extern "C" void ls_temples_cb_char_resurrect(Character *c) { c->resurrect(); }
extern "C" int ls_temples_cb_char_get_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
#endif
extern "C" void ls_temples_cb_char_anim(Character *c, int op)
{
    switch (op) {
    case 0: c->instance->clear_state_anims(); break;
    case 1: c->instance->clear_action_anims(); break;
    case 2: c->update_locomotion_anim(); break;
    }
}
#ifndef RUST_LS_TEMPLES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void ls_temples_cb_char_instance_process(Character *c, float t, bool a, int b) { c->instance->process(t, a, b); }
extern "C" bool ls_temples_cb_char_is_in_view(Character *c, float radius_scale) { return c->is_in_view(radius_scale); }
extern "C" void ls_temples_cb_char_set_ai_active(Character *c, int on) { c->set_ai_active(on); }
extern "C" void ls_temples_cb_char_summon_return_lent_max_hp(Character *c) { c->summon_return_lent_max_hp(); }
extern "C" void ls_temples_cb_char_deinit(Character *c) { c->deinit(); }
#endif

// ---- The public names ------------------------------------------------------------------------------------------------

#ifndef RUST_LS_TEMPLES_CHECK

void ls_lpalaceint_init() { rs_ls_temples_lpalaceint_init(); }
void ls_lpalaceint_frame() { rs_ls_temples_lpalaceint_frame(); }
bool ls_lpalaceint_guard_in_group(Character *c, bool upper) { return rs_ls_temples_lpalaceint_guard_in_group(c, upper); }
void ls_lpalaceint_action(dialogue_action *action) { rs_ls_temples_lpalaceint_action(action); }
char ls_lpalaceint_use(const char *name) { return rs_ls_temples_lpalaceint_use(name); }
void ls_lpalaceint02_init() { rs_ls_temples_lpalaceint02_init(); }
void ls_lpalaceint02_frame() { rs_ls_temples_lpalaceint02_frame(); }
void ls_lpalaceint02_leave() { rs_ls_temples_lpalaceint02_leave(); }
char ls_lpalaceint02_use(const char *name) { return rs_ls_temples_lpalaceint02_use(name); }
void ls_templeint2_init() { rs_ls_temples_templeint2_init(); }
void ls_templeint2_frame() { rs_ls_temples_templeint2_frame(); }
char ls_templeint2_use(const char *name) { return rs_ls_temples_templeint2_use(name); }
void goto_credits() { rs_ls_temples_goto_credits(); }
void ls_templeint_init() { rs_ls_temples_templeint_init(); }
void ls_templeint_frame() { rs_ls_temples_templeint_frame(); }
void ls_templeint_action(dialogue_action *action) { rs_ls_temples_templeint_action(action); }
char ls_templeint_use(const char *name) { return rs_ls_temples_templeint_use(name); }

#else // RUST_LS_TEMPLES_CHECK

// Trace-only: the C++ alone.
void ls_lpalaceint_init() { RG_TRACE_ONLY(&M, K_LP_INIT, cpp_ls_lpalaceint_init()); }
void ls_lpalaceint_frame() { RG_TRACE_ONLY(&M, K_LP_FRAME, cpp_ls_lpalaceint_frame()); }
void ls_lpalaceint_action(dialogue_action *action) { RG_TRACE_ONLY(&M, K_LP_ACTION, cpp_ls_lpalaceint_action(action)); }
char ls_lpalaceint_use(const char *name) { RG_TRACE_ONLY(&M, K_LP_USE, cpp_ls_lpalaceint_use(name)); }
void ls_lpalaceint02_init() { RG_TRACE_ONLY(&M, K_LP2_INIT, cpp_ls_lpalaceint02_init()); }
void ls_lpalaceint02_frame() { RG_TRACE_ONLY(&M, K_LP2_FRAME, cpp_ls_lpalaceint02_frame()); }
void ls_lpalaceint02_leave() { RG_TRACE_ONLY(&M, K_LP2_LEAVE, cpp_ls_lpalaceint02_leave()); }
char ls_lpalaceint02_use(const char *name) { RG_TRACE_ONLY(&M, K_LP2_USE, cpp_ls_lpalaceint02_use(name)); }
void ls_templeint2_init() { RG_TRACE_ONLY(&M, K_TI2_INIT, cpp_ls_templeint2_init()); }
void ls_templeint2_frame() { RG_TRACE_ONLY(&M, K_TI2_FRAME, cpp_ls_templeint2_frame()); }
char ls_templeint2_use(const char *name) { RG_TRACE_ONLY(&M, K_TI2_USE, cpp_ls_templeint2_use(name)); }
void goto_credits() { RG_TRACE_ONLY(&M, K_GOTO_CREDITS, cpp_goto_credits()); }
void ls_templeint_init() { RG_TRACE_ONLY(&M, K_TI_INIT, cpp_ls_templeint_init()); }
void ls_templeint_frame() { RG_TRACE_ONLY(&M, K_TI_FRAME, cpp_ls_templeint_frame()); }
char ls_templeint_use(const char *name) { RG_TRACE_ONLY(&M, K_TI_USE, cpp_ls_templeint_use(name)); }

// guard_in_group: reads the character only; no state to snapshot. The C++ result is returned.
bool ls_lpalaceint_guard_in_group(Character *c, bool upper)
{
    RG_NESTED(&M, K_LP_GUARD, cpp_ls_lpalaceint_guard_in_group(c, upper));
    rg_check chk;
    rg_begin(&chk, &M, K_LP_GUARD);
    bool r = rs_ls_temples_lpalaceint_guard_in_group(c, upper);
    cpp_calls[K_LP_GUARD]++;
    bool k = cpp_ls_lpalaceint_guard_in_group(c, upper);
    rg_ck_i(&chk, "result", r, k);
    if (rg_end(&chk))
        rg_log_diff(&chk, "compared calls):%s name %s type %d upper %d", chk.why, c->get_name(), c->type, upper);
    return k;
}

// ls_templeint_action: writes the eight story bools only (no call but _stricmp). Rust first, then the C++ from the
// same state; the C++'s state is kept.
static rg_snapshot action_snap;
void ls_templeint_action(dialogue_action *action)
{
    RG_NESTED(&M, K_TI_ACTION, cpp_ls_templeint_action(action));
    rg_check chk;
    rg_begin(&chk, &M, K_TI_ACTION);
    rg_snapshot *s = &action_snap;
    rg_snap_clear(s);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth1a);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth1b);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth1c);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth1d);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth2a);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth2b);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth2c);
    RG_SNAP_VAR(s, ls_templeint_play_urathmyth2d);
    rg_snap_save(s);
    rs_ls_temples_templeint_action(action);
    rg_snap_mid(s);
    cpp_calls[K_TI_ACTION]++;
    cpp_ls_templeint_action(action);
    rg_snap_compare(s, &chk, true);
    if (rg_end(&chk))
        rg_log_diff(&chk, "compared calls):%s action %s", chk.why, action->name ? action->name : "(null)");
}

// For tools/rust-ls_temples-difftest.mjs: the totals of the comparisons.
extern "C" void rs_lt_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < RS_LT_FUNCTIONS; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}

#endif // RUST_LS_TEMPLES_CHECK

// ---- The counters' report (both modes; engine/rust/rust_glue.h) ------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void rust_ls_temples_report(const char *when)
{
    const unsigned long long *ev = rs_ls_temples_counters + RS_LT_FUNCTIONS;
    char extra[200];
    snprintf(extra, sizeof extra, "; events: localized lines of 80 characters or more %llu", ev[0]);
#ifdef RUST_LS_TEMPLES_CHECK
    rg_report(&M, &report_fmt, true, when, extra);
#else
    rg_report(&M, &report_fmt, false, when, extra);
#endif
}
static void rust_ls_temples_atexit() { rust_ls_temples_report("at exit"); }

void rust_ls_temples_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_ls_temples_atexit)) {
    case 1:
#ifdef RUST_LS_TEMPLES_CHECK
        exp_log("rust ls_temples: check mode (--rust-check): ls_lpalaceint_guard_in_group and ls_templeint_action run the "
                "C++ and the Rust and compare; the other hooks of the palace and temple scripts run the C++ only");
#else
        exp_log("rust ls_temples: --rust: the palace and temple interior level scripts (43 functions) run in Rust");
#endif
        break;
    case 2:
        rust_ls_temples_report("5 s");
        break;
    }
}
#else
void rust_ls_temples_frame() {}
#endif // FIXED_BUILD

void rust_ls_temples_level_loaded() {}

#endif // RUST_LS_TEMPLES
