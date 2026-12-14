// engine/rust/ai_combat_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_combat.md,
// 2026-12-14): the AI combat unit (game/unnamed_ai_combat_0x4bce60.cpp) also written in Rust
// (src/rust/pathfinding/src/ai_combat.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_AI_COMBAT (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_AI_COMBAT each of the unit's 28 ported functions sits in a window that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_ai_combat.cpp defines (forwarding to
// the Rust export rs_<name>, or with RUST_AI_COMBAT_CHECK running both sides for the check-mode functions). The 27
// ai_state members become members of ai_state_ac_cpp below (the shared window device, src/rust/notes/README.md): a
// struct derived from ai_state with no data of its own; the glue calls them as RG_CPP_REF(ai_state_ac_cpp, this).
//
// The globals stay C++'s; the Rust reaches some by their plain names (game_flags, cur_character, mp_local_player,
// living_list, ai_move_flags, ai_follow_target, world_mouse_target_handle, ai_combat_aim_point) and the rest through
// the extern "C" shims rs_cb_ac_* in modern/rust_ai_combat.cpp. The Rust reads Character, ai_state, char_info,
// ai_group, boss_target, ai_spell_choice, spell_info, ai_path, move_info and mp_player through byte offsets; the
// asserts below hold those numbers (64-bit), and ai_combat.rs carries the same ones.
#ifndef ENGINE_RUST_AI_COMBAT_RUST_H
#define ENGINE_RUST_AI_COMBAT_RUST_H

#include <stddef.h>
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "summoner/multi/multi.h"
#include "vsdk/math/matrix.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, anim_stand) == 0x610 && offsetof(Character, anim_ready) == 0x61c
              && offsetof(Character, hp) == 0x65c && offsetof(Character, ap) == 0x662
              && offsetof(Character, level) == 0x664 && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, _unk690) == 0x6f4 && offsetof(Character, stance_blend) == 0x6f8
              && offsetof(Character, forward_speed) == 0x6fc && offsetof(Character, info) == 0x788
              && offsetof(Character, prop_tag) == 0x790 && offsetof(Character, default_prop_tag) == 0x794,
              "ai_combat_rust: Character");
static_assert(sizeof(((Character *)0)->ap) == 2 && sizeof(((Character *)0)->level) == 2
              && sizeof(((Character *)0)->_unk690) == 2, "ai_combat_rust: Character shorts");
static_assert(sizeof(ai_state) == 0x260 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, combat_style) == 0x18
              && offsetof(ai_state, timer) == 0x1c && offsetof(ai_state, approach_pos) == 0x20
              && offsetof(ai_state, approach_layer) == 0x2c && offsetof(ai_state, timer30) == 0x30
              && offsetof(ai_state, attack_range) == 0x34 && offsetof(ai_state, priority) == 0x38
              && offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, flags) == 0x58
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, prev_target) == 0x6c
              && offsetof(ai_state, _unk7c) == 0x84 && offsetof(ai_state, mode_target) == 0x8c
              && offsetof(ai_state, _unk88) == 0x90 && offsetof(ai_state, emerge_move) == 0x1b4
              && offsetof(ai_state, disable_timer) == 0x1c0 && offsetof(ai_state, group) == 0x1c8
              && offsetof(ai_state, attackers) == 0x1d4 && offsetof(ai_state, attack_point_users) == 0x1fc
              && offsetof(ai_state, path) == 0x238, "ai_combat_rust: ai_state");
static_assert(sizeof(ai_state::ai_attacker) == 8, "ai_combat_rust: ai_attacker");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, size) == 0xe4 && offsetof(char_info, num_target_points) == 0x220
              && offsetof(char_info, target_points) == 0x222 && offsetof(char_info, fov_range) == 0x2c0
              && offsetof(char_info, intelligence) == 0x2dc, "ai_combat_rust: char_info");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4
              && offsetof(ai_group, num_enemies) == 0x1c && offsetof(ai_group, enemies) == 0x20,
              "ai_combat_rust: ai_group");
static_assert(sizeof(boss_target) == 0x18 && offsetof(boss_target, dist) == 8 && offsetof(boss_target, score) == 0xc
              && offsetof(boss_target, flags) == 0x10, "ai_combat_rust: boss_target");
static_assert(sizeof(ai_spell_choice) == 8 && offsetof(ai_spell_choice, score) == 4, "ai_combat_rust: ai_spell_choice");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, cost) == 0x7c
              && offsetof(spell_info, ai_recovery_time) == 0x90 && offsetof(spell_info, distance) == 0x98,
              "ai_combat_rust: spell_info");
static_assert(offsetof(ai_path, pos) == 0 && offsetof(ai_path, dir) == 0x10 && offsetof(ai_path, flags) == 0x20
              && offsetof(move_info, id) == 0x1c && offsetof(mp_player, flags) == 0x18 && sizeof(matrix) == 0x24
              && sizeof(GameTimer) == 4 && sizeof(vector3) == 12 && sizeof(vector2) == 8,
              "ai_combat_rust: ai_path / move_info / mp_player / matrix / GameTimer");
