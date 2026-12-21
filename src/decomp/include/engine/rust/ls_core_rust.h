// engine/rust/ls_core_rust.h - the Rust port, round 6 (docs/future/rust-port.md, src/rust/notes/ls_core.md, 2026-12-16):
// game/level_scripts.cpp (the level-script machinery, part 1: the savegame object, the stage, selection, quest and
// door code) also written in Rust (src/rust/pathfinding/src/ls_core.rs), for the 64-bit player build only. Not
// original source. Used only with RUST_LS_CORE (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_LS_CORE each of the 113 ported functions sits in a window that renames its definition to cpp_<name>; the
// savegame members become members of savegame_lsc_cpp below (the shared window device, src/rust/notes/README.md), a
// struct derived from savegame with no data of its own, called by the glue as RG_CPP_REF(savegame_lsc_cpp, this).
// The calls inside the bodies keep the public names, which modern/rust_ls_core.cpp defines. Left in C++ (not renamed):
// the constructor, write / read / read_info / read_thumbnail_file (File locals: EH frames), savegame_alloc,
// events_parse_table, level_parse_automap_table, savegame_build_layout, script_filenames_parse_table (TextFile
// locals), level_create_world_effects (an unused File local), and the static initialisers.
// *(Updated 2026-12-20: round 12 ported all of these but the static initialisers: the parsers in tables_levels, the saves
// and level_create_world_effects in console_saves.)*
//
// The data stays C++'s; the Rust reaches this unit's globals by their plain names through #[repr(C)] mirrors. The
// asserts below hold the 64-bit offsets ls_core.rs uses (it asserts the same numbers on its side).
#ifndef ENGINE_RUST_LS_CORE_RUST_H
#define ENGINE_RUST_LS_CORE_RUST_H

#include <stddef.h>
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(savegame_section) == 0x10 && sizeof(savegame_level_data) == 0x20
              && offsetof(savegame_level_data, num_flags) == 8 && offsetof(savegame_level_data, size) == 0x18,
              "ls_core_rust: savegame sections");
static_assert(offsetof(savegame, buffer_size) == 8 && offsetof(savegame, used) == 0xc && offsetof(savegame, header) == 0x10
              && offsetof(savegame, thumbnail) == 0x20 && offsetof(savegame, visit_counts) == 0x30
              && offsetof(savegame, levels) == 0x38 && offsetof(savegame, conversation_data) == 0x698
              && offsetof(savegame, conversations) == 0x6a0 && offsetof(savegame, items) == 0x1cf0
              && offsetof(savegame, inventory) == 0x1d00 && offsetof(savegame, living) == 0x1d10
              && offsetof(savegame, camera) == 0x1d20 && offsetof(savegame, item_objects) == 0x1d30
              && offsetof(savegame, quest_flags) == 0x1d40 && offsetof(savegame, level_item_hashes) == 0x1d50
              && offsetof(savegame, two_stage) == 0x1d60 && offsetof(savegame, map_labels) == 0x1d70
              && offsetof(savegame, hot_buttons) == 0x1d80 && offsetof(savegame, pending_load) == 0x1d90
              && offsetof(savegame, pending_slot) == 0x1e10 && sizeof(savegame) == 0x1e18,
              "ls_core_rust: savegame");
static_assert(sizeof(level_script_info) == 0x78 && offsetof(level_script_info, init) == 8
              && offsetof(level_script_info, use) == 0x20 && offsetof(level_script_info, action) == 0x30
              && offsetof(level_script_info, load_steps) == 0x38 && offsetof(level_script_info, music) == 0x40
              && offsetof(level_script_info, num_flags) == 0x48 && offsetof(level_script_info, flag_hashes) == 0x50
              && offsetof(level_script_info, automap_layers) == 0x58 && offsetof(level_script_info, num_ints) == 0x5c
              && offsetof(level_script_info, int_hashes) == 0x60 && offsetof(level_script_info, num_floats) == 0x68
              && offsetof(level_script_info, float_hashes) == 0x70,
              "ls_core_rust: level_script_info");
