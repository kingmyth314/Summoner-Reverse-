// The Rust port, round 6 (docs/future/rust-port.md, src/rust/notes/ls_common.md, 2026-12-16): the glue of the module
// ls_common (game/level_scripts_common.cpp and game/script_internal.cpp, the level-script machinery, part 2) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LS_COMMON. Not original code.
//
// --rust (RUST_LS_COMMON): each of the 103 ported public names forwards to the Rust export rs_ls_common_<name>
// (src/rust/pathfinding/src/ls_common.rs); the C++ bodies, renamed cpp_<name> in the units (engine/rust/ls_common_rust.h),
// are linked but not called. The pointers the units hand to other code (the cmd_* functions in the console_command
// constructors, script_cutscene_done as the parked frame hook) stay the public names, so they reach the Rust through
// these wrappers too. The Rust's call counters are logged every 5 s and at exit ([Debug] ExperimentalLog=1).
//
// --rust-check (RUST_LS_COMMON_CHECK as well):
//   - 37 check-mode functions run both sides, the Rust first, outermost call only (the depth guard), with a snapshot of
//     what they write: the lookups and distance tests (navpoints, script objects, lc entries, shopkeepers, items, the
//     guard's view test, the avoid-spline slots, the file name helpers) by result, the trigger flag setters and
//     level_trigger_trip with level_triggers (and string_buffer and the two outputs), level_find_player_starts with
//     level_info, lc_entry_add / lc_entry_clear with lc_entries, navpoint_get_position with its two outputs,
//     script_avoid_splines_reset with the slots. Their callees read only (Inferred from their source, 2026-12-16). The
//     printf of the trigger setters and script_check_navpoint is made by both sides (stdout only).
//   - the other 66 are trace-only (the C++ alone): they change the world through callees no snapshot can cover (the
//     script objects' AI goals, animations, spawns and items, sound emitters, effects, music, cutscenes, the savegame
//     state, the TextFile parser position, the level change, the hooks of the level's own script). Their test is the
//     frame-by-frame state trace with [Debug] StateTraceScripts=1 against the plain build
//     (docs/future/repeatable-runs.md, src/rust/notes/scripts-check.md) and the module's difftest
//     (tools/rust-ls_common-difftest.mjs), whose ordered call log checks the Rust makes the same calls in the same
//     order with the same arguments.
#if defined(RUST_LS_COMMON) && !defined(RUST_LS_COMMON_RETIRED)   // --retire: src/rust/pathfinding/src/rewire/ls_common.rs has the callbacks

#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/snd/snd.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/ca/character_instance.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/gamesound/gamesound.h"
#include "summoner/summoner.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "levelscripts/script_internal.h"
#include "engine/rust/ls_common_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_CMD_DONT_LOAD_FX, F_CMD_DO_FRAME_CALLBACK, F_CMD_EAX_SAVE_PROPS, F_LEVEL_CHECK_TRIGGERS,
    F_LEVEL_TRIGGER_POINT_LEFT_OF_LINE, F_LEVEL_FIND_PLAYER_STARTS, F_SCRIPT_PLACE_PARTY_AT_STARTS, F_LEVEL_SCRIPT_RESTART,
    F_LEVEL_SCRIPT_RELOAD, F_LEVEL_SCRIPT_REPARSE, F_LEVEL_PARSE_AMBIENT, F_LEVEL_PARSE_TRIGGER,
    F_LEVEL_PARSE_SHOPKEEPER, F_LEVEL_SCRIPT_INIT, F_LEVEL_SCRIPT_FRAME, F_LEVEL_AMBIENT_SOUNDS_FRAME,
    F_LEVEL_SCRIPT_ENTRIES_FRAME, F_SCRIPT_CHARACTER_HAS_PENDING_GOAL, F_LEVEL_SCRIPT_LEAVE, F_LEVEL_APPLY_PENDING_CHANGE,
    F_SCRIPT_CUTSCENE_DONE, F_CMD_NO_CUTSCENES, F_SCRIPT_PLAY_CUTSCENE, F_LEVEL_TRIGGER_SET_EXIT,
    F_LEVEL_TRIGGER_SET_SCRIPT_USE, F_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME, F_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME, F_LEVEL_TRIGGER_TRIP,
    F_LEVEL_AMBIENT_ADD, F_LEVEL_AMBIENT_REMOVE, F_LEVEL_AMBIENT_FIND_AT, F_LC_ENTRY_ADD,
    F_LC_ENTRY_CLEAR, F_LC_ENTRY_EXISTS, F_LC_ENTRY_MARK_USED, F_LC_FIND_BY_NAME,
    F_LC_FIND_BY_HASH, F_SCRIPT_OBJECT_RESUME, F_SCRIPT_OBJECT_FIND, F_SCRIPT_OBJECT_FIND_CHARACTER,
    F_SCRIPT_OBJECT_SAY, F_SCRIPT_PARTY_MEMBER_SAY, F_SCRIPT_PARTY_REMOVE_ITEM, F_SCRIPT_ELEH_STRIP_PARTY_GEAR,
    F_SCRIPT_OBJECT_SET_DISABLED, F_SCRIPT_NPC_SET_DISABLED, F_SCRIPT_OBJECT_IS_TYPE5, F_SCRIPT_OBJECT_RECEIVE_GO,
    F_SCRIPT_NPC_SEND_GO, F_SCRIPT_OBJECT_GOTO_LABEL, F_SCRIPT_NPC_GOTO_LABEL, F_SCRIPT_CHECK_NAVPOINT,
    F_SCRIPT_OBJECT_NEAR_PLAYER, F_SCRIPT_PLAYER_NEAR_NAVPOINT, F_SCRIPT_NPC_NEAR_PLAYER, F_SCRIPT_OBJECT_IS_DEAD,
    F_SCRIPT_OBJECT_DROP_LOOT, F_SCRIPT_NPC_IS_DEAD, F_SCRIPT_NPC_DROP_LOOT, F_SCRIPT_OBJECT_TALK,
    F_SCRIPT_NPC_TALK, F_SCRIPT_GUARD_SEES_PLAYER, F_LEVEL_SHOPKEEPER_FIND, F_PARTY_COUNT_ITEM_BY_NAME,
    F_SCRIPT_PLAYER_HAS_EQUIPPED, F_SCRIPT_PARTY_ACQUIRE_ITEM, F_SCRIPT_PARTY_GAIN_XP, F_SCRIPT_TOPIC_TOGGLE_BY_ITEM,
    F_SCRIPT_TOPIC_TOGGLE_BY_ITEM_INV, F_PARTY_SET_LEVEL, F_SCRIPT_AVOID_SPLINE_FIND_FREE, F_SCRIPT_AVOID_SPLINES_RESET,
    F_SCRIPT_AVOID_SPLINE_IN_USE, F_SCRIPT_ALLOC_AVOID_SPLINE, F_SCRIPT_FREE_AVOID_SPLINE, F_STR_COPY_APPEND_32,
    F_FILENAME_HAS_CSCRIPT_SUFFIX, F_SCRIPT_OBJECT_SPAWN_AT_NAVPOINT, F_SCRIPT_PARSE_NAVPOINT, F_SCRIPT_PARSE_NAVPOINTS,
    F_SCRIPT_PARSE_OBJECTS, F_SCRIPT_OBJECT_COPY_FROM_TEMPLATE, F_NAVPOINT_FIND, F_NAVPOINT_GET_POSITION,
    F_SCRIPT_ACTION_WALK_TO, F_SCRIPT_ACTION_WAIT_AT, F_SCRIPT_ACTION_DO_STATE, F_SCRIPT_ACTION_PLAY_ACTION,
    F_SCRIPT_ACTION_DIE, F_SCRIPT_ACTION_GOTO, F_SCRIPT_ACTION_WANDER, F_SCRIPT_ACTION_FOLLOW,
    F_SCRIPT_ACTION_COMBAT_MODE, F_SCRIPT_ACTION_REPLACE_WEAPON, F_SCRIPT_ACTION_REPLACE_ARMOR, F_SCRIPT_ENTRY_START,
    F_SCRIPT_ENTRY_ADVANCE, F_SCRIPT_ENTRY_CHECK_DONE, F_SCRIPT_OBJECT_NEAR_PLAYER_DIST, F_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST,
    F_SCRIPT_CHECK_VISIT_COUNT, F_SCRIPT_ENTRY_JUMP_TO_SEQUENCE, F_SCRIPT_BUILD_AVOID_SPLINE, F_COUNT
};
static_assert(F_COUNT == RS_LS_COMMON_COUNT, "rust_ls_common: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "cmd_dont_load_fx", "cmd_do_frame_callback", "cmd_eax_save_props", "level_check_triggers",
    "level_trigger_point_left_of_line", "level_find_player_starts", "script_place_party_at_starts", "level_script_restart",
    "level_script_reload", "level_script_reparse", "level_parse_ambient", "level_parse_trigger",
    "level_parse_shopkeeper", "level_script_init", "level_script_frame", "level_ambient_sounds_frame",
    "level_script_entries_frame", "script_character_has_pending_goal", "level_script_leave", "level_apply_pending_change",
    "script_cutscene_done", "cmd_No_cutscenes", "script_play_cutscene", "level_trigger_set_exit",
    "level_trigger_set_script_use", "level_trigger_set_exit_by_refname", "level_trigger_set_script_use_by_refname", "level_trigger_trip",
    "level_ambient_add", "level_ambient_remove", "level_ambient_find_at", "lc_entry_add",
    "lc_entry_clear", "lc_entry_exists", "lc_entry_mark_used", "lc_find_by_name",
    "lc_find_by_hash", "script_object_resume", "script_object_find", "script_object_find_character",
    "script_object_say", "script_party_member_say", "script_party_remove_item", "script_eleh_strip_party_gear",
    "script_object_set_disabled", "script_npc_set_disabled", "script_object_is_type5", "script_object_receive_go",
    "script_npc_send_go", "script_object_goto_label", "script_npc_goto_label", "script_check_navpoint",
    "script_object_near_player", "script_player_near_navpoint", "script_npc_near_player", "script_object_is_dead",
    "script_object_drop_loot", "script_npc_is_dead", "script_npc_drop_loot", "script_object_talk",
    "script_npc_talk", "script_guard_sees_player", "level_shopkeeper_find", "party_count_item_by_name",
    "script_player_has_equipped", "script_party_acquire_item", "script_party_gain_xp", "script_topic_toggle_by_item",
    "script_topic_toggle_by_item_inv", "party_set_level", "script_avoid_spline_find_free", "script_avoid_splines_reset",
    "script_avoid_spline_in_use", "script_alloc_avoid_spline", "script_free_avoid_spline", "str_copy_append_32",
    "filename_has_cscript_suffix", "script_object_spawn_at_navpoint", "script_parse_navpoint", "script_parse_navpoints",
    "script_parse_objects", "script_object_copy_from_template", "navpoint_find", "navpoint_get_position",
    "script_action_walk_to", "script_action_wait_at", "script_action_do_state", "script_action_play_action",
    "script_action_die", "script_action_goto", "script_action_wander", "script_action_follow",
    "script_action_combat_mode", "script_action_replace_weapon", "script_action_replace_armor", "script_entry_start",
    "script_entry_advance", "script_entry_check_done", "script_object_near_player_dist", "script_navpoint_near_player_dist",
    "script_check_visit_count", "script_entry_jump_to_sequence", "script_build_avoid_spline",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0,
};

