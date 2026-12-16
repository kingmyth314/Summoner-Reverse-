// engine/rust/ls_common_rust.h - the Rust port, round 6 (docs/future/rust-port.md, src/rust/notes/ls_common.md,
// 2026-12-16): the level-script machinery, part 2 (game/level_scripts_common.cpp and game/script_internal.cpp) also
// written in Rust (src/rust/pathfinding/src/ls_common.rs and ls_common/), for the 64-bit player build only. Not original
// source. Used only with RUST_LS_COMMON (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_LS_COMMON each of the 103 ported functions sits in a window of its unit that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_ls_common.cpp defines (forwarding to
// the Rust export rs_ls_common_<name>, or with RUST_LS_COMMON_CHECK running both sides for the check-mode functions).
// Left in C++ (no window): the static initialisers and their console_command / GameTimer objects, and the three table
// parsers with a TextFile / File local (level_items_parse_table, level_parse_table, level_script_parse_table: the
// destructor closes the file, an EH frame).
//
// The data stays C++'s; the Rust reaches it by its plain names and reads the records through the byte offsets asserted
// below (64-bit; src/rust/pathfinding/src/ls_common/defs.rs carries the same numbers).
#ifndef ENGINE_RUST_LS_COMMON_RUST_H
#define ENGINE_RUST_LS_COMMON_RUST_H

#include <stddef.h>
#include "vsdk/vsdk.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "summoner/player/player.h"
#include "summoner/level_info.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/conversation.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(obj, next) == 0x8 && offsetof(obj, type) == 0x18 && offsetof(obj, pos) == 0x1c
              && offsetof(obj, last_pos) == 0x28 && offsetof(obj, start_navpoint) == 0x40 && offsetof(obj, orient) == 0x48
              && offsetof(obj, handle) == 0x90 && offsetof(obj, obj_flags) == 0x94 && offsetof(item_obj, level_item) == 0xb4,
              "ls_common_rust: obj");
static_assert(offsetof(Character, name) == 0x308 && offsetof(Character, instance) == 0x328
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, base_max_hp) == 0x658 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, base_max_ap) == 0x660 && offsetof(Character, ap) == 0x662 && offsetof(Character, level) == 0x664
              && offsetof(Character, xp) == 0x668 && offsetof(Character, frametime) == 0x674 && offsetof(Character, skill) == 0x678
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, cutscene_object) == 0x744
              && offsetof(Character, script_object) == 0x748 && offsetof(Character, info) == 0x788
              && offsetof(Character, prop_tag) == 0x790 && offsetof(Character, default_prop_tag) == 0x794
              && offsetof(Character, equipment) == 0x7c8 && offsetof(Character, light_level) == 0x81c
              && offsetof(Character, anim_stand) == 0x610,
              "ls_common_rust: Character");
static_assert(offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, goals) == 0x98
              && offsetof(ai_state, group) == 0x1c8 && offsetof(ai_state, perception_timer) == 0x22c && sizeof(ai_goal) == 0x38
              && offsetof(ai_goal, flags) == 0x4 && offsetof(ai_goal, path) == 0x30,
              "ls_common_rust: ai_state");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14 && offsetof(Player, num_progression) == 0x30
              && offsetof(Player, progression) == 0x38 && offsetof(Player, skill_points) == 0x194
              && offsetof(Player, skill_cap) == 0x198 && sizeof(skill_progression) == 0xc
              && offsetof(skill_progression, skill) == 0 && offsetof(skill_progression, level) == 4,
              "ls_common_rust: Player");
