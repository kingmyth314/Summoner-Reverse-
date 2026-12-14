// engine/rust/ai_move_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/ai_move.md,
// 2026-12-14): the AI movement unit (game/unnamed_ai_move_0x4b1410.cpp) also written in Rust
// (src/rust/pathfinding/src/ai_move.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_AI_MOVE (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_AI_MOVE each of the unit's 17 ported functions sits in a window that renames its definition to the C++
// reference body; the calls inside the bodies keep the public names, which modern/rust_ai_move.cpp defines
// (forwarding to the Rust export rs_am_<name>, or with RUST_AI_MOVE_CHECK running both sides for the check-mode
// functions). The 14 ai_state members become members of ai_state_am_cpp below (the shared window device,
// src/rust/notes/README.md): a struct derived from ai_state with no data of its own; the glue calls them as
// RG_CPP_REF(ai_state_am_cpp, this). One exception to the cpp_ prefix: follow_path's body calls
// `mount->ai.follow_path(speed)` on a plain ai_state, which a renaming macro would turn into a member ai_state does
// not have; so its reference keeps the name follow_path in ai_state_am_cpp (hiding the public one), and the one other
// body that calls follow_path on `this` (mode_traveling_frame) reaches the public name through am_pub_follow_path.
//
// The globals stay C++'s; the Rust reaches them by their plain names. Everything the Rust calls in other C++ goes
// through the extern "C" shims rs_cb_am_* in modern/rust_ai_move.cpp. The Rust reads Character, ai_state, char_info,
// ai_path, pf_edge, pf_cell, pf_graph, avoid_obstacle, Player, effect_object and move_info through byte offsets; the
// asserts below hold those numbers (64-bit), and ai_move.rs carries the same ones.
#ifndef ENGINE_RUST_AI_MOVE_RUST_H
#define ENGINE_RUST_AI_MOVE_RUST_H

#include <stddef.h>
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "summoner/player/player.h"
#include "vsdk/math/matrix.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, move_fx) == 0x670 && offsetof(Character, frametime) == 0x674
              && offsetof(Character, skill) == 0x678 && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, stance_blend) == 0x6f8 && offsetof(Character, forward_speed) == 0x6fc
              && offsetof(Character, slowdown_rate) == 0x714 && offsetof(Character, run_speed) == 0x718
              && offsetof(Character, walk_speed) == 0x71c && offsetof(Character, speed_scale) == 0x720
              && offsetof(Character, info) == 0x788 && offsetof(Character, prop_tag) == 0x790
              && offsetof(Character, attachments) == 0x79c && offsetof(Character, equipment) == 0x7c8,
              "ai_move_rust: Character");
static_assert(sizeof(matrix) == 0x24 && offsetof(matrix, rvec) == 0 && offsetof(matrix, uvec) == 0xc
              && offsetof(matrix, fvec) == 0x18, "ai_move_rust: matrix");
static_assert(sizeof(ai_state) == 0x260 && offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4
              && offsetof(ai_state, prev_mode) == 8 && offsetof(ai_state, prev_submode) == 0xc
              && offsetof(ai_state, pending_mode) == 0x10 && offsetof(ai_state, pending_submode) == 0x14
              && offsetof(ai_state, timer) == 0x1c && offsetof(ai_state, timer40) == 0x40
              && offsetof(ai_state, timer44) == 0x44 && offsetof(ai_state, _unk48) == 0x48
              && offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, flags) == 0x58
              && offsetof(ai_state, travel_dest) == 0x5c && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, cast_point) == 0x70 && offsetof(ai_state, cast_arg) == 0x7c
              && offsetof(ai_state, wander_radius) == 0x80 && offsetof(ai_state, mode_target) == 0x8c
              && offsetof(ai_state, _unk88) == 0x90 && offsetof(ai_state, emerge_move) == 0x1b4
              && offsetof(ai_state, turn_move) == 0x1b8 && offsetof(ai_state, disable_timer) == 0x1c0
              && offsetof(ai_state, disable_ms) == 0x1c4 && offsetof(ai_state, group) == 0x1c8
              && offsetof(ai_state, path_started) == 0x21c && offsetof(ai_state, prev_path_started) == 0x220
              && offsetof(ai_state, steer_offset) == 0x228 && offsetof(ai_state, perception_timer) == 0x22c
              && offsetof(ai_state, steer_side) == 0x230 && offsetof(ai_state, path) == 0x238
              && offsetof(ai_state, path_start) == 0x240 && offsetof(ai_state, avoid_handle) == 0x24c
              && offsetof(ai_state, timer224) == 0x250 && offsetof(ai_state, path_timer_a) == 0x254
              && offsetof(ai_state, path_timer_b) == 0x258 && offsetof(ai_state, path_flags) == 0x25c,
              "ai_move_rust: ai_state");
static_assert(offsetof(ai_group, leader) == 0x48, "ai_move_rust: ai_group");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, default_weapons) == 0x16e && offsetof(char_info, slow_turn_rate) == 0x2d0
              && offsetof(char_info, fast_turn_rate) == 0x2d4 && offsetof(char_info, moving_turn_rate) == 0x2d8
              && offsetof(char_info, head_height) == 0x308, "ai_move_rust: char_info");
