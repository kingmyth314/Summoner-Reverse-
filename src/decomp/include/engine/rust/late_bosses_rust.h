// engine/rust/late_bosses_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/late_bosses.md,
// 2026-12-15): the three late boss units (game/unnamed_evil_urath_0x4c4170.cpp, game/unnamed_luminar_0x4c8d10.cpp,
// game/unnamed_titus_0x4c20e0.cpp) also written in Rust (src/rust/pathfinding/src/late_bosses.rs), for the 64-bit
// player build only. Not original source. Used only with RUST_LATE_BOSSES (tools/link-build.mjs --rust /
// --rust-check, clang x64) and by tools/rust-late_bosses-difftest.mjs.
//
// With RUST_LATE_BOSSES each of the units' 72 functions (all but the static initialisers, the GameTimer constructors
// and the four console_command objects) sits in a window that renames its definition to cpp_<name>; the calls inside
// the bodies keep the public names, which modern/rust_late_bosses.cpp defines (forwarding to the Rust export
// rs_late_bosses_<name>, or with RUST_LATE_BOSSES_CHECK running both sides for the check-mode functions). The ai_state
// members become members of ai_state_lb_cpp below, derived from ai_state with no data of its own (the window device of
// src/rust/notes/README.md, "Shared helpers").
//
// The globals stay C++'s; the Rust reaches them by their plain names. Everything the Rust calls in other C++ goes
// through the extern "C" shims rs_late_bosses_cb_* in modern/rust_late_bosses.cpp (round 4's rule: every exported
// name starts with the module's). The asserts below hold the 64-bit numbers the Rust reads (late_bosses.rs carries
// the same ones).
#ifndef ENGINE_RUST_LATE_BOSSES_RUST_H
#define ENGINE_RUST_LATE_BOSSES_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, anim_ready) == 0x61c
              && offsetof(Character, anim_ready_hurt) == 0x634 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, ap) == 0x662 && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, cur_anim) == 0x730 && offsetof(Character, cur_move) == 0x738
              && offsetof(Character, info) == 0x788, "late_bosses_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, attack_range) == 0x34
              && offsetof(ai_state, priority) == 0x38 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, travel_dest) == 0x5c && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, disable_timer) == 0x1c0 && offsetof(ai_state, group) == 0x1c8
              && offsetof(ai_state, path) == 0x238, "late_bosses_rust: ai_state");
static_assert(offsetof(living_combat, owner) == 0 && offsetof(living_combat, target) == 8
              && offsetof(living_combat, opponent) == 0x10 && offsetof(living_combat, state) == 0x20,
              "late_bosses_rust: living_combat");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, size) == 0xe4, "late_bosses_rust: char_info");
static_assert(offsetof(move_info, anim) == 0x10 && offsetof(move_info, id) == 0x1c, "late_bosses_rust: move_info");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, variation) == 0x78, "late_bosses_rust: spell_info");
static_assert(offsetof(character_instance, character) == 0x40 && offsetof(character_instance, _unkb4) == 0xcc,
              "late_bosses_rust: character_instance");
static_assert(offsetof(navpoint, heading) == 0x10 && offsetof(navpoint, pos) == 0x14 && offsetof(navpoint, layer) == 0x20,
              "late_bosses_rust: navpoint");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4,
              "late_bosses_rust: ai_group");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "late_bosses_rust: Player");
static_assert(offsetof(pf_grid_cell, num_walls) == 4 && offsetof(pf_grid_cell, walls) == 8 && offsetof(seg2d, b) == 8,
              "late_bosses_rust: pf_grid_cell");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, dir) == 0xc && offsetof(lobj_ray, _unk18) == 0x18
              && offsetof(lobj_ray, flags) == 0x1c && offsetof(lobj_ray, require_flags) == 0x20
              && offsetof(lobj_ray, exclude_flags) == 0x24 && offsetof(lobj_ray, min_radius) == 0x30
              && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4, "late_bosses_rust: lobj_ray");
