// engine/rust/ai_think_rust.h - the Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/ai_think.md,
// 2026-12-13): the AI think unit (game/unnamed_ai_think_0x4b5140.cpp) also written in Rust
// (src/rust/pathfinding/src/ai_think.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_AI_THINK (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_AI_THINK each of the unit's 32 ported functions sits in a window that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_ai_think.cpp defines (forwarding to
// the Rust export rs_<name>, or with RUST_AI_THINK_CHECK running both sides for the check-mode functions). The 30
// ai_state members become members of ai_state_at_cpp below (the shared window device, src/rust/notes/README.md): a
// struct derived from ai_state with no data of its own; the glue calls them as RG_CPP_REF(ai_state_at_cpp, this).
//
// The globals stay C++'s; the Rust reaches them by their plain names (ai_formation_*, living_list, cur_character,
// party_leader, game_flags, combat_mode, world_mouse_target_handle, ai_prof_think_*). Everything the Rust calls in
// other C++ goes through the extern "C" shims rs_cb_at_* in modern/rust_ai_think.cpp. The Rust reads Character,
// ai_state, ai_group, char_info, living_combat, ai_target_query, obj and ai_path through byte offsets; the asserts
// below hold those numbers (64-bit), and ai_think.rs carries the same ones.
#ifndef ENGINE_RUST_AI_THINK_RUST_H
#define ENGINE_RUST_AI_THINK_RUST_H

#include <stddef.h>
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "vsdk/math/matrix.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, forward_speed) == 0x6fc
              && offsetof(Character, run_speed) == 0x718 && offsetof(Character, walk_speed) == 0x71c
              && offsetof(Character, speed_scale) == 0x720 && offsetof(Character, info) == 0x788,
              "ai_think_rust: Character");
static_assert(offsetof(matrix, rvec) == 0 && offsetof(matrix, fvec) == 0x18, "ai_think_rust: matrix");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, timer) == 0x18, "ai_think_rust: living_combat");
static_assert(sizeof(ai_state) == 0x260 && offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4
              && offsetof(ai_state, attack_range) == 0x34 && offsetof(ai_state, priority) == 0x38
              && offsetof(ai_state, timer3c) == 0x3c && offsetof(ai_state, timer40) == 0x40
              && offsetof(ai_state, timer44) == 0x44 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, cast_point) == 0x70 && offsetof(ai_state, cast_arg) == 0x7c
              && offsetof(ai_state, wander_radius) == 0x80 && offsetof(ai_state, _unk7c) == 0x84
              && offsetof(ai_state, mode_target) == 0x8c && offsetof(ai_state, goals) == 0x98
              && offsetof(ai_state, emerge_move) == 0x1b4 && offsetof(ai_state, disable_timer) == 0x1c0
              && offsetof(ai_state, group) == 0x1c8 && offsetof(ai_state, formation_slot) == 0x1d0
              && offsetof(ai_state, attackers) == 0x1d4 && offsetof(ai_state, attack_point_users) == 0x1fc
              && offsetof(ai_state, path_step) == 0x224 && offsetof(ai_state, path) == 0x238
              && offsetof(ai_state, path_timer_a) == 0x254 && offsetof(ai_state, path_timer_b) == 0x258,
              "ai_think_rust: ai_state");
static_assert(sizeof(ai_state::ai_attacker) == 8 && sizeof(ai_goal) == 0x38 && offsetof(ai_goal, target) == 0x28,
              "ai_think_rust: ai_attacker / ai_goal");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4
              && offsetof(ai_group, leader) == 0x48, "ai_think_rust: ai_group");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, size) == 0xe4 && offsetof(char_info, num_target_points) == 0x220
              && offsetof(char_info, fov_range) == 0x2c0 && offsetof(char_info, detection_range) == 0x2c4
              && offsetof(char_info, intelligence) == 0x2dc, "ai_think_rust: char_info");
static_assert(sizeof(ai_target_query) == 0x28 && offsetof(ai_target_query, self) == 0
              && offsetof(ai_target_query, candidate) == 8 && offsetof(ai_target_query, max_attackers) == 0x10
              && offsetof(ai_target_query, result) == 0x18 && offsetof(ai_target_query, best) == 0x20
              && offsetof(ai_target_query, rating) == 0x24, "ai_think_rust: ai_target_query");
static_assert(offsetof(obj, type) == 0x18 && offsetof(obj, pos) == 0x1c && offsetof(ai_path, pos) == 0
              && offsetof(ai_path, cost) == 0x1c && sizeof(GameTimer) == 4 && sizeof(vector3) == 12,
              "ai_think_rust: obj / ai_path / GameTimer");
