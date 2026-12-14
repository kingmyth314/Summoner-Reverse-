// engine/rust/small_bosses_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/small_bosses.md,
// 2026-12-14): the three small boss units (game/unnamed_murod_0x4c5140.cpp, game/unnamed_murod_oni_0x4c5c20.cpp,
// game/unnamed_giant_salamanka_0x4c8030.cpp) also written in Rust (src/rust/pathfinding/src/small_bosses.rs), for
// the 64-bit player build only. Not original source. Used only with RUST_SMALL_BOSSES (tools/link-build.mjs --rust /
// --rust-check, clang x64) and by tools/rust-small_bosses-difftest.mjs.
//
// With RUST_SMALL_BOSSES each of the units' 51 functions (all but the static initialisers, the GameTimer constructors
// and the two console_command objects) sits in a window that renames its definition to cpp_<name>; the calls inside
// the bodies keep the public names, which modern/rust_small_bosses.cpp defines (forwarding to the Rust export
// rs_<name>, or with RUST_SMALL_BOSSES_CHECK running both sides for the check-mode functions). The 20 ai_state members
// become members of ai_state_sb_cpp below, derived from ai_state with no data of its own (the window device of
// src/rust/notes/README.md, "Shared helpers").
//
// The globals stay C++'s; the Rust reaches them by their plain names. Everything the Rust calls in other C++ goes
// through the extern "C" shims rs_cb_sb_* in modern/rust_small_bosses.cpp. The asserts below hold the 64-bit numbers
// the Rust reads (small_bosses.rs carries the same ones).
#ifndef ENGINE_RUST_SMALL_BOSSES_RUST_H
#define ENGINE_RUST_SMALL_BOSSES_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/unnamed_giant_salamanka_0x4c8030.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, pos) == 0x1c && offsetof(Character, centre_offset) == 0x34
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, type) == 0x18 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, anim_stand) == 0x610
              && offsetof(Character, anim_norm_walk) == 0x614 && offsetof(Character, anim_ready) == 0x61c
              && offsetof(Character, anim_walk) == 0x620 && offsetof(Character, anim_stand_hurt) == 0x628
              && offsetof(Character, anim_norm_walk_hurt) == 0x62c && offsetof(Character, anim_ready_hurt) == 0x634
              && offsetof(Character, anim_walk_hurt) == 0x638 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, cur_move) == 0x738 && offsetof(Character, info) == 0x788,
              "small_bosses_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, attack_range) == 0x34
              && offsetof(ai_state, priority) == 0x38 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, group) == 0x1c8,
              "small_bosses_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, state) == 0x20, "small_bosses_rust: living_combat");
static_assert(offsetof(char_info, flags) == 0x300 && offsetof(char_info, moves) == 0x60 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, attack_radius) == 0x44, "small_bosses_rust: char_info");
static_assert(offsetof(move_info, action) == 0 && offsetof(move_info, anim_file) == 8 && offsetof(move_info, anim) == 0x10
              && offsetof(move_info, next) == 0x50, "small_bosses_rust: move_info");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, variation) == 0x78, "small_bosses_rust: spell_info");
static_assert(offsetof(character_instance, character) == 0x40 && offsetof(character_instance, _unkb4) == 0xcc,
              "small_bosses_rust: character_instance");
static_assert(offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14, "small_bosses_rust: navpoint");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4,
              "small_bosses_rust: ai_group");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "small_bosses_rust: Player");
static_assert(sizeof(giant_salamanka_boss) == 0x620 && offsetof(giant_salamanka_boss, threat) == 0x1c
              && offsetof(giant_salamanka_boss, attack_timer) == 0x94 && offsetof(giant_salamanka_boss, num_offense_points) == 0x98
              && offsetof(giant_salamanka_boss, offense_points) == 0x9c && offsetof(giant_salamanka_boss, moves) == 0x1b4
              && offsetof(giant_salamanka_boss, stage_move_id) == 0x574 && offsetof(giant_salamanka_boss, current_move) == 0x580
              && offsetof(giant_salamanka_boss, target_handle) == 0x588 && offsetof(giant_salamanka_boss, flinch_status) == 0x590
              && offsetof(giant_salamanka_boss, flinch_area) == 0x5a8 && offsetof(giant_salamanka_boss, flinch_right) == 0x5c0
              && offsetof(giant_salamanka_boss, flinch_left) == 0x5d8 && offsetof(giant_salamanka_boss, flinch_front) == 0x5f0
              && offsetof(giant_salamanka_boss, stage1_attacks) == 0x608, "small_bosses_rust: giant_salamanka_boss");
