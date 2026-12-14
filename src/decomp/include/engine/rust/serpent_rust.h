// engine/rust/serpent_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/serpent.md,
// 2026-12-14): the Serpent Rider unit (game/unnamed_serpent_0x495290.cpp) also written in Rust
// (src/rust/pathfinding/src/serpent.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_SERPENT (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-serpent-difftest.mjs.
//
// With RUST_SERPENT each of the unit's 45 functions (all but the static initialisers and the console objects) sits in
// a window that renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_serpent.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_SERPENT_CHECK running both
// sides for the check-mode functions). The twelve ai_state members cannot be renamed inside ai_state (ai.h is shared),
// so their C++ bodies become members of ai_state_sp_cpp below, derived from ai_state with no data of its own (the
// window device of src/rust/notes/README.md, "Shared helpers"): the glue calls them as
// RG_CPP_REF(ai_state_sp_cpp, this)->cpp_<name>().
//
// The globals stay C++'s; the Rust reaches them by their plain names (serpent, serpent_attack_anim_a..f,
// serpent_illusion_anim, serpent_mount, serpent_boss_needs_setup, cur_character, arg_type, command_argument_int).
// Everything the Rust calls in other C++ goes through the extern "C" shims rs_cb_sp_* in modern/rust_serpent.cpp.
// The Rust reads Character, ai_state, ai_group, living_combat, char_info, move_info and character_instance through
// byte offsets; the asserts below hold those numbers (64-bit), and serpent.rs carries the same ones.
#ifndef ENGINE_RUST_SERPENT_RUST_H
#define ENGINE_RUST_SERPENT_RUST_H

#include <stddef.h>
#include "engine/ai/unnamed_serpent_0x495290.h"
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, pos) == 0x1c && offsetof(Character, centre_offset) == 0x34
              && offsetof(Character, orient) == 0x48 && offsetof(Character, handle) == 0x90
              && offsetof(Character, obj_flags) == 0x94 && offsetof(Character, instance) == 0x328
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, loco_anims) == 0x610
              && offsetof(Character, anim_stand) == 0x610 && offsetof(Character, anim_norm_walk) == 0x614
              && offsetof(Character, anim_norm_run) == 0x618 && offsetof(Character, anim_ready) == 0x61c
              && offsetof(Character, anim_walk) == 0x620 && offsetof(Character, anim_run) == 0x624
              && offsetof(Character, anim_stand_hurt) == 0x628 && offsetof(Character, anim_norm_walk_hurt) == 0x62c
              && offsetof(Character, anim_norm_run_hurt) == 0x630 && offsetof(Character, anim_ready_hurt) == 0x634
              && offsetof(Character, anim_walk_hurt) == 0x638 && offsetof(Character, anim_run_hurt) == 0x63c
              && offsetof(Character, anim_tripped_liedown) == 0x648 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, mount_link) == 0x74c
              && offsetof(Character, mount_flags) == 0x750 && offsetof(Character, info) == 0x788
              && offsetof(Character, num_attachments) == 0x798 && offsetof(Character, attachments) == 0x79c
              && offsetof(Character, attachments[0].item_type) == 0x7a0,
              "serpent_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, attack_range) == 0x34
              && offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, group) == 0x1c8 && sizeof(ai_state) == 0x260, "serpent_rust: ai_state");
static_assert(offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4 && offsetof(ai_group, timer) == 0x50,
              "serpent_rust: ai_group");
static_assert(offsetof(living_combat, target) == 8 && sizeof(living_combat) == 0x68, "serpent_rust: living_combat");
static_assert(offsetof(character_instance, character) == 0x40 && offsetof(character_instance, _unkb4) == 0xcc,
              "serpent_rust: character_instance");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4 && offsetof(char_info, moves) == 0x60,
              "serpent_rust: char_info");
static_assert(offsetof(move_info, action) == 0 && offsetof(move_info, anim_file) == 8 && offsetof(move_info, next) == 0x50,
              "serpent_rust: move_info");