static_assert(offsetof(char_info, name) == 0 && offsetof(char_info, species) == 0x20 && offsetof(char_info, max_hp) == 0x34
              && offsetof(char_info, hp) == 0x36 && offsetof(char_info, max_ap) == 0x38 && offsetof(char_info, ap) == 0x3a
              && offsetof(char_info, level) == 0x40 && offsetof(char_info, team) == 0xe0 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, skill) == 0xe8 && offsetof(char_info, fov_range) == 0x2c0
              && offsetof(char_info, detection_range) == 0x2c4 && sizeof(char_info) == 0x488 && MAX_SKILLS == 0x54,
              "ls_common_rust: char_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, name) == 0 && offsetof(ItemType, value) == 0x28
              && offsetof(ItemType, slot) == 0x2c && offsetof(item_info, type) == 8 && sizeof(party_inventory_entry) == 0x10
              && offsetof(party_inventory_entry, count) == 0 && offsetof(party_inventory_entry, item) == 8,
              "ls_common_rust: items");
static_assert(sizeof(script_action) == 0x20 && offsetof(script_action, type) == 0 && offsetof(script_action, nav) == 8
              && offsetof(script_action, text) == 0x10 && sizeof(((script_action *)0)->text) == 4
              && offsetof(script_action, arg0c) == 0x14 && offsetof(script_action, arg10) == 0x18
              && offsetof(script_action, flag14) == 0x1c,
              "ls_common_rust: script_action");
static_assert(sizeof(script_object) == 0x708 && offsetof(script_object, end_mode) == 0 && offsetof(script_object, actions) == 8
              && offsetof(script_object, path) == 0x6c8 && offsetof(script_object, timer) == 0x6d0
              && offsetof(script_object, num_actions) == 0x6d4 && offsetof(script_object, cur_action) == 0x6d8
              && offsetof(script_object, handle) == 0x6dc && offsetof(script_object, suspended) == 0x6e0
              && offsetof(script_object, hidden) == 0x6e1 && offsetof(script_object, trigger_level) == 0x6e4
              && offsetof(script_object, trigger) == 0x6e8 && NUM_SCRIPT_ACTIONS == 0x21 && NUM_LOCO_ANIMS == 18,
              "ls_common_rust: script_object");
static_assert(sizeof(navpoint) == 0x30 && offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14
              && offsetof(navpoint, layer) == 0x20 && offsetof(navpoint, ground_height) == 0x24 && offsetof(navpoint, type) == 0x28
              && offsetof(navpoint, level_item) == 0x2c,
              "ls_common_rust: navpoint");
static_assert(sizeof(level_trigger) == 0x70 && offsetof(level_trigger, script) == 0x20 && offsetof(level_trigger, ref_name) == 0x28
              && offsetof(level_trigger, id) == 0x4c && offsetof(level_trigger, type) == 0x50 && offsetof(level_trigger, index) == 0x54
              && offsetof(level_trigger, flags) == 0x58 && offsetof(level_trigger, plane) == 0x5c && offsetof(level_trigger, path) == 0x60
              && offsetof(level_trigger, radius) == 0x68 && offsetof(s3d_named_path, points) == 0x10,
              "ls_common_rust: level_trigger");
static_assert(sizeof(lc_entry) == 0x110 && offsetof(lc_entry, name) == 8 && offsetof(lc_entry, flags) == 0x108
              && offsetof(lc_entry, gold) == 0x10c && sizeof(lobj) == 0x90 && offsetof(lobj, name) == 0 && offsetof(lobj, pos) == 0x28
              && offsetof(lobj, orient) == 0x34 && sizeof(door_info) == 0x98 && offsetof(door_info, closed_pos) == 0xc
              && offsetof(door_info, closed_orient) == 0x18 && offsetof(door_info, state) == 0x54,
              "ls_common_rust: lc_entry / lobj / door_info");
static_assert(sizeof(level_ambient) == 0x10 && offsetof(level_ambient, pos) == 4 && sizeof(level_effect) == 0x28
              && offsetof(level_effect, handle) == 0x20 && offsetof(level_effect, flag) == 0x24 && sizeof(shopkeeper) == 0x28
              && offsetof(shopkeeper, num_sell) == 8 && offsetof(shopkeeper, sell) == 0x10 && offsetof(shopkeeper, num_buy) == 0x18
              && offsetof(shopkeeper, buy) == 0x20 && sizeof(shop_item) == 8 && sizeof(level_item_rec) == 0x80
              && offsetof(level_item_rec, type) == 0x40 && offsetof(level_item_rec, count) == 0x48
              && offsetof(level_item_rec, navpoint) == 0x50 && sizeof(script_avoid_spline) == 8,
              "ls_common_rust: level tables");
