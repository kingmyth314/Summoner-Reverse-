// engine/rust/evil_joseph_rust.h - the Rust port, round 4 (docs/future/rust-port.md, src/rust/notes/evil_joseph.md,
// 2026-12-15): the Evil Joseph unit (game/unnamed_evil_joseph_0x4c3470.cpp) and the cutscene camera unit
// (game/unnamed_cutscene_camera_0x493e50.cpp) also written in Rust (src/rust/pathfinding/src/evil_joseph.rs), for the
// 64-bit player build only. Not original source. Used only with RUST_EVIL_JOSEPH (tools/link-build.mjs --rust /
// --rust-check, clang x64) and by tools/rust-evil_joseph-difftest.mjs.
//
// With RUST_EVIL_JOSEPH each of the 26 ported functions sits in a window of its unit that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_evil_joseph.cpp defines (forwarding
// to the Rust export rs_evil_joseph_<name>, or with RUST_EVIL_JOSEPH_CHECK running both sides for the check-mode
// functions). Members become members of the *_ej_cpp classes below, derived from the public classes with no data of
// their own (the window device of src/rust/notes/README.md, "Shared helpers").
//
// The globals stay C++'s; the Rust reaches them by their plain names. Everything the Rust calls in other C++ goes
// through the extern "C" shims rs_evil_joseph_cb_* in modern/rust_evil_joseph.cpp. The asserts below hold the 64-bit
// numbers the Rust reads (evil_joseph.rs carries the same ones).
#ifndef ENGINE_RUST_EVIL_JOSEPH_RUST_H
#define ENGINE_RUST_EVIL_JOSEPH_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/camera/camera_sequence.h"
#include "engine/camera/camera.h"
#include "levelscripts/level_scripts.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/vfx.h"
#include "summoner/unnamed_cutscene_0x434900.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(Character, pos) == 0x1c && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, instance) == 0x328
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, info) == 0x788,
              "evil_joseph_rust: Character");
static_assert(offsetof(ai_state, submode) == 4 && offsetof(ai_state, owner) == 0x50, "evil_joseph_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, state) == 0x20, "evil_joseph_rust: living_combat");
static_assert(offsetof(char_info, size) == 0xe4 && offsetof(char_info, fov_range) == 0x2c0, "evil_joseph_rust: char_info");
static_assert(offsetof(character_instance, character) == 0x40, "evil_joseph_rust: character_instance");
static_assert(offsetof(navpoint, pos) == 0x14 && offsetof(navpoint, layer) == 0x20, "evil_joseph_rust: navpoint");
static_assert(offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, instance) == 0xb8 && offsetof(effect_object, kind) == 0xc0
              && offsetof(effect_object, owner) == 0xd0, "evil_joseph_rust: effect_object");
static_assert(sizeof(evil_joseph_boss) == 0x358 && offsetof(evil_joseph_boss, threat) == 4
              && offsetof(evil_joseph_boss, num_offense_points) == 0x7c && offsetof(evil_joseph_boss, offense_points) == 0x80
              && offsetof(evil_joseph_boss, moves) == 0x198 && offsetof(evil_joseph_boss, current_move) == 0x2d8
              && offsetof(evil_joseph_boss, target_handle) == 0x2e4 && offsetof(evil_joseph_boss, attack_timer) == 0x2e8
              && offsetof(evil_joseph_boss, attack_move_id) == 0x2ec && offsetof(evil_joseph_boss, summon_handle) == 0x2f0
              && offsetof(evil_joseph_boss, helpers) == 0x2f4 && offsetof(evil_joseph_boss, summon_pos) == 0x304
              && offsetof(evil_joseph_boss, resurrect_count) == 0x310 && offsetof(evil_joseph_boss, helper_index) == 0x314
              && offsetof(evil_joseph_boss, teleport_index) == 0x318 && offsetof(evil_joseph_boss, teleports) == 0x328
              && offsetof(evil_joseph_boss, _unk338) == 0x350 && offsetof(evil_joseph_boss, _unk33c) == 0x354,
              "evil_joseph_rust: evil_joseph_boss");
static_assert(sizeof(boss_attack) == 0x20 && offsetof(boss_attack, spell) == 0x14 && offsetof(boss_attack, variation) == 0x18
              && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18 && offsetof(boss_target, dist) == 8
              && offsetof(boss_target, flags) == 0x10 && sizeof(boss_offense_point) == 0x1c && sizeof(GameTimer) == 4,
              "evil_joseph_rust: boss records");
static_assert(offsetof(cutscene_camera_sequence, state) == 8 && offsetof(cutscene_camera_sequence, fov) == 0xc
              && offsetof(cutscene_camera_sequence, start) == 0x10 && offsetof(cutscene_camera_sequence, end) == 0x14
              && offsetof(cutscene_camera_sequence, track) == 0x18 && offsetof(cutscene_camera_sequence, pos) == 0x44
              && offsetof(cutscene_camera_sequence, orient) == 0x50 && sizeof(cutscene_camera_sequence) == 0x78,
              "evil_joseph_rust: cutscene_camera_sequence");
static_assert(offsetof(camera_blend_sequence, elapsed) == 0xc && offsetof(camera_blend_sequence, hold) == 0x10
              && offsetof(camera_blend_sequence, blend_in) == 0x14 && offsetof(camera_blend_sequence, blend_out) == 0x18
              && offsetof(camera_blend_sequence, pos) == 0x1c && offsetof(camera_blend_sequence, orient) == 0x28
              && offsetof(camera_blend_sequence, cam) == 0x50 && offsetof(camera_blend_sequence, target_pos) == 0x58
              && offsetof(camera_blend_sequence, target_orient) == 0x64 && sizeof(camera_blend_sequence) == 0x88,
              "evil_joseph_rust: camera_blend_sequence");
