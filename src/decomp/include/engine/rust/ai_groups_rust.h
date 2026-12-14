// engine/rust/ai_groups_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_groups.md and
// objects-design.md, 2026-12-14): the AI groups unit (game/unnamed_ai_groups_0x492b00.cpp) also written in Rust
// (src/rust/pathfinding/src/ai_groups.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_AI_GROUPS (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// Rust owns ai_groups[10], ai_think_enemies[10], ai_think_num_members and ai_think_members[6]: the unit does not
// define them under RUST_AI_GROUPS and ai.h's extern declarations resolve to the Rust's #[no_mangle] statics.
// Party_controller_check and the console object stay C++. Each of the 18 functions sits in a window that renames its
// definition to cpp_<name>; modern/rust_ai_groups.cpp defines the public names.
#ifndef ENGINE_RUST_AI_GROUPS_RUST_H
#define ENGINE_RUST_AI_GROUPS_RUST_H

#include <stddef.h>
#include "engine/ai/ai.h"
#include "engine/ai/boss_ai.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "summoner/player/player.h"
#include "summoner/summoner.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The 64-bit numbers ai_groups.rs uses (the same ones are const asserts or constants there).
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4
              && offsetof(ai_group, num_enemies) == 0x1c && offsetof(ai_group, enemies) == 0x20
              && offsetof(ai_group, leader) == 0x48 && offsetof(ai_group, flags) == 0x4c && offsetof(ai_group, timer) == 0x50
              && sizeof(GameTimer) == 4, "ai_groups_rust: ai_group");
static_assert(offsetof(Character, type) == 24 && offsetof(Character, pos) == 28 && offsetof(Character, orient) == 72
              && offsetof(matrix, fvec) == 24 && offsetof(Character, handle) == 144 && offsetof(Character, obj_flags) == 148
              && offsetof(Character, live_next) == 816 && offsetof(Character, flags) == 832 && offsetof(Character, ai) == 840
              && offsetof(Character, combat) == 1448 && offsetof(Character, hp) == 1628 && offsetof(Character, ap) == 1634
              && sizeof(((Character *)0)->ap) == 2 && offsetof(Character, info) == 1928, "ai_groups_rust: Character");
static_assert(offsetof(ai_state, flags) == 88 && offsetof(ai_state, target) == 104 && offsetof(ai_state, goals) == 152
              && offsetof(ai_goal, flags) == 4 && offsetof(ai_state, group) == 456, "ai_groups_rust: ai_state");
static_assert(offsetof(char_info, fov_range) == 704 && offsetof(char_info, detection_range) == 708, "ai_groups_rust: char_info");
static_assert(sizeof(boss_target) == 24 && offsetof(boss_target, character) == 0 && offsetof(boss_target, score) == 12
              && offsetof(boss_target, flags) == 16, "ai_groups_rust: boss_target");
static_assert(GF_SINGLE_PLAYER == 1 && GF_MULTIPLAYER == 2 && AI_GROUP_PARTY == 1 && AI_GROUP_FIGHTING == 4
              && AI_GROUP_COMBAT_SET == 8 && AI_GROUP_LOCAL == 16 && AI_FLAG_PLAYER_CONTROL == 1 && CF_COMBAT_READY == 1
              && CF_SUMMONLIKE == 2 && STATUS_SILENCE == 1 && STATUS_BLESS == 4 && STATUS_INVISIBLE == 8
              && STATUS_SLEEP == 9 && STATUS_PARALYZE == 10 && STATUS_ICE_COFFIN == 16 && STATUS_BLIND == 0
              && AI_STATE_DISABLED == 8, "ai_groups_rust: constants");
#pragma clang diagnostic pop
#endif

// The C++ bodies (game/unnamed_ai_groups_0x492b00.cpp under RUST_AI_GROUPS).
void cpp_ai_groups_reset();
void cpp_ai_groups_restart_timers();
ai_group *cpp_ai_group_create(Character *c);
void cpp_ai_group_add_member(ai_group *g, Character *c);
void cpp_ai_group_remove_member(Character *c);
void cpp_ai_groups_frame();
void cpp_ai_group_combat_think(ai_group *g);
int  cpp_ai_group_count_helpless(ai_group *g);
int  cpp_character_is_helpless(Character *c);
bool cpp_ai_member_skips_group_orders(Character *c);
void cpp_ai_group_think_style0(Character *c, ai_group *g);
void cpp_ai_group_order_attack(Character *c, Character *target, ai_group *g, bool mark);
void cpp_ai_group_think_style1(Character *c, ai_group *g);
void cpp_ai_group_think_style2(Character *c, ai_group *g);
void cpp_ai_group_think_caster(Character *c, ai_group *g, int first_pass);
void cpp_ai_group_collect_enemies(ai_group *g);
void cpp_ai_group_shuffle_enemies(ai_group *g);
void cpp_cmd_party_controller_check();

// The Rust exports (src/rust/pathfinding/src/ai_groups.rs).
extern "C" {
void rs_ai_groups_reset();
void rs_ai_groups_restart_timers();
ai_group *rs_ai_group_create(Character *c);
void rs_ai_group_add_member(ai_group *g, Character *c);
void rs_ai_group_remove_member(Character *c);
void rs_ai_groups_frame();
void rs_ai_group_combat_think(ai_group *g);
int  rs_ai_group_count_helpless(ai_group *g);
int  rs_character_is_helpless(Character *c);
bool rs_ai_member_skips_group_orders(Character *c);
void rs_ai_group_think_style0(Character *c, ai_group *g);
void rs_ai_group_order_attack(Character *c, Character *target, ai_group *g, bool mark);
void rs_ai_group_think_style1(Character *c, ai_group *g);
void rs_ai_group_think_style2(Character *c, ai_group *g);
void rs_ai_group_think_caster(Character *c, ai_group *g, int first_pass);
void rs_ai_group_collect_enemies(ai_group *g);
void rs_ai_group_shuffle_enemies(ai_group *g);
void rs_cmd_party_controller_check();

// One counter per function in the order above, then the event (ai_groups.rs).
#define RS_AG_FUNCS 18
#define RS_AG_COUNTERS 19
extern unsigned long long rs_ai_groups_counters[RS_AG_COUNTERS];
// The Rust's sizes: ai_groups, ai_think_enemies, ai_think_members, sizeof(ai_group).
extern const long long rs_ai_groups_layout[4];
}

#endif