static_assert(sizeof(murod_oni_boss) == 0x310 && offsetof(murod_oni_boss, threat) == 4
              && offsetof(murod_oni_boss, num_offense_points) == 0x7c && offsetof(murod_oni_boss, offense_points) == 0x80
              && offsetof(murod_oni_boss, moves) == 0x198 && offsetof(murod_oni_boss, current_move) == 0x2d8
              && offsetof(murod_oni_boss, target_handle) == 0x2e0 && offsetof(murod_oni_boss, saved_target_handle) == 0x2e4
              && offsetof(murod_oni_boss, attack_timer) == 0x2e8 && offsetof(murod_oni_boss, crowd_timer) == 0x2ec
              && offsetof(murod_oni_boss, timer_b) == 0x2f4 && offsetof(murod_oni_boss, area_hit_count) == 0x2f8
              && offsetof(murod_oni_boss, area_hits) == 0x2fc, "small_bosses_rust: murod_oni_boss");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, flags) == 0x10 && sizeof(boss_offense_point) == 0x1c && sizeof(matrix) == 0x24
              && sizeof(GameTimer) == 4 && sizeof(vector3) == 12, "small_bosses_rust: small records");
#pragma clang diagnostic pop
#endif

// The 20 ai_state members' C++ bodies (the three units under RUST_SMALL_BOSSES).
struct ai_state_sb_cpp : ai_state {
    // Murod
    bool cpp_murod_start_leap();
    void cpp_murod_ai_leap();
    void cpp_murod_end_move();
    bool cpp_murod_try_self_heal();
    void cpp_murod_cast_spell(int spell, Character *target);
    void cpp_murod_ai_idle();
    void cpp_murod_boss_load();
    void cpp_murod_check_stage();
    int  cpp_murod_ai_select_action();
    void cpp_murod_ai_frame();
    // Murod Oni
    void cpp_murod_oni_ai_idle();
    void cpp_murod_oni_boss_load();
    int  cpp_murod_oni_ai_select_action();
    void cpp_murod_oni_ai_frame();
    void cpp_murod_oni_check_stage();
    // Giant Salamanka
    void cpp_giant_salamanka_boss_load();
    void cpp_giant_salamanka_check_stage();
    void cpp_giant_salamanka_ai_idle();
    void cpp_giant_salamanka_ai_frame();
    int  cpp_giant_salamanka_ai_select_action();
};

// The free functions' C++ bodies.
void cpp_murod_unload();
void cpp_murod_set_attack_timer(int min_ms, int max_ms);
void cpp_murod_filter_target(Character *boss, boss_target *t);
void cpp_murod_oni_init_move_tables();
void cpp_murod_oni_init_timers(Character *c);
void cpp_murod_oni_update_offense_points(Character *c);
void cpp_murod_oni_set_attack_timer(int min_ms, int max_ms);
void cpp_murod_oni_evaluate_target(Character *boss, boss_target *t);
bool cpp_murod_oni_offense_point_reaches(Character *c, boss_attack *move);
int  cpp_murod_oni_get_attack_kind(Character *c);
bool cpp_murod_oni_collect_area_hits(Character *c);
void cpp_murod_oni_apply_area_hits(Character *c);
bool cpp_murod_oni_move_is_kick();
void cpp_murod_oni_unload();
void cpp_murod_oni_fire_attack(Character *boss, Character *target);
bool cpp_murod_oni_cast_special(Character *c, int anim);
void cpp_cmd_gs_stage();
void cpp_cmd_gsal_combat();
void cpp_character_set_locomotion_anims(Character *c, int anim);
void cpp_giant_salamanka_place_boss1(Character *c);
void cpp_giant_salamanka_place_boss2(Character *c);
void cpp_giant_salamanka_place_boss3(Character *c);
void cpp_giant_salamanka_set_flinch(move_info *moves);
void cpp_giant_salamanka_free_bitmap();
void cpp_giant_salamanka_get_missile_bone(Character *c, matrix *orient, vector3 *pos);
bool cpp_giant_salamanka_move_has_spell(int handle, int anim);
void cpp_giant_salamanka_fire_attack(Character *boss, Character *target);
bool cpp_giant_salamanka_move_pushes();
bool cpp_giant_salamanka_move_knocks_down();
int  cpp_giant_salamanka_target_in_reach(Character *boss, Character *target);
bool cpp_giant_salamanka_stage_attack_enabled(int index);