static_assert(offsetof(camera, eye_pos) == 0x1b4 && offsetof(camera, view_orient) == 0x294, "evil_joseph_rust: camera");
static_assert(sizeof(anim_track) == 0x2c && offsetof(anim_track, num_rot_keys) == 2 && offsetof(anim_track, pos_keys) == 8
              && offsetof(anim_track, rot_keys) == 0xc && offsetof(anim_track, pos_aux_a) == 0x14
              && offsetof(anim_track, pos_aux_b) == 0x18 && offsetof(anim_track, rot_aux_a) == 0x1c
              && offsetof(anim_track, rot_aux_b) == 0x20 && sizeof(anim_pos_key) == 0x28 && sizeof(anim_rot_key) == 0x14
              && sizeof(cquat) == 8 && sizeof(quaternion) == 16 && sizeof(matrix3) == 0x24,
              "evil_joseph_rust: anim_track");
#pragma clang diagnostic pop
#endif

// The members' C++ bodies (the windows of the two units under RUST_EVIL_JOSEPH).
struct ai_state_ej_cpp : ai_state {
    void cpp_evil_joseph_boss_load();
    void cpp_evil_joseph_ai_idle();
    void cpp_evil_joseph_ai_frame();
    int  cpp_evil_joseph_ai_select_action();
    void cpp_evil_joseph_check_stage();
    void cpp_evil_joseph_check_stage_b();
};
struct camera_sequence_ej_cpp : camera_sequence {
    int cpp_get_state();
};
struct cutscene_camera_sequence_ej_cpp : cutscene_camera_sequence {
    void cpp_read_track(File *f, float shot_start);
    void cpp_sample();
};
struct camera_blend_sequence_ej_cpp : camera_blend_sequence {
    float cpp_time_left();
    void  cpp_advance(float dt);
};

// The free functions' C++ bodies.
void cpp_cmd_darkjo_combat();
void cpp_evil_joseph_spawn_helpers(Character *boss);
void cpp_evil_joseph_find_teleports();
void cpp_evil_joseph_init_move_tables();
void cpp_evil_joseph_unload();
bool cpp_evil_joseph_cast_special(Character *c, int anim);
int  cpp_boss_target_list_find(boss_target *list, int count, int handle);
void cpp_evil_joseph_set_attack_timer(int min_ms, int max_ms);
void cpp_evil_joseph_pick_helper_summon(Character *boss);
void cpp_boss_resurrect_full(Character *c);
void cpp_evil_joseph_fire_attack(Character *boss, Character *target);
void cpp_evil_joseph_filter_target(Character *boss, boss_target *t);
int  cpp_evil_joseph_get_attack_move_id();
void cpp_evil_joseph_destroy_effects();
void cpp_cutscene_camera_tracks_clear();

// The Rust exports (src/rust/pathfinding/src/evil_joseph.rs). Members take their object as `self_`.
extern "C" {
void rs_evil_joseph_cmd_darkjo_combat();
void rs_evil_joseph_spawn_helpers(Character *boss);
void rs_evil_joseph_boss_load(ai_state *self_);
void rs_evil_joseph_find_teleports();
void rs_evil_joseph_init_move_tables();
void rs_evil_joseph_unload();
void rs_evil_joseph_ai_idle(ai_state *self_);
void rs_evil_joseph_ai_frame(ai_state *self_);
bool rs_evil_joseph_cast_special(Character *c, int anim);
int  rs_evil_joseph_ai_select_action(ai_state *self_);
int  rs_evil_joseph_boss_target_list_find(boss_target *list, int count, int handle);
void rs_evil_joseph_set_attack_timer(int min_ms, int max_ms);
void rs_evil_joseph_pick_helper_summon(Character *boss);
void rs_evil_joseph_check_stage(ai_state *self_);
void rs_evil_joseph_check_stage_b(ai_state *self_);
void rs_evil_joseph_boss_resurrect_full(Character *c);
void rs_evil_joseph_fire_attack(Character *boss, Character *target);
void rs_evil_joseph_filter_target(Character *boss, boss_target *t);
int  rs_evil_joseph_get_attack_move_id();
void rs_evil_joseph_destroy_effects();
int  rs_evil_joseph_cam_get_state(camera_sequence *self_);
void rs_evil_joseph_cam_read_track(cutscene_camera_sequence *self_, File *f, float shot_start);
void rs_evil_joseph_cam_sample(cutscene_camera_sequence *self_);
float rs_evil_joseph_cam_time_left(camera_blend_sequence *self_);
void rs_evil_joseph_cam_advance(camera_blend_sequence *self_, float dt);
void rs_evil_joseph_cam_tracks_clear();

// One Rust call counter per function (the order above), then the event counters: the original's out-of-range
// accesses the Rust met (src/rust/notes/evil_joseph.md, "Undefined behaviour").
#define RS_EJ_FUNCTIONS 26
#define RS_EJ_EV_LIST6 (RS_EJ_FUNCTIONS + 0)       // boss_target_list_build gave more than five candidates
#define RS_EJ_EV_POS_POOL (RS_EJ_FUNCTIONS + 1)    // read_track: a position key past its pools
#define RS_EJ_EV_ROT_POOL (RS_EJ_FUNCTIONS + 2)    // read_track: a rotation key past its pools
#define RS_EJ_COUNT (RS_EJ_FUNCTIONS + 3)
extern unsigned long long rs_evil_joseph_counters[RS_EJ_COUNT];
}

#endif