// ---- The shims (the Rust's calls out of the units) ------------------------------------------------------------------
// One per call the C++ bodies make into other code, with the same arguments and the same constants; data the C++ reads
// through macros (num_doors, lobjs, cutscene_data, mp_netgame ...) is read here.

extern "C" {
// Console, files, errors, localisation.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_process_command(int types) { process_command(types); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_print_to_console(const char *text, int flags) { print_to_console((char *)text, flags); }
void rs_ls_common_cb_file_make_path(int path, const char *name, char *out) { file_make_path(path, name, out); }
#endif
bool rs_ls_common_cb_eax_save_props(const char *path) { return eax_save_props(path) ? true : false; }
void rs_ls_common_cb_vsdk_error(int file, int line, const char *text)
{
    if (file == 1)
        VSDK_ERROR("D:\\projects\\Summoner\\pccode\\levelscripts\\script_internal.cpp", line, (char *)text);
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\levelscripts\\Scripts\\level_scripts_common.cpp", line, (char *)text);
}
const char *rs_ls_common_cb_xstr(int id) { return XSTR("", id); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
unsigned int rs_ls_common_cb_name_hash_nocase(const char *s) { return (unsigned int)name_hash_nocase(s); }
#endif
// Objects and characters.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
Character *rs_ls_common_cb_living_from_handle(int h) { return living_from_handle(h); }
obj *rs_ls_common_cb_obj_from_handle(int h) { return obj_from_handle(h); }
bool rs_ls_common_cb_obj_is_dead_type(obj *o) { return o->is_dead_type(); }
bool rs_ls_common_cb_obj_is_living(obj *o) { return o->is_living(); }
#endif
void rs_ls_common_cb_obj_deinit(obj *o) { o->deinit(); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
const char *rs_ls_common_cb_get_name(Character *c) { return c->get_name(); }
void rs_ls_common_cb_say(Character *c, const char *text, float time) { c->say(text, time); }
bool rs_ls_common_cb_ai_is_mode(ai_state *ai, int mode, int sub) { return ai->is_mode(mode, sub); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_ai_has_goal_without_flag20(Character *c) { return c->ai.has_goal_without_flag20() == true; }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_ai_suspended(Character *c) { return c->ai_suspended(); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_ai_reset(Character *c) { c->ai.reset(); }
int rs_ls_common_cb_ai_goal_find(Character *c, int a, int type, int b, int d, int e, vector3 *pos, int layer, int spell)
{
    return c->ai.goal_find(a, type, b, d, e, pos, layer, spell);
}
void rs_ls_common_cb_ai_goal_remove(Character *c, int g) { c->ai.goal_remove(g); }
int rs_ls_common_cb_ai_goal_add(Character *c, int type, int prio, int flags, int target, vector3 *pos, int layer, int spell, float f)
{
    return c->ai.goal_add(type, prio, flags, target, pos, layer, spell, f);
}
int rs_ls_common_cb_ai_add_move_to(Character *c, vector3 *goal, int layer, bool walk, int prio)
{
    return c->ai.add_move_to(goal, layer, walk, prio);
}
int rs_ls_common_cb_ai_add_move_to_timed(Character *c, vector3 *pos, int layer, float t, bool walk, int prio)
{
    return c->ai.add_move_to_timed(pos, layer, t, walk, prio);
}
int rs_ls_common_cb_ai_set_combat_mode_goal(Character *c, bool on, int prio) { return c->ai.set_combat_mode_goal(on, prio); }
void rs_ls_common_cb_ai_goals_remove_unmarked(Character *c) { c->ai.goals_remove_unmarked(); }
void rs_ls_common_cb_ai_go_idle(Character *c) { c->ai.go_idle(); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_ai_group_create(Character *c) { ai_group_create(c); }
void rs_ls_common_cb_ai_group_add_member(ai_group *g, Character *c) { ai_group_add_member(g, c); }
void rs_ls_common_cb_ai_group_remove_member(Character *c) { ai_group_remove_member(c); }
void rs_ls_common_cb_place_at_party_start(Character *c, int slot) { c->place_at_party_start(slot); }
#endif
void rs_ls_common_cb_camera_reset_to_player(int a) { camera_reset_to_player(a); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_character_is_serpent_part(Character *c) { return character_is_serpent_part(c) ? true : false; }
void rs_ls_common_cb_matrix_set_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
void rs_ls_common_cb_matrix_extract_angles(matrix *m, float *p, float *b, float *h) { m->extract_angles(p, b, h); }
void rs_ls_common_cb_matrix_set_from_forward_up(matrix *m, const vector3 *f, const vector3 *u) { m->set_from_forward_up(*f, *u); }
#endif
// The animation reset of level_script_restart, the synch actions and script_entry_jump_to_sequence.
void rs_ls_common_cb_anim_reset(Character *c)
{
    character_instance *inst = c->instance;
    inst->clear_action_anims();
    inst->clear_state_anims();
    c->update_locomotion_anim();
    inst->process(0.0f, false, 0);
}
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_scale_stats_to_level(Character *c) { c->scale_stats_to_level(); }
void rs_ls_common_cb_add_xp(Character *c, int xp, bool a, bool b) { c->add_xp(xp, a, b); }
void rs_ls_common_cb_set_armour_alt_texture(Character *c, bool on, bool b) { c->set_armour_alt_texture(on, b); }
void rs_ls_common_cb_set_flag_2_4(Character *c, int v) { c->set_flag_2_4(v); }
void rs_ls_common_cb_clear_flag_2_4(Character *c) { c->clear_flag_2_4(); }
#endif
void rs_ls_common_cb_set_ai_active(Character *c, bool on) { c->set_ai_active(on); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_monster_drop_loot(Character *c) { c->monster_drop_loot(); }
bool rs_ls_common_cb_has_status(Character *c, int s) { return c->has_status(s) ? true : false; }
float rs_ls_common_cb_status_value(Character *c, int s) { return c->status_value(s); }
float rs_ls_common_cb_size_height(Character *c) { return c->size_height(); }
#endif
void rs_ls_common_cb_walk_to_point(Character *c, const vector3 *pos, int prio) { c->walk_to_point(*pos, prio); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_set_state_weight(Character *c, int anim, float w) { c->instance->set_state_weight(anim, w); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_play_move(Character *c, move_info *m, float speed, bool a, bool b, bool hold)
{
    c->play_move((int)(intptr_t)m, speed, a, b, hold);
}
void rs_ls_common_cb_find_ground(Character *c) { c->find_ground(); }
void rs_ls_common_cb_kill(Character *c, int id) { c->kill(id); }
void rs_ls_common_cb_resurrect(Character *c) { c->resurrect(); }
void rs_ls_common_cb_set_team(Character *c, int team) { c->set_team(team); }
void rs_ls_common_cb_set_name(Character *c, const char *name) { c->set_name(name); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float rs_ls_common_cb_get_anim_time_left(Character *c, int anim) { return c->instance->get_anim_time_left(anim); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
Character *rs_ls_common_cb_living_entity_create(int type, int ci, const vector3 *pos, const matrix *m, bool a, int layer,
                                                int level, int b, bool d)
{
    return living_entity_create(type, ci, pos, m, a, layer, level, b, d);
}
#endif
int rs_ls_common_cb_species_is_boss(int s) { return species_is_boss(s); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_species_is_hero(int s) { return species_is_hero(s); }
int rs_ls_common_cb_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
move_info *rs_ls_common_cb_charinfo_find_move(char_info *info, int a, int n, bool b) { return charinfo_find_move(info, a, n, b); }
move_info *rs_ls_common_cb_charinfo_find_move_any(char_info *info, int id, bool b) { return charinfo_find_move_any(info, id, b); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_charinfo_load_script_anim(char_info *info, const char *text, int path)
{
    return charinfo_load_script_anim(info, text, path);
}
#endif
int rs_ls_common_cb_cutscene_path_id() { return cutscene_path_id; }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_boss_set_ride_anims(Character *c) { boss_set_ride_anims(c); }
void rs_ls_common_cb_boss_set_foot_anims(Character *c) { boss_set_foot_anims(c); }
void rs_ls_common_cb_boss_script_hook_stub(Character *c) { boss_script_hook_stub(c); }
void rs_ls_common_cb_boss_dismount_dispatch(Character *c) { boss_dismount_dispatch(c); }
#endif
// Items and the party.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_item_type_find(const char *name) { return item_type_find(name); }
item_info *rs_ls_common_cb_item_create_by_name(const char *name) { return item_create_by_name(name); }
item_info *rs_ls_common_cb_item_create(int type) { return item_create(type); }
item_info *rs_ls_common_cb_item_create_weapon(int type) { return item_create_weapon(type); }
void rs_ls_common_cb_item_free(item_info *it) { item_free(it); }
bool rs_ls_common_cb_item_is_identified(item_info *it) { return item_is_identified(it) ? true : false; }
bool rs_ls_common_cb_character_has_equipped_type(Character *c, ItemType *t) { return character_has_equipped_type(c, t) ? true : false; }
void rs_ls_common_cb_character_equip_item(item_info **o1, item_info **o2, Character *c, int slot, item_info *it)
{
    character_equip_item(o1, o2, c, slot, it);
}
#endif
item_info *rs_ls_common_cb_character_unequip_slot(Character *c, int slot, int a) { return character_unequip_slot(c, slot, a); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_party_inventory_find_type(ItemType *t) { return party_inventory_find_type(t); }
#endif
void rs_ls_common_cb_party_inventory_remove(int slot, int a, int b) { party_inventory_remove(slot, a, b); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_party_inventory_add_item(item_info *it, int a, int b) { party_inventory_add_item(it, a, b); }
void rs_ls_common_cb_party_inventory_add_by_name(const char *name, int count, int a, int b) { party_inventory_add_by_name(name, count, a, b); }
const char *rs_ls_common_cb_localize_item_name(const char *name) { return localize_item_name(name); }
void rs_ls_common_cb_hud_show_message(const char *text) { hud_show_message((char *)text); }
int rs_ls_common_cb_xp_for_level(int level) { return xp_for_level(level); }
void rs_ls_common_cb_shop_inventory_sort(shop_item *items, int n) { shop_inventory_sort(items, n); }
void rs_ls_common_cb_containers_free_all() { containers_free_all(); }
void rs_ls_common_cb_containers_reset() { containers_reset(); }
container *rs_ls_common_cb_level_item_spawn(item_info *it, const vector3 *pos, const matrix *m, int count, int index, int layer)
{
    return level_item_spawn(it, pos, m, count, index, layer);
}
#endif
// The level and its scripts.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
char rs_ls_common_cb_level_script_use(const char *name) { return level_script_use(name); }
int rs_ls_common_cb_level_script_find(const char *name) { return level_script_find(name); }
int rs_ls_common_cb_level_script_find_index(int level, const char *name) { return level_script_find_index(level, name); }
int rs_ls_common_cb_level_table_find_id(int level) { return level_table_find_id(level); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_level_script_parse_table() { return level_script_parse_table(); }
void rs_ls_common_cb_level_items_parse_table() { level_items_parse_table(); }
void rs_ls_common_cb_level_parse_table() { level_parse_table(); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
s3d_named_path *rs_ls_common_cb_level_trigger_record_find(const char *name) { return level_trigger_record_find(name); }
bool rs_ls_common_cb_level_marker_find(const char *name, vector3 *pos, matrix *m) { return level_marker_find(name, pos, m) == true; }
#endif
bool rs_ls_common_cb_mp_is_host() { return MP_IS_HOST() ? true : false; }
void rs_ls_common_cb_mp_change_level(int entry) { mp_change_level(entry); }
void rs_ls_common_cb_mp_set_netgame_level(int level) { mp_netgame_level = level; }
int rs_ls_common_cb_mp_game_difficulty() { return mp_game_difficulty; }
int rs_ls_common_cb_mp_netgame_host_level() { return mp_netgame_host_level; }
float rs_ls_common_cb_mp_netgame_level_scale() { return mp_netgame_level_scale; }
int rs_ls_common_cb_mp_netgame_level() { return mp_netgame_level; }
// level_script_init's multiplayer boss levels: 0 Titus, 1 Pyrul, 2 Machival.
void rs_ls_common_cb_boss_combat_enable(int which)
{
    if (which == 0)
        titus_combat_enabled = true;
    else if (which == 1)
        pyrul_combat_enabled = true;
    else
        machival_combat_enabled = true;
}
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_gameseq_set_state(int s) { gameseq_set_state(s); }
void rs_ls_common_cb_music_play(int m, bool a) { music_play(m, a); }
void rs_ls_common_cb_music_stop(int ms) { music_stop(ms); }
const char *rs_ls_common_cb_cutscene_script_table() { return cutscene_script_table(); }
void rs_ls_common_cb_cutscene_play(const char *name) { cutscene_play(name); }
#endif
void *rs_ls_common_cb_cutscene_data() { return (void *)cutscene_data; }
const char *rs_ls_common_cb_cutscene_data_name(void *d) { return ((cutscene_entry *)d)->name; }
int rs_ls_common_cb_cutscene_cur_sequence() { return cutscene_cur_sequence; }
// The public C++ symbol, so the frame hook compares equal to it (modern/repro.cpp's script_hook_code).
void (*rs_ls_common_cb_script_cutscene_done_ptr())() { return script_cutscene_done; }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_sound_emitter_update_position(int e, const vector3 *pos, const vector3 *vel, float f)
{
    sound_emitter_update_position(e, pos, vel, f);
}
int rs_ls_common_cb_sound_create_emitter(int sound, int a, int delay) { return sound_create_emitter(sound, a, delay); }
#endif
void rs_ls_common_cb_sound_emitter_delete(int e, int a) { sound_emitter_delete(e, a); }
int rs_ls_common_cb_snd_get_handle(const char *sound, float p1, float p2, float p3) { return snd_get_handle(sound, p1, p2, p3, 0, false); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_fx_stop(int h) { fx_stop(h); }
void rs_ls_common_cb_fx_level_restart() { fx_level_restart(); }
void rs_ls_common_cb_fx_disable_by_effect_name(const char *name) { fx_disable_by_effect_name(name); }
#endif
void rs_ls_common_cb_fx_attach_to_character(const char *name, int h) { fx_attach_to_character(name, h, -1, -1, 0, 0); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
float rs_ls_common_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_conversation_is_idle() { return conversation_active.is_idle(); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_conversation_begin(const char *name, Character *c) { conversation_begin(name, c); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_set_topic_available(const char *speaker, const char *topic, bool on)
{
    conversation_db.set_topic_available(speaker, topic, on);
}
void rs_ls_common_cb_savegame_two_stage_set(bool a, bool b, lobj *l) { savegame_state.two_stage_set(a, b, l); }
void rs_ls_common_cb_savegame_two_stage_get(bool *open, bool *locked, lobj *l) { savegame_state.two_stage_get(open, locked, l); }
#endif
bool rs_ls_common_cb_savegame_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name) ? true : false; }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_ls_common_cb_savegame_get_visit_count(int level) { return savegame_state.get_visit_count(level); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_quat_to_matrix_b(quaternion *q, matrix *m) { q->to_matrix_b(m); }
#endif
int rs_ls_common_cb_num_doors() { return num_doors; }
door_info *rs_ls_common_cb_doors() { return doors; }
lobj *rs_ls_common_cb_lobjs() { return lobjs; }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
lobj *rs_ls_common_cb_lobj_from_index(int i) { return lobj_from_index(i); }
int rs_ls_common_cb_lobj_pick_layer(lobj *l, const vector3 *pos, int r) { return l->pick_layer(pos, r); }
void rs_ls_common_cb_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
void rs_ls_common_cb_avoid_spline_free(int s) { avoid_spline_free(s); }
int rs_ls_common_cb_avoid_spline_create(avoid_spline_def *def) { return avoid_spline_create(def); }
void rs_ls_common_cb_ai_path_free(ai_path *p) { ai_path_free(p); }
ai_path *rs_ls_common_cb_ai_path_find(const vector3 *from, int layer, vector3 *to, int to_layer, int size, float f)
{
    return ai_path_find(from, layer, to, to_layer, size, f);
}
bool rs_ls_common_cb_segments_intersect_xz(const vector3 *a, const vector3 *b, const vector3 *c, const vector3 *d)
{
    return segments_intersect_xz(a, b, c, d) == true;
}
float rs_ls_common_cb_distance_squared(const vector3 *a, const vector3 *b) { return distance_squared(a, b); }
float rs_ls_common_cb_distance(const vector3 *a, const vector3 *b) { return distance(a, b); }
void rs_ls_common_cb_vector3_normalize(vector3 *v) { v->normalize(); }
void rs_ls_common_cb_vector3_normalize_safe(vector3 *v) { v->normalize_safe(); }
void rs_ls_common_cb_vector2_from_xz(vector2 *out, const vector3 *v) { out->from_xz(v); }
bool rs_ls_common_cb_seg2d_point_left_of(const vector2 *p, const pf_edge *s, int flags) { return seg2d_point_left_of(p, s, flags); }
#endif
int rs_ls_common_cb_pf_trace_edge_crossings(const vector3 *pos, int layer, const vector3 *dest)
{
    return pf_trace_edge_crossings(pos, layer, *dest);
}
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_pf_first_edge_crossing(const seg2d *seg, int layer, vector2 *hit, int *hit_layer)
{
    return pf_first_edge_crossing(seg, layer, hit, hit_layer);
}
#endif
// The TextFile parser the caller passes.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
bool rs_ls_common_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool rs_ls_common_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
void rs_ls_common_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
#endif
void rs_ls_common_cb_tf_parse_string(TextFile *tf, char *buf, int n) { tf->ParseString(buf, n, '"', '"'); }
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
float rs_ls_common_cb_tf_parse_float(TextFile *tf) { return tf->ParseFloat(); }
int rs_ls_common_cb_tf_parse_int(TextFile *tf) { return tf->ParseInt(); }
bool rs_ls_common_cb_tf_read_line(TextFile *tf, char *buf, int n) { return tf->ReadLine(buf, n); }
int rs_ls_common_cb_tf_parse_type_string(TextFile *tf, const char **names, int n) { return tf->ParseTypeString(names, n); }
void rs_ls_common_cb_tf_parse_vector(TextFile *tf, vector3 *v) { tf->ParseVector(v); }
void rs_ls_common_cb_tf_parse_matrix(TextFile *tf, matrix *m) { tf->ParseMatrix(m); }
bool rs_ls_common_cb_tf_skip_to(TextFile *tf, const char *a, const char *b) { return tf->SkipTo(a, b); }
void rs_ls_common_cb_localize_remap_charset(char *text, int a) { localize_remap_charset(text, a); }
#endif
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *rs_ls_common_cb_level_stringpool_add(const char *text) { return level_script_stringpool.Add(text); }
const char *rs_ls_common_cb_cutscene_stringpool_add(const char *text) { return cutscene_script_stringpool.Add(text); }
#endif
// GameTimer methods on a record's timer.
#ifndef RUST_LS_COMMON_RETIRED   // tools/glue-collapse.mjs: retired, the Rust calls the target's Rust directly
void rs_ls_common_cb_timer_invalidate(GameTimer *t) { t->invalidate(); }
void rs_ls_common_cb_timer_set_timeout(GameTimer *t, int ms) { t->SetTimeout(ms); }
bool rs_ls_common_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
bool rs_ls_common_cb_timer_valid(GameTimer *t) { return t->valid() == true; }
#endif
bool rs_ls_common_cb_settle_uninit() { return true; }
}

// ---- The report --------------------------------------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "ls_common", F_COUNT, fn_names, rs_ls_common_counters, fn_checked);
static const char *const ev_names[RS_LS_COMMON_SLOTS - RS_LS_COMMON_COUNT] = {
    "player_starts[4] read", "lc_entries past 50", "lc hash name past 0x44", "saved equipment past 16",
    "item_types[-1]", "actions[-1]", "+No create trigger settled", "progression empty", "table past its size", "spawn navpoint missing (settled)",
};
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LS_COMMON_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_events(const char *when)
{
    char buf[512];
    int n = 0;
    buf[0] = 0;
    for (int i = 0; i < RS_LS_COMMON_SLOTS - RS_LS_COMMON_COUNT; i++)
        if (rs_ls_common_counters[RS_LS_COMMON_COUNT + i])
            rg_append(buf, sizeof(buf), &n, " %s %llu;", ev_names[i], rs_ls_common_counters[RS_LS_COMMON_COUNT + i]);
    if (n)
        exp_log("rust ls_common: events (%s):%s", when, buf);
}
static void report_at_exit()
{
    rg_report(&M, &fmt, check, "at exit", NULL);
    report_events("at exit");
}
void rust_ls_common_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust ls_common: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2) {
        rg_report(&M, &fmt, check, "5 s", NULL);
        report_events("5 s");
    }
}
void rust_ls_common_level_loaded() {}

// ---- The public names -----------------------------------------------------------------------------------------------
#ifndef RUST_LS_COMMON_CHECK
void cmd_dont_load_fx() { rs_ls_common_cmd_dont_load_fx(); }
void cmd_do_frame_callback() { rs_ls_common_cmd_do_frame_callback(); }
void cmd_eax_save_props() { rs_ls_common_cmd_eax_save_props(); }
void level_check_triggers() { rs_ls_common_level_check_triggers(); }
int level_trigger_point_left_of_line(s3d_named_path *path, const vector3 *prev, const vector3 *cur) { return rs_ls_common_level_trigger_point_left_of_line(path, prev, cur); }
void level_find_player_starts() { rs_ls_common_level_find_player_starts(); }
void script_place_party_at_starts() { rs_ls_common_script_place_party_at_starts(); }
void level_script_restart() { rs_ls_common_level_script_restart(); }
void level_script_reload() { rs_ls_common_level_script_reload(); }
void level_script_reparse() { rs_ls_common_level_script_reparse(); }
void level_parse_ambient(TextFile *tf) { rs_ls_common_level_parse_ambient(tf); }
void level_parse_trigger(TextFile *tf) { rs_ls_common_level_parse_trigger(tf); }
void level_parse_shopkeeper(TextFile *tf) { rs_ls_common_level_parse_shopkeeper(tf); }
void level_script_init(bool scale_levels) { rs_ls_common_level_script_init(scale_levels); }
void level_script_frame() { rs_ls_common_level_script_frame(); }
void level_ambient_sounds_frame() { rs_ls_common_level_ambient_sounds_frame(); }
void level_script_entries_frame() { rs_ls_common_level_script_entries_frame(); }
bool script_character_has_pending_goal(Character *c) { return rs_ls_common_script_character_has_pending_goal(c); }
void level_script_leave() { rs_ls_common_level_script_leave(); }
void level_apply_pending_change() { rs_ls_common_level_apply_pending_change(); }
void script_cutscene_done() { rs_ls_common_script_cutscene_done(); }
void cmd_No_cutscenes() { rs_ls_common_cmd_No_cutscenes(); }
void script_play_cutscene(const char *name, void (*done)()) { rs_ls_common_script_play_cutscene(name, done); }
void level_trigger_set_exit(const char *name, const char *script) { rs_ls_common_level_trigger_set_exit(name, script); }
void level_trigger_set_script_use(const char *name, const char *script) { rs_ls_common_level_trigger_set_script_use(name, script); }
void level_trigger_set_exit_by_refname(const char *ref_name) { rs_ls_common_level_trigger_set_exit_by_refname(ref_name); }
void level_trigger_set_script_use_by_refname(const char *ref_name) { rs_ls_common_level_trigger_set_script_use_by_refname(ref_name); }
void level_trigger_trip(obj *o, int *out_id, int *out_index) { rs_ls_common_level_trigger_trip(o, out_id, out_index); }
void level_ambient_add(int sound, const vector3 *pos, int delay_ms) { rs_ls_common_level_ambient_add(sound, pos, delay_ms); }
void level_ambient_remove(int index) { rs_ls_common_level_ambient_remove(index); }
int level_ambient_find_at(const vector3 *pos) { return rs_ls_common_level_ambient_find_at(pos); }
void lc_entry_add(lobj *object) { rs_ls_common_lc_entry_add(object); }
void lc_entry_clear(lobj *object) { rs_ls_common_lc_entry_clear(object); }
bool lc_entry_exists(lobj *object) { return rs_ls_common_lc_entry_exists(object); }
void lc_entry_mark_used(int index) { rs_ls_common_lc_entry_mark_used(index); }
int lc_find_by_name(const char *name) { return rs_ls_common_lc_find_by_name(name); }
int lc_find_by_hash(unsigned int hash) { return rs_ls_common_lc_find_by_hash(hash); }
void script_object_resume(script_object *so) { rs_ls_common_script_object_resume(so); }
int script_object_find(const char *name) { return rs_ls_common_script_object_find(name); }
Character * script_object_find_character(const char *name) { return rs_ls_common_script_object_find_character(name); }
void script_object_say(int index, const char *text, float time) { rs_ls_common_script_object_say(index, text, time); }
void script_party_member_say(const char *name, const char *text, float time) { rs_ls_common_script_party_member_say(name, text, time); }
void script_party_remove_item(const char *name) { rs_ls_common_script_party_remove_item(name); }
void script_eleh_strip_party_gear(bool strip) { rs_ls_common_script_eleh_strip_party_gear(strip); }
void script_object_set_disabled(int index, bool disabled) { rs_ls_common_script_object_set_disabled(index, disabled); }
void script_npc_set_disabled(const char *name, bool disabled) { rs_ls_common_script_npc_set_disabled(name, disabled); }
bool script_object_is_type5(int obj) { return rs_ls_common_script_object_is_type5(obj); }
void script_object_receive_go(int index) { rs_ls_common_script_object_receive_go(index); }
void script_npc_send_go(const char *name) { rs_ls_common_script_npc_send_go(name); }
void script_object_goto_label(int index, int label) { rs_ls_common_script_object_goto_label(index, label); }
void script_npc_goto_label(const char *name, int label) { rs_ls_common_script_npc_goto_label(name, label); }
bool script_check_navpoint(int index, const char *navpoint, float dist) { return rs_ls_common_script_check_navpoint(index, navpoint, dist); }
bool script_object_near_player(int index, float dist) { return rs_ls_common_script_object_near_player(index, dist); }
bool script_player_near_navpoint(const char *navpoint, float dist) { return rs_ls_common_script_player_near_navpoint(navpoint, dist); }
bool script_npc_near_player(const char *name, float dist) { return rs_ls_common_script_npc_near_player(name, dist); }
bool script_object_is_dead(int index) { return rs_ls_common_script_object_is_dead(index); }
void script_object_drop_loot(int index) { rs_ls_common_script_object_drop_loot(index); }
bool script_npc_is_dead(const char *name) { return rs_ls_common_script_npc_is_dead(name); }
void script_npc_drop_loot(const char *name) { rs_ls_common_script_npc_drop_loot(name); }
void script_object_talk(int index) { rs_ls_common_script_object_talk(index); }
void script_npc_talk(const char *name) { rs_ls_common_script_npc_talk(name); }
bool script_guard_sees_player(Character *guard, float cone) { return rs_ls_common_script_guard_sees_player(guard, cone); }
shopkeeper * level_shopkeeper_find(const char *name) { return rs_ls_common_level_shopkeeper_find(name); }
int party_count_item_by_name(const char *name) { return rs_ls_common_party_count_item_by_name(name); }
bool script_player_has_equipped(const char *item) { return rs_ls_common_script_player_has_equipped(item); }
void script_party_acquire_item(const char *name, int count) { rs_ls_common_script_party_acquire_item(name, count); }
void script_party_gain_xp(int xp) { rs_ls_common_script_party_gain_xp(xp); }
void script_topic_toggle_by_item(const char *item, const char *speaker, const char *topic) { rs_ls_common_script_topic_toggle_by_item(item, speaker, topic); }
void script_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic) { rs_ls_common_script_topic_toggle_by_item_inv(item, speaker, topic); }
void party_set_level(int level) { rs_ls_common_party_set_level(level); }
int script_avoid_spline_find_free() { return rs_ls_common_script_avoid_spline_find_free(); }
void script_avoid_splines_reset() { rs_ls_common_script_avoid_splines_reset(); }
bool script_avoid_spline_in_use(int key) { return rs_ls_common_script_avoid_spline_in_use(key); }
void script_alloc_avoid_spline(int handle, int target) { rs_ls_common_script_alloc_avoid_spline(handle, target); }
void script_free_avoid_spline(int handle) { rs_ls_common_script_free_avoid_spline(handle); }
void str_copy_append_32(char *out, const char *base, const char *suffix) { rs_ls_common_str_copy_append_32(out, base, suffix); }
bool filename_has_cscript_suffix(const char *name) { return rs_ls_common_filename_has_cscript_suffix(name); }
int script_object_spawn_at_navpoint(int char_info, int type, navpoint *np, int level) { return rs_ls_common_script_object_spawn_at_navpoint(char_info, type, np, level); }
void script_parse_navpoint(navpoint *np, TextFile *tf) { rs_ls_common_script_parse_navpoint(np, tf); }
void script_parse_navpoints(TextFile *tf) { rs_ls_common_script_parse_navpoints(tf); }
void script_parse_objects(TextFile *tf, bool level) { rs_ls_common_script_parse_objects(tf, level); }
void script_object_copy_from_template(Character *tmpl, Character *c) { rs_ls_common_script_object_copy_from_template(tmpl, c); }
navpoint * navpoint_find(const char *name) { return rs_ls_common_navpoint_find(name); }
bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient) { return rs_ls_common_navpoint_get_position(name, pos, orient); }
bool script_action_walk_to(Character *c, script_object *so) { return rs_ls_common_script_action_walk_to(c, so); }
bool script_action_wait_at(Character *c, script_object *so) { return rs_ls_common_script_action_wait_at(c, so); }
bool script_action_do_state(Character *c, script_action *a) { return rs_ls_common_script_action_do_state(c, a); }
bool script_action_play_action(Character *c, script_action *a, bool hold) { return rs_ls_common_script_action_play_action(c, a, hold); }
bool script_action_die(Character *c, script_action *a) { return rs_ls_common_script_action_die(c, a); }
bool script_action_goto(Character *c, script_action *a, script_object *so) { return rs_ls_common_script_action_goto(c, a, so); }
bool script_action_wander(Character *c, script_action *a, bool walk) { return rs_ls_common_script_action_wander(c, a, walk); }
bool script_action_follow(script_object *so, Character *c, const char *leader, int seconds) { return rs_ls_common_script_action_follow(so, c, leader, seconds); }
bool script_action_combat_mode(script_action *a, script_object *so, Character *c) { return rs_ls_common_script_action_combat_mode(a, so, c); }
bool script_action_replace_weapon(script_action *a, Character *c) { return rs_ls_common_script_action_replace_weapon(a, c); }
bool script_action_replace_armor(script_action *a, Character *c) { return rs_ls_common_script_action_replace_armor(a, c); }
void script_entry_start(script_object *so, Character *c) { rs_ls_common_script_entry_start(so, c); }
void script_entry_advance(script_object *so, Character *c) { rs_ls_common_script_entry_advance(so, c); }
bool script_entry_check_done(script_object *so, Character *c) { return rs_ls_common_script_entry_check_done(so, c); }
bool script_object_near_player_dist(Character *c, float dist) { return rs_ls_common_script_object_near_player_dist(c, dist); }
bool script_navpoint_near_player_dist(navpoint *np, float dist) { return rs_ls_common_script_navpoint_near_player_dist(np, dist); }
bool script_check_visit_count(int count) { return rs_ls_common_script_check_visit_count(count); }
void script_entry_jump_to_sequence(script_object *so, Character *c) { rs_ls_common_script_entry_jump_to_sequence(so, c); }
int script_build_avoid_spline(Character *c, Character *target) { return rs_ls_common_script_build_avoid_spline(c, target); }
#else
static rg_snapshot snap;
// str_copy_append_32 writes min(strlen(base), 32 - strlen(suffix)) bytes and the suffix with its NUL.
static size_t str_copy_extent(const char *base, const char *suffix)
{
    size_t n = strlen(base), room = 32 - strlen(suffix);
    if (room < n)
        n = room;
    return n + strlen(suffix) + 1;
}

void cmd_dont_load_fx() { RG_TRACE_ONLY(&M, F_CMD_DONT_LOAD_FX, cpp_cmd_dont_load_fx()); }

void cmd_do_frame_callback() { RG_TRACE_ONLY(&M, F_CMD_DO_FRAME_CALLBACK, cpp_cmd_do_frame_callback()); }

void cmd_eax_save_props() { RG_TRACE_ONLY(&M, F_CMD_EAX_SAVE_PROPS, cpp_cmd_eax_save_props()); }

void level_check_triggers() { RG_TRACE_ONLY(&M, F_LEVEL_CHECK_TRIGGERS, cpp_level_check_triggers()); }

int level_trigger_point_left_of_line(s3d_named_path *path, const vector3 *prev, const vector3 *cur)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_POINT_LEFT_OF_LINE, cpp_level_trigger_point_left_of_line(path, prev, cur));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_POINT_LEFT_OF_LINE);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_level_trigger_point_left_of_line(path, prev, cur);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_POINT_LEFT_OF_LINE]++;
    int v = cpp_level_trigger_point_left_of_line(path, prev, cur);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void level_find_player_starts()
{
    RG_NESTED(&M, F_LEVEL_FIND_PLAYER_STARTS, cpp_level_find_player_starts());
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_FIND_PLAYER_STARTS);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_info);
    rg_snap_save(&snap);
    rs_ls_common_level_find_player_starts();
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_FIND_PLAYER_STARTS]++;
    cpp_level_find_player_starts();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void script_place_party_at_starts() { RG_TRACE_ONLY(&M, F_SCRIPT_PLACE_PARTY_AT_STARTS, cpp_script_place_party_at_starts()); }

void level_script_restart() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_RESTART, cpp_level_script_restart()); }

void level_script_reload() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_RELOAD, cpp_level_script_reload()); }

void level_script_reparse() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_REPARSE, cpp_level_script_reparse()); }

void level_parse_ambient(TextFile *tf) { RG_TRACE_ONLY(&M, F_LEVEL_PARSE_AMBIENT, cpp_level_parse_ambient(tf)); }

void level_parse_trigger(TextFile *tf) { RG_TRACE_ONLY(&M, F_LEVEL_PARSE_TRIGGER, cpp_level_parse_trigger(tf)); }

void level_parse_shopkeeper(TextFile *tf) { RG_TRACE_ONLY(&M, F_LEVEL_PARSE_SHOPKEEPER, cpp_level_parse_shopkeeper(tf)); }

void level_script_init(bool scale_levels) { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_INIT, cpp_level_script_init(scale_levels)); }

void level_script_frame() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_FRAME, cpp_level_script_frame()); }

void level_ambient_sounds_frame() { RG_TRACE_ONLY(&M, F_LEVEL_AMBIENT_SOUNDS_FRAME, cpp_level_ambient_sounds_frame()); }

void level_script_entries_frame() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_ENTRIES_FRAME, cpp_level_script_entries_frame()); }

