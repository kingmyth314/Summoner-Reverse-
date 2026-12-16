// engine/rust/characterinfo_rust.h - the Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/characterinfo.md,
// 2026-12-15): the character info unit (game/characterinfo.cpp) also written in Rust
// (src/rust/pathfinding/src/characterinfo.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_CHARACTERINFO (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Rust owns the unit's mutable tables (char_infos, num_char_infos, move_infos, move_info_free_list,
// multi_charinfo_slots, charinfo_cast_spells, charinfo_cast_spells_used; src/rust/notes/characterinfo-design.md):
// characterinfo.cpp defines them only without RUST_CHARACTERINFO, and the declarations of
// engine/characterinfo/characterinfo.h resolve to the Rust statics. With RUST_CHARACTERINFO 60 of the unit's functions
// sit in a window that renames their definition to cpp_<name>; the calls inside the bodies keep the public names,
// which modern/rust_characterinfo.cpp defines. The asserts below hold the byte offsets the Rust uses (64-bit);
// characterinfo.rs carries the same numbers.
#ifndef ENGINE_RUST_CHARACTERINFO_RUST_H
#define ENGINE_RUST_CHARACTERINFO_RUST_H

#include <stddef.h>
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "summoner/player/player.h"
#include "vsdk/os/memory.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"

class TextFile;

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(char_info) == 1160 && alignof(char_info) == 8 && offsetof(char_info, portrait) == 8
              && offsetof(char_info, texture_effect) == 16 && offsetof(char_info, vfx) == 24
              && offsetof(char_info, species) == 32 && offsetof(char_info, checksum) == 36
              && offsetof(char_info, anim_folder) == 40 && offsetof(char_info, anim_class) == 44
              && offsetof(char_info, anim_class_mask) == 48 && offsetof(char_info, max_hp) == 52
              && offsetof(char_info, hp) == 54 && offsetof(char_info, max_ap) == 56 && offsetof(char_info, ap) == 58
              && offsetof(char_info, xp_gained) == 60 && offsetof(char_info, level) == 64
              && offsetof(char_info, attack_radius) == 68 && offsetof(char_info, damage) == 72
              && offsetof(char_info, special_ability) == 76 && offsetof(char_info, special_arg) == 78
              && offsetof(char_info, special_chance) == 80 && offsetof(char_info, reflex_ability) == 84
              && offsetof(char_info, reflex_arg) == 86 && offsetof(char_info, reflex_chance) == 88
              && offsetof(char_info, moves) == 96 && offsetof(char_info, team) == 224 && offsetof(char_info, size) == 228
              && offsetof(char_info, skill) == 232 && offsetof(char_info, up_skill) == 316
              && offsetof(char_info, down_skill) == 317 && offsetof(char_info, right_skill) == 318
              && offsetof(char_info, left_skill) == 319 && offsetof(char_info, alert_sound) == 320
              && offsetof(char_info, resistance) == 336 && offsetof(char_info, num_default_weapons) == 364
              && offsetof(char_info, default_weapons) == 366 && offsetof(char_info, default_weapon_materials) == 372
              && offsetof(char_info, prop_tag) == 380 && offsetof(char_info, prop_tags) == 384
              && offsetof(char_info, prop_tag_bones) == 512 && offsetof(char_info, num_target_points) == 544
              && offsetof(char_info, target_points) == 546 && offsetof(char_info, num_footstep_sets) == 562
              && offsetof(char_info, num_cast_spells) == 564 && offsetof(char_info, footstep_sounds_a) == 568
              && offsetof(char_info, footstep_sounds_b) == 628 && offsetof(char_info, skin) == 688
              && offsetof(char_info, cast_spells) == 696 && offsetof(char_info, fov_range) == 704
              && offsetof(char_info, detection_range) == 708 && offsetof(char_info, speedup_rate) == 712
              && offsetof(char_info, slowdown_rate) == 716 && offsetof(char_info, slow_turn_rate) == 720
              && offsetof(char_info, fast_turn_rate) == 724 && offsetof(char_info, moving_turn_rate) == 728
              && offsetof(char_info, intelligence) == 732 && offsetof(char_info, has_light) == 736
              && offsetof(char_info, light_pos) == 744 && offsetof(char_info, light_color) == 752
              && offsetof(char_info, light_atten) == 764 && offsetof(char_info, flags) == 768
              && offsetof(char_info, head_bone) == 772 && offsetof(char_info, head_height) == 776
              && offsetof(char_info, icon_height) == 780 && offsetof(char_info, alt_textures) == 784
              && offsetof(char_info, alt_index) == 792 && offsetof(char_info, alt_parent) == 800
              && offsetof(char_info, num_drops) == 808 && offsetof(char_info, drop_items) == 812
              && offsetof(char_info, drop_chances) == 880 && offsetof(char_info, num_mp_drops) == 948
              && offsetof(char_info, mp_drop_items) == 952 && offsetof(char_info, mp_drop_chances) == 1020
              && offsetof(char_info, mp_drop_levels) == 1088,
              "characterinfo_rust: char_info");