// The Rust exports (src/rust/pathfinding/src/small_bosses.rs). The members take the ai_state as `self_`.
extern "C" {
bool rs_murod_start_leap(ai_state *self_);
void rs_murod_ai_leap(ai_state *self_);
void rs_murod_end_move(ai_state *self_);
bool rs_murod_try_self_heal(ai_state *self_);
void rs_murod_cast_spell(ai_state *self_, int spell, Character *target);
void rs_murod_ai_idle(ai_state *self_);
void rs_murod_unload();
void rs_murod_boss_load(ai_state *self_);
void rs_murod_check_stage(ai_state *self_);
int  rs_murod_ai_select_action(ai_state *self_);
void rs_murod_set_attack_timer(int min_ms, int max_ms);
void rs_murod_ai_frame(ai_state *self_);
void rs_murod_filter_target(Character *boss, boss_target *t);
void rs_murod_oni_ai_idle(ai_state *self_);
void rs_murod_oni_boss_load(ai_state *self_);
void rs_murod_oni_init_move_tables();
void rs_murod_oni_init_timers(Character *c);
int  rs_murod_oni_ai_select_action(ai_state *self_);
void rs_murod_oni_update_offense_points(Character *c);
void rs_murod_oni_set_attack_timer(int min_ms, int max_ms);
void rs_murod_oni_ai_frame(ai_state *self_);
void rs_murod_oni_evaluate_target(Character *boss, boss_target *t);
bool rs_murod_oni_offense_point_reaches(Character *c, boss_attack *move);
int  rs_murod_oni_get_attack_kind(Character *c);
bool rs_murod_oni_collect_area_hits(Character *c);
void rs_murod_oni_apply_area_hits(Character *c);
bool rs_murod_oni_move_is_kick();
void rs_murod_oni_unload();
void rs_murod_oni_check_stage(ai_state *self_);
void rs_murod_oni_fire_attack(Character *boss, Character *target);
bool rs_murod_oni_cast_special(Character *c, int anim);
void rs_cmd_gs_stage();
void rs_cmd_gsal_combat();
void rs_character_set_locomotion_anims(Character *c, int anim);
void rs_giant_salamanka_place_boss1(Character *c);
void rs_giant_salamanka_place_boss2(Character *c);
void rs_giant_salamanka_place_boss3(Character *c);
void rs_giant_salamanka_set_flinch(move_info *moves);
void rs_giant_salamanka_boss_load(ai_state *self_);
void rs_giant_salamanka_free_bitmap();
void rs_giant_salamanka_check_stage(ai_state *self_);
void rs_giant_salamanka_ai_idle(ai_state *self_);
void rs_giant_salamanka_ai_frame(ai_state *self_);
int  rs_giant_salamanka_ai_select_action(ai_state *self_);
void rs_giant_salamanka_get_missile_bone(Character *c, matrix *orient, vector3 *pos);
bool rs_giant_salamanka_move_has_spell(int handle, int anim);
void rs_giant_salamanka_fire_attack(Character *boss, Character *target);
bool rs_giant_salamanka_move_pushes();
bool rs_giant_salamanka_move_knocks_down();
int  rs_giant_salamanka_target_in_reach(Character *boss, Character *target);
bool rs_giant_salamanka_stage_attack_enabled(int index);

// One Rust call counter per function (the order above: Murod, Murod Oni, Giant Salamanka, each in address order), then
// the event counters of the original's out-of-range accesses (small_bosses.md, "Undefined behaviour").
#define RS_SB_FUNCTIONS 51
#define RS_SB_EV_MUROD_MEMBERS   51   // murod_start_leap: a sixth living party record (members[5] overflows)
#define RS_SB_EV_ONI_AREA_HITS   52   // murod_oni_collect_area_hits: a sixth hit (area_hits[5] overflows)
#define RS_SB_EV_GSAL_CANDIDATES 53   // giant_salamanka_ai_select_action: a sixth candidate (cand[5] overflows)
#define RS_SB_EV_GSAL_FLINCH     54   // giant_salamanka_set_flinch: a stage digit outside 1-3
#define RS_SB_EV_GSAL_STAGE      55   // a giant_salamanka_stage outside 1-3 used as a table index
#define RS_SB_COUNTERS 56
extern unsigned long long rs_small_bosses_counters[RS_SB_COUNTERS];
}

#endif
