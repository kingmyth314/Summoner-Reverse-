// engine/rust/combat_rust.h - round 1 of the parallel Rust port (docs/future/rust-port.md, 2026-12-13): the melee
// combat unit (game/combat.cpp) also written in Rust (src/rust/pathfinding/src/combat.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_COMBAT (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Most of the unit's functions are members of living_combat, and a member cannot be renamed by a macro without
// changing its class (engine/combat/combat.h, not this module's file). So instead of the pathfinding modules'
// rename windows, each of the 58 ported functions opens with a hook under RUST_COMBAT:
//     RC_HOOK(RC_<NAME>, return rc_<name>(this, ...);)
// rc_divert() says whether the call goes to the glue (modern/rust_combat.cpp) or runs the C++ body below the hook:
//   --rust:       always to the glue, which calls the Rust export rs_combat_<name>;
//   --rust-check: to the glue for an outermost call; the glue then runs the C++ body (rc_depth > 0, or the one-shot
//                 rc_body_once for a trace-only function) and, for the functions that can run twice, the Rust, and
//                 compares. The C++ body's own calls keep the public names, so they reach the hook again and run the
//                 C++ body while a comparison is open.
// Without RUST_COMBAT the hook lines are not compiled: the unit's text is the byte-matched one.
#ifndef ENGINE_RUST_COMBAT_RUST_H
#define ENGINE_RUST_COMBAT_RUST_H

#include <stddef.h>
#include "engine/combat/combat.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "engine/ai/ai.h"
#include "summoner/multi/multi.h"

// The 64-bit layouts src/rust/pathfinding/src/combat.rs assumes (it asserts the living_combat mirror; the other
// types it reaches by these offsets).
#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(living_combat) == 104 && offsetof(living_combat, opponent) == 16 && offsetof(living_combat, state) == 32
              && offsetof(living_combat, chain_learn) == 40 && offsetof(living_combat, attack_turn) == 56
              && offsetof(living_combat, defense_move) == 64 && offsetof(living_combat, hits) == 84
              && offsetof(living_combat, backstab_full) == 100, "combat_rust: living_combat");
static_assert(offsetof(Character, type) == 24 && offsetof(Character, pos) == 28 && offsetof(Character, orient) == 72
              && offsetof(Character, handle) == 144 && offsetof(Character, instance) == 808
              && offsetof(Character, live_next) == 816 && offsetof(Character, flags) == 832 && offsetof(Character, ai) == 840
              && offsetof(Character, combat) == 1448 && offsetof(Character, hp) == 1628 && offsetof(Character, ap) == 1634
              && offsetof(Character, level) == 1636 && offsetof(Character, ground_hit) == 1760
              && offsetof(Character, ground_lobj) == 1772 && offsetof(Character, ground_face) == 1774
              && offsetof(Character, layer) == 1776 && offsetof(Character, loco_blend) == 1804
              && offsetof(Character, cur_move) == 1848 && offsetof(Character, pos_mod_text) == 1880
              && offsetof(Character, pos_mod_text_timer) == 1888 && offsetof(Character, info) == 1928
              && offsetof(Character, equipment) == 1992, "combat_rust: Character");
static_assert(sizeof(matrix) == 36 && offsetof(matrix, fvec) == 24 && sizeof(matrix43) == 48, "combat_rust: matrix");
static_assert(offsetof(ai_state, flags) == 88 && offsetof(ai_state, target) == 104 && offsetof(ai_state, _unk7c) == 132
              && offsetof(ai_state, emerge_move) == 436, "combat_rust: ai_state");
static_assert(offsetof(char_info, species) == 32 && offsetof(char_info, attack_radius) == 68 && offsetof(char_info, damage) == 72
              && offsetof(char_info, special_ability) == 76 && offsetof(char_info, special_chance) == 80
              && offsetof(char_info, reflex_ability) == 84 && offsetof(char_info, reflex_chance) == 88
              && offsetof(char_info, size) == 228 && offsetof(char_info, _unk168) == 512 && offsetof(char_info, skin) == 688
              && offsetof(char_info, flags) == 768, "combat_rust: char_info");