static_assert(sizeof(avoid_spline_def) == 0xc4 && offsetof(avoid_spline_def, p0) == 0x44 && offsetof(avoid_spline_def, p1) == 0x84
              && sizeof(cutscene_saved_item) == 0x18 && offsetof(cutscene_saved_item, item) == 8
              && offsetof(cutscene_saved_item, slot) == 0x10 && sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, min_radius) == 0x30
              && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, face) == 0x24 && sizeof(pf_edge) == 0x18 && sizeof(seg2d) == 0x10
              && sizeof(matrix) == 0x24 && offsetof(matrix, fvec) == 0x18 && sizeof(GameTimer) == 4,
              "ls_common_rust: geometry records");
static_assert(offsetof(level_info_block, player_starts) == 0x68 && offsetof(level_info_block, entry_point) == 0x88
              && offsetof(level_info_block, script_name) == 0x20 && offsetof(level_info_block, prev_filename) == 0x40
              && offsetof(level_info_block, session_time) == 0x60 && offsetof(ai_path, layer) == 0xc
              && offsetof(ai_path, flags) == 0x20 && offsetof(ai_path, next) == 0x28 && offsetof(move_info, anim) == 0x10
              && offsetof(move_info, id) == 0x1c && offsetof(conversation_save_info, level_cap) == 0x10,
              "ls_common_rust: level_info / ai_path / move_info");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order, level_scripts_common.cpp then script_internal.cpp); the Rust's
// C_* constants follow it.
#define RS_LS_COMMON_COUNT 103
// Event slots after the functions (ls_common/defs.rs C_EV_*).
#define RS_LS_COMMON_SLOTS 112

