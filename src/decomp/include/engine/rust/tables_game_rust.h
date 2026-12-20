// engine/rust/tables_game_rust.h - the Rust port, round 12 (2026-12-20): the module tables_game, the table parsers of
// the game's records (conversations, items, materials, spells, experience, credits, surfaces, music and feedback,
// sounds, boss attacks). Not original code. Notes: src/rust/notes/tables_game.md. Used by the eight units (their rename
// windows and their data tables), the glue modern/rust_tables_game.cpp and the difftest
// (src/rust/pathfinding/src/tables_game/difftest.cpp).
//
// - The C++ reference bodies: cpp_<name> (conversation::parse_table: conversation_tg_cpp::cpp_parse_table).
// - The data stays the C++'s. gamesound.cpp's file statics are reached through one table of pointers
//   (tables_game_gs_d); the globals by their names.
// - The x64 layouts the Rust reads by offset are asserted at the end of this file (the same numbers are constants in
//   src/rust/pathfinding/src/tables_game.rs).
#ifndef ENGINE_RUST_TABLES_GAME_RUST_H
#define ENGINE_RUST_TABLES_GAME_RUST_H

#include <stddef.h>
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/parse/parse.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/ai/boss_ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/conversation.h"

// ---- Function indices (the Rust's counters use the same order) --------------------------------------------------------
enum {
    TG_F_BOSS_AI_PARSE_TABLE, TG_F_MUSIC_FEEDBACK_PARSE_TABLES, TG_F_SURFACES_PARSE_TABLE, TG_F_ITEMS_PARSE_TABLE,
    TG_F_MATERIALS_PARSE_TABLE, TG_F_CREDITS_PARSE_TABLE, TG_F_SPELLS_PARSE_TABLE, TG_F_CONVERSATION_PARSE_TABLE,
    TG_F_EXPERIENCE_PARSE_TABLE, TG_F_SOUNDS_PARSE_TABLE,
    TG_F_COUNT
};

// ---- The C++ reference bodies (the rename windows of the units) ------------------------------------------------------
void cpp_boss_ai_parse_table(const char *filename, int num_stages, boss_attack table[][BOSS_MAX_OFFENSE_POINTS],
                             int num_offense_points);
void cpp_music_feedback_parse_tables();
void cpp_surfaces_parse_table(const char *level_name);
void cpp_items_parse_table();
void cpp_materials_parse_table();
void cpp_credits_parse_table();
void cpp_spells_parse_table();
void cpp_experience_parse_table();
void cpp_sounds_parse_table();
struct conversation_tg_cpp : conversation {
    int cpp_parse_table(const char *script_name);
};

// ---- gamesound.cpp's file statics (defined in the unit under RUST_TABLES_GAME) --------------------------------------
struct tables_game_gs_data {
    const char **surface_type_names;     // [5]
    surface_type *surface_types;         // [MAX_SURFACE_TYPES]
    int *num_surface_types;
    const char **feedback_event_names;   // [MAX_FEEDBACK_EVENTS]
    ubyte *feedback_first_sound;         // [MAX_FEEDBACK_PARTY][MAX_FEEDBACK_EVENTS]
    ubyte *feedback_sound_count;
    ubyte *feedback_chance;
    unsigned int *num_feedback_sounds;
    int *feedback_sounds;                // [MAX_FEEDBACK_SOUNDS]
};
static_assert(sizeof(tables_game_gs_data) == 9 * sizeof(void *), "tables_game_gs_data: the Rust mirrors it field by field");
extern "C" const tables_game_gs_data tables_game_gs_d;
// new_credits.cpp's wrap widths ([3]) and the dialogue table unit's five stored action names ("AdjustXP" .. "Lose Item").
extern "C" const int *const tables_game_credits_text_width;
extern "C" const char *const tables_game_dlg_names[5];

