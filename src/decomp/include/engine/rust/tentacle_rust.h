// engine/rust/tentacle_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/tentacle.md,
// 2026-12-15): the Tentacle Beast unit (game/unnamed_tentacle_beast_0x4c6480.cpp) also written in Rust
// (src/rust/pathfinding/src/tentacle.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_TENTACLE (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-tentacle-difftest.mjs.
//
// With RUST_TENTACLE each of the unit's 24 functions (all but the static initialisers, tentacle_slot's constructor and
// the two console_command objects) sits in a window that renames its definition to cpp_<name>; the calls inside the
// bodies keep the public names, which modern/rust_tentacle.cpp defines (forwarding to the Rust export
// rs_tentacle_<name>, or with RUST_TENTACLE_CHECK running both sides for the check-mode functions). The 9 ai_state
// members become members of ai_state_tn_cpp below, derived from ai_state with no data of its own (the window device of
// src/rust/notes/README.md, "Shared helpers"). The experimental grab's 27 static helpers stay static in the unit (the
// C++ bodies call them); the Rust has its own copies, called from its exports.
//
// The globals stay C++'s; the Rust reaches them by their plain names. Under RUST_TENTACLE the five file statics of the
// experimental grab (the switch state, the chance, the trace switch, the per-record throw start and flight time) have
// external linkage so the Rust shares them (the unit's EXP_TENTACLE_DATA). Everything the Rust calls in other C++
// goes through the extern "C" shims rs_cb_tentacle_* in modern/rust_tentacle.cpp. The asserts below hold the 64-bit
// numbers the Rust reads (tentacle.rs carries the same ones).
#ifndef ENGINE_RUST_TENTACLE_RUST_H
#define ENGINE_RUST_TENTACLE_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, instance) == 0x328
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340
              && offsetof(Character, ai) == 0x348 && offsetof(Character, combat) == 0x5a8
              && offsetof(Character, anim_ready) == 0x61c && offsetof(Character, anim_ready_hurt) == 0x634
              && offsetof(Character, hp) == 0x65c && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, cur_anim) == 0x730 && offsetof(Character, info) == 0x788,
              "tentacle_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, attack_range) == 0x34
              && offsetof(ai_state, priority) == 0x38 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, emerge_move) == 0x1b4
              && offsetof(ai_state, group) == 0x1c8, "tentacle_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8, "tentacle_rust: living_combat");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, size) == 0xe4, "tentacle_rust: char_info");
static_assert(offsetof(move_info, anim) == 0x10 && offsetof(move_info, id) == 0x1c, "tentacle_rust: move_info");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, char_info) == 0x10 && offsetof(Player, handle) == 0x14,
              "tentacle_rust: Player");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4,
              "tentacle_rust: ai_group");
static_assert(offsetof(navpoint, pos) == 0x14 && offsetof(navpoint, layer) == 0x20, "tentacle_rust: navpoint");
static_assert(offsetof(character_instance, character) == 0x40, "tentacle_rust: character_instance");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, dir) == 0xc && offsetof(lobj_ray, _unk18) == 0x18
              && offsetof(lobj_ray, require_flags) == 0x20 && offsetof(lobj_ray, min_radius) == 0x30
              && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4, "tentacle_rust: lobj_ray / lobj_hit");
static_assert(sizeof(tentacle_slot) == 0x18 && sizeof(tentacle_info) == 0x120 && offsetof(tentacle_info, move) == 0x80
              && offsetof(tentacle_info, character) == 0x88 && offsetof(tentacle_info, flags) == 0x90
              && offsetof(tentacle_info, hits) == 0xa0 && offsetof(tentacle_info, death_anim) == 0xb0
              && offsetof(tentacle_info, think_timer) == 0xb4 && offsetof(tentacle_info, pickup_pos) == 0xb8
              && offsetof(tentacle_info, victim) == 0xc8 && offsetof(tentacle_info, squeeze_timer) == 0xd4
              && offsetof(tentacle_info, thrown) == 0xd8 && offsetof(tentacle_info, throw_velocity) == 0xdc
              && offsetof(tentacle_info, reach) == 0xf0 && offsetof(tentacle_info, swipe_pos) == 0xf4
              && offsetof(tentacle_info, squeeze_pos) == 0x100 && offsetof(tentacle_info, sink_timer) == 0x10c
              && offsetof(tentacle_info, hp_mark) == 0x118, "tentacle_rust: tentacle_info");
static_assert(sizeof(matrix) == 0x24 && sizeof(GameTimer) == 4 && sizeof(vector3) == 12, "tentacle_rust: small records");
#pragma clang diagnostic pop
#endif

