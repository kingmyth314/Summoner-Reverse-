// engine/rust/tiger_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/tiger.md,
// 2026-12-14): the Tiger Rider unit (game/unnamed_tiger_0x499e50.cpp) also written in Rust
// (src/rust/pathfinding/src/tiger.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_TIGER (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-tiger-difftest.mjs.
//
// With RUST_TIGER each of the unit's 50 functions (all but the static initialisers and the console objects) sits in
// a window that renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_tiger.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_TIGER_CHECK running both sides
// for the check-mode functions). The twelve ai_state members cannot be renamed inside ai_state (ai.h is shared), so
// their C++ bodies become members of ai_state_tg_cpp below, derived from ai_state with no data of its own (the window
// device of src/rust/notes/README.md, "Shared helpers"): the glue calls them as
// RG_CPP_REF(ai_state_tg_cpp, this)->cpp_<name>().
//
// The globals stay C++'s; the Rust reaches them by their plain names (tiger, tiger_mount, tiger_wander_misses,
// living_list, cur_character, arg_type, command_argument_int, ai_move_flags, spells). Everything the Rust calls in
// other C++ goes through the extern "C" shims rs_cb_tg_* in modern/rust_tiger.cpp. The Rust reads Character,
// ai_state, living_combat, char_info, move_info, item_info, ItemType, ai_group, ai_path and spell_info through byte
// offsets; the asserts below hold those numbers (64-bit), and tiger.rs carries the same ones.
#ifndef ENGINE_RUST_TIGER_RUST_H
#define ENGINE_RUST_TIGER_RUST_H

#include <stddef.h>
#include "engine/ai/unnamed_tiger_0x499e50.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, pos) == 0x1c && offsetof(Character, centre_offset) == 0x34
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, loco_anims) == 0x610
              && offsetof(Character, anim_stand) == 0x610 && offsetof(Character, anim_norm_walk) == 0x614
              && offsetof(Character, anim_norm_run) == 0x618 && offsetof(Character, anim_ready) == 0x61c
              && offsetof(Character, anim_walk) == 0x620 && offsetof(Character, anim_run) == 0x624
              && offsetof(Character, anim_stand_hurt) == 0x628 && offsetof(Character, anim_norm_walk_hurt) == 0x62c
              && offsetof(Character, anim_norm_run_hurt) == 0x630 && offsetof(Character, anim_ready_hurt) == 0x634
              && offsetof(Character, anim_walk_hurt) == 0x638 && offsetof(Character, anim_run_hurt) == 0x63c
              && offsetof(Character, hp) == 0x65c && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, stance_blend) == 0x6f8 && offsetof(Character, velocity) == 0x700
              && offsetof(Character, speed_scale) == 0x720 && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, mount_link) == 0x74c && offsetof(Character, mount_flags) == 0x750
              && offsetof(Character, info) == 0x788 && offsetof(Character, prop_tag) == 0x790
              && offsetof(Character, num_attachments) == 0x798 && offsetof(Character, attachments) == 0x79c
              && offsetof(Character, attachments[0].item_type) == 0x7a0 && sizeof(Character::attachments[0]) == 8,
              "tiger_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, emerge_move) == 0x1b4 && offsetof(ai_state, disable_timer) == 0x1c0
              && offsetof(ai_state, group) == 0x1c8 && offsetof(ai_state, path) == 0x238
              && offsetof(ai_state, path_flags) == 0x25c, "tiger_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, state) == 0x20, "tiger_rust: living_combat");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, attack_radius) == 0x44
              && offsetof(char_info, moves) == 0x60 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, fov_range) == 0x2c0 && offsetof(char_info, speedup_rate) == 0x2c8, "tiger_rust: char_info");
static_assert(offsetof(move_info, action) == 0 && offsetof(move_info, anim_file) == 8 && offsetof(move_info, id) == 0x1c
              && offsetof(move_info, triggers) == 0x24 && offsetof(move_info, next) == 0x50, "tiger_rust: move_info");
static_assert(offsetof(item_info, type) == 8 && offsetof(ItemType, attack_radius) == 0xb4, "tiger_rust: items");
static_assert(sizeof(ai_group) == 0x54 && offsetof(ai_group, members) == 4, "tiger_rust: ai_group");
static_assert(sizeof(ai_target_query) == 0x28 && offsetof(ai_target_query, candidate) == 8
              && offsetof(ai_target_query, _unk08) == 0x10 && offsetof(ai_target_query, result) == 0x18
              && offsetof(ai_target_query, best) == 0x20, "tiger_rust: ai_target_query");
