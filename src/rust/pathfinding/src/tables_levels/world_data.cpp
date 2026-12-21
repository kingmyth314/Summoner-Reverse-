// The world of tools/rust-tables_levels-difftest.mjs (2026-12-20, round 12; src/rust/notes/tables_levels.md): every C++
// datum the nine parsers read or write, defined here as raw bytes of the 64-bit size (engine/rust/tables_levels_rust.h
// asserts those sizes) plus 64 KB of slack after each table the original does not bound, so a "full table" case
// overruns into this test's own memory, the same on both sides, and is compared. This file includes no game header:
// the C++ declarations elsewhere (`extern level_item_rec level_items[32]` ...) bind to these plain (unmangled) names.
// Not original code; no game data.
#include <stddef.h>

#define SLACK 0x10000
#define D(name, size) alignas(16) unsigned char name[(size)]
#define DS(name, size) alignas(16) unsigned char name[(size) + SLACK]

D(game_flags, 4);
D(path_tables, 4);
D(path_tables_levels, 4);
D(path_scripts, 4);
D(path_internal_copy, 4);
D(level_info, 0x158);
D(cur_level_index, 4);
D(level_is_town, 4);
D(script_object_count, 4);
DS(lc_entries, 50 * 0x110);
D(lc_entry_count, 4);
DS(level_items, 32 * 0x80);
D(level_item_count, 4);
D(level_script_restarting, 4);
D(Dont_load_fx, 4);
DS(level_effects, 10 * 0x28);
D(level_effect_count, 4);
D(level_fog_near, 4);
D(level_fog_far, 4);
D(level_script_table, 51 * 0x78);
DS(events_int_pool, 0x4000);
D(events_int_pool_offset, 4);
D(events_tbl_checksum, 4);
D(Script_filenames_tbl_checksum, 4);
DS(quest_table, 200 * 0xd8);
D(quest_count, 4);
D(events_string_pool, 0x18);
D(script_filenames_string_pool, 0x18);
D(level_script_stringpool, 0x18);
DS(conversation_save_table, 357 * 4 * 8);
D(item_types, 0x209 * 0x148);
D(char_infos, 256 * 0x488 + SLACK);
DS(cutscene_entries, 85 * 0x280);
D(cutscene_num_entries, 4);
D(cutscene_alloc_pool, 0x30);
D(cutscene_pool_buffer, 0x9800);
DS(automap_labels, 32 * 0x30);
D(automap_corners_found, 4);
D(savegame_state, 0x2000);

// The mocks' own state (difftest.cpp): the fake navpoints, lobjs, doors, the objects the spawn mock returns, the three
// string pools' text, the counters of the mocks.
DS(dt_navpoints, 64 * 0x30);
DS(dt_lobjs, 64 * 0x90);
DS(dt_doors, 64 * 0x98);
D(dt_objects, 64 * 0xa8);
D(dt_items, 64 * 0x40);
D(dt_pools, 3 * 0x10000);
D(dt_mock_state, 0x400);

struct dt_region { const char *name; unsigned char *p; size_t n; };
#define R(name) { #name, name, sizeof name }
extern "C" const dt_region dt_regions[] = {
    R(game_flags), R(path_tables), R(path_tables_levels), R(path_scripts), R(path_internal_copy), R(level_info),
    R(cur_level_index), R(level_is_town), R(script_object_count), R(lc_entries), R(lc_entry_count), R(level_items),
    R(level_item_count), R(level_script_restarting), R(Dont_load_fx), R(level_effects), R(level_effect_count),
    R(level_fog_near), R(level_fog_far), R(level_script_table), R(events_int_pool), R(events_int_pool_offset),
    R(events_tbl_checksum), R(Script_filenames_tbl_checksum), R(quest_table), R(quest_count), R(events_string_pool),
    R(script_filenames_string_pool), R(level_script_stringpool), R(conversation_save_table), R(item_types), R(char_infos),
    R(cutscene_entries), R(cutscene_num_entries), R(cutscene_alloc_pool), R(cutscene_pool_buffer), R(automap_labels),
    R(automap_corners_found), R(savegame_state), R(dt_navpoints), R(dt_lobjs), R(dt_doors), R(dt_objects), R(dt_items),
    R(dt_pools), R(dt_mock_state),
    { 0, 0, 0 },
};