bool script_character_has_pending_goal(Character *c)
{
    RG_NESTED(&M, F_SCRIPT_CHARACTER_HAS_PENDING_GOAL, cpp_script_character_has_pending_goal(c));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_CHARACTER_HAS_PENDING_GOAL);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_character_has_pending_goal(c);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_CHARACTER_HAS_PENDING_GOAL]++;
    bool v = cpp_script_character_has_pending_goal(c);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void level_script_leave() { RG_TRACE_ONLY(&M, F_LEVEL_SCRIPT_LEAVE, cpp_level_script_leave()); }

void level_apply_pending_change() { RG_TRACE_ONLY(&M, F_LEVEL_APPLY_PENDING_CHANGE, cpp_level_apply_pending_change()); }

void script_cutscene_done() { RG_TRACE_ONLY(&M, F_SCRIPT_CUTSCENE_DONE, cpp_script_cutscene_done()); }

void cmd_No_cutscenes() { RG_TRACE_ONLY(&M, F_CMD_NO_CUTSCENES, cpp_cmd_No_cutscenes()); }

void script_play_cutscene(const char *name, void (*done)()) { RG_TRACE_ONLY(&M, F_SCRIPT_PLAY_CUTSCENE, cpp_script_play_cutscene(name, done)); }

void level_trigger_set_exit(const char *name, const char *script)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_SET_EXIT, cpp_level_trigger_set_exit(name, script));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_SET_EXIT);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_triggers); RG_SNAP_VAR(&snap, level_trigger_count);
    rg_snap_save(&snap);
    rs_ls_common_level_trigger_set_exit(name, script);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_SET_EXIT]++;
    cpp_level_trigger_set_exit(name, script);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void level_trigger_set_script_use(const char *name, const char *script)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_SET_SCRIPT_USE, cpp_level_trigger_set_script_use(name, script));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_SET_SCRIPT_USE);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_triggers); RG_SNAP_VAR(&snap, level_trigger_count);
    rg_snap_save(&snap);
    rs_ls_common_level_trigger_set_script_use(name, script);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_SET_SCRIPT_USE]++;
    cpp_level_trigger_set_script_use(name, script);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void level_trigger_set_exit_by_refname(const char *ref_name)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME, cpp_level_trigger_set_exit_by_refname(ref_name));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_triggers); RG_SNAP_VAR(&snap, level_trigger_count);
    rg_snap_save(&snap);
    rs_ls_common_level_trigger_set_exit_by_refname(ref_name);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_SET_EXIT_BY_REFNAME]++;
    cpp_level_trigger_set_exit_by_refname(ref_name);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void level_trigger_set_script_use_by_refname(const char *ref_name)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME, cpp_level_trigger_set_script_use_by_refname(ref_name));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_triggers); RG_SNAP_VAR(&snap, level_trigger_count);
    rg_snap_save(&snap);
    rs_ls_common_level_trigger_set_script_use_by_refname(ref_name);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_SET_SCRIPT_USE_BY_REFNAME]++;
    cpp_level_trigger_set_script_use_by_refname(ref_name);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void level_trigger_trip(obj *o, int *out_id, int *out_index)
{
    RG_NESTED(&M, F_LEVEL_TRIGGER_TRIP, cpp_level_trigger_trip(o, out_id, out_index));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_TRIGGER_TRIP);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, level_triggers); RG_SNAP_VAR(&snap, level_trigger_count); rg_snap_add(&snap, "string_buffer", string_buffer, 256); rg_snap_add(&snap, "out_id", out_id, sizeof(int)); rg_snap_add(&snap, "out_index", out_index, sizeof(int));
    rg_snap_save(&snap);
    rs_ls_common_level_trigger_trip(o, out_id, out_index);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_TRIGGER_TRIP]++;
    cpp_level_trigger_trip(o, out_id, out_index);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void level_ambient_add(int sound, const vector3 *pos, int delay_ms) { RG_TRACE_ONLY(&M, F_LEVEL_AMBIENT_ADD, cpp_level_ambient_add(sound, pos, delay_ms)); }

