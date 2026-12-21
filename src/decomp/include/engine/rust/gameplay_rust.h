// engine/rust/gameplay_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/gameplay.md,
// 2026-12-15): the game-state unit (game/gameplay.cpp) and the experience table (game/unnamed_experience_0x489930.cpp)
// also written in Rust (src/rust/pathfinding/src/gameplay.rs), for the 64-bit player build only. Not original source.
// Used only with RUST_GAMEPLAY (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_GAMEPLAY each of the 42 ported functions (35 of gameplay.cpp, 7 of the experience unit) sits in a window
// that renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_gameplay.cpp defines (forwarding to the Rust export rs_gameplay_<name>, or with RUST_GAMEPLAY_CHECK
// running both sides for the check-mode functions). Left in C++ (no window): experience_parse_table and
// level_script_read_town_characters (a TextFile local, whose destructor closes the file), level_load (a File local),
// state_game_frame (the original's EH frame for its profile_label scopes, a guarded local static), game_render_frame
// (a guarded function-local static GameTimer with an atexit destructor), and the static initialisers.
// *(Updated 2026-12-20: round 12 ported all of these but the static initialisers: experience_parse_table in tables_game,
// level_script_read_town_characters in tables_levels, level_load, state_game_frame and game_render_frame in main_loop.)*
//
// The data stays C++'s; the Rust reaches it by its plain names (game_flags, the console globals, xp_level_table, the
// party lists, level_info, level_s3d, level_layer_ground, game_camera, ...) and reads the records through the byte
// offsets asserted below (64-bit; gameplay.rs carries the same numbers). Every call out of the units goes through the
// extern "C" shims rs_gameplay_cb_* of the glue, except sprintf, strcat, strlen and _stricmp (the C runtime).
#ifndef ENGINE_RUST_GAMEPLAY_RUST_H
#define ENGINE_RUST_GAMEPLAY_RUST_H

#include <stddef.h>
#include "vsdk/vsdk.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/level_info.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(Character, handle) == 0x90 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, orient) == 0x48 && offsetof(Character, flags) == 0x340
              && offsetof(Character, ai) == 0x348 && offsetof(Character, ai.group) == 0x348 + 0x1c8
              && offsetof(Character, hp) == 0x65c && offsetof(Character, ap) == 0x662
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, prop_tag) == 0x790
              && offsetof(Character, skill) == 0x678 && sizeof(vector3) == 0xc && sizeof(matrix) == 0x24,
              "gameplay_rust: Character");
static_assert(offsetof(obj, next) == 0x8 && offsetof(obj, handle) == 0x90 && offsetof(obj, type) == 0x18, "gameplay_rust: obj");
static_assert(sizeof(Player) == 0x1a0 && offsetof(Player, next) == 0 && offsetof(Player, char_info) == 0x10
              && offsetof(Player, handle) == 0x14 && offsetof(Player, flags) == 0x18 && offsetof(Player, mp_owner) == 0x20
              && offsetof(Player, num_progression) == 0x30 && offsetof(Player, progression) == 0x38
              && sizeof(skill_progression) == 12 && offsetof(skill_progression, skill) == 0
              && offsetof(skill_progression, level) == 4,
              "gameplay_rust: Player");
static_assert(offsetof(mp_player, next) == 0 && offsetof(mp_player, flags) == 0x18 && offsetof(mp_player, id) == 0x24
              && offsetof(mp_player, object) == 0x30 && offsetof(mp_player, char_info) == 0x38
              && offsetof(mp_player, name) == 0x40,
              "gameplay_rust: mp_player");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, flags) == 0x10 && sizeof(s3d_vis_set) == 0x18
              && offsetof(s3d_vis_set, name) == 0 && offsetof(s3d_vis_set, count) == 8 && offsetof(s3d_vis_set, indices) == 0x10
              && offsetof(s3d_level, num_meshes) == 0x38 && offsetof(s3d_level, meshes) == 0x40
              && offsetof(s3d_level, num_vis_sets) == 0x88 && offsetof(s3d_level, vis_sets) == 0x90,
              "gameplay_rust: lobj / s3d");
static_assert(offsetof(camera, num_saved_states) == 0x10 && offsetof(camera, yaw) == 0x190 && offsetof(camera, zoom) == 0x194,
              "gameplay_rust: camera");
static_assert(offsetof(item_info, type) == 8 && offsetof(ItemType, flags) == 0x98, "gameplay_rust: items");
static_assert(sizeof(level_script_info) == 0x78 && offsetof(level_script_info, name) == 0, "gameplay_rust: level_script_info");
static_assert(offsetof(level_info_block, filename) == 0 && offsetof(level_info_block, script_name) == 0x20
              && offsetof(level_info_block, session_time) == 0x60,
              "gameplay_rust: level_info_block");
static_assert(sizeof(xp_level) == 0x18 && offsetof(xp_level, skill_points) == 4 && offsetof(xp_level, skill_cap) == 5
              && offsetof(xp_level, groups) == 6 && sizeof(xp_level_gain) == 4,
              "gameplay_rust: xp_level");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order, gameplay.cpp then the experience unit); the Rust's C_* constants