static_assert(sizeof(titus_boss) == 0x5c0 && offsetof(titus_boss, threat) == 0x10
              && offsetof(titus_boss, num_offense_points) == 0x88 && offsetof(titus_boss, offense_points) == 0x8c
              && offsetof(titus_boss, moves) == 0x1a4 && offsetof(titus_boss, current_move) == 0x568
              && offsetof(titus_boss, action_timer) == 0x570 && offsetof(titus_boss, turn_lock) == 0x574
              && offsetof(titus_boss, target_handle) == 0x578 && offsetof(titus_boss, attack_timer) == 0x57c
              && offsetof(titus_boss, move10_timer) == 0x580 && offsetof(titus_boss, move13_timer) == 0x584
              && offsetof(titus_boss, stage_timer_a) == 0x588 && offsetof(titus_boss, stage_timer_b) == 0x58c
              && offsetof(titus_boss, pending_mode) == 0x590 && offsetof(titus_boss, area_hit_count) == 0x594
              && offsetof(titus_boss, area_hits) == 0x598 && offsetof(titus_boss, rock_erupt_move) == 0x5b0
              && offsetof(titus_boss, rock_erupt_fx_handle) == 0x5bc, "late_bosses_rust: titus_boss");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, dist) == 8 && offsetof(boss_target, flags) == 0x10
              && sizeof(boss_offense_point) == 0x1c && sizeof(matrix) == 0x24 && sizeof(GameTimer) == 4
              && sizeof(vector3) == 12 && sizeof(vector2) == 8, "late_bosses_rust: small records");
#pragma clang diagnostic pop
#endif

// The ai_state members' C++ bodies (the three units under RUST_LATE_BOSSES).
struct ai_state_lb_cpp : ai_state {
    // Evil Urath
    void cpp_evil_urath_cast_spell(int spell, Character *target);
    void cpp_evil_urath_boss_load();
    void cpp_evil_urath_hold_height();
    void cpp_evil_urath_ai_idle();
    void cpp_evil_urath_ai_frame();
    void cpp_evil_urath_check_stage();
    void cpp_evil_urath_ai_leap_start();
    void cpp_evil_urath_ai_leap_rise();
    void cpp_evil_urath_ai_leap_travel();
    void cpp_evil_urath_ai_leap_land();
    int  cpp_evil_urath_ai_select_action();
    // Luminar
    void cpp_luminar_boss_load();
    void cpp_luminar_ai_select_action(Character *t);
    void cpp_luminar_ai_idle();
    void cpp_luminar_ai_frame();
    int  cpp_luminar_choose_melee_move(Character *t);
    bool cpp_luminar_ai_melee(Character *t);
    bool cpp_luminar_try_start_grab(Character *t);
    bool cpp_luminar_ai_grab_approach(Character *t);
    void cpp_luminar_ai_grab(Character *t);
    void cpp_luminar_start_release();
    void cpp_luminar_ai_release();
    bool cpp_luminar_teleport_out();
    void cpp_luminar_teleport_in();
    void cpp_luminar_ai_beam_move_end();
    bool cpp_luminar_beam_start(Character *t);
    void cpp_luminar_beam_hit(Character *t);
    void cpp_predict_owner_position(vector3 *out, float seconds);
    // Titus
    void cpp_titus_boss_load();
    void cpp_titus_check_stage();
    void cpp_titus_ai_frame();
    int  cpp_titus_ai_select_action();
    void cpp_titus_ai_idle();
    void cpp_titus_ai_rock_erupt();
    void cpp_titus_start_rock_erupt();
    void cpp_titus_ai_wait_rock_erupt_fx();
};

