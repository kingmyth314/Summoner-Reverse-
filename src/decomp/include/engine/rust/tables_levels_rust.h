// engine/rust/tables_levels_rust.h - the Rust port, round 12 (docs/future/rust-port.md, src/rust/notes/tables_levels.md,
// 2026-12-20): the nine table parsers of the levels also written in Rust (src/rust/pathfinding/src/tables_levels.rs), for
// the 64-bit player build only. Not original source. Used only with RUST_TABLES_LEVELS (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// With RUST_TABLES_LEVELS each of the nine functions sits in a window of its unit that renames its definition to
// cpp_<name> (game/gameplay.cpp, game/level_scripts.cpp, game/level_scripts_common.cpp,
// game/unnamed_cutscene_0x434900.cpp, game/unnamed_worldmap_automap_0x42f1e0.cpp); modern/rust_tables_levels.cpp defines
// the public names (forwarding to the Rust export rs_tables_levels_<name>, or with RUST_TABLES_LEVELS_CHECK running the
// C++ alone: a parser cannot run twice). With --retire tables_levels (RUST_TABLES_LEVELS_RETIRED) the windows and their
// bodies are compiled out.
//
// The data stays C++'s; the Rust reaches it by its plain names and reads the records through the byte offsets asserted
// below (64-bit; tables_levels.rs carries the same numbers).
#ifndef ENGINE_RUST_TABLES_LEVELS_RUST_H
#define ENGINE_RUST_TABLES_LEVELS_RUST_H

#include <stddef.h>
#include "vsdk/vsdk.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/norlsallocpool.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "summoner/level_info.h"
#include "summoner/automap.h"
#include "summoner/unnamed_cutscene_0x434900.h"

// The C++ reference bodies (the windows' names).
void cpp_level_script_read_town_characters(const char *script_name, bool *is_town, int *num_characters, int *num_models);
void cpp_events_parse_table();
void cpp_level_parse_automap_table();
void cpp_script_filenames_parse_table();
void cpp_level_items_parse_table();
void cpp_level_parse_table();
int  cpp_level_script_parse_table();
void cpp_cutscene_parse_table();
void cpp_automap_labels_parse_table();

extern "C" {
// The Rust exports.
void rs_tables_levels_level_script_read_town_characters(const char *script_name, bool *is_town, int *num_characters,
                                                        int *num_models);
void rs_tables_levels_events_parse_table();
void rs_tables_levels_level_parse_automap_table();
void rs_tables_levels_script_filenames_parse_table();
void rs_tables_levels_level_items_parse_table();
void rs_tables_levels_level_parse_table();
int  rs_tables_levels_level_script_parse_table();
void rs_tables_levels_cutscene_parse_table();
void rs_tables_levels_automap_labels_parse_table();
// The counters: 9 functions in address order, then 6 events (tables_levels.rs, C_*).
#define RS_TABLES_LEVELS_FN_COUNT 9
#define RS_TABLES_LEVELS_COUNT 15
extern unsigned long long rs_tables_levels_counters[RS_TABLES_LEVELS_COUNT];
}

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(TextFile) == 0x58 && sizeof(File) == 0x118 && sizeof(TextFilePosition) == 0x10
              && offsetof(TextFilePosition, cursor) == 8, "tables_levels_rust: TextFile, File");
static_assert(sizeof(level_info_block) == 0x158 && offsetof(level_info_block, filename) == 0
              && offsetof(level_info_block, script_name) == 0x20 && offsetof(level_info_block, num_layers) == 0x8c
              && offsetof(level_info_block, layer_maps) == 0x90 && sizeof(level_info.layer_maps) == 10 * 4
              && offsetof(level_info_block, layer_automap_index) == 0xb8 && sizeof(level_info.layer_automap_index) == 40 * 4,
              "tables_levels_rust: level_info");
static_assert(sizeof(level_script_info) == 0x78 && offsetof(level_script_info, name) == 0
              && offsetof(level_script_info, num_flags) == 0x48 && offsetof(level_script_info, flag_hashes) == 0x50
              && offsetof(level_script_info, automap_layers) == 0x58 && offsetof(level_script_info, num_ints) == 0x5c
              && offsetof(level_script_info, int_hashes) == 0x60 && offsetof(level_script_info, num_floats) == 0x68
              && offsetof(level_script_info, float_hashes) == 0x70 && NUM_LEVEL_SCRIPTS == 51,
              "tables_levels_rust: level_script_info");
static_assert(sizeof(quest_info) == 0xd8 && offsetof(quest_info, side_quest) == 8 && offsetof(quest_info, steps) == 0x10
              && sizeof(quest_info::steps[0]) == 0x10 && offsetof(quest_info, num_steps) == 0xd0
              && offsetof(quest_info, invalidate_step) == 0xd1 && MAX_QUESTS == 200,
              "tables_levels_rust: quest_info");
static_assert(sizeof(conversation_save_info) == 0x18 && offsetof(conversation_save_info, num_speakers) == 8
              && offsetof(conversation_save_info, num_topics) == 0xc && offsetof(conversation_save_info, level_cap) == 0x10
              && sizeof(void *) * 4 == 0x20 && SAVEGAME_NUM_SLOTS == 7,
              "tables_levels_rust: conversation_save_info (CONVERSATION_SAVE_INFO steps 4 pointers)");