static_assert(offsetof(ai_path, pos) == 0 && offsetof(ai_path, next) == 0x28, "tiger_rust: ai_path");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, distance) == 0x98, "tiger_rust: spell_info");
static_assert(sizeof(tiger_boss) == 0x240 && offsetof(tiger_boss, anim_remap_count) == 0xc
              && offsetof(tiger_boss, remap_slot) == 0x10 && offsetof(tiger_boss, remap_weight) == 0x18
              && offsetof(tiger_boss, weapon) == 0x20 && offsetof(tiger_boss, axe) == 0x28
              && offsetof(tiger_boss, spear_uses_left) == 0x30 && offsetof(tiger_boss, weapon_ready) == 0x34
              && offsetof(tiger_boss, threat) == 0x38 && offsetof(tiger_boss, wander_point) == 0xb0
              && offsetof(tiger_boss, wander_state) == 0xc8 && offsetof(tiger_boss, reposition_timer) == 0xd4
              && offsetof(tiger_boss, charge_state) == 0xe0 && offsetof(tiger_boss, charging) == 0xe8
              && offsetof(tiger_boss, cached_move) == 0xf0 && offsetof(tiger_boss, pending_submode) == 0x100
              && offsetof(tiger_boss, moves) == 0x104 && offsetof(tiger_boss, cur_move) == 0x1c8
              && offsetof(tiger_boss, target_timer) == 0x1d0 && offsetof(tiger_boss, target) == 0x1d4
              && offsetof(tiger_boss, flinch_status) == 0x1d8 && offsetof(tiger_boss, flinch_area) == 0x1f0
              && offsetof(tiger_boss, anim_ride_stand) == 0x208 && offsetof(tiger_boss, anim_run) == 0x238,
              "tiger_rust: tiger_boss");
static_assert(sizeof(boss_attack) == 0x20 && offsetof(boss_attack, variation) == 0x18 && sizeof(boss_threat) == 0x18
              && sizeof(loco_blend_set) == 0x14 && sizeof(GameTimer) == 4 && sizeof(vector3) == 12 && sizeof(matrix) == 0x24,
              "tiger_rust: small records");
#pragma clang diagnostic pop
#endif

// The twelve ai_state members' C++ bodies (game/unnamed_tiger_0x499e50.cpp under RUST_TIGER).
struct ai_state_tg_cpp : ai_state {
    void cpp_tiger_check_stage();
    bool cpp_tiger_wander_start(int target_handle);
    void cpp_tiger_boss_load();
    bool cpp_tiger_seat_rider();
    void cpp_tiger_ai_idle();
    int  cpp_tiger_choose_attack();
    void cpp_tiger_combat_update(Character *t);
    void cpp_tiger_approach_target(Character *t);
    void cpp_tiger_wander_update();
    void cpp_tiger_reposition_update(Character *t);
    void cpp_tiger_ai_frame();
    bool cpp_tiger_stage_move_update();
};

// The free functions' C++ bodies.
void cpp_cmd_tiger_stage();
void cpp_cmd_tiger_unlink();
void cpp_cmd_tiger_combat();
Character *cpp_tiger_find_rider();
void cpp_cmd_tiger_solo();
int  cpp_tiger_current_move_index();
void cpp_tiger_set_ride_stand_anims(Character *c);
void cpp_tiger_set_stage1_anims(Character *c);
void cpp_tiger_set_stage2_anims(Character *c);
void cpp_tiger_rider_set_flinch(move_info *moves);
void cpp_tiger_equip_weapon(Character *c, bool on_foot);
void cpp_tiger_swap_weapon(Character *c);
void cpp_tiger_setup_anims(Character *c);
void cpp_tiger_set_ride_anims(Character *c);
bool cpp_tiger_pick_wander_point(Character *self, Character *target, int tries, float rmin, float rmax, float dot_min,
                                 float dot_max, float min_dist);