// follow it.
#define RS_GAMEPLAY_COUNT 42
// One event slot after the functions: cmd_character's skipped name[-1] write (gameplay.rs C_EV_NAME_UNDERRUN).
#define RS_GAMEPLAY_SLOTS 43

class TextFile;

// The C++ bodies (the units under RUST_GAMEPLAY).
void cpp_cmd_full_party();
void cpp_cmd_dump_sound_usage();
void cpp_cmd_add_xp();
void cpp_loading_screen_load_bitmap(int num_models, int unused);
void cpp_LoadingScreenDraw(int step, int flags);
void cpp_level_load_report();
void cpp_level_unload(bool leaving_game);
void cpp_party_level_reset(bool leaving_game);
void cpp_cmd_Give_all_items();
void cpp_state_game_enter();
bool cpp_level_load_files();
void cpp_level_load_layers();
void cpp_level_restore_doors();
void cpp_level_spawn_party();
void cpp_state_game_leave();
void cpp_gameplay_update_cursor();
void cpp_party_check_all_dead();
void cpp_camera_reset_to_player(bool snap);
void cpp_combat_mode_set(bool on);
int cpp_party_toggle_hold();
void cpp_party_select_member(Player *p);
void cpp_party_teleport_to(vector3 *pos, int layer);
void cpp_items_reset_for_new_game();
void cpp_cmd_render_3d_obstacles();
void cpp_cmd_character();
Character *cpp_party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index);
void cpp_cmd_flece();
void cpp_cmd_jekhar();
void cpp_cmd_rosalind();
void cpp_help_controls_window_draw(int y);
void cpp_help_draw_page();
void cpp_state_help_key_handler(int key);
void cpp_state_help_enter();
void cpp_state_help_frame();
void cpp_state_help_leave();
void cpp_experience_parse_level(TextFile *tf, xp_level *level);
void cpp_experience_parse_stat_gain(TextFile *tf, ubyte *value, ubyte *random);
int cpp_xp_for_level(int level);
bool cpp_xp_level_reached(int level, int xp);
void cpp_xp_level_up_gains(int species, short *level, float *max_hp, short *max_ap, int *points, int *cap);
float cpp_xp_level_skill_cap(int level);
int cpp_xp_max_level();

// The Rust exports (src/rust/pathfinding/src/gameplay.rs).
extern "C" {
extern unsigned long long rs_gameplay_counters[RS_GAMEPLAY_SLOTS];
void rs_gameplay_cmd_full_party();
void rs_gameplay_cmd_dump_sound_usage();
void rs_gameplay_cmd_add_xp();
void rs_gameplay_loading_screen_load_bitmap(int num_models, int unused);
void rs_gameplay_loading_screen_draw(int step, int flags);
void rs_gameplay_level_load_report();
void rs_gameplay_level_unload(bool leaving_game);
void rs_gameplay_party_level_reset(bool leaving_game);
void rs_gameplay_cmd_give_all_items();
void rs_gameplay_state_game_enter();
bool rs_gameplay_level_load_files();
void rs_gameplay_level_load_layers();
void rs_gameplay_level_restore_doors();
void rs_gameplay_level_spawn_party();
void rs_gameplay_state_game_leave();
void rs_gameplay_update_cursor();
void rs_gameplay_party_check_all_dead();
void rs_gameplay_camera_reset_to_player(bool snap);
void rs_gameplay_combat_mode_set(bool on);
int rs_gameplay_party_toggle_hold();
void rs_gameplay_party_select_member(Player *p);
void rs_gameplay_party_teleport_to(vector3 *pos, int layer);
void rs_gameplay_items_reset_for_new_game();
void rs_gameplay_cmd_render_3d_obstacles();
void rs_gameplay_cmd_character();
Character *rs_gameplay_party_member_join(const char *name, int level, bool leader, bool place_at_start, int char_index);
void rs_gameplay_cmd_flece();
void rs_gameplay_cmd_jekhar();
void rs_gameplay_cmd_rosalind();
void rs_gameplay_help_controls_window_draw(int y);
void rs_gameplay_help_draw_page();
void rs_gameplay_state_help_key_handler(int key);
void rs_gameplay_state_help_enter();
void rs_gameplay_state_help_frame();
void rs_gameplay_state_help_leave();
void rs_gameplay_experience_parse_level(TextFile *tf, xp_level *level);
void rs_gameplay_experience_parse_stat_gain(TextFile *tf, ubyte *value, ubyte *random);
int rs_gameplay_xp_for_level(int level);
bool rs_gameplay_xp_level_reached(int level, int xp);
void rs_gameplay_xp_level_up_gains(int species, short *level, float *max_hp, short *max_ap, int *points, int *cap);
float rs_gameplay_xp_level_skill_cap(int level);
int rs_gameplay_xp_max_level();
}

#endif