static_assert(sizeof(move_info) == 104 && alignof(move_info) == 8 && offsetof(move_info, anim_file) == 8
              && offsetof(move_info, anim) == 16 && offsetof(move_info, anim_class) == 20
              && offsetof(move_info, category) == 24 && offsetof(move_info, id) == 28 && offsetof(move_info, variant) == 32
              && offsetof(move_info, triggers) == 36 && sizeof(move_info::triggers[0]) == 8
              && offsetof(move_info, sound) == 64 && offsetof(move_info, next) == 80
              && offsetof(move_info, hit_tag) == 88 && offsetof(move_info, effect) == 96,
              "characterinfo_rust: move_info");
static_assert(sizeof(sound_ref) == 16 && offsetof(sound_ref, handle) == 8 && offsetof(sound_ref, params) == 12,
              "characterinfo_rust: sound_ref");
static_assert(sizeof(multi_charinfo_slot_t) == 1192 && offsetof(multi_charinfo_slot_t, info) == 8
              && offsetof(multi_charinfo_slot_t, textures) == 1168, "characterinfo_rust: multi_charinfo_slot_t");
static_assert(sizeof(skill_info) == 72 && offsetof(skill_info, ap_cost) == 8 && offsetof(skill_info, spell) == 28
              && offsetof(skill_info, display_name) == 32 && offsetof(skill_info, flags) == 40,
              "characterinfo_rust: skill_info");
static_assert(sizeof(chain_skill) == 24 && offsetof(chain_skill, species) == 8 && offsetof(chain_skill, skill) == 12
              && offsetof(chain_skill, slot) == 16 && offsetof(chain_skill, points) == 20, "characterinfo_rust: chain_skill");
static_assert(sizeof(species_info) == 16 && offsetof(species_info, species) == 8 && offsetof(species_info, load) == 12,
              "characterinfo_rust: species_info");
static_assert(offsetof(Mempool, offset) == 12, "characterinfo_rust: Mempool");
static_assert(offsetof(Character, instance) == 808 && offsetof(Character, ap) == 1634 && offsetof(Character, level) == 1636
              && offsetof(Character, cur_anim) == 1840 && offsetof(Character, info) == 1928
              && offsetof(Character, default_prop_tag) == 1940, "characterinfo_rust: Character");
static_assert(offsetof(Character, live_next) == 816 && offsetof(Character, anim_statscreen) == 1620,
              "characterinfo_rust: Character lists");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, char_info) == 16 && offsetof(Player, handle) == 20 && offsetof(Player, default_chain) == 412,
              "characterinfo_rust: Player");
static_assert(offsetof(character_instance, character) == 64 && offsetof(ca_character, num_anims) == 72,
              "characterinfo_rust: character_instance / ca_character");
#pragma clang diagnostic pop
#endif

#define RS_CHARACTERINFO_FUNCS 65
#define RS_CHARACTERINFO_COUNT 72     // the functions, then seven event counters (characterinfo.rs E_*)