class TextFile;
// The C++ bodies (the units' definitions, renamed).
void cpp_cmd_dont_load_fx();
void cpp_cmd_do_frame_callback();
void cpp_cmd_eax_save_props();
void cpp_level_check_triggers();
int cpp_level_trigger_point_left_of_line(s3d_named_path *path, const vector3 *prev, const vector3 *cur);
void cpp_level_find_player_starts();
void cpp_script_place_party_at_starts();
void cpp_level_script_restart();
void cpp_level_script_reload();
void cpp_level_script_reparse();
void cpp_level_parse_ambient(TextFile *tf);
void cpp_level_parse_trigger(TextFile *tf);
void cpp_level_parse_shopkeeper(TextFile *tf);
void cpp_level_script_init(bool scale_levels);
void cpp_level_script_frame();
void cpp_level_ambient_sounds_frame();
void cpp_level_script_entries_frame();
bool cpp_script_character_has_pending_goal(Character *c);
void cpp_level_script_leave();
void cpp_level_apply_pending_change();
void cpp_script_cutscene_done();
void cpp_cmd_No_cutscenes();
void cpp_script_play_cutscene(const char *name, void (*done)());
void cpp_level_trigger_set_exit(const char *name, const char *script);
void cpp_level_trigger_set_script_use(const char *name, const char *script);
void cpp_level_trigger_set_exit_by_refname(const char *ref_name);
void cpp_level_trigger_set_script_use_by_refname(const char *ref_name);
void cpp_level_trigger_trip(obj *o, int *out_id, int *out_index);
void cpp_level_ambient_add(int sound, const vector3 *pos, int delay_ms);
void cpp_level_ambient_remove(int index);
int cpp_level_ambient_find_at(const vector3 *pos);
void cpp_lc_entry_add(lobj *object);
void cpp_lc_entry_clear(lobj *object);
bool cpp_lc_entry_exists(lobj *object);
void cpp_lc_entry_mark_used(int index);
int cpp_lc_find_by_name(const char *name);
int cpp_lc_find_by_hash(unsigned int hash);
void cpp_script_object_resume(script_object *so);
int cpp_script_object_find(const char *name);
Character * cpp_script_object_find_character(const char *name);
void cpp_script_object_say(int index, const char *text, float time);
void cpp_script_party_member_say(const char *name, const char *text, float time);
void cpp_script_party_remove_item(const char *name);
void cpp_script_eleh_strip_party_gear(bool strip);
void cpp_script_object_set_disabled(int index, bool disabled);
void cpp_script_npc_set_disabled(const char *name, bool disabled);
bool cpp_script_object_is_type5(int obj);
void cpp_script_object_receive_go(int index);
void cpp_script_npc_send_go(const char *name);
void cpp_script_object_goto_label(int index, int label);
void cpp_script_npc_goto_label(const char *name, int label);
bool cpp_script_check_navpoint(int index, const char *navpoint, float dist);
bool cpp_script_object_near_player(int index, float dist);
bool cpp_script_player_near_navpoint(const char *navpoint, float dist);
bool cpp_script_npc_near_player(const char *name, float dist);
bool cpp_script_object_is_dead(int index);
void cpp_script_object_drop_loot(int index);
bool cpp_script_npc_is_dead(const char *name);
void cpp_script_npc_drop_loot(const char *name);
void cpp_script_object_talk(int index);
void cpp_script_npc_talk(const char *name);
bool cpp_script_guard_sees_player(Character *guard, float cone);
shopkeeper * cpp_level_shopkeeper_find(const char *name);
int cpp_party_count_item_by_name(const char *name);
bool cpp_script_player_has_equipped(const char *item);
void cpp_script_party_acquire_item(const char *name, int count);
void cpp_script_party_gain_xp(int xp);
void cpp_script_topic_toggle_by_item(const char *item, const char *speaker, const char *topic);
void cpp_script_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic);
void cpp_party_set_level(int level);
int cpp_script_avoid_spline_find_free();
void cpp_script_avoid_splines_reset();
bool cpp_script_avoid_spline_in_use(int key);
void cpp_script_alloc_avoid_spline(int handle, int target);
void cpp_script_free_avoid_spline(int handle);
void cpp_str_copy_append_32(char *out, const char *base, const char *suffix);
bool cpp_filename_has_cscript_suffix(const char *name);
int cpp_script_object_spawn_at_navpoint(int char_info, int type, navpoint *np, int level);
void cpp_script_parse_navpoint(navpoint *np, TextFile *tf);
void cpp_script_parse_navpoints(TextFile *tf);
void cpp_script_parse_objects(TextFile *tf, bool level);
void cpp_script_object_copy_from_template(Character *tmpl, Character *c);
navpoint * cpp_navpoint_find(const char *name);
bool cpp_navpoint_get_position(const char *name, vector3 *pos, matrix *orient);
bool cpp_script_action_walk_to(Character *c, script_object *so);
bool cpp_script_action_wait_at(Character *c, script_object *so);
bool cpp_script_action_do_state(Character *c, script_action *a);
bool cpp_script_action_play_action(Character *c, script_action *a, bool hold);
bool cpp_script_action_die(Character *c, script_action *a);
bool cpp_script_action_goto(Character *c, script_action *a, script_object *so);
bool cpp_script_action_wander(Character *c, script_action *a, bool walk);
bool cpp_script_action_follow(script_object *so, Character *c, const char *leader, int seconds);
bool cpp_script_action_combat_mode(script_action *a, script_object *so, Character *c);
bool cpp_script_action_replace_weapon(script_action *a, Character *c);
bool cpp_script_action_replace_armor(script_action *a, Character *c);
void cpp_script_entry_start(script_object *so, Character *c);
void cpp_script_entry_advance(script_object *so, Character *c);
bool cpp_script_entry_check_done(script_object *so, Character *c);
bool cpp_script_object_near_player_dist(Character *c, float dist);
bool cpp_script_navpoint_near_player_dist(navpoint *np, float dist);
bool cpp_script_check_visit_count(int count);
void cpp_script_entry_jump_to_sequence(script_object *so, Character *c);
int cpp_script_build_avoid_spline(Character *c, Character *target);