void level_ambient_remove(int index) { RG_TRACE_ONLY(&M, F_LEVEL_AMBIENT_REMOVE, cpp_level_ambient_remove(index)); }

int level_ambient_find_at(const vector3 *pos)
{
    RG_NESTED(&M, F_LEVEL_AMBIENT_FIND_AT, cpp_level_ambient_find_at(pos));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_AMBIENT_FIND_AT);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_level_ambient_find_at(pos);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_AMBIENT_FIND_AT]++;
    int v = cpp_level_ambient_find_at(pos);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void lc_entry_add(lobj *object)
{
    RG_NESTED(&M, F_LC_ENTRY_ADD, cpp_lc_entry_add(object));
    // An append past the 50 records writes outside the snapshot: the C++ alone (the Rust counts the event).
    if (lc_entry_count >= 50)
        RG_TRACE_ONLY(&M, F_LC_ENTRY_ADD, cpp_lc_entry_add(object));
    rg_check k;
    rg_begin(&k, &M, F_LC_ENTRY_ADD);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, lc_entries); RG_SNAP_VAR(&snap, lc_entry_count);
    rg_snap_save(&snap);
    rs_ls_common_lc_entry_add(object);
    rg_snap_mid(&snap);
    M.cpp[F_LC_ENTRY_ADD]++;
    cpp_lc_entry_add(object);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void lc_entry_clear(lobj *object)
{
    RG_NESTED(&M, F_LC_ENTRY_CLEAR, cpp_lc_entry_clear(object));
    rg_check k;
    rg_begin(&k, &M, F_LC_ENTRY_CLEAR);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, lc_entries);
    rg_snap_save(&snap);
    rs_ls_common_lc_entry_clear(object);
    rg_snap_mid(&snap);
    M.cpp[F_LC_ENTRY_CLEAR]++;
    cpp_lc_entry_clear(object);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