// The C++ bodies (the unit's rename windows).
int cpp_move_skip_on_level(char_info *info, move_info *m, bool full_set);
void cpp_characterinfo_load_party(int path_id);
char_info *cpp_characterinfo_parse_table(const char *filename);
move_info *cpp_characterinfo_add_move();
void cpp_move_info_free(move_info *m);
void cpp_sound_ref_parse(TextFile *tf, char_info *info, sound_ref *ref, const char *folder);
void cpp_characterinfo_parse_name(TextFile *tf, char_info *info);
void cpp_characterinfo_parse_resistances(TextFile *tf, char_info *info);
void cpp_living_entity_setup_head(char_info *info, character_instance *ci);
int cpp_charinfo_find_by_name(const char *name);
int cpp_charinfo_find_by_species(int species);
int cpp_summon_find_charinfo(int spell);
const char *cpp_summon_skill_creature_name(int skill);
move_info *cpp_charinfo_find_move_any(char_info *info, int anim, bool loaded_only);
move_info *cpp_charinfo_find_move(char_info *info, int category, int id, bool loaded_only);
move_info *cpp_charinfo_find_move_alt(char_info *info, int category, int variant, bool loaded_only);
int cpp_charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class);
multi_charinfo_slot_t *cpp_multi_charinfo_slot(char_info *info);
float cpp_move_get_trigger_time(move_info *m, int trigger);
bool cpp_skill_is_summon(int skill);
bool cpp_character_can_use_summon(int skill, Character *c);
bool cpp_skill_has_flag8(int skill);
bool cpp_skill_is_combat_special(int skill);
void cpp_charinfo_load_move_anim(char_info *info, ca_character *ca, move_info *m, bool load_sounds, int anim_folder, bool full_set);
void cpp_charinfo_remap_town_moves(char_info *info, bool full_set);
unsigned int cpp_str_hash_nocase_rol6(const char *s);
void cpp_charinfo_mark_anims_loaded(char_info *info);
void cpp_character_reinit_anims(Character *c, int anim_class);
void cpp_charinfo_free_moves(char_info *info);
void cpp_charinfo_mark_anims_unloaded(char_info *info);
void cpp_charinfo_unload_anims(char_info *info);
void cpp_charinfo_page_in_sounds(char_info *info);
const char *cpp_offense_point_name(int i);
void cpp_characterinfo_level_unload(bool reset_player_pool);
float cpp_resistance_level_damage_mult(int level);
int cpp_summon_skill_from_creature_name(const char *name);
int cpp_skill_find_by_display_name(const char *name);
int cpp_charinfo_find_anim(char_info *info, const char *name);
Mempool *cpp_charinfo_select_mempool(int species, int summon);
void cpp_chain_config_set(int species, int slot, int skill);
int cpp_chain_config_get(int species, int slot);
void cpp_chain_points_set(int species, int slot, int points);
int cpp_chain_points_get(int species, int slot);
void cpp_chain_config_reset_defaults();
void cpp_character_set_chain_skill(Player *p, int slot, int skill);
int cpp_character_get_chain_skill(Player *p, int slot);
void cpp_character_cycle_default_chain(Player *p);
void cpp_character_learn_chain_skill(Player *p, int skill, int count);
int cpp_chain_count_unlocked_skills(Player *p);
int cpp_chain_get_unlocked_skill(Player *p, int n);
int cpp_chain_config_find_skill(Player *p, int skill);
int cpp_chain_skill_get_points(Player *p, int skill);
void cpp_chain_skill_set_points(Player *p, int skill, int points);
int cpp_species_is_hero(int species);
char_info *cpp_characterinfo_find_multi_slot(int index);
void cpp_multi_charinfo_slot_release(char_info *info);
void cpp_multi_charinfo_slots_clear();
void *cpp_charinfo_get_multi_appearance(char_info *info);
void cpp_cmd_All_summons();
void cpp_cmd_Quick_combo();
void cpp_characterinfo_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon);
void cpp_level_load_preload(char_info *info, bool load_sounds, int summon, Mempool *pool);
void cpp_characterinfo_alloc_level_buffers();
void cpp_statscreen_load_anim(Character *c, int heavy);
void cpp_statscreen_unload_anim(Character *c);

