// engine/rust/spells_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/spells.md, 2026-12-15):
// the spells unit (game/spells.cpp) also written in Rust (src/rust/pathfinding/src/spells.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_SPELLS (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_SPELLS 36 of the unit's functions sit in a window that renames their definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_spells.cpp defines (forwarding to the Rust export
// rs_spells_<name>, or with RUST_SPELLS_CHECK running both sides for the check-mode functions). Left in C++:
// spells_parse_table (a TextFile local, whose destructor closes the file), spell_spawn_creature (four Character list
// heads, constructed and destroyed), spell_cast_execute (its `spell_vec where` has a destructor, D5508), the
// spell_vec members and the static initialisers. The unit has no member functions to port, so no derived class.
//
// The data stays C++'s; the Rust reaches it by its plain names. Every call out of the unit goes through the extern "C"
// shims rs_spells_cb_* of the glue, except the C runtime's _stricmp, strcmp, sprintf and printf. The asserts below
// hold the byte offsets the Rust uses (64-bit); spells.rs carries the same numbers.
#ifndef ENGINE_RUST_SPELLS_RUST_H
#define ENGINE_RUST_SPELLS_RUST_H

#include <stddef.h>
#include "engine/spells/spells.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/ai/ai.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/rendering/levelrender.h"
#include "summoner/player/player.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, base_max_hp) == 0x658
              && offsetof(Character, hp) == 0x65c && offsetof(Character, ap) == 0x662
              && offsetof(Character, level) == 0x664 && offsetof(Character, move_fx) == 0x670
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, info) == 0x788 && offsetof(Character, equipment) == 0x7c8,
              "spells_rust: Character");
static_assert(offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, emerge_move) == 0x1b4
              && offsetof(ai_state, disable_timer) == 0x1c0 && offsetof(ai_state, group) == 0x1c8
              && offsetof(living_combat, chain_count) == 0x2c, "spells_rust: ai_state / living_combat");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, species) == 0x20
              && offsetof(char_info, special_arg) == 0x4e && offsetof(char_info, reflex_arg) == 0x56
              && offsetof(char_info, flags) == 0x300, "spells_rust: char_info");
static_assert(sizeof(skill_info) == 0x48 && offsetof(skill_info, hp_share) == 0x10 && offsetof(skill_info, spell) == 0x1c
              && offsetof(skill_info, flags) == 0x28, "spells_rust: skill_info");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, char_info) == 0x10 && offsetof(Player, handle) == 0x14
              && offsetof(Player, flags) == 0x18 && offsetof(Player, mp_owner) == 0x20
              && offsetof(Player, lent_max_hp) == 0x190, "spells_rust: Player");
static_assert(offsetof(ai_group, num_enemies) == 0x1c && offsetof(ai_group, enemies) == 0x20, "spells_rust: ai_group");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, charge_effect) == 0x90
              && offsetof(ItemType, weapon_triggered_effect) == 0xd8 && offsetof(ItemType, armour_triggered_effect) == 0x138
              && offsetof(item_triggered_effect, value) == 0x8 && offsetof(item_charge_effect, _unk0c) == 0xc
              && offsetof(item_info, type) == 0x8, "spells_rust: ItemType / item effects / item_info");