static_assert(sizeof(serpent_boss) == 0x668 && offsetof(serpent_boss, anim_remap_count) == 0x10
              && offsetof(serpent_boss, remap_slot) == 0x14 && offsetof(serpent_boss, remap_weight) == 0x1c
              && offsetof(serpent_boss, num_offense_points) == 0x24 && offsetof(serpent_boss, offense_points) == 0x28
              && offsetof(serpent_boss, attacks) == 0x140 && offsetof(serpent_boss, timer_attack) == 0x500
              && offsetof(serpent_boss, num_extra_parts) == 0x510 && offsetof(serpent_boss, handles) == 0x514
              && offsetof(serpent_boss, part_pos) == 0x520 && offsetof(serpent_boss, illusion_active_timer) == 0x544
              && offsetof(serpent_boss, illusion_fx_on) == 0x548 && offsetof(serpent_boss, threat) == 0x550
              && offsetof(serpent_boss, whip_hit_count) == 0x5c8 && offsetof(serpent_boss, whip_hits) == 0x5cc
              && offsetof(serpent_boss, part_target) == 0x5e0 && offsetof(serpent_boss, part_busy) == 0x5f0
              && offsetof(serpent_boss, part_move) == 0x608 && offsetof(serpent_boss, part_attack_count) == 0x614
              && offsetof(serpent_boss, pending_submode) == 0x620 && offsetof(serpent_boss, timer_a) == 0x624
              && offsetof(serpent_boss, first_attack) == 0x630 && offsetof(serpent_boss, flinch_status) == 0x638
              && offsetof(serpent_boss, flinch_area) == 0x650,
              "serpent_rust: serpent_boss");
static_assert(sizeof(boss_attack) == 0x20 && offsetof(boss_attack, range_max) == 8 && offsetof(boss_attack, cos_max_angle) == 0xc
              && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18 && offsetof(boss_target, flags) == 0x10
              && sizeof(serpent_offense_point) == 0x1c && sizeof(matrix) == 0x24 && sizeof(loco_blend_set) == 0x14
              && sizeof(GameTimer) == 4, "serpent_rust: small records");
#pragma clang diagnostic pop
#endif

// The twelve ai_state members' C++ bodies (game/unnamed_serpent_0x495290.cpp under RUST_SERPENT).
struct ai_state_sp_cpp : ai_state {
    void cpp_serpent_boss_load();
    void cpp_serpent_check_stage();
    bool cpp_serpent_seat_rider();
    void cpp_serpent_ai_idle();
    int  cpp_serpent_choose_attack();
    void cpp_serpent_wander_update();
    void cpp_serpent_illusion_start();
    void cpp_serpent_illusion_update();
    bool cpp_serpent_place_parts();
    bool cpp_serpent_wander_start();
    void cpp_serpent_ai_frame();
    void cpp_serpent_part_check_timeout();
};

// The free functions' C++ bodies.
void cpp_cmd_serpent_stage();
void cpp_cmd_serpent_unlink();
Character *cpp_serpent_get_rider();
void cpp_cmd_serpent_solo();
void cpp_cmd_serpent_combat();
void cpp_serpent_rider_set_flinch(move_info *moves);
void cpp_serpent_spawn_rider(Character *c);
void cpp_serpent_setup_anims(Character *c);
void cpp_serpent_deactivate_parts(Character *c);
void cpp_serpent_unload();
void cpp_serpent_anim_remap_in(Character *c, int *anims);
void cpp_serpent_anim_remap_out(Character *c, int *anims);
float cpp_serpent_target_weight(int species);
int  cpp_serpent_pick_target(boss_target *list, int count);
bool cpp_serpent_part_is_asleep(boss_target *list, int i);
bool cpp_serpent_part_is_busy(boss_target *list, bool asleep, int i);
bool cpp_serpent_part_is_busy_or_asleep(boss_target *list, int i);
void cpp_serpent_timer_a_set_random(int lo, int hi);
void cpp_serpent_timer_b_set_random(int lo, int hi);
void cpp_serpent_evaluate_target(Character *boss, boss_target *t);
void cpp_serpent_illusion_freeze_party();
void cpp_serpent_part_update_alpha(Character *c);
int  cpp_serpent_part_index(Character *c);
void cpp_boss_part_deactivate(Character *c);
void cpp_serpent_set_foot_anims(Character *c);
void cpp_serpent_script_hook(Character *c);
void cpp_serpent_dismount(Character *c);
void cpp_serpent_set_ride_anims(Character *c);
void cpp_serpent_set_cutscene_walk_anim();
bool cpp_serpent_whip_test(Character *boss);
void cpp_serpent_whip_resolve_hit(Character *boss);
bool cpp_serpent_move_in_range(Character *boss, Character *target);
void cpp_serpent_set_solo(Character *rider);