// ---- The Rust (src/rust/pathfinding/src/tables_game.rs) -------------------------------------------------------------
// Each body parses into a TextFile its caller constructed (and destroys after); the glue keeps the frame (the File /
// TextFile / NoRlsAllocPool locals and their destructors) until the frame-object device of round 12 is used.
extern "C" {
extern unsigned long long rs_tables_game_counters[TG_F_COUNT];
void rs_tables_game_boss_ai_parse_table(TextFile *tf, const char *filename, int num_stages, boss_attack *table,
                                        int num_offense_points);
void rs_tables_game_music_feedback_parse_tables(TextFile *tf);
void rs_tables_game_surfaces_parse_table(File *file, TextFile *tf, const char *level_name);
void rs_tables_game_items_parse_table(TextFile *tf);
void rs_tables_game_materials_parse_table(TextFile *tf);
void rs_tables_game_credits_parse_table(TextFile *tf, TextFilePosition *pos);
void rs_tables_game_spells_parse_table(TextFile *tf);
int rs_tables_game_conversation_parse_table(conversation *self, TextFile *tf, NoRlsAllocPool *pending_pool,
                                            char *pending_buffer, NoRlsAllocPool *ext_pool, char *ext_buffer,
                                            NoRlsAllocPool *speaker_pool, char *speaker_buffer, const char *script_name);
void rs_tables_game_experience_parse_table(TextFile *tf);
void rs_tables_game_sounds_parse_table(TextFile *tf);
// The frames in Rust (helper_a's device 1), used when RUST_FILE_OBJECTS and RUST_ALLOCATORS are on.
void rs_tables_game_frame_boss_ai_parse_table(const char *filename, int num_stages, boss_attack *table, int num_offense_points);
void rs_tables_game_frame_music_feedback_parse_tables();
void rs_tables_game_frame_surfaces_parse_table(const char *level_name);
void rs_tables_game_frame_items_parse_table();
void rs_tables_game_frame_materials_parse_table();
void rs_tables_game_frame_credits_parse_table();
void rs_tables_game_frame_spells_parse_table();
int rs_tables_game_frame_conversation_parse_table(conversation *self, const char *script_name);
void rs_tables_game_frame_experience_parse_table();
void rs_tables_game_frame_sounds_parse_table();
}

// ---- The x64 layouts the Rust reads by offset (tables_game.rs, "Layouts") ------------------------------------------
#ifdef _WIN64
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, kind) == 0x8 && offsetof(ItemType, material) == 0xc &&
              offsetof(ItemType, model) == 0x10 && offsetof(ItemType, mesh) == 0x18 && offsetof(ItemType, animation) == 0x20 &&
              offsetof(ItemType, value) == 0x28 && offsetof(ItemType, slot) == 0x2c && offsetof(ItemType, skill_mods) == 0x30 &&
              offsetof(ItemType, resist_mods) == 0x50 && offsetof(ItemType, stat_mods) == 0x70 &&
              offsetof(ItemType, status_effects) == 0x80 && offsetof(ItemType, ap_regen) == 0x8c &&
              offsetof(ItemType, charge_effect) == 0x90 && offsetof(ItemType, flags) == 0x98 && offsetof(ItemType, bitmap) == 0x9a &&
              offsetof(ItemType, render_mask) == 0x9c && offsetof(ItemType, restricted) == 0xa3, "ItemType (tables_game.rs IT_*)");
static_assert(offsetof(ItemType, damage) == 0xa8 && offsetof(ItemType, weapon_flags) == 0xaa && offsetof(ItemType, weapon_skill) == 0xac &&
              offsetof(ItemType, speed) == 0xb0 && offsetof(ItemType, attack_radius) == 0xb4 && offsetof(ItemType, weight) == 0xb8 &&
              offsetof(ItemType, drop_tag1) == 0xbc && offsetof(ItemType, drop_tag2) == 0xc0 &&
              offsetof(ItemType, render_distance) == 0xc4 && offsetof(ItemType, weapon_class) == 0xc8 &&
              offsetof(ItemType, damage_type) == 0xcc && offsetof(ItemType, elemental_damage) == 0xd0 &&
              offsetof(ItemType, weapon_triggered_effect) == 0xd8 && offsetof(ItemType, armour_textures) == 0xa8 &&
              sizeof(((ItemType *)0)->armour_textures[0][0][0]) == 4 && offsetof(ItemType, armour_speed) == 0x128 &&
              offsetof(ItemType, armour_weight) == 0x12c && offsetof(ItemType, protection) == 0x130 &&
              offsetof(ItemType, armour_triggered_effect) == 0x138 && offsetof(ItemType, description) == 0x140, "ItemType (weapon / armour)");
static_assert(sizeof(item_mod) == 8 && sizeof(item_stat_mod) == 8 && sizeof(item_charge_effect) == 0x18 &&
              offsetof(item_charge_effect, max_charges) == 4 && offsetof(item_charge_effect, _unk08) == 8 &&
              offsetof(item_charge_effect, _unk0c) == 0xc && offsetof(item_charge_effect, self_only) == 0x10 &&
              offsetof(item_charge_effect, disposable) == 0x14 && sizeof(item_triggered_effect) == 0xc &&
              offsetof(item_triggered_effect, chance) == 4 && offsetof(item_triggered_effect, value) == 8, "item records");