bool lc_entry_exists(lobj *object)
{
    RG_NESTED(&M, F_LC_ENTRY_EXISTS, cpp_lc_entry_exists(object));
    rg_check k;
    rg_begin(&k, &M, F_LC_ENTRY_EXISTS);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_lc_entry_exists(object);
    rg_snap_mid(&snap);
    M.cpp[F_LC_ENTRY_EXISTS]++;
    bool v = cpp_lc_entry_exists(object);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void lc_entry_mark_used(int index) { RG_TRACE_ONLY(&M, F_LC_ENTRY_MARK_USED, cpp_lc_entry_mark_used(index)); }

int lc_find_by_name(const char *name)
{
    RG_NESTED(&M, F_LC_FIND_BY_NAME, cpp_lc_find_by_name(name));
    rg_check k;
    rg_begin(&k, &M, F_LC_FIND_BY_NAME);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_lc_find_by_name(name);
    rg_snap_mid(&snap);
    M.cpp[F_LC_FIND_BY_NAME]++;
    int v = cpp_lc_find_by_name(name);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

int lc_find_by_hash(unsigned int hash)
{
    RG_NESTED(&M, F_LC_FIND_BY_HASH, cpp_lc_find_by_hash(hash));
    rg_check k;
    rg_begin(&k, &M, F_LC_FIND_BY_HASH);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_lc_find_by_hash(hash);
    rg_snap_mid(&snap);
    M.cpp[F_LC_FIND_BY_HASH]++;
    int v = cpp_lc_find_by_hash(hash);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_object_resume(script_object *so) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_RESUME, cpp_script_object_resume(so)); }

int script_object_find(const char *name)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_FIND, cpp_script_object_find(name));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_FIND);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_script_object_find(name);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_FIND]++;
    int v = cpp_script_object_find(name);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