static_assert(offsetof(character_instance, _unkb4) == 0xcc, "spells_rust: character_instance");
static_assert(sizeof(effect_object) == 0x130 && offsetof(effect_object, pos) == 0x1c && offsetof(effect_object, orient) == 0x48
              && offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, spell) == 0xc4
              && offsetof(effect_object, source) == 0xc8 && offsetof(effect_object, caster) == 0xcc
              && offsetof(effect_object, owner) == 0xd0 && offsetof(effect_object, timer) == 0xf8
              && offsetof(effect_object, avoid_area) == 0x11c && offsetof(effect_object, spell_effect) == 0x128,
              "spells_rust: effect_object");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, index) == 0x4 && offsetof(spell_info, name) == 0x8
              && offsetof(spell_info, cast_effect) == 0x10 && offsetof(spell_info, cast_sound) == 0x18
              && offsetof(spell_info, hit_effect) == 0x28 && offsetof(spell_info, hit_sound) == 0x30
              && offsetof(spell_info, preloaded_hit_effect) == 0x40 && offsetof(spell_info, misc_effect) == 0x48
              && offsetof(spell_info, misc_sound) == 0x50 && offsetof(spell_info, banish_sound) == 0x68
              && offsetof(spell_info, variation) == 0x78 && offsetof(spell_info, hit_chance) == 0x84
              && offsetof(spell_info, die) == 0x88 && offsetof(spell_info, loop_time) == 0x92
              && offsetof(spell_info, emerge_time) == 0x94 && offsetof(spell_info, distance) == 0x98
              && offsetof(spell_info, flags) == 0x9c && offsetof(spell_info, damage_type) == 0xa0
              && offsetof(spell_info, target_radius) == 0xa4, "spells_rust: spell_info");
static_assert(sizeof(sound_ref) == 0x10 && offsetof(sound_ref, handle) == 0x8 && offsetof(sound_ref, params) == 0xc,
              "spells_rust: sound_ref");
static_assert(sizeof(spell_group) == 0x10 && sizeof(spell_missile) == 0x34 && offsetof(spell_missile, orient) == 4
              && offsetof(spell_missile, pos) == 0x28 && sizeof(spell_effect) == 0x34 && sizeof(spell_cast_params) == 0x34,
              "spells_rust: spell_group / spell_missile / spell_effect / spell_cast_params");
static_assert(sizeof(spell_hit) == 0x60 && offsetof(spell_hit, item) == 0x20 && offsetof(spell_hit, power) == 0x28,
              "spells_rust: spell_hit (its parameters at +0x2c, D27465)");
static_assert(sizeof(spell_cast_request) == 0x68 && offsetof(spell_cast_request, target) == 0xc
              && offsetof(spell_cast_request, target_pos) == 0x10 && offsetof(spell_cast_request, layer) == 0x18
              && offsetof(spell_cast_request, _unk14) == 0x1c && offsetof(spell_cast_request, source_type) == 0x20
              && offsetof(spell_cast_request, _unk1c) == 0x24 && offsetof(spell_cast_request, params) == 0x30,
              "spells_rust: spell_cast_request");
static_assert(sizeof(avoid_area_desc) == 0x30 && sizeof(lobj_ray) == 0x4c && sizeof(lobj_hit) == 0x2c
              && offsetof(lobj_hit, t) == 4 && sizeof(matrix) == 0x24 && sizeof(vector3) == 0xc,
              "spells_rust: avoid_area_desc / lobj_ray / lobj_hit / matrix");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_SPELLS_COUNT 36

// The C++ bodies (the unit under RUST_SPELLS).
void cpp_spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref);
void cpp_spells_free_strings();
void cpp_spells_reset_runtime();
int  cpp_spell_find_by_name(const char *name);
int  cpp_spell_find_by_cast_id(int id);
int  cpp_spell_get_group(int spell);
const char *cpp_spell_get_cast_effect(int spell);
const char *cpp_spell_get_effect_1c(int spell);
const char *cpp_spell_get_hit_effect(int spell);
int  cpp_damage_type_to_status(int spell);
float cpp_status_effect_modifier(int status, int level);
int  cpp_spell_get_duration_ms(int spell, int level);
int  cpp_status_effect_duration(int status);
spell_cast_params cpp_spell_prepare_cast(Character *caster, int spell, int target, ItemType *item, int source_type,
                                         float power);
void cpp_spell_compute_resist(float *out_magic_resist, float *out_resist, int spell, Character *caster,
                              Character *target, int power, int source_type);