static_assert(sizeof(material) == 0x14 && offsetof(material, damage_mult) == 4 && offsetof(material, weight_mult) == 8 &&
              offsetof(material, speed_mult) == 0xc && offsetof(material, protection_mult) == 0x10, "material");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, index) == 4 && offsetof(spell_info, name) == 8 &&
              offsetof(spell_info, cast_effect) == 0x10 && offsetof(spell_info, cast_sound) == 0x18 &&
              offsetof(spell_info, hit_effect) == 0x28 && offsetof(spell_info, hit_sound) == 0x30 &&
              offsetof(spell_info, preloaded_hit_effect) == 0x40 && offsetof(spell_info, misc_effect) == 0x48 &&
              offsetof(spell_info, misc_sound) == 0x50 && offsetof(spell_info, banish_effect) == 0x60 &&
              offsetof(spell_info, variation) == 0x78 && offsetof(spell_info, cost) == 0x7c && offsetof(spell_info, skill) == 0x80 &&
              offsetof(spell_info, hit_chance) == 0x84 && offsetof(spell_info, die) == 0x88 && offsetof(spell_info, duration) == 0x8c &&
              offsetof(spell_info, recovery_time) == 0x8e && offsetof(spell_info, ai_recovery_time) == 0x90 &&
              offsetof(spell_info, loop_time) == 0x92 && offsetof(spell_info, emerge_time) == 0x94 &&
              offsetof(spell_info, distance) == 0x98 && offsetof(spell_info, flags) == 0x9c && offsetof(spell_info, damage_type) == 0xa0 &&
              offsetof(spell_info, target_radius) == 0xa4, "spell_info");
static_assert(sizeof(spell_group) == 0x10 && offsetof(spell_group, first) == 8 && sizeof(spell_effect) == 0x34, "spell_group / spell_effect");
static_assert(sizeof(boss_attack) == 0x20 && offsetof(boss_attack, range_min) == 4 && offsetof(boss_attack, range_max) == 8 &&
              offsetof(boss_attack, cos_max_angle) == 0xc && offsetof(boss_attack, enabled) == 0x10 &&
              offsetof(boss_attack, spell) == 0x14 && offsetof(boss_attack, variation) == 0x18 && offsetof(boss_attack, flags) == 0x1c,
              "boss_attack");
static_assert(sizeof(xp_level) == 0x18 && sizeof(surface_type) == 8 && sizeof(music_track) == 0x10 &&
              offsetof(music_track, filename) == 8, "xp_level / surface_type / music_track");
static_assert(sizeof(NoRlsAllocPool) == 0x30 && sizeof(TextFilePosition) == 0x10, "pools");
static_assert(sizeof(conversation_speaker) == 0x30 && offsetof(conversation_speaker, flags) == 8 &&
              offsetof(conversation_speaker, move_in_time) == 0xa && offsetof(conversation_speaker, move_out_time) == 0xc &&
              offsetof(conversation_speaker, name) == 0x10 && offsetof(conversation_speaker, topics) == 0x18 &&
              offsetof(conversation_speaker, greeting) == 0x28, "conversation_speaker");
static_assert(sizeof(conversation_topic) == 0x88 && offsetof(conversation_topic, flags) == 8 && offsetof(conversation_topic, name) == 0x10 &&
              offsetof(conversation_topic, lines) == 0x20, "conversation_topic");
static_assert(sizeof(conversation_line) == 0x28 && sizeof(dialogue_action) == 0x20 && offsetof(dialogue_action, flag) == 4 &&
              sizeof(((dialogue_action *)0)->flag) == 4 && offsetof(dialogue_action, value) == 0xc, "conversation_line / dialogue_action");
static_assert(sizeof(conversation_topic_ref) == 0x18 && offsetof(conversation_topic_ref, speaker) == 8 &&
              offsetof(conversation_topic_ref, next) == 0x10 && sizeof(conversation_quest_ref) == 0x10 &&
              offsetof(conversation_quest_ref, next) == 8 && sizeof(conversation_speaker_ref) == 0x10 &&
              offsetof(conversation_speaker_ref, next) == 8, "conversation refs");
static_assert(offsetof(conversation, names) == 0 && offsetof(conversation, pool) == 0x420, "conversation");
static_assert(sizeof(species_info) == 0x10 && offsetof(species_info, species) == 8, "species_info");
#endif

#endif // ENGINE_RUST_TABLES_GAME_RUST_H
