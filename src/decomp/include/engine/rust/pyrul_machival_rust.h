// engine/rust/pyrul_machival_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/pyrul_machival.md,
// 2026-12-15): the bosses Pyrul (game/unnamed_pyrul_0x4b87c0.cpp) and Machival (game/unnamed_machival_0x4c0c40.cpp) also
// written in Rust (src/rust/pathfinding/src/pyrul_machival.rs), for the 64-bit player build only. Not original source.
// Used only with RUST_PYRUL_MACHIVAL (tools/link-build.mjs --rust / --rust-check, clang x64) and by
// tools/rust-pyrul_machival-difftest.mjs.
//
// With RUST_PYRUL_MACHIVAL each of the units' 52 functions (all but the static initialisers, the GameTimer constructors
// and the three console_command objects) sits in a window that renames its definition to cpp_<name>; the calls inside
// the bodies keep the public names, which modern/rust_pyrul_machival.cpp defines (forwarding to the Rust export
// rs_pyrul_machival_<name>, or with RUST_PYRUL_MACHIVAL_CHECK running both sides for the check-mode functions). The 16
// ai_state members become members of ai_state_pm_cpp below, derived from ai_state with no data of its own (the window
// device of src/rust/notes/README.md, "Shared helpers").
//
// The globals stay C++'s; the Rust reaches them by their plain names (`pyrul`, `machival` and the 17 move pointers).
// Everything the Rust calls in other C++ goes through the extern "C" shims pyrul_machival_cb_* in the glue. Every
// exported name starts with rs_pyrul_machival_ or pyrul_machival_ (round 4's rule). The asserts below hold the 64-bit
// numbers the Rust reads (pyrul_machival.rs carries the same ones).
#ifndef ENGINE_RUST_PYRUL_MACHIVAL_RUST_H
#define ENGINE_RUST_PYRUL_MACHIVAL_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "engine/effects/fx.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, pos) == 0x1c && offsetof(Character, centre_offset) == 0x34
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, instance) == 0x328
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, cur_move) == 0x738 && offsetof(Character, info) == 0x788,
              "pyrul_machival_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, priority) == 0x38
              && offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, group) == 0x1c8,
              "pyrul_machival_rust: ai_state");
static_assert(offsetof(living_combat, owner) == 0 && offsetof(living_combat, target) == 8
              && offsetof(living_combat, opponent) == 0x10 && offsetof(living_combat, state) == 0x20,
              "pyrul_machival_rust: living_combat");
static_assert(offsetof(char_info, flags) == 0x300 && offsetof(char_info, attack_radius) == 0x44, "pyrul_machival_rust: char_info");
static_assert(offsetof(move_info, anim) == 0x10, "pyrul_machival_rust: move_info");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, variation) == 0x78, "pyrul_machival_rust: spell_info");
static_assert(offsetof(character_instance, character) == 0x40 && offsetof(character_instance, _unkb4) == 0xcc,
              "pyrul_machival_rust: character_instance");
static_assert(offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14, "pyrul_machival_rust: navpoint");
static_assert(offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4, "pyrul_machival_rust: ai_group");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "pyrul_machival_rust: Player");
static_assert(offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, source) == 0xc8 && offsetof(effect_object, owner) == 0xd0,
              "pyrul_machival_rust: effect_object");
static_assert(sizeof(pyrul_boss) == 0x5b0 && offsetof(pyrul_boss, target_stage) == 4 && offsetof(pyrul_boss, _unk30) == 8
              && offsetof(pyrul_boss, missile_bone) == 0xc && offsetof(pyrul_boss, combat_enabled) == 0x10
              && offsetof(pyrul_boss, threat) == 0x14 && offsetof(pyrul_boss, num_offense_points) == 0x8c
              && offsetof(pyrul_boss, offense_points) == 0x90 && offsetof(pyrul_boss, attacks) == 0x1a8
              && offsetof(pyrul_boss, cur_move) == 0x568 && offsetof(pyrul_boss, move_timer) == 0x570
              && offsetof(pyrul_boss, target) == 0x574 && offsetof(pyrul_boss, target_timer) == 0x578
              && offsetof(pyrul_boss, timer_a) == 0x57c && offsetof(pyrul_boss, timer_b) == 0x580
              && offsetof(pyrul_boss, ground_fx) == 0x584 && offsetof(pyrul_boss, _unk2ac) == 0x588
              && offsetof(pyrul_boss, num_hits) == 0x594 && offsetof(pyrul_boss, hits) == 0x598,
              "pyrul_machival_rust: pyrul_boss");