extern "C" {
extern unsigned long long rs_ls_common_counters[RS_LS_COMMON_SLOTS];
// The Rust exports.
void rs_ls_common_cmd_dont_load_fx();
void rs_ls_common_cmd_do_frame_callback();
void rs_ls_common_cmd_eax_save_props();
void rs_ls_common_level_check_triggers();
int rs_ls_common_level_trigger_point_left_of_line(s3d_named_path *path, const vector3 *prev, const vector3 *cur);
void rs_ls_common_level_find_player_starts();
void rs_ls_common_script_place_party_at_starts();
void rs_ls_common_level_script_restart();
void rs_ls_common_level_script_reload();
void rs_ls_common_level_script_reparse();
void rs_ls_common_level_parse_ambient(TextFile *tf);
void rs_ls_common_level_parse_trigger(TextFile *tf);
void rs_ls_common_level_parse_shopkeeper(TextFile *tf);
void rs_ls_common_level_script_init(bool scale_levels);
void rs_ls_common_level_script_frame();
void rs_ls_common_level_ambient_sounds_frame();
void rs_ls_common_level_script_entries_frame();
bool rs_ls_common_script_character_has_pending_goal(Character *c);
void rs_ls_common_level_script_leave();
void rs_ls_common_level_apply_pending_change();
void rs_ls_common_script_cutscene_done();
void rs_ls_common_cmd_No_cutscenes();
void rs_ls_common_script_play_cutscene(const char *name, void (*done)());
void rs_ls_common_level_trigger_set_exit(const char *name, const char *script);
void rs_ls_common_level_trigger_set_script_use(const char *name, const char *script);
void rs_ls_common_level_trigger_set_exit_by_refname(const char *ref_name);
void rs_ls_common_level_trigger_set_script_use_by_refname(const char *ref_name);
void rs_ls_common_level_trigger_trip(obj *o, int *out_id, int *out_index);
void rs_ls_common_level_ambient_add(int sound, const vector3 *pos, int delay_ms);
void rs_ls_common_level_ambient_remove(int index);
int rs_ls_common_level_ambient_find_at(const vector3 *pos);
void rs_ls_common_lc_entry_add(lobj *object);
void rs_ls_common_lc_entry_clear(lobj *object);
bool rs_ls_common_lc_entry_exists(lobj *object);
void rs_ls_common_lc_entry_mark_used(int index);
int rs_ls_common_lc_find_by_name(const char *name);
int rs_ls_common_lc_find_by_hash(unsigned int hash);
void rs_ls_common_script_object_resume(script_object *so);
int rs_ls_common_script_object_find(const char *name);
Character * rs_ls_common_script_object_find_character(const char *name);
void rs_ls_common_script_object_say(int index, const char *text, float time);
void rs_ls_common_script_party_member_say(const char *name, const char *text, float time);
void rs_ls_common_script_party_remove_item(const char *name);
void rs_ls_common_script_eleh_strip_party_gear(bool strip);
void rs_ls_common_script_object_set_disabled(int index, bool disabled);
void rs_ls_common_script_npc_set_disabled(const char *name, bool disabled);
bool rs_ls_common_script_object_is_type5(int obj);
void rs_ls_common_script_object_receive_go(int index);
void rs_ls_common_script_npc_send_go(const char *name);
void rs_ls_common_script_object_goto_label(int index, int label);
void rs_ls_common_script_npc_goto_label(const char *name, int label);
bool rs_ls_common_script_check_navpoint(int index, const char *navpoint, float dist);
bool rs_ls_common_script_object_near_player(int index, float dist);
bool rs_ls_common_script_player_near_navpoint(const char *navpoint, float dist);
bool rs_ls_common_script_npc_near_player(const char *name, float dist);
bool rs_ls_common_script_object_is_dead(int index);
void rs_ls_common_script_object_drop_loot(int index);
bool rs_ls_common_script_npc_is_dead(const char *name);
void rs_ls_common_script_npc_drop_loot(const char *name);
void rs_ls_common_script_object_talk(int index);
void rs_ls_common_script_npc_talk(const char *name);
bool rs_ls_common_script_guard_sees_player(Character *guard, float cone);
shopkeeper * rs_ls_common_level_shopkeeper_find(const char *name);
int rs_ls_common_party_count_item_by_name(const char *name);
bool rs_ls_common_script_player_has_equipped(const char *item);
void rs_ls_common_script_party_acquire_item(const char *name, int count);
void rs_ls_common_script_party_gain_xp(int xp);
void rs_ls_common_script_topic_toggle_by_item(const char *item, const char *speaker, const char *topic);
void rs_ls_common_script_topic_toggle_by_item_inv(const char *item, const char *speaker, const char *topic);
void rs_ls_common_party_set_level(int level);
int rs_ls_common_script_avoid_spline_find_free();
void rs_ls_common_script_avoid_splines_reset();
bool rs_ls_common_script_avoid_spline_in_use(int key);
void rs_ls_common_script_alloc_avoid_spline(int handle, int target);
void rs_ls_common_script_free_avoid_spline(int handle);
void rs_ls_common_str_copy_append_32(char *out, const char *base, const char *suffix);
bool rs_ls_common_filename_has_cscript_suffix(const char *name);
int rs_ls_common_script_object_spawn_at_navpoint(int char_info, int type, navpoint *np, int level);
void rs_ls_common_script_parse_navpoint(navpoint *np, TextFile *tf);
void rs_ls_common_script_parse_navpoints(TextFile *tf);
void rs_ls_common_script_parse_objects(TextFile *tf, bool level);
void rs_ls_common_script_object_copy_from_template(Character *tmpl, Character *c);
navpoint * rs_ls_common_navpoint_find(const char *name);
bool rs_ls_common_navpoint_get_position(const char *name, vector3 *pos, matrix *orient);
bool rs_ls_common_script_action_walk_to(Character *c, script_object *so);
bool rs_ls_common_script_action_wait_at(Character *c, script_object *so);
bool rs_ls_common_script_action_do_state(Character *c, script_action *a);
bool rs_ls_common_script_action_play_action(Character *c, script_action *a, bool hold);
bool rs_ls_common_script_action_die(Character *c, script_action *a);
bool rs_ls_common_script_action_goto(Character *c, script_action *a, script_object *so);
bool rs_ls_common_script_action_wander(Character *c, script_action *a, bool walk);
bool rs_ls_common_script_action_follow(script_object *so, Character *c, const char *leader, int seconds);
bool rs_ls_common_script_action_combat_mode(script_action *a, script_object *so, Character *c);
bool rs_ls_common_script_action_replace_weapon(script_action *a, Character *c);
bool rs_ls_common_script_action_replace_armor(script_action *a, Character *c);
void rs_ls_common_script_entry_start(script_object *so, Character *c);
void rs_ls_common_script_entry_advance(script_object *so, Character *c);
bool rs_ls_common_script_entry_check_done(script_object *so, Character *c);
bool rs_ls_common_script_object_near_player_dist(Character *c, float dist);
bool rs_ls_common_script_navpoint_near_player_dist(navpoint *np, float dist);
bool rs_ls_common_script_check_visit_count(int count);
void rs_ls_common_script_entry_jump_to_sequence(script_object *so, Character *c);
int rs_ls_common_script_build_avoid_spline(Character *c, Character *target);
}

#endif // ENGINE_RUST_LS_COMMON_RUST_H