void cpp_tiger_init_move_table();
void cpp_tiger_load_anims(Character *c);
void cpp_tiger_reset_b58();
void cpp_tiger_reset_b50();
void cpp_tiger_reset_b54();
void cpp_tiger_reset_move_state();
void cpp_tiger_cache_move_b8(Character *c);
void cpp_tiger_unload();
int  cpp_tiger_threat_find(int handle);
int  cpp_tiger_pick_target(Character *boss);
ai_path *cpp_tiger_path_to_target(Character *self, Character *t);
void cpp_tiger_anim_remap_in(Character *c, int *anims);
void cpp_tiger_anim_remap_out(Character *c, int *anims);
void cpp_tiger_set_foot_anims(Character *c);
void cpp_boss_dismount(Character *c);
void cpp_tiger_dismount(Character *c);
void cpp_tiger_script_hook(Character *c);
void cpp_tiger_move_done_hook(Character *c);
int  cpp_tiger_move_in_range(Character *boss, Character *target);
bool cpp_tiger_get_attack_range(Character *c, float *out);
void cpp_tiger_restore_ride_anims(Character *rider);
bool cpp_tiger_move_trigger(Character *c);
void cpp_tiger_set_solo(Character *rider);

// The Rust exports (src/rust/pathfinding/src/tiger.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_cmd_tiger_stage();
void rs_cmd_tiger_unlink();
void rs_cmd_tiger_combat();
Character *rs_tiger_find_rider();
void rs_cmd_tiger_solo();
int  rs_tiger_current_move_index();
void rs_tiger_set_ride_stand_anims(Character *c);
void rs_tiger_set_stage1_anims(Character *c);
void rs_tiger_set_stage2_anims(Character *c);
void rs_tiger_rider_set_flinch(move_info *moves);
void rs_tiger_equip_weapon(Character *c, bool on_foot);
void rs_tiger_swap_weapon(Character *c);
void rs_tiger_setup_anims(Character *c);
void rs_tiger_set_ride_anims(Character *c);
void rs_tiger_check_stage(ai_state *self_);
bool rs_tiger_pick_wander_point(Character *self, Character *target, int tries, float rmin, float rmax, float dot_min,
                                float dot_max, float min_dist);
bool rs_tiger_wander_start(ai_state *self_, int target_handle);
void rs_tiger_init_move_table();
void rs_tiger_load_anims(Character *c);
void rs_tiger_reset_b58();
void rs_tiger_reset_b50();
void rs_tiger_reset_b54();
void rs_tiger_reset_move_state();
void rs_tiger_cache_move_b8(Character *c);
void rs_tiger_boss_load(ai_state *self_);
void rs_tiger_unload();
bool rs_tiger_seat_rider(ai_state *self_);
void rs_tiger_ai_idle(ai_state *self_);
int  rs_tiger_threat_find(int handle);
int  rs_tiger_pick_target(Character *boss);
int  rs_tiger_choose_attack(ai_state *self_);
ai_path *rs_tiger_path_to_target(Character *self, Character *t);
void rs_tiger_combat_update(ai_state *self_, Character *t);
void rs_tiger_approach_target(ai_state *self_, Character *t);
void rs_tiger_wander_update(ai_state *self_);
void rs_tiger_reposition_update(ai_state *self_, Character *t);
void rs_tiger_ai_frame(ai_state *self_);
void rs_tiger_anim_remap_in(Character *c, int *anims);
void rs_tiger_anim_remap_out(Character *c, int *anims);
bool rs_tiger_stage_move_update(ai_state *self_);
void rs_tiger_set_foot_anims(Character *c);
void rs_boss_dismount(Character *c);
void rs_tiger_dismount(Character *c);
void rs_tiger_script_hook(Character *c);
void rs_tiger_move_done_hook(Character *c);
int  rs_tiger_move_in_range(Character *boss, Character *target);
bool rs_tiger_get_attack_range(Character *c, float *out);
void rs_tiger_restore_ride_anims(Character *rider);
bool rs_tiger_move_trigger(Character *c);
void rs_tiger_set_solo(Character *rider);

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_TG_FUNCS 50
#define RS_TG_EV_GROUP_OVER_5 50      // tiger_pick_target: an AI group of more than five members (the C++ writes past cand[5])
#define RS_TG_COUNTERS 51
extern unsigned long long rs_tiger_counters[RS_TG_COUNTERS];
}

#endif