static_assert(sizeof(machival_boss) == 0x370 && offsetof(machival_boss, combat_enabled) == 4
              && offsetof(machival_boss, timers_started) == 5 && offsetof(machival_boss, threat) == 8
              && offsetof(machival_boss, num_offense_points) == 0x80 && offsetof(machival_boss, offense_points) == 0x84
              && offsetof(machival_boss, attacks) == 0x19c && offsetof(machival_boss, current_move) == 0x2e0
              && offsetof(machival_boss, target_handle) == 0x2ec && offsetof(machival_boss, attack_timer) == 0x2f0
              && offsetof(machival_boss, teleport_timer) == 0x2f4 && offsetof(machival_boss, spell100_timer) == 0x2f8
              && offsetof(machival_boss, spell101_timer) == 0x2fc && offsetof(machival_boss, spell102_timer) == 0x300
              && offsetof(machival_boss, cast_anim) == 0x304 && offsetof(machival_boss, casting_spell) == 0x308
              && offsetof(machival_boss, party_spell_timer) == 0x30c && offsetof(machival_boss, area_hit_count) == 0x310
              && offsetof(machival_boss, area_hits) == 0x314 && offsetof(machival_boss, teleports) == 0x328
              && offsetof(machival_boss, teleport_navpoint) == 0x358 && offsetof(machival_boss, teleport_pos) == 0x360,
              "pyrul_machival_rust: machival_boss");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, dist) == 8 && offsetof(boss_target, flags) == 0x10 && sizeof(boss_offense_point) == 0x1c
              && sizeof(matrix) == 0x24 && sizeof(GameTimer) == 4 && sizeof(vector3) == 12,
              "pyrul_machival_rust: small records");
#pragma clang diagnostic pop
#endif

// The 16 ai_state members' C++ bodies (the two units under RUST_PYRUL_MACHIVAL).
struct ai_state_pm_cpp : ai_state {
    // Pyrul
    void cpp_pyrul_ai_idle();
    void cpp_pyrul_boss_load();
    void cpp_pyrul_check_stage();
    void cpp_pyrul_ai_frame();
    int  cpp_pyrul_choose_attack();
    // Machival
    void cpp_machival_ai_idle();
    void cpp_machival_boss_load();
    void cpp_machival_ai_frame();
    int  cpp_machival_ai_select_action();
    void cpp_machival_cast_spell_at(int spell, vector3 *pos, int layer);
    void cpp_machival_cast_spell(int spell, Character *target);
    void cpp_machival_check_stage();
    void cpp_machival_ai_melee(Character *target);
    bool cpp_machival_teleport(int index);
    void cpp_machival_ai_special_move();
    void cpp_machival_ai_wait_move_end();
};

// The free functions' C++ bodies.
void  cpp_cmd_pyrul_stage();
void  cpp_cmd_pyrul_combat();
void  cpp_pyrul_target_filter(Character *boss, boss_target *t);
void  cpp_pyrul_timer_a_reset(Character *c);
void  cpp_pyrul_timer_b_reset(Character *c);
void  cpp_pyrul_stage1_reset(Character *c);
void  cpp_pyrul_unload();
void  cpp_pyrul_init_move_ptrs();
void  cpp_pyrul_timer_set_random(int min_ms, int max_ms);
void  cpp_pyrul_update_attack_points(Character *c);
bool  cpp_pyrul_cast_special(Character *c, int anim);
void  cpp_pyrul_get_missile_origin(Character *c, matrix *orient, vector3 *pos);
void  cpp_pyrul_fire_attack(Character *boss, Character *target);
float cpp_pyrul_move_range(Character *c);
int   cpp_pyrul_is_own_move(Character *c);
bool  cpp_pyrul_attack_test_class0(Character *c);
bool  cpp_pyrul_point_in_attack_cone(Character *c, boss_attack *move);
bool  cpp_pyrul_attack_test_class2(Character *c);
void  cpp_pyrul_resolve_hit(Character *c);
int   cpp_random_stun_duration();
void  cpp_cmd_machival_combat();
void  cpp_machival_filter_target(Character *boss, boss_target *t);
bool  cpp_machival_offense_point_reaches(Character *c, boss_attack *move);
void  cpp_machival_reset_timers();
void  cpp_machival_find_teleports();
void  cpp_machival_init_move_tables();
void  cpp_machival_count_targets_in_reach(Character *boss, int *in_reach, int *in_melee, int *in_move1, boss_target *list,
                                          int count);
int   cpp_machival_pick_random_party_member();
void  cpp_machival_set_attack_timer(int min_ms, int max_ms);
void  cpp_machival_update_offense_points(Character *c);
void  cpp_machival_knock_down_party(Character *boss, Character *target);
int   cpp_machival_get_attack_kind();
bool  cpp_machival_attack_test(Character *c);
bool  cpp_machival_collect_area_hits(Character *c);
void  cpp_machival_apply_area_hits(Character *c);
void  cpp_machival_unload();