Character * script_object_find_character(const char *name)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_FIND_CHARACTER, cpp_script_object_find_character(name));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_FIND_CHARACTER);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    Character * r = rs_ls_common_script_object_find_character(name);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_FIND_CHARACTER]++;
    Character * v = cpp_script_object_find_character(name);
    rg_ck_p(&k, "result", (const void *)r, (const void *)v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_object_say(int index, const char *text, float time) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_SAY, cpp_script_object_say(index, text, time)); }

void script_party_member_say(const char *name, const char *text, float time) { RG_TRACE_ONLY(&M, F_SCRIPT_PARTY_MEMBER_SAY, cpp_script_party_member_say(name, text, time)); }

void script_party_remove_item(const char *name) { RG_TRACE_ONLY(&M, F_SCRIPT_PARTY_REMOVE_ITEM, cpp_script_party_remove_item(name)); }

void script_eleh_strip_party_gear(bool strip) { RG_TRACE_ONLY(&M, F_SCRIPT_ELEH_STRIP_PARTY_GEAR, cpp_script_eleh_strip_party_gear(strip)); }

void script_object_set_disabled(int index, bool disabled) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_SET_DISABLED, cpp_script_object_set_disabled(index, disabled)); }

void script_npc_set_disabled(const char *name, bool disabled) { RG_TRACE_ONLY(&M, F_SCRIPT_NPC_SET_DISABLED, cpp_script_npc_set_disabled(name, disabled)); }