static_assert(sizeof(ai_path) == 0x30 && offsetof(ai_path, pos) == 0 && offsetof(ai_path, layer) == 0xc
              && offsetof(ai_path, dir) == 0x10 && offsetof(ai_path, cost) == 0x1c && offsetof(ai_path, flags) == 0x20
              && offsetof(ai_path, next) == 0x28, "ai_move_rust: ai_path");
static_assert(sizeof(pf_edge) == 0x18 && offsetof(pf_edge, a) == 0 && offsetof(pf_edge, b) == 8
              && offsetof(pf_edge, flags) == 0x10 && sizeof(pf_cell) == 0x30 && offsetof(pf_cell, num_edges) == 0
              && offsetof(pf_cell, edges) == 8 && offsetof(pf_cell, bounds) == 0x14 && offsetof(pf_cell, next) == 0x28
              && offsetof(rect2d, max_y) == 0 && offsetof(rect2d, min_y) == 4 && offsetof(rect2d, min_x) == 8
              && offsetof(rect2d, max_x) == 0xc && sizeof(pf_graph) == 0x80 && offsetof(pf_graph, cells) == 0x30,
              "ai_move_rust: pf_edge / pf_cell / pf_graph");
static_assert(sizeof(avoid_obstacle) == 0x88 && offsetof(avoid_obstacle, flags) == 0
              && offsetof(avoid_obstacle, num_points) == 2 && offsetof(avoid_obstacle, size) == 4
              && offsetof(avoid_obstacle, layer) == 6 && offsetof(avoid_obstacle, points) == 0x38
              && AVOID_NUM_OBSTACLES == 14 && PF_MAX_LAYERS == 20 && NUM_AI_STATES == 13,
              "ai_move_rust: avoid_obstacle");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14 && offsetof(Player, flags) == 0x18,
              "ai_move_rust: Player");
static_assert(offsetof(effect_object, fx_next) == 0xa8 && offsetof(effect_object, instance) == 0xb8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, avoid_area) == 0x11c,
              "ai_move_rust: effect_object");
static_assert(offsetof(move_info, anim) == 0x10 && offsetof(move_info, id) == 0x1c
              && offsetof(character_instance, _unkb4) == 0xcc && sizeof(GameTimer) == 4 && sizeof(vector3) == 12
              && sizeof(vector2) == 8, "ai_move_rust: move_info / character_instance / GameTimer");
#pragma clang diagnostic pop
#endif

// The 14 ai_state members' C++ bodies (game/unnamed_ai_move_0x4b1410.cpp under RUST_AI_MOVE).
struct ai_state_am_cpp : ai_state {
    bool cpp_avoid_characters();
    void cpp_steer_jitter(float dt);
    void cpp_path_closest_point(float max_dist);
    void cpp_wall_avoid_steer();
    bool cpp_turn_towards(vector3 *point, bool boss_rate);
    bool follow_path(float speed);          // hides ai_state::follow_path: see the top of this file
    void cpp_travel_steer_update();
    void cpp_mode_traveling_frame();
    void cpp_mode_cast_spell_frame();
    void cpp_summon_emerge_update();
    void cpp_cast_spell_update();
    void cpp_mode_disabled_frame();
    void cpp_mode_hiding_frame();
    void cpp_mode_sneaking_frame();
};
// mode_traveling_frame's calls of follow_path on `this` (an ai_state_am_cpp in its window) go to the public name.
inline bool am_pub_follow_path(ai_state *s, float speed) { return s->follow_path(speed); }

// The three free functions' C++ bodies.
bool cpp_ai_find_nearest_wall_hit(vector2 *from, vector2 *to, vector3 *dir, int size, int layer, bool obstacles);
bool cpp_ai_probe_move_for_walls(vector3 *pos, vector3 *move, int size, int layer, bool obstacles);
float cpp_closest_approach_time(vector3 *va, vector3 *vb, obj *a, obj *b);

// The Rust exports (src/rust/pathfinding/src/ai_move.rs). The members take the ai_state as `self_`.
extern "C" {
bool rs_am_ai_find_nearest_wall_hit(vector2 *from, vector2 *to, vector3 *dir, int size, int layer, bool obstacles);
bool rs_am_ai_probe_move_for_walls(vector3 *pos, vector3 *move, int size, int layer, bool obstacles);
float rs_am_closest_approach_time(vector3 *va, vector3 *vb, obj *a, obj *b);
bool rs_am_avoid_characters(ai_state *self_);
void rs_am_steer_jitter(ai_state *self_, float dt);
void rs_am_path_closest_point(ai_state *self_, float max_dist);
void rs_am_wall_avoid_steer(ai_state *self_);
bool rs_am_turn_towards(ai_state *self_, vector3 *point, bool boss_rate);
bool rs_am_follow_path(ai_state *self_, float speed);
void rs_am_travel_steer_update(ai_state *self_);
void rs_am_mode_traveling_frame(ai_state *self_);
void rs_am_mode_cast_spell_frame(ai_state *self_);
void rs_am_summon_emerge_update(ai_state *self_);
void rs_am_cast_spell_update(ai_state *self_);
void rs_am_mode_disabled_frame(ai_state *self_);
void rs_am_mode_hiding_frame(ai_state *self_);
void rs_am_mode_sneaking_frame(ai_state *self_);

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_AM_FUNCS 17
#define RS_AM_COUNTERS 19
extern unsigned long long rs_ai_move_counters[RS_AM_COUNTERS];
}

#endif