void cpp_spell_cast_launch_effects(spell_cast_request *req);
bool cpp_spell_effect_pool_full();
void cpp_spell_play_cast_sound(int spell, Character *c);
void cpp_spell_play_hit_sound(int spell, const vector3 *pos);
void cpp_spell_play_sound_34(int spell, const vector3 *pos);
int  cpp_spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient);
void cpp_spell_find_ground_points(vector3 *out, int first, int last, effect_object *fx);
bool cpp_spell_probe_ground_point(effect_object *fx, int node, vector3 *point);
void cpp_spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient);
int  cpp_spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient);
int  cpp_spell_missile_remove(int handle);
void cpp_spell_launch_missile(Character *caster, int handle);
int  cpp_spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                            const matrix *orient);
void cpp_summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing);
void cpp_summon_dismiss(int handle);
float cpp_spell_target_value(Character *target, int spell);
float cpp_spell_roll_amount(Character *target, int spell, int count, int die, float resist);
spell_effect *cpp_spell_effect_add(const spell_effect *rec);
spell_effect *cpp_spell_effect_alloc();
void cpp_spell_effect_free(spell_effect *e);
void cpp_cmd_summon();

// The Rust exports (src/rust/pathfinding/src/spells.rs).
extern "C" {
extern unsigned long long rs_spells_counters[RS_SPELLS_COUNT];
void rs_spells_spells_parse_sound(TextFile *tf, spell_info *spell, sound_ref *ref);
void rs_spells_spells_free_strings();
void rs_spells_spells_reset_runtime();
int  rs_spells_spell_find_by_name(const char *name);
int  rs_spells_spell_find_by_cast_id(int id);
int  rs_spells_spell_get_group(int spell);
const char *rs_spells_spell_get_cast_effect(int spell);
const char *rs_spells_spell_get_effect_1c(int spell);
const char *rs_spells_spell_get_hit_effect(int spell);
int  rs_spells_damage_type_to_status(int spell);
float rs_spells_status_effect_modifier(int status, int level);
int  rs_spells_spell_get_duration_ms(int spell, int level);
int  rs_spells_status_effect_duration(int status);
void rs_spells_spell_prepare_cast(spell_cast_params *out, Character *caster, int spell, int target, ItemType *item,
                                  int source_type, float power);
void rs_spells_spell_compute_resist(float *out_magic_resist, float *out_resist, int spell, Character *caster,
                                    Character *target, int power, int source_type);
void rs_spells_spell_cast_launch_effects(spell_cast_request *req);
bool rs_spells_spell_effect_pool_full();
void rs_spells_spell_play_cast_sound(int spell, Character *c);
void rs_spells_spell_play_hit_sound(int spell, const vector3 *pos);
void rs_spells_spell_play_sound_34(int spell, const vector3 *pos);
int  rs_spells_spell_place_ground_effect(int spell, int caster, const vector3 *pos, int owner, const matrix *orient);
void rs_spells_spell_find_ground_points(vector3 *out, int first, int last, effect_object *fx);
bool rs_spells_spell_probe_ground_point(effect_object *fx, int node, vector3 *point);
void rs_spells_spell_effect_obj_set_timer(int caster, int handle, const vector3 *pos, int owner, const matrix *orient);
int  rs_spells_spell_spawn_hit_fx(int caster, const vector3 *pos, int owner, const matrix *orient);
int  rs_spells_spell_missile_remove(int handle);
void rs_spells_spell_launch_missile(Character *caster, int handle);
int  rs_spells_spell_fire_missile(int spell, int missile, Character *caster, Character *target, const vector3 *start,
                                  const matrix *orient);
void rs_spells_summon_create(Character *caster, vector3 *pos, int layer, int spell, int existing);
void rs_spells_summon_dismiss(int handle);
float rs_spells_spell_target_value(Character *target, int spell);
float rs_spells_spell_roll_amount(Character *target, int spell, int count, int die, float resist);
spell_effect *rs_spells_spell_effect_add(const spell_effect *rec);
spell_effect *rs_spells_spell_effect_alloc();
void rs_spells_spell_effect_free(spell_effect *e);
void rs_spells_cmd_summon();
}

#endif