#pragma clang diagnostic pop
#endif

// The 27 ai_state members' C++ bodies (game/unnamed_ai_combat_0x4bce60.cpp under RUST_AI_COMBAT).
struct ai_state_ac_cpp : ai_state {
    bool cpp_within_attack_radius(float dist);
    bool cpp_approach_random_offset(Character *target);
    bool cpp_approach_target_point(Character *target);
    bool cpp_approach_attack_slot(Character *target);
    bool cpp_combat_start_approach(Character *target, bool random_offset);
    bool cpp_combat_approach(Character *target);
    bool cpp_combat_toggle_ready_stance();
    int  cpp_chase_target_until_in_range(Character *target, float range);
    void cpp_combat_close_in(Character *target);
    bool cpp_combat_face_target(Character *target);
    void cpp_combat_melee_attack(Character *target);
    void cpp_combat_ranged_attack(Character *target);
    void cpp_combat_follow_and_strike(Character *target);
    void cpp_combat_close_strike(Character *target);
    int  cpp_choose_support_spell(boss_target *list, int count, boss_target **out);
    void cpp_rate_spell_targets(int spell, boss_target *t, ai_spell_choice *out, int *count, float *total);
    int  cpp_consider_blind_or_silence(boss_target *list, int count, boss_target **out);
    int  cpp_consider_area_spell(int spell, boss_target *list, int count);
    int  cpp_consider_power_leech(boss_target *list, int count, boss_target *cur);
    int  cpp_consider_death(boss_target *list, int count, boss_target *cur);
    int  cpp_consider_poison(boss_target *list, int count, boss_target *cur);
    int  cpp_consider_jade_beam(boss_target *list, int count, boss_target *cur);
    int  cpp_consider_life_drain(boss_target *list, int count, boss_target *cur);
    int  cpp_choose_offensive_spell(boss_target *list, int count, boss_target **out);
    void cpp_combat_cast_frame(Character *target);
    void cpp_alert_guards_of_target(Character *attacker);
    void cpp_mode_combat_frame();
};

// The free function's C++ body.
float cpp_ai_score_support_targets(boss_target *list, int count, int heal, int cure);

// The Rust exports (src/rust/pathfinding/src/ai_combat.rs). The members take the ai_state as `self_`.
extern "C" {
bool rs_ac_within_attack_radius(ai_state *self_, float dist);
bool rs_ac_approach_random_offset(ai_state *self_, Character *target);
bool rs_ac_approach_target_point(ai_state *self_, Character *target);
bool rs_ac_approach_attack_slot(ai_state *self_, Character *target);
bool rs_ac_combat_start_approach(ai_state *self_, Character *target, bool random_offset);
bool rs_ac_combat_approach(ai_state *self_, Character *target);
bool rs_ac_combat_toggle_ready_stance(ai_state *self_);
int  rs_ac_chase_target_until_in_range(ai_state *self_, Character *target, float range);
void rs_ac_combat_close_in(ai_state *self_, Character *target);
bool rs_ac_combat_face_target(ai_state *self_, Character *target);
void rs_ac_combat_melee_attack(ai_state *self_, Character *target);
void rs_ac_combat_ranged_attack(ai_state *self_, Character *target);
void rs_ac_combat_follow_and_strike(ai_state *self_, Character *target);
void rs_ac_combat_close_strike(ai_state *self_, Character *target);
float rs_ac_ai_score_support_targets(boss_target *list, int count, int heal, int cure);
int  rs_ac_choose_support_spell(ai_state *self_, boss_target *list, int count, boss_target **out);
void rs_ac_rate_spell_targets(ai_state *self_, int spell, boss_target *t, ai_spell_choice *out, int *count, float *total);
int  rs_ac_consider_blind_or_silence(ai_state *self_, boss_target *list, int count, boss_target **out);
int  rs_ac_consider_area_spell(ai_state *self_, int spell, boss_target *list, int count);
int  rs_ac_consider_power_leech(ai_state *self_, boss_target *list, int count, boss_target *cur);
int  rs_ac_consider_death(ai_state *self_, boss_target *list, int count, boss_target *cur);
int  rs_ac_consider_poison(ai_state *self_, boss_target *list, int count, boss_target *cur);
int  rs_ac_consider_jade_beam(ai_state *self_, boss_target *list, int count, boss_target *cur);
int  rs_ac_consider_life_drain(ai_state *self_, boss_target *list, int count, boss_target *cur);
int  rs_ac_choose_offensive_spell(ai_state *self_, boss_target *list, int count, boss_target **out);
void rs_ac_combat_cast_frame(ai_state *self_, Character *target);
void rs_ac_alert_guards_of_target(ai_state *self_, Character *attacker);
void rs_ac_mode_combat_frame(ai_state *self_);

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_AC_FUNCS 28
#define RS_AC_COUNTERS 30
extern unsigned long long rs_ai_combat_counters[RS_AC_COUNTERS];
}

#endif