// The Rust exports (src/rust/pathfinding/src/characterinfo.rs).
extern "C" {
int rs_characterinfo_move_skip_on_level(char_info *info, move_info *m, bool full_set);
void rs_characterinfo_characterinfo_load_party(int path_id);
char_info *rs_characterinfo_characterinfo_parse_table(TextFile *tf, const char *filename);
move_info *rs_characterinfo_characterinfo_add_move();
void rs_characterinfo_move_info_free(move_info *m);
void rs_characterinfo_sound_ref_parse(TextFile *tf, char_info *info, sound_ref *ref, const char *folder);
void rs_characterinfo_characterinfo_parse_name(TextFile *tf, char_info *info);
void rs_characterinfo_characterinfo_parse_resistances(TextFile *tf, char_info *info);
void rs_characterinfo_living_entity_setup_head(char_info *info, character_instance *ci);
int rs_characterinfo_charinfo_find_by_name(const char *name);
int rs_characterinfo_charinfo_find_by_species(int species);
int rs_characterinfo_summon_find_charinfo(int spell);
const char *rs_characterinfo_summon_skill_creature_name(int skill);
move_info *rs_characterinfo_charinfo_find_move_any(char_info *info, int anim, bool loaded_only);
move_info *rs_characterinfo_charinfo_find_move(char_info *info, int category, int id, bool loaded_only);
move_info *rs_characterinfo_charinfo_find_move_alt(char_info *info, int category, int variant, bool loaded_only);
int rs_characterinfo_charinfo_collect_moves(move_info **out, int max, char_info *info, int category, int exclude, int anim_class);
multi_charinfo_slot_t *rs_characterinfo_multi_charinfo_slot(char_info *info);
float rs_characterinfo_move_get_trigger_time(move_info *m, int trigger);
bool rs_characterinfo_skill_is_summon(int skill);
bool rs_characterinfo_character_can_use_summon(int skill, Character *c);
bool rs_characterinfo_skill_has_flag8(int skill);
bool rs_characterinfo_skill_is_combat_special(int skill);
void rs_characterinfo_charinfo_load_move_anim(char_info *info, ca_character *ca, move_info *m, bool load_sounds, int anim_folder, bool full_set);
void rs_characterinfo_charinfo_remap_town_moves(char_info *info, bool full_set);
unsigned int rs_characterinfo_str_hash_nocase_rol6(const char *s);
void rs_characterinfo_charinfo_mark_anims_loaded(char_info *info);
void rs_characterinfo_character_reinit_anims(Character *c, int anim_class);
void rs_characterinfo_charinfo_free_moves(char_info *info);
void rs_characterinfo_charinfo_mark_anims_unloaded(char_info *info);
void rs_characterinfo_charinfo_unload_anims(char_info *info);
void rs_characterinfo_charinfo_page_in_sounds(char_info *info);
const char *rs_characterinfo_offense_point_name(int i);
void rs_characterinfo_characterinfo_level_unload(bool reset_player_pool);
float rs_characterinfo_resistance_level_damage_mult(int level);
int rs_characterinfo_summon_skill_from_creature_name(const char *name);
int rs_characterinfo_skill_find_by_display_name(const char *name);
int rs_characterinfo_charinfo_find_anim(char_info *info, const char *name);
Mempool *rs_characterinfo_charinfo_select_mempool(int species, int summon);
void rs_characterinfo_chain_config_set(int species, int slot, int skill);
int rs_characterinfo_chain_config_get(int species, int slot);
void rs_characterinfo_chain_points_set(int species, int slot, int points);
int rs_characterinfo_chain_points_get(int species, int slot);
void rs_characterinfo_chain_config_reset_defaults();
void rs_characterinfo_character_set_chain_skill(Player *p, int slot, int skill);
int rs_characterinfo_character_get_chain_skill(Player *p, int slot);
void rs_characterinfo_character_cycle_default_chain(Player *p);
void rs_characterinfo_character_learn_chain_skill(Player *p, int skill, int count);
int rs_characterinfo_chain_count_unlocked_skills(Player *p);
int rs_characterinfo_chain_get_unlocked_skill(Player *p, int n);
int rs_characterinfo_chain_config_find_skill(Player *p, int skill);
int rs_characterinfo_chain_skill_get_points(Player *p, int skill);
void rs_characterinfo_chain_skill_set_points(Player *p, int skill, int points);
int rs_characterinfo_species_is_hero(int species);
char_info *rs_characterinfo_characterinfo_find_multi_slot(int index);
void rs_characterinfo_multi_charinfo_slot_release(char_info *info);
void rs_characterinfo_multi_charinfo_slots_clear();
void *rs_characterinfo_charinfo_get_multi_appearance(char_info *info);
void rs_characterinfo_cmd_All_summons();
void rs_characterinfo_cmd_Quick_combo();
void rs_characterinfo_characterinfo_load_party_anims(char_info *info, int anim_class, bool load_sounds, int summon);
void rs_characterinfo_level_load_preload(char_info *info, bool load_sounds, int summon, Mempool *pool);
void rs_characterinfo_characterinfo_alloc_level_buffers();
void rs_characterinfo_statscreen_load_anim(Character *c, int heavy);
void rs_characterinfo_statscreen_unload_anim(Character *c);
}
extern "C" {
extern unsigned long long rs_characterinfo_counters[RS_CHARACTERINFO_COUNT];
extern const long long rs_characterinfo_layout[10];
}

#endif