#pragma clang diagnostic pop
#endif

// The 30 ai_state members' C++ bodies (game/unnamed_ai_think_0x4b5140.cpp under RUST_AI_THINK).
struct ai_state_at_cpp : ai_state {
    void cpp_group_assign_formation();
    void cpp_formation_slot_position(vector3 *out, const vector3 *base, const vector3 *dir, int slot);
    void cpp_retaliate_on_hit(int attacker);
    void cpp_pick_attack_target(int max_attackers);
    int  cpp_follow_repath(Character *self, Character *target);
    int  cpp_follow_character(Character *t);
    int  cpp_goal_do_attack(int target_handle, unsigned int goal_flags);
    int  cpp_goal_do_follow(int target_handle);
    int  cpp_goal_do_travel(vector3 *pos, int layer, int priority, unsigned int goal_flags);
    int  cpp_goal_do_nothing();
    int  cpp_goal_do_approach_party(int target_handle);
    int  cpp_goal_do_combat_mode();
    int  cpp_goal_do_cast_spell(int spell);
    int  cpp_goal_do_cast_at_target(int spell, int target_handle);
    int  cpp_goal_do_cast_at_point(int spell, vector3 *pos, int layer);
    int  cpp_goal_do_move_to(vector3 *pos, int layer, bool walk, ai_path *p);
    void cpp_goal_do_move_to_timed(vector3 *pos, int layer, float arg, bool walk);
    void cpp_goal_do_hide();
    void cpp_goal_do_sneak();
    void cpp_goal_do_special_attack(int target_handle);
    void cpp_goal_do_pickup(int target_handle);
    void cpp_party_follow_think();
    void cpp_clear_target_and_idle();
    void cpp_party_spread_attackers();
    void cpp_think_party_update();
    void cpp_think_idle();
    void cpp_think_travel_wait();
    void cpp_think_travel_escort();
    void cpp_think_combat();
    void cpp_think();
};

// The two free functions' C++ bodies.
void cpp_ai_score_target(ai_target_query *q, bool boss_list);
float cpp_ai_choose_attack_slot(Character *attacker, Character *target);

// The Rust exports (src/rust/pathfinding/src/ai_think.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_group_assign_formation(ai_state *self_);
void rs_formation_slot_position(ai_state *self_, vector3 *out, const vector3 *base, const vector3 *dir, int slot);
void rs_ai_score_target(ai_target_query *q, bool boss_list);
void rs_retaliate_on_hit(ai_state *self_, int attacker);
void rs_pick_attack_target(ai_state *self_, int max_attackers);
int  rs_follow_repath(ai_state *self_, Character *self, Character *target);
int  rs_follow_character(ai_state *self_, Character *t);
int  rs_goal_do_attack(ai_state *self_, int target_handle, unsigned int goal_flags);
int  rs_goal_do_follow(ai_state *self_, int target_handle);
int  rs_goal_do_travel(ai_state *self_, vector3 *pos, int layer, int priority, unsigned int goal_flags);
int  rs_goal_do_nothing(ai_state *self_);
int  rs_goal_do_approach_party(ai_state *self_, int target_handle);
int  rs_goal_do_combat_mode(ai_state *self_);
int  rs_goal_do_cast_spell(ai_state *self_, int spell);
int  rs_goal_do_cast_at_target(ai_state *self_, int spell, int target_handle);
int  rs_goal_do_cast_at_point(ai_state *self_, int spell, vector3 *pos, int layer);
int  rs_goal_do_move_to(ai_state *self_, vector3 *pos, int layer, bool walk, ai_path *p);
void rs_goal_do_move_to_timed(ai_state *self_, vector3 *pos, int layer, float arg, bool walk);
void rs_goal_do_hide(ai_state *self_);
void rs_goal_do_sneak(ai_state *self_);
void rs_goal_do_special_attack(ai_state *self_, int target_handle);
void rs_goal_do_pickup(ai_state *self_, int target_handle);
void rs_party_follow_think(ai_state *self_);
void rs_clear_target_and_idle(ai_state *self_);
float rs_ai_choose_attack_slot(Character *attacker, Character *target);
void rs_party_spread_attackers(ai_state *self_);
void rs_think_party_update(ai_state *self_);
void rs_think_idle(ai_state *self_);
void rs_think_travel_wait(ai_state *self_);
void rs_think_travel_escort(ai_state *self_);
void rs_think_combat(ai_state *self_);
void rs_think(ai_state *self_);

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_AT_FUNCS 32
#define RS_AT_COUNTERS 34
extern unsigned long long rs_ai_think_counters[RS_AT_COUNTERS];
}

#endif