// The Rust exports (src/rust/pathfinding/src/serpent.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_cmd_serpent_stage();
void rs_cmd_serpent_unlink();
Character *rs_serpent_get_rider();
void rs_cmd_serpent_solo();
void rs_cmd_serpent_combat();
void rs_serpent_rider_set_flinch(move_info *moves);
void rs_serpent_spawn_rider(Character *c);
void rs_serpent_setup_anims(Character *c);
void rs_serpent_deactivate_parts(Character *c);
void rs_serpent_boss_load(ai_state *self_);
void rs_serpent_check_stage(ai_state *self_);
void rs_serpent_unload();
void rs_serpent_anim_remap_in(Character *c, int *anims);
void rs_serpent_anim_remap_out(Character *c, int *anims);
bool rs_serpent_seat_rider(ai_state *self_);
void rs_serpent_ai_idle(ai_state *self_);
float rs_serpent_target_weight(int species);
int  rs_serpent_pick_target(boss_target *list, int count);
bool rs_serpent_part_is_asleep(boss_target *list, int i);
bool rs_serpent_part_is_busy(boss_target *list, bool asleep, int i);
bool rs_serpent_part_is_busy_or_asleep(boss_target *list, int i);
void rs_serpent_timer_a_set_random(int lo, int hi);
void rs_serpent_timer_b_set_random(int lo, int hi);
void rs_serpent_evaluate_target(Character *boss, boss_target *t);
int  rs_serpent_choose_attack(ai_state *self_);
void rs_serpent_wander_update(ai_state *self_);
void rs_serpent_illusion_freeze_party();
void rs_serpent_illusion_start(ai_state *self_);
void rs_serpent_illusion_update(ai_state *self_);
bool rs_serpent_place_parts(ai_state *self_);
bool rs_serpent_wander_start(ai_state *self_);
void rs_serpent_part_update_alpha(Character *c);
void rs_serpent_ai_frame(ai_state *self_);
int  rs_serpent_part_index(Character *c);
void rs_boss_part_deactivate(Character *c);
void rs_serpent_part_check_timeout(ai_state *self_);
void rs_serpent_set_foot_anims(Character *c);
void rs_serpent_script_hook(Character *c);
void rs_serpent_dismount(Character *c);
void rs_serpent_set_ride_anims(Character *c);
void rs_serpent_set_cutscene_walk_anim();
bool rs_serpent_whip_test(Character *boss);
void rs_serpent_whip_resolve_hit(Character *boss);
bool rs_serpent_move_in_range(Character *boss, Character *target);
void rs_serpent_set_solo(Character *rider);

// One Rust call counter per function, in address order (the glue's names follow it), then the event counters.
#define RS_SP_FUNCS 45
#define RS_SP_EV_CUR_MISSING 45      // serpent_choose_attack stage 3: list[cur] with cur == -1 (C++: stack garbage)
#define RS_SP_EV_NULL_CANDIDATE 46   // serpent_pick_target: a NULL candidate (C++: its weight left uninitialised)
#define RS_SP_EV_LIST_OVER 47        // boss_target_list_build returned more than the C++'s list[5] holds
#define RS_SP_COUNTERS 48
extern unsigned long long rs_serpent_counters[RS_SP_COUNTERS];
}

#endif