static_assert(offsetof(item_info, type) == 8 && offsetof(ItemType, kind) == 8 && offsetof(ItemType, material) == 12
              && offsetof(ItemType, mesh) == 24 && offsetof(ItemType, damage) == 168 && offsetof(ItemType, weapon_skill) == 172
              && offsetof(ItemType, weapon_class) == 200 && offsetof(ItemType, damage_type) == 204
              && offsetof(ItemType, elemental_damage) == 208 && offsetof(ItemType, weapon_triggered_effect) == 216
              && offsetof(ItemType, protection) == 304 && offsetof(ItemType, armour_triggered_effect) == 312,
              "combat_rust: item_info / ItemType");
static_assert(offsetof(item_triggered_effect, spell) == 0 && offsetof(item_triggered_effect, chance) == 4
              && sizeof(material) == 20 && offsetof(material, damage_mult) == 4 && offsetof(material, protection_mult) == 16,
              "combat_rust: item_triggered_effect / material");
static_assert(offsetof(move_info, category) == 24 && offsetof(move_info, id) == 28 && offsetof(move_info, variant) == 32
              && offsetof(move_info, hit_tag) == 88, "combat_rust: move_info");
static_assert(sizeof(spell_info) == 168 && offsetof(spell_info, flags) == 156 && offsetof(mp_player, flags) == 24,
              "combat_rust: spell_info / mp_player");
static_assert(sizeof(bool) == 1, "combat_rust: Super_power is a u8 in Rust");
#pragma clang diagnostic pop
#endif

// The ported functions, in the order of rs_combat_counters (combat.rs F_*).
enum rc_fn {
    RC_SEND_NET, RC_RESET, RC_PLAY_ATTACK, RC_PLAY_SPECIAL, RC_PLAY_FLINCH_SECONDARY, RC_PLAY_FLINCH, RC_PICK_PARRY,
    RC_PICK_DODGE, RC_QUEUE_COUNTER_ATTACK, RC_PLAY_DEFENSE, RC_FIRE_WEAPON_MISSILE, RC_ATTACK_RATING, RC_WEAPON_SKILL,
    RC_HAS_WEAPON_SKILL, RC_SPEED_SHARE, RC_AI_CHOOSE_SPECIAL, RC_PICK_ATTACK_MOVE, RC_BEGIN_ATTACK,
    RC_BEGIN_ATTACK_THUNK, RC_RANGED_ATTACK, RC_TEST_DEFENSE, RC_RESOLVE_HIT_VS, RC_ROLL_DEFENSE, RC_PLAY_SKILL_ATTACK,
    RC_RESOLVE_EXCHANGE, RC_DEFENSE_IN_TIME, RC_POSITION_MODIFIER, RC_GET_PROTECTION, RC_MELEE_DAMAGE,
    RC_APPLY_MELEE_HIT, RC_WEAPON_TAG_POSITION, RC_BONE_WORLD_MATRIX, RC_SPAWN_HIT_VFX, RC_PLAY_WEAPON_HIT_SOUND,
    RC_CHAIN_CHECK_WINDOW, RC_UPDATE_EXCHANGE, RC_SPAWN_SPARK_VFX, RC_UPDATE_ATTACK, RC_UPDATE_RANGED,
    RC_TRIGGER_SPECIAL_ABILITY, RC_TRIGGER_REFLEX_ABILITY, RC_UPDATE_SPECIAL, RC_BREAK_PARALYSIS, RC_RESOLVE_HIT,
    RC_FLINCH_IF_IDLE, RC_SET_OWNER, RC_GET_TARGET, RC_SET_TARGET, RC_UPDATE, RC_UPDATE_BOSS_ATTACK,
    RC_APPLY_NET_EXCHANGE, RC_IS_BUSY, RC_SET_38, RC_BLOOD_SPLOT_PLACE, RC_SPAWN_BLOOD, RC_SET_SPECIAL_SKILL,
    RC_GET_SPECIAL_SKILL, RC_SET_40, RC_COUNT
};
#define RS_COMBAT_COUNTERS 58
static_assert(RC_COUNT == RS_COMBAT_COUNTERS, "combat_rust: one counter per ported function");
extern "C" unsigned long long rs_combat_counters[RS_COMBAT_COUNTERS];