static_assert(sizeof(level_item_rec) == 0x80 && offsetof(level_item_rec, script) == 0x20 && offsetof(level_item_rec, type) == 0x40
              && offsetof(level_item_rec, count) == 0x48 && offsetof(level_item_rec, navpoint) == 0x50
              && offsetof(level_item_rec, flag_level) == 0x58 && offsetof(level_item_rec, flag) == 0x5c && MAX_LEVEL_ITEMS == 32,
              "tables_levels_rust: level_item_rec");
static_assert(sizeof(navpoint) == 0x30 && offsetof(navpoint, layer) == 0x20 && offsetof(navpoint, level_item) == 0x2c,
              "tables_levels_rust: navpoint");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, name) == 0 && sizeof(char_info) == 0x488
              && offsetof(char_info, alt_parent) == 0x320 && offsetof(obj, obj_flags) == 0x94,
              "tables_levels_rust: ItemType, char_info, obj");
static_assert(sizeof(level_effect) == 0x28 && offsetof(level_effect, handle) == 0x20 && offsetof(level_effect, flag) == 0x24
              && MAX_LEVEL_EFFECTS == 10, "tables_levels_rust: level_effect");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, name) == 0 && offsetof(lobj, pos) == 0x28 && offsetof(lobj, orient) == 0x34,
              "tables_levels_rust: lobj");
static_assert(sizeof(door_info) == 0x98 && offsetof(door_info, closed_pos) == 0xc && offsetof(door_info, closed_orient) == 0x18
              && offsetof(door_info, open_pos) == 0x28 && offsetof(door_info, open_orient) == 0x34
              && offsetof(door_info, state) == 0x54 && offsetof(door_info, lock) == 0x58 && offsetof(door_info, key) == 0x5c
              && sizeof(((door_info *)0)->key) == 4 && offsetof(door_info, open_sound) == 0x60
              && offsetof(door_info, close_sound) == 0x70, "tables_levels_rust: door_info");
static_assert(sizeof(sound_ref) == 0x10 && offsetof(sound_ref, handle) == 8 && offsetof(sound_ref, params) == 0xc,
              "tables_levels_rust: sound_ref");
static_assert(sizeof(lc_entry) == 0x110 && offsetof(lc_entry, name) == 8 && offsetof(lc_entry, flags) == 0x108
              && offsetof(lc_entry, gold) == 0x10c, "tables_levels_rust: lc_entry");
static_assert(sizeof(cutscene_entry) == 0x280 && offsetof(cutscene_entry, flags) == 8 && offsetof(cutscene_entry, level) == 0x10
              && offsetof(cutscene_entry, script) == 0x18 && offsetof(cutscene_entry, num_cameras) == 0x20
              && offsetof(cutscene_entry, cameras) == 0x28 && offsetof(cutscene_entry, num_effects) == 0x48
              && offsetof(cutscene_entry, effects) == 0x50 && offsetof(cutscene_entry, num_shot_effects) == 0x60
              && offsetof(cutscene_entry, shot_effects) == 0x68 && offsetof(cutscene_entry, soundtrack) == 0xb8
              && offsetof(cutscene_entry, num_minitracks) == 0xc0 && offsetof(cutscene_entry, minitracks) == 0xc8
              && offsetof(cutscene_entry, num_fogs) == 0xe8 && offsetof(cutscene_entry, fogs) == 0xf0
              && offsetof(cutscene_entry, num_vissets) == 0x170 && offsetof(cutscene_entry, num_fades) == 0x1f8
              && offsetof(cutscene_entry, fades) == 0x200 && MAX_CUTSCENES == 85 && CUTSCENE_POOL_SIZE == 0x9800,
              "tables_levels_rust: cutscene_entry");
static_assert(sizeof(cutscene_effect) == 0x10 && offsetof(cutscene_effect, character) == 8
              && sizeof(cutscene_shot_effect) == 0x20 && offsetof(cutscene_shot_effect, shot) == 8
              && offsetof(cutscene_shot_effect, character) == 0x10 && offsetof(cutscene_shot_effect, length) == 0x18
              && sizeof(cutscene_minitrack) == 0x10 && offsetof(cutscene_minitrack, shot) == 8
              && sizeof(cutscene_fog) == 0xc && offsetof(cutscene_fog, far_dist) == 4 && offsetof(cutscene_fog, shot) == 8
              && sizeof(cutscene_fade) == 0x10 && offsetof(cutscene_fade, time) == 4 && offsetof(cutscene_fade, length) == 8
              && offsetof(cutscene_fade, shot) == 0xc, "tables_levels_rust: the cutscene records");
static_assert(sizeof(automap_label) == 0x30 && offsetof(automap_label, x) == 4 && offsetof(automap_label, z) == 8
              && offsetof(automap_label, layer) == 0xc && offsetof(automap_label, text) == 0x10 && AUTOMAP_MAX_LABELS == 32,
              "tables_levels_rust: automap_label");
#pragma clang diagnostic pop
#endif

#endif // ENGINE_RUST_TABLES_LEVELS_RUST_H