// The free functions' C++ bodies.
void cpp_cmd_urath_combat();
bool cpp_evil_urath_leap_check_path(Character *boss, int layer, float *dist);
void cpp_evil_urath_pick_teleport_point();
void cpp_evil_urath_filter_target(Character *boss, boss_target *t);
int  cpp_boss_target_list_find_b(boss_target *list, int count, int handle);
void cpp_evil_urath_load_hook();
void cpp_evil_urath_unload();
void cpp_evil_urath_find_teleports();
void cpp_evil_urath_set_attack_timer(int min_ms, int max_ms);
void cpp_cmd_stage();
void cpp_luminar_free_bitmap();
void cpp_luminar_frame_hook(Character *c);
bool cpp_luminar_hold_attack(Character *boss, Character *target);
bool cpp_luminar_can_switch_target();
void cpp_luminar_delay_next_attack(Character *c);
void cpp_cmd_titus_stage();
void cpp_cmd_titus_combat();
void cpp_titus_filter_target(boss_target *t);
bool cpp_titus_target_list_any_within(boss_target *list, int count, float range);
void cpp_titus_update_turn_lock(Character *c);
void cpp_titus_reset_attack_timers(Character *c);
void cpp_titus_reset_stage_timers(Character *c);
void cpp_titus_stage1_reset(Character *c);
void cpp_titus_unload();
void cpp_titus_init_move_tables();
void cpp_titus_end_attack(Character *c);
void cpp_titus_set_attack_timer(int min_ms, int max_ms);
void cpp_titus_update_offense_points(Character *c);
float cpp_titus_get_attack_reach(Character *c);
void cpp_titus_knock_down_party(Character *boss, Character *target);
int  cpp_titus_get_attack_kind(Character *c);
bool cpp_titus_hold_attack(Character *boss, Character *target);
bool cpp_titus_collect_area_hits(Character *c);
void cpp_titus_apply_area_hits(Character *c);
bool cpp_titus_cast_special(Character *c, int anim);
void cpp_titus_rock_erupt_damage(const vector3 *pos, int source);