bool script_object_is_type5(int obj)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_IS_TYPE5, cpp_script_object_is_type5(obj));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_IS_TYPE5);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_object_is_type5(obj);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_IS_TYPE5]++;
    bool v = cpp_script_object_is_type5(obj);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_object_receive_go(int index) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_RECEIVE_GO, cpp_script_object_receive_go(index)); }

void script_npc_send_go(const char *name) { RG_TRACE_ONLY(&M, F_SCRIPT_NPC_SEND_GO, cpp_script_npc_send_go(name)); }

void script_object_goto_label(int index, int label) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_GOTO_LABEL, cpp_script_object_goto_label(index, label)); }

void script_npc_goto_label(const char *name, int label) { RG_TRACE_ONLY(&M, F_SCRIPT_NPC_GOTO_LABEL, cpp_script_npc_goto_label(name, label)); }

bool script_check_navpoint(int index, const char *navpoint, float dist)
{
    RG_NESTED(&M, F_SCRIPT_CHECK_NAVPOINT, cpp_script_check_navpoint(index, navpoint, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_CHECK_NAVPOINT);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_check_navpoint(index, navpoint, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_CHECK_NAVPOINT]++;
    bool v = cpp_script_check_navpoint(index, navpoint, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_object_near_player(int index, float dist)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_NEAR_PLAYER, cpp_script_object_near_player(index, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_NEAR_PLAYER);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_object_near_player(index, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_NEAR_PLAYER]++;
    bool v = cpp_script_object_near_player(index, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_player_near_navpoint(const char *navpoint, float dist)
{
    RG_NESTED(&M, F_SCRIPT_PLAYER_NEAR_NAVPOINT, cpp_script_player_near_navpoint(navpoint, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_PLAYER_NEAR_NAVPOINT);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_player_near_navpoint(navpoint, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_PLAYER_NEAR_NAVPOINT]++;
    bool v = cpp_script_player_near_navpoint(navpoint, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_npc_near_player(const char *name, float dist)
{
    RG_NESTED(&M, F_SCRIPT_NPC_NEAR_PLAYER, cpp_script_npc_near_player(name, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_NPC_NEAR_PLAYER);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_npc_near_player(name, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_NPC_NEAR_PLAYER]++;
    bool v = cpp_script_npc_near_player(name, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_object_is_dead(int index)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_IS_DEAD, cpp_script_object_is_dead(index));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_IS_DEAD);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_object_is_dead(index);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_IS_DEAD]++;
    bool v = cpp_script_object_is_dead(index);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_object_drop_loot(int index) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_DROP_LOOT, cpp_script_object_drop_loot(index)); }

bool script_npc_is_dead(const char *name)
{
    RG_NESTED(&M, F_SCRIPT_NPC_IS_DEAD, cpp_script_npc_is_dead(name));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_NPC_IS_DEAD);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_npc_is_dead(name);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_NPC_IS_DEAD]++;
    bool v = cpp_script_npc_is_dead(name);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_npc_drop_loot(const char *name) { RG_TRACE_ONLY(&M, F_SCRIPT_NPC_DROP_LOOT, cpp_script_npc_drop_loot(name)); }

void script_object_talk(int index) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_TALK, cpp_script_object_talk(index)); }

void script_npc_talk(const char *name) { RG_TRACE_ONLY(&M, F_SCRIPT_NPC_TALK, cpp_script_npc_talk(name)); }

bool script_guard_sees_player(Character *guard, float cone)
{
    RG_NESTED(&M, F_SCRIPT_GUARD_SEES_PLAYER, cpp_script_guard_sees_player(guard, cone));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_GUARD_SEES_PLAYER);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_guard_sees_player(guard, cone);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_GUARD_SEES_PLAYER]++;
    bool v = cpp_script_guard_sees_player(guard, cone);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

shopkeeper * level_shopkeeper_find(const char *name)
{
    RG_NESTED(&M, F_LEVEL_SHOPKEEPER_FIND, cpp_level_shopkeeper_find(name));
    rg_check k;
    rg_begin(&k, &M, F_LEVEL_SHOPKEEPER_FIND);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    shopkeeper * r = rs_ls_common_level_shopkeeper_find(name);
    rg_snap_mid(&snap);
    M.cpp[F_LEVEL_SHOPKEEPER_FIND]++;
    shopkeeper * v = cpp_level_shopkeeper_find(name);
    rg_ck_p(&k, "result", (const void *)r, (const void *)v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

int party_count_item_by_name(const char *name)
{
    RG_NESTED(&M, F_PARTY_COUNT_ITEM_BY_NAME, cpp_party_count_item_by_name(name));
    rg_check k;
    rg_begin(&k, &M, F_PARTY_COUNT_ITEM_BY_NAME);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_party_count_item_by_name(name);
    rg_snap_mid(&snap);
    M.cpp[F_PARTY_COUNT_ITEM_BY_NAME]++;
    int v = cpp_party_count_item_by_name(name);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_player_has_equipped(const char *item)
{
    RG_NESTED(&M, F_SCRIPT_PLAYER_HAS_EQUIPPED, cpp_script_player_has_equipped(item));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_PLAYER_HAS_EQUIPPED);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_player_has_equipped(item);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_PLAYER_HAS_EQUIPPED]++;
    bool v = cpp_script_player_has_equipped(item);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_party_acquire_item(const char *name, int count) { RG_TRACE_ONLY(&M, F_SCRIPT_PARTY_ACQUIRE_ITEM, cpp_script_party_acquire_item(name, count)); }

void script_party_gain_xp(int xp) { RG_TRACE_ONLY(&M, F_SCRIPT_PARTY_GAIN_XP, cpp_script_party_gain_xp(xp)); }

void script_topic_toggle_by_item(const char *item, const char *speaker, const char *topic) { RG_TRACE_ONLY(&M, F_SCRIPT_TOPIC_TOGGLE_BY_ITEM, cpp_script_topic_toggle_by_item(item, speaker, topic)); }

void script_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic) { RG_TRACE_ONLY(&M, F_SCRIPT_TOPIC_TOGGLE_BY_ITEM_INV, cpp_script_topic_toggle_by_item_inv(item, speaker, topic)); }

void party_set_level(int level) { RG_TRACE_ONLY(&M, F_PARTY_SET_LEVEL, cpp_party_set_level(level)); }

int script_avoid_spline_find_free()
{
    RG_NESTED(&M, F_SCRIPT_AVOID_SPLINE_FIND_FREE, cpp_script_avoid_spline_find_free());
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_AVOID_SPLINE_FIND_FREE);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    int r = rs_ls_common_script_avoid_spline_find_free();
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_AVOID_SPLINE_FIND_FREE]++;
    int v = cpp_script_avoid_spline_find_free();
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_avoid_splines_reset()
{
    RG_NESTED(&M, F_SCRIPT_AVOID_SPLINES_RESET, cpp_script_avoid_splines_reset());
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_AVOID_SPLINES_RESET);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, script_avoid_splines);
    rg_snap_save(&snap);
    rs_ls_common_script_avoid_splines_reset();
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_AVOID_SPLINES_RESET]++;
    cpp_script_avoid_splines_reset();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