static_assert(sizeof(void *) * 4 == 0x20 && offsetof(conversation_save_info, num_speakers) == 8
              && offsetof(conversation_save_info, num_topics) == 0xc && offsetof(conversation_save_info, level_cap) == 0x10
              && sizeof(conversation_save_info) <= 0x20,
              "ls_core_rust: conversation_save_info");
static_assert(sizeof(quest_info) == 0xd8 && offsetof(quest_info, side_quest) == 8 && offsetof(quest_info, steps) == 0x10
              && offsetof(quest_info, num_steps) == 0xd0 && offsetof(quest_info, invalidate_step) == 0xd1,
              "ls_core_rust: quest_info");
static_assert(sizeof(level_table_entry) == 0x18 && offsetof(level_table_entry, display_name) == 8
              && offsetof(level_table_entry, mp_flags) == 0x10, "ls_core_rust: level_table_entry");
static_assert(offsetof(conversation_speaker, next) == 0 && offsetof(conversation_speaker, flags) == 8
              && offsetof(conversation_speaker, name) == 0x10 && offsetof(conversation_speaker, topics) == 0x18
              && offsetof(conversation_speaker, greeting) == 0x28 && offsetof(conversation_topic, next) == 0
              && offsetof(conversation_topic, flags) == 8 && offsetof(conversation_topic, name) == 0x10,
              "ls_core_rust: conversation records");
static_assert(offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14 && offsetof(navpoint, layer) == 0x20
              && offsetof(navpoint, ground_height) == 0x24, "ls_core_rust: navpoint");
static_assert(sizeof(savegame_party_state) == 0x24 && SAVEGAME_VERSION == 0x27 && SAVEGAME_MAX_LIVING == 175
              && SAVEGAME_MAX_TWO_STAGE == 0x79 && SAVEGAME_TWO_STAGE_BYTES == 0x673f
              && offsetof(savegame_two_stage, bits) == 0x6138 && NUM_LEVEL_SCRIPTS == 51 && MAX_QUESTS == 200,
              "ls_core_rust: constants");
#pragma clang diagnostic pop
#endif