// The Rust exports (src/rust/pathfinding/src/pyrul_machival.rs). The members take the ai_state as `self_`.
extern "C" {
void  rs_pyrul_machival_cmd_pyrul_stage();
void  rs_pyrul_machival_cmd_pyrul_combat();
void  rs_pyrul_machival_pyrul_target_filter(Character *boss, boss_target *t);
void  rs_pyrul_machival_pyrul_timer_a_reset(Character *c);
void  rs_pyrul_machival_pyrul_timer_b_reset(Character *c);
void  rs_pyrul_machival_pyrul_stage1_reset(Character *c);
void  rs_pyrul_machival_pyrul_unload();
void  rs_pyrul_machival_pyrul_ai_idle(ai_state *self_);
void  rs_pyrul_machival_pyrul_boss_load(ai_state *self_);
void  rs_pyrul_machival_pyrul_init_move_ptrs();
void  rs_pyrul_machival_pyrul_check_stage(ai_state *self_);
void  rs_pyrul_machival_pyrul_ai_frame(ai_state *self_);
int   rs_pyrul_machival_pyrul_choose_attack(ai_state *self_);
void  rs_pyrul_machival_pyrul_timer_set_random(int min_ms, int max_ms);
void  rs_pyrul_machival_pyrul_update_attack_points(Character *c);
bool  rs_pyrul_machival_pyrul_cast_special(Character *c, int anim);
void  rs_pyrul_machival_pyrul_get_missile_origin(Character *c, matrix *orient, vector3 *pos);
void  rs_pyrul_machival_pyrul_fire_attack(Character *boss, Character *target);
float rs_pyrul_machival_pyrul_move_range(Character *c);
int   rs_pyrul_machival_pyrul_is_own_move(Character *c);
bool  rs_pyrul_machival_pyrul_attack_test_class0(Character *c);
bool  rs_pyrul_machival_pyrul_point_in_attack_cone(Character *c, boss_attack *move);
bool  rs_pyrul_machival_pyrul_attack_test_class2(Character *c);
void  rs_pyrul_machival_pyrul_resolve_hit(Character *c);
int   rs_pyrul_machival_random_stun_duration();
void  rs_pyrul_machival_cmd_machival_combat();
void  rs_pyrul_machival_machival_filter_target(Character *boss, boss_target *t);
bool  rs_pyrul_machival_machival_offense_point_reaches(Character *c, boss_attack *move);
void  rs_pyrul_machival_machival_reset_timers();
void  rs_pyrul_machival_machival_find_teleports();
void  rs_pyrul_machival_machival_ai_idle(ai_state *self_);
void  rs_pyrul_machival_machival_boss_load(ai_state *self_);
void  rs_pyrul_machival_machival_init_move_tables();
void  rs_pyrul_machival_machival_ai_frame(ai_state *self_);
void  rs_pyrul_machival_machival_count_targets_in_reach(Character *boss, int *in_reach, int *in_melee, int *in_move1,
                                                        boss_target *list, int count);
int   rs_pyrul_machival_machival_pick_random_party_member();
int   rs_pyrul_machival_machival_ai_select_action(ai_state *self_);
void  rs_pyrul_machival_machival_set_attack_timer(int min_ms, int max_ms);
void  rs_pyrul_machival_machival_update_offense_points(Character *c);
void  rs_pyrul_machival_machival_cast_spell_at(ai_state *self_, int spell, vector3 *pos, int layer);
void  rs_pyrul_machival_machival_cast_spell(ai_state *self_, int spell, Character *target);
void  rs_pyrul_machival_machival_check_stage(ai_state *self_);
void  rs_pyrul_machival_machival_ai_melee(ai_state *self_, Character *target);
void  rs_pyrul_machival_machival_knock_down_party(Character *boss, Character *target);
int   rs_pyrul_machival_machival_get_attack_kind();
bool  rs_pyrul_machival_machival_attack_test(Character *c);
bool  rs_pyrul_machival_machival_collect_area_hits(Character *c);
void  rs_pyrul_machival_machival_apply_area_hits(Character *c);
bool  rs_pyrul_machival_machival_teleport(ai_state *self_, int index);
void  rs_pyrul_machival_machival_ai_special_move(ai_state *self_);
void  rs_pyrul_machival_machival_ai_wait_move_end(ai_state *self_);
void  rs_pyrul_machival_machival_unload();

// One Rust call counter per function (the order above: Pyrul, then Machival, each in address order), then the event
// counters of the original's out-of-range accesses (pyrul_machival.md, "Undefined behaviour").
#define RS_PM_FUNCTIONS 52
#define RS_PM_EV_PYRUL_LIST     52   // pyrul_choose_attack: a sixth candidate (list[5] overflows)
#define RS_PM_EV_PYRUL_HITS     53   // pyrul_attack_test_class0 / 2: a sixth hit (pyrul.hits[5] overflows)
#define RS_PM_EV_PYRUL_POINT    54   // pyrul_point_in_attack_cone: an offense point index outside 0-9 (-1 in every retail move)
#define RS_PM_EV_MACH_LIST      55   // machival_ai_select_action: a sixth candidate (list[5] overflows)
#define RS_PM_EV_MACH_HITS      56   // machival_attack_test / collect_area_hits: a sixth hit (area_hits[5] overflows)
#define RS_PM_EV_MACH_PARTY     57   // machival_pick_random_party_member: a sixth member (handles[5] overflows)
#define RS_PM_EV_MACH_POINT     58   // machival_offense_point_reaches: an offense point index outside 0-9
#define RS_PM_COUNTERS 59
extern unsigned long long rs_pyrul_machival_counters[RS_PM_COUNTERS];
}

#endif