// The Rust exports (src/rust/pathfinding/src/late_bosses.rs). The members take the ai_state as `self_`.
extern "C" {
// Evil Urath
void rs_late_bosses_cmd_urath_combat();
bool rs_late_bosses_evil_urath_leap_check_path(Character *boss, int layer, float *dist);
void rs_late_bosses_evil_urath_pick_teleport_point();
void rs_late_bosses_evil_urath_cast_spell(ai_state *self_, int spell, Character *target);
void rs_late_bosses_evil_urath_filter_target(Character *boss, boss_target *t);
int  rs_late_bosses_boss_target_list_find_b(boss_target *list, int count, int handle);
void rs_late_bosses_evil_urath_load_hook();
void rs_late_bosses_evil_urath_unload();
void rs_late_bosses_evil_urath_boss_load(ai_state *self_);
void rs_late_bosses_evil_urath_find_teleports();
void rs_late_bosses_evil_urath_hold_height(ai_state *self_);
void rs_late_bosses_evil_urath_ai_idle(ai_state *self_);
void rs_late_bosses_evil_urath_ai_frame(ai_state *self_);
void rs_late_bosses_evil_urath_check_stage(ai_state *self_);
void rs_late_bosses_evil_urath_ai_leap_start(ai_state *self_);
void rs_late_bosses_evil_urath_ai_leap_rise(ai_state *self_);
void rs_late_bosses_evil_urath_ai_leap_travel(ai_state *self_);
void rs_late_bosses_evil_urath_ai_leap_land(ai_state *self_);
int  rs_late_bosses_evil_urath_ai_select_action(ai_state *self_);
void rs_late_bosses_evil_urath_set_attack_timer(int min_ms, int max_ms);
// Luminar
void rs_late_bosses_cmd_stage();
void rs_late_bosses_luminar_boss_load(ai_state *self_);
void rs_late_bosses_luminar_free_bitmap();
void rs_late_bosses_luminar_frame_hook(Character *c);
void rs_late_bosses_luminar_ai_select_action(ai_state *self_, Character *t);
void rs_late_bosses_luminar_ai_idle(ai_state *self_);
void rs_late_bosses_luminar_ai_frame(ai_state *self_);
int  rs_late_bosses_luminar_choose_melee_move(ai_state *self_, Character *t);
bool rs_late_bosses_luminar_ai_melee(ai_state *self_, Character *t);
bool rs_late_bosses_luminar_try_start_grab(ai_state *self_, Character *t);
bool rs_late_bosses_luminar_ai_grab_approach(ai_state *self_, Character *t);
void rs_late_bosses_luminar_ai_grab(ai_state *self_, Character *t);
void rs_late_bosses_luminar_start_release(ai_state *self_);
void rs_late_bosses_luminar_ai_release(ai_state *self_);
bool rs_late_bosses_luminar_teleport_out(ai_state *self_);
void rs_late_bosses_luminar_teleport_in(ai_state *self_);
void rs_late_bosses_luminar_ai_beam_move_end(ai_state *self_);
bool rs_late_bosses_luminar_beam_start(ai_state *self_, Character *t);
void rs_late_bosses_luminar_beam_hit(ai_state *self_, Character *t);
bool rs_late_bosses_luminar_hold_attack(Character *boss, Character *target);
bool rs_late_bosses_luminar_can_switch_target();
void rs_late_bosses_luminar_delay_next_attack(Character *c);
void rs_late_bosses_predict_owner_position(ai_state *self_, vector3 *out, float seconds);
// Titus
void rs_late_bosses_cmd_titus_stage();
void rs_late_bosses_cmd_titus_combat();
void rs_late_bosses_titus_filter_target(boss_target *t);
bool rs_late_bosses_titus_target_list_any_within(boss_target *list, int count, float range);
void rs_late_bosses_titus_update_turn_lock(Character *c);
void rs_late_bosses_titus_reset_attack_timers(Character *c);
void rs_late_bosses_titus_reset_stage_timers(Character *c);
void rs_late_bosses_titus_stage1_reset(Character *c);
void rs_late_bosses_titus_unload();
void rs_late_bosses_titus_boss_load(ai_state *self_);
void rs_late_bosses_titus_init_move_tables();
void rs_late_bosses_titus_check_stage(ai_state *self_);
void rs_late_bosses_titus_end_attack(Character *c);
void rs_late_bosses_titus_ai_frame(ai_state *self_);
int  rs_late_bosses_titus_ai_select_action(ai_state *self_);
void rs_late_bosses_titus_set_attack_timer(int min_ms, int max_ms);
void rs_late_bosses_titus_update_offense_points(Character *c);
void rs_late_bosses_titus_ai_idle(ai_state *self_);
float rs_late_bosses_titus_get_attack_reach(Character *c);
void rs_late_bosses_titus_knock_down_party(Character *boss, Character *target);
int  rs_late_bosses_titus_get_attack_kind(Character *c);
bool rs_late_bosses_titus_hold_attack(Character *boss, Character *target);
bool rs_late_bosses_titus_collect_area_hits(Character *c);
void rs_late_bosses_titus_apply_area_hits(Character *c);
void rs_late_bosses_titus_ai_rock_erupt(ai_state *self_);
void rs_late_bosses_titus_start_rock_erupt(ai_state *self_);
void rs_late_bosses_titus_ai_wait_rock_erupt_fx(ai_state *self_);
bool rs_late_bosses_titus_cast_special(Character *c, int anim);
void rs_late_bosses_titus_rock_erupt_damage(const vector3 *pos, int source);

// One Rust call counter per function (the order above: Evil Urath, Luminar, Titus, each in source order), then the
// event counters of the original's undefined or out-of-range accesses (late_bosses.md, "Undefined behaviour").
#define RS_LB_FUNCTIONS 72
#define RS_LB_EV_URATH_LIST       72   // evil_urath_ai_select_action: a sixth candidate (list[5] overflows)
#define RS_LB_EV_TITUS_LIST       73   // titus_ai_select_action: a sixth candidate (list[5] overflows)
#define RS_LB_EV_TITUS_AREA_HITS  74   // titus_collect_area_hits: a sixth hit (titus_area_hits[5] overflows)
#define RS_LB_EV_MELEE_NO_MOVE    75   // luminar_choose_melee_move: no move listed (a NaN distance; moves[0] unset)
#define RS_LB_COUNTERS 76
extern unsigned long long rs_late_bosses_counters[RS_LB_COUNTERS];
}

#endif