// The hook (see the top). rc_divert counts the C++ body's runs when it says no.
bool rc_divert(int f);
#ifdef RUST_COMBAT_RETIRED   // link-build --retire combat: every hook returns at once, so the C++ body behind it is not compiled in
#define RC_HOOK(f, ...) { __VA_ARGS__ }
#else
#define RC_HOOK(f, ...) if (rc_divert(f)) { __VA_ARGS__ }
#endif

#ifdef RUST_COMBAT_CHECK
// The unit's direct rand() / frand() calls under RUST_COMBAT_CHECK (game/combat.cpp #defines them to these): the
// values the C++ reference of a compared call draws are recorded, and the Rust side gets the same values (rsc_rand),
// so the CRT's rand state advances once, as in the C++ build.
int rc_rand();
float rc_frand();
#endif

// The glue's entry points (modern/rust_combat.cpp), one per ported function.
void rc_send_net(living_combat *self, bool state_arg, bool special);
void rc_reset(living_combat *self);
void rc_play_attack(living_combat *self, move_info *m);
void rc_play_special(living_combat *self, move_info *m);
void rc_play_flinch_secondary(living_combat *self, int variant);
void rc_play_flinch(living_combat *self, int variant);
void rc_pick_parry(living_combat *self);
void rc_pick_dodge(living_combat *self);
void rc_queue_counter_attack(living_combat *self);
void rc_play_defense(living_combat *self);
bool rc_fire_weapon_missile(living_combat *self);
float rc_attack_rating(living_combat *self);
float rc_weapon_skill(living_combat *self);
bool rc_has_weapon_skill(living_combat *self);
float rc_speed_share(living_combat *self, living_combat *other);
void rc_ai_choose_special(living_combat *self);
move_info *rc_pick_attack_move(living_combat *self, int allow_any);
void rc_begin_attack(living_combat *self);
void rc_begin_attack_thunk(living_combat *self);
void rc_ranged_attack(living_combat *self);
bool rc_test_defense(living_combat *c, living_combat *opp);
bool rc_resolve_hit_vs(living_combat *c, living_combat *opp);
void rc_roll_defense(living_combat *self, living_combat *att, bool simulate);
void rc_play_skill_attack(living_combat *self);
void rc_resolve_exchange(living_combat *self, bool one_sided);
bool rc_defense_in_time(living_combat *self);
float rc_position_modifier(Character *attacker, Character *defender);
float rc_get_protection(living_combat *self);
float rc_melee_damage(living_combat *self, int unused);
void rc_apply_melee_hit(living_combat *self, bool flinch);
int rc_weapon_tag_position(Character *attacker, Character *defender);
void rc_bone_world_matrix(Character *c, int bone, vector3 *out_pos, matrix *out_orient);
void rc_spawn_hit_vfx(Character *attacker, Character *defender);
void rc_play_weapon_hit_sound(Character *attacker, Character *defender);
float rc_chain_check_window(living_combat *self, int skill);
void rc_update_exchange(living_combat *self);
void rc_spawn_spark_vfx(Character *attacker, Character *defender);
void rc_update_attack(living_combat *self);
void rc_update_ranged(living_combat *self);
void rc_trigger_special_ability(living_combat *self, float damage);
void rc_trigger_reflex_ability(living_combat *self, float damage);
void rc_update_special(living_combat *self);
void rc_break_paralysis(Character *c);
bool rc_resolve_hit(living_combat *self);
void rc_flinch_if_idle(living_combat *self, int variant);
void rc_set_owner(living_combat *self, Character *c);
Character *rc_get_target(living_combat *self);
void rc_set_target(living_combat *self, int unused, Character *c);
bool rc_update(living_combat *self, int move_id);
void rc_update_boss_attack(living_combat *self, int move_id);
void rc_apply_net_exchange(living_combat *self, int hit, int move, int defence, int skill, bool special);
bool rc_is_busy(living_combat *self);
void rc_set_38(living_combat *self, int s);
void rc_blood_splot_place(living_combat *self, int size, float grey);
void rc_spawn_blood(living_combat *self, float damage);
void rc_set_special_skill(living_combat *self, int s);
int rc_get_special_skill(living_combat *self);
void rc_set_40(living_combat *self, int n);