// The window class of the renamed savegame members.
struct savegame_lsc_cpp : savegame {
    void cpp_report_sizes(int *off);
    int  cpp_report_read_sizes(int *off);
    void cpp_write_party_state(int *off);
    savegame_party_state cpp_read_party_state(int *off);
    int  cpp_write_character(Character *c, int *off);
    int  cpp_read_character(int *off);
    void cpp_write_groups(int *off);
    int  cpp_read_groups(int *off);
    void cpp_init_buffer(ubyte *buffer, int size);
    int  cpp_data_offset(int level, int type, int index);
    int  cpp_get_visit_count(int level);
    void cpp_set_visit_count(int level, int count);
    void cpp_inc_visit_count(int level);
    int  cpp_get_flag(int level, const char *name);
    void cpp_set_flag(int level, const char *name, bool value);
    int  cpp_get_bit(int level, int index);
    void cpp_set_bit(int level, int index, bool value);
    int  cpp_get_int(int level, const char *name);
    void cpp_set_int(int level, const char *name, int value);
    float cpp_get_float(int level, const char *name);
    void cpp_set_float(int level, const char *name, float value);
    int  cpp_find_flag_level(unsigned int hash);
    void cpp_init_conversation_slot(int level, int slot, conversation_speaker *speakers);
    bool cpp_has_conversation_data(int level, int slot);
    int  cpp_get_speaker_bit(int level, int slot, const char *speaker, int kind);
    void cpp_set_speaker_bit(int level, int slot, const char *speaker, int kind, bool value, bool propagate);
    int  cpp_get_topic_bit(int level, int slot, const char *speaker, const char *topic, int kind);
    void cpp_set_topic_bit(int level, int slot, const char *speaker, const char *topic, int kind, bool value,
                           bool propagate);
    int  cpp_get_quest_bit(int quest);
    void cpp_set_quest_bit(int quest, bool value);
    void cpp_quest_evaluate(unsigned int flag_hash);
    int  cpp_level_item_add(const char *name);
    int  cpp_level_item_remove(const char *name);
    int  cpp_level_item_has(const char *name);
    void cpp_two_stage_set(bool open, bool locked, lobj *obj);
    void cpp_two_stage_get(bool *open, bool *locked, lobj *obj);
    void cpp_automap_label_add(int level, int script, automap_label *label);
    void cpp_automap_label_remove(int level, int script, automap_label *label);
    void cpp_automap_labels_reset_level(int level, int script);
    int  cpp_automap_label_count();
    void cpp_hot_buttons_clear_member(int member);
    void cpp_hot_button_clear(int member, int slot);
    void cpp_hot_button_set(int kind, int id, int member, int slot);
    bool cpp_hot_button_get(int *kind, int *id, int member, int slot);
    void cpp_clear_buffer();
    void cpp_layout_header();
    void cpp_layout_thumbnail();
    void cpp_layout_level_data();
    void cpp_layout_conversation();
    void cpp_layout_items();
    void cpp_layout_inventory();
    void cpp_layout_living();
    void cpp_layout_camera();
    void cpp_layout_item_objects();
    void cpp_layout_quest_flags();
    void cpp_layout_level_items();
    void cpp_layout_two_stage();
    void cpp_layout_automap_labels();
    void cpp_layout_hot_buttons();
    int  cpp_write_header(const char *description);
    int  cpp_write_thumbnail();
    int  cpp_write_items();
    int  cpp_write_inventory();
    int  cpp_write_living();
    int  cpp_write_camera();
    int  cpp_write_item_objects();
    int  cpp_chunk_stub();
    int  cpp_read_header(char *level_name, char *script_name, int *unk_a8, float *level_time, char *description,
                         int *version);
    int  cpp_read_items();
    int  cpp_read_inventory();
    int  cpp_read_living();
    int  cpp_read_camera();
    int  cpp_read_item_objects();
    int  cpp_read_level_items();
    int  cpp_read_two_stage();
    int  cpp_read_automap_labels();
    void cpp_set_pending_load(const char *filename, int slot);
    int  cpp_pending_load_length();
    int  cpp_load_pending();
};

// The renamed free functions.
struct s3d_navpoint;
void cpp_cmd_Preparse_scripts();
void cpp_savegame_refresh_object_flags();
void cpp_savegame_refresh_character_flags();
void cpp_level_script_event_flag_clear();
void cpp_game_stage_set(int stage);
int  cpp_game_stage_get();
int  cpp_savegame_location_allowed();
void cpp_cmd_gamestage();
void cpp_cmd_savegame();
void cpp_cmd_loadgame();
void cpp_level_script_select();
int  cpp_level_script_load_steps(const char *level_file);
bool cpp_level_add_navpoint(s3d_navpoint *np);
void cpp_navpoints_reset();
void cpp_script_object_suspend(int index);
void cpp_script_object_resume_index(int index);
void cpp_conversation_execute_action(dialogue_action *action);
char cpp_level_script_use(const char *name);
void cpp_cmd_door_open();
int  cpp_level_script_flag_hash_known(unsigned int hash);
int  cpp_level_script_int_hash_known(unsigned int hash);
int  cpp_name_hash_nocase(const char *name);
int  cpp_quest_find_by_name(const char *name);
void cpp_quest_journal_set_entry(int quest, int value);
int  cpp_quest_get_current_step(int quest);
int  cpp_level_script_find(const char *level_name);
int  cpp_level_script_find_index(int level, const char *script_name);
int  cpp_level_table_find_id(int level);
void cpp_level_format_display_name(char *out, int level);
char *cpp_level_table_display_name(int level);
void cpp_level_ambient_pause_all();
void cpp_level_ambient_unpause_all();
void cpp_cmd_door_close();
void cpp_cmd_door_toggle();

#define RS_LS_CORE_FUNCS 113
#define RS_LS_CORE_COUNT 116
extern "C" unsigned long long rs_ls_core_counters[RS_LS_CORE_COUNT];

#endif