// The experimental grab's shared statics (the unit, EXPERIMENTAL_BUILD; external under RUST_TENTACLE).
extern int   exp_tentacle_state;
extern float exp_tentacle_chance;
extern int   exp_tentacle_trace_on;
extern float exp_tentacle_throw_start_y[NUM_TENTACLES];
extern float exp_tentacle_flight_time[NUM_TENTACLES];

// The 9 ai_state members' C++ bodies (the unit under RUST_TENTACLE).
struct ai_state_tn_cpp : ai_state {
    int  cpp_tentacle_beast_ai_select_action();
    void cpp_tentacle_beast_start_grab();
    void cpp_tentacle_beast_ai_grab(Character *victim);
    void cpp_tentacle_beast_start_release();
    void cpp_tentacle_beast_ai_release();
    void cpp_tentacle_beast_boss_load();
    void cpp_tentacle_beast_ai_idle();
    void cpp_tentacle_beast_ai_frame();
    void cpp_tentacle_beast_check_stage();
};

// The free functions' C++ bodies.
void cpp_tentacle_begin_rise(tentacle_info *t);
void cpp_tentacle_begin_sink(tentacle_info *t, int ms);
void cpp_tentacle_beast_unload();
tentacle_info *cpp_tentacle_find(Character *c);
void cpp_tentacle_beast_tentacle_submerge(tentacle_info *t);
void cpp_tentacle_beast_tentacle_resurface(tentacle_info *t);
void cpp_tentacle_beast_battle_update();
void cpp_tentacle_beast_cycle_tentacles();
int  cpp_tentacle_get_attack_kind(Character *c);
bool cpp_tentacle_collect_area_hits(Character *c);
void cpp_tentacle_apply_area_hits(Character *c);
bool cpp_tentacle_target_in_reach(Character *boss, Character *target);
void cpp_tentacle_beast_frame_hook(Character *c);
void cpp_cmd_tentacles();
void cpp_cmd_tentacle_test();

// The Rust exports (src/rust/pathfinding/src/tentacle.rs). The members take the ai_state as `self_`.
extern "C" {
int  rs_tentacle_beast_ai_select_action(ai_state *self_);
void rs_tentacle_beast_start_grab(ai_state *self_);
void rs_tentacle_beast_ai_grab(ai_state *self_, Character *victim);
void rs_tentacle_beast_start_release(ai_state *self_);
void rs_tentacle_beast_ai_release(ai_state *self_);
void rs_tentacle_begin_rise(tentacle_info *t);
void rs_tentacle_begin_sink(tentacle_info *t, int ms);
void rs_tentacle_beast_boss_load(ai_state *self_);
void rs_tentacle_beast_unload();
void rs_tentacle_beast_ai_idle(ai_state *self_);
void rs_tentacle_beast_ai_frame(ai_state *self_);
tentacle_info *rs_tentacle_find(Character *c);
void rs_tentacle_beast_check_stage(ai_state *self_);
void rs_tentacle_beast_tentacle_submerge(tentacle_info *t);
void rs_tentacle_beast_tentacle_resurface(tentacle_info *t);
void rs_tentacle_beast_battle_update();
void rs_tentacle_beast_cycle_tentacles();
int  rs_tentacle_get_attack_kind(Character *c);
bool rs_tentacle_collect_area_hits(Character *c);
void rs_tentacle_apply_area_hits(Character *c);
bool rs_tentacle_target_in_reach(Character *boss, Character *target);
void rs_tentacle_beast_frame_hook(Character *c);
void rs_tentacle_cmd_tentacles();
void rs_tentacle_cmd_tentacle_test();

// One Rust call counter per function (the order above, the unit's address order), then the event counters
// (tentacle.rs, EV_*): the original's out-of-range accesses and the experimental grab's steps.
enum {
    RS_TN_FUNCTIONS = 24,
    RS_TN_EV_RECORD_PAST_END = RS_TN_FUNCTIONS,   // boss_load took a fifth record (past the array)
    RS_TN_EV_HITS_PAST_END,                       // collect_area_hits stored a fifth hit (over death_anim)
    RS_TN_EV_CYCLE_INDEX,                         // cycle_tentacles' rise index out of 0..3
    RS_TN_EV_GRAB_PICK,                           // the grab branch chose a victim
    RS_TN_EV_GRAB_TAKE,                           // trigger 7 took the victim
    RS_TN_EV_THROW,                               // trigger 8 threw it
    RS_TN_EV_LANDING,                             // a thrown victim landed
    RS_TN_EV_DROP,                                // a held or thrown victim was put down (battle end, gone, dead)
    RS_TN_COUNTERS
};
extern unsigned long long rs_tentacle_counters[RS_TN_COUNTERS];
}

#endif