bool script_avoid_spline_in_use(int key)
{
    RG_NESTED(&M, F_SCRIPT_AVOID_SPLINE_IN_USE, cpp_script_avoid_spline_in_use(key));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_AVOID_SPLINE_IN_USE);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_avoid_spline_in_use(key);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_AVOID_SPLINE_IN_USE]++;
    bool v = cpp_script_avoid_spline_in_use(key);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_alloc_avoid_spline(int handle, int target) { RG_TRACE_ONLY(&M, F_SCRIPT_ALLOC_AVOID_SPLINE, cpp_script_alloc_avoid_spline(handle, target)); }

void script_free_avoid_spline(int handle) { RG_TRACE_ONLY(&M, F_SCRIPT_FREE_AVOID_SPLINE, cpp_script_free_avoid_spline(handle)); }

void str_copy_append_32(char *out, const char *base, const char *suffix)
{
    RG_NESTED(&M, F_STR_COPY_APPEND_32, cpp_str_copy_append_32(out, base, suffix));
    rg_check k;
    rg_begin(&k, &M, F_STR_COPY_APPEND_32);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "out", out, str_copy_extent(base, suffix));
    rg_snap_save(&snap);
    rs_ls_common_str_copy_append_32(out, base, suffix);
    rg_snap_mid(&snap);
    M.cpp[F_STR_COPY_APPEND_32]++;
    cpp_str_copy_append_32(out, base, suffix);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

bool filename_has_cscript_suffix(const char *name)
{
    RG_NESTED(&M, F_FILENAME_HAS_CSCRIPT_SUFFIX, cpp_filename_has_cscript_suffix(name));
    rg_check k;
    rg_begin(&k, &M, F_FILENAME_HAS_CSCRIPT_SUFFIX);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_filename_has_cscript_suffix(name);
    rg_snap_mid(&snap);
    M.cpp[F_FILENAME_HAS_CSCRIPT_SUFFIX]++;
    bool v = cpp_filename_has_cscript_suffix(name);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

int script_object_spawn_at_navpoint(int char_info, int type, navpoint *np, int level) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_SPAWN_AT_NAVPOINT, cpp_script_object_spawn_at_navpoint(char_info, type, np, level)); }

void script_parse_navpoint(navpoint *np, TextFile *tf) { RG_TRACE_ONLY(&M, F_SCRIPT_PARSE_NAVPOINT, cpp_script_parse_navpoint(np, tf)); }

void script_parse_navpoints(TextFile *tf) { RG_TRACE_ONLY(&M, F_SCRIPT_PARSE_NAVPOINTS, cpp_script_parse_navpoints(tf)); }

void script_parse_objects(TextFile *tf, bool level) { RG_TRACE_ONLY(&M, F_SCRIPT_PARSE_OBJECTS, cpp_script_parse_objects(tf, level)); }

void script_object_copy_from_template(Character *tmpl, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_OBJECT_COPY_FROM_TEMPLATE, cpp_script_object_copy_from_template(tmpl, c)); }

navpoint * navpoint_find(const char *name)
{
    RG_NESTED(&M, F_NAVPOINT_FIND, cpp_navpoint_find(name));
    rg_check k;
    rg_begin(&k, &M, F_NAVPOINT_FIND);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    navpoint * r = rs_ls_common_navpoint_find(name);
    rg_snap_mid(&snap);
    M.cpp[F_NAVPOINT_FIND]++;
    navpoint * v = cpp_navpoint_find(name);
    rg_ck_p(&k, "result", (const void *)r, (const void *)v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool navpoint_get_position(const char *name, vector3 *pos, matrix *orient)
{
    RG_NESTED(&M, F_NAVPOINT_GET_POSITION, cpp_navpoint_get_position(name, pos, orient));
    rg_check k;
    rg_begin(&k, &M, F_NAVPOINT_GET_POSITION);
    rg_snap_clear(&snap);
    if (pos) rg_snap_add(&snap, "pos", pos, sizeof(vector3)); if (orient) rg_snap_add(&snap, "orient", orient, sizeof(matrix));
    rg_snap_save(&snap);
    bool r = rs_ls_common_navpoint_get_position(name, pos, orient);
    rg_snap_mid(&snap);
    M.cpp[F_NAVPOINT_GET_POSITION]++;
    bool v = cpp_navpoint_get_position(name, pos, orient);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_action_walk_to(Character *c, script_object *so) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_WALK_TO, cpp_script_action_walk_to(c, so)); }

bool script_action_wait_at(Character *c, script_object *so) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_WAIT_AT, cpp_script_action_wait_at(c, so)); }

bool script_action_do_state(Character *c, script_action *a) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_DO_STATE, cpp_script_action_do_state(c, a)); }

bool script_action_play_action(Character *c, script_action *a, bool hold) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_PLAY_ACTION, cpp_script_action_play_action(c, a, hold)); }

bool script_action_die(Character *c, script_action *a) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_DIE, cpp_script_action_die(c, a)); }

bool script_action_goto(Character *c, script_action *a, script_object *so) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_GOTO, cpp_script_action_goto(c, a, so)); }

bool script_action_wander(Character *c, script_action *a, bool walk) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_WANDER, cpp_script_action_wander(c, a, walk)); }

bool script_action_follow(script_object *so, Character *c, const char *leader, int seconds) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_FOLLOW, cpp_script_action_follow(so, c, leader, seconds)); }

bool script_action_combat_mode(script_action *a, script_object *so, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_COMBAT_MODE, cpp_script_action_combat_mode(a, so, c)); }

bool script_action_replace_weapon(script_action *a, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_REPLACE_WEAPON, cpp_script_action_replace_weapon(a, c)); }

bool script_action_replace_armor(script_action *a, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ACTION_REPLACE_ARMOR, cpp_script_action_replace_armor(a, c)); }

void script_entry_start(script_object *so, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ENTRY_START, cpp_script_entry_start(so, c)); }

void script_entry_advance(script_object *so, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ENTRY_ADVANCE, cpp_script_entry_advance(so, c)); }

bool script_entry_check_done(script_object *so, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ENTRY_CHECK_DONE, cpp_script_entry_check_done(so, c)); }

bool script_object_near_player_dist(Character *c, float dist)
{
    RG_NESTED(&M, F_SCRIPT_OBJECT_NEAR_PLAYER_DIST, cpp_script_object_near_player_dist(c, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_OBJECT_NEAR_PLAYER_DIST);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_object_near_player_dist(c, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_OBJECT_NEAR_PLAYER_DIST]++;
    bool v = cpp_script_object_near_player_dist(c, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_navpoint_near_player_dist(navpoint *np, float dist)
{
    RG_NESTED(&M, F_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST, cpp_script_navpoint_near_player_dist(np, dist));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_navpoint_near_player_dist(np, dist);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_NAVPOINT_NEAR_PLAYER_DIST]++;
    bool v = cpp_script_navpoint_near_player_dist(np, dist);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

bool script_check_visit_count(int count)
{
    RG_NESTED(&M, F_SCRIPT_CHECK_VISIT_COUNT, cpp_script_check_visit_count(count));
    rg_check k;
    rg_begin(&k, &M, F_SCRIPT_CHECK_VISIT_COUNT);
    rg_snap_clear(&snap);
    rg_snap_save(&snap);
    bool r = rs_ls_common_script_check_visit_count(count);
    rg_snap_mid(&snap);
    M.cpp[F_SCRIPT_CHECK_VISIT_COUNT]++;
    bool v = cpp_script_check_visit_count(count);
    rg_ck_i(&k, "result", r, v);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void script_entry_jump_to_sequence(script_object *so, Character *c) { RG_TRACE_ONLY(&M, F_SCRIPT_ENTRY_JUMP_TO_SEQUENCE, cpp_script_entry_jump_to_sequence(so, c)); }

int script_build_avoid_spline(Character *c, Character *target) { RG_TRACE_ONLY(&M, F_SCRIPT_BUILD_AVOID_SPLINE, cpp_script_build_avoid_spline(c, target)); }
#endif

#endif // RUST_LS_COMMON