// The Rust exports (src/rust/pathfinding/src/combat.rs).
extern "C" {
void rs_combat_send_net(living_combat *self, bool state_arg, bool special);
void rs_combat_reset(living_combat *self);
void rs_combat_play_attack(living_combat *self, move_info *m);
void rs_combat_play_special(living_combat *self, move_info *m);
void rs_combat_play_flinch_secondary(living_combat *self, int variant);
void rs_combat_play_flinch(living_combat *self, int variant);
void rs_combat_pick_parry(living_combat *self);
void rs_combat_pick_dodge(living_combat *self);
void rs_combat_queue_counter_attack(living_combat *self);
void rs_combat_play_defense(living_combat *self);
bool rs_combat_fire_weapon_missile(living_combat *self);
float rs_combat_attack_rating(living_combat *self);
float rs_combat_weapon_skill(living_combat *self);
bool rs_combat_has_weapon_skill(living_combat *self);
float rs_combat_speed_share(living_combat *self, living_combat *other);
void rs_combat_ai_choose_special(living_combat *self);
move_info *rs_combat_pick_attack_move(living_combat *self, int allow_any);
void rs_combat_begin_attack(living_combat *self);
void rs_combat_begin_attack_thunk(living_combat *self);
void rs_combat_ranged_attack(living_combat *self);
bool rs_combat_test_defense(living_combat *c, living_combat *opp);
bool rs_combat_resolve_hit_vs(living_combat *c, living_combat *opp);
void rs_combat_roll_defense(living_combat *self, living_combat *att, bool simulate);
void rs_combat_play_skill_attack(living_combat *self);
void rs_combat_resolve_exchange(living_combat *self, bool one_sided);
bool rs_combat_defense_in_time(living_combat *self);
float rs_combat_position_modifier(Character *attacker, Character *defender);
float rs_combat_get_protection(living_combat *self);
bool rs_combat_melee_damage_has_effects(int skill);
float rs_combat_melee_damage(living_combat *self, int unused);
void rs_combat_apply_melee_hit(living_combat *self, bool flinch);
int rs_combat_weapon_tag_position(Character *attacker, Character *defender);
void rs_combat_bone_world_matrix(Character *c, int bone, vector3 *out_pos, matrix *out_orient);
void rs_combat_spawn_hit_vfx(Character *attacker, Character *defender);
void rs_combat_play_weapon_hit_sound(Character *attacker, Character *defender);
float rs_combat_chain_check_window(living_combat *self, int skill);
void rs_combat_update_exchange(living_combat *self);
void rs_combat_spawn_spark_vfx(Character *attacker, Character *defender);
void rs_combat_update_attack(living_combat *self);
void rs_combat_update_ranged(living_combat *self);
void rs_combat_trigger_special_ability(living_combat *self, float damage);
void rs_combat_trigger_reflex_ability(living_combat *self, float damage);
void rs_combat_update_special(living_combat *self);
void rs_combat_break_paralysis(Character *c);
bool rs_combat_resolve_hit(living_combat *self);
void rs_combat_flinch_if_idle(living_combat *self, int variant);
void rs_combat_set_owner(living_combat *self, Character *c);
Character *rs_combat_get_target(living_combat *self);
void rs_combat_set_target(living_combat *self, int unused, Character *c);
bool rs_combat_update(living_combat *self, int move_id);
void rs_combat_update_boss_attack(living_combat *self, int move_id);
void rs_combat_apply_net_exchange(living_combat *self, int hit, int move, int defence, int skill, bool special);
bool rs_combat_is_busy(living_combat *self);
void rs_combat_set_38(living_combat *self, int s);
void rs_combat_blood_splot_place(living_combat *self, int size, float grey);
void rs_combat_spawn_blood(living_combat *self, float damage);
void rs_combat_set_special_skill(living_combat *self, int s);
int rs_combat_get_special_skill(living_combat *self);
void rs_combat_set_40(living_combat *self, int n);
}

#endif
