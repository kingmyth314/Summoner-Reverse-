// engine/rust/phoenix_rust.h - the Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/phoenix.md,
// 2026-12-13): the Phoenix Rider unit (game/unnamed_phoenix_0x497ac0.cpp) also written in Rust
// (src/rust/pathfinding/src/phoenix.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_PHOENIX (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-phoenix-difftest.mjs.
//
// With RUST_PHOENIX each of the unit's 38 functions (all but the static initialisers and the console objects) sits in
// a window that renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_phoenix.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_PHOENIX_CHECK running both
// sides for the check-mode functions). The twelve ai_state members cannot be renamed inside ai_state (ai.h is shared),
// so their C++ bodies become members of ai_state_px_cpp below, derived from ai_state with no data of its own (the
// window device of src/rust/notes/README.md, "Shared helpers"): the glue calls them as
// RG_CPP_REF(ai_state_px_cpp, this)->cpp_<name>().
//
// The globals stay C++'s; the Rust reaches them by their plain names (phoenix, phoenix_move_*, phoenix_mount,
// phoenix_loaded, living_list, party_list, cur_character, arg_type, command_argument_int, fx_active_list, spells).
// Everything the Rust calls in other C++ goes through the extern "C" shims rs_cb_px_* in modern/rust_phoenix.cpp.
// The Rust reads Character, ai_state, living_combat, char_info, move_info, effect_object, spell_info and Player through
// byte offsets; the asserts below hold those numbers (64-bit), and phoenix.rs carries the same ones.
#ifndef ENGINE_RUST_PHOENIX_RUST_H
#define ENGINE_RUST_PHOENIX_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/effects/fx.h"
#include "engine/spells/spells.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/player/player.h"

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
              && offsetof(Character, anim_tripped_liedown) == 0x648 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, cur_anim) == 0x730
              && offsetof(Character, mount_link) == 0x74c && offsetof(Character, mount_flags) == 0x750
              && offsetof(Character, info) == 0x788 && offsetof(Character, num_attachments) == 0x798
              && offsetof(Character, attachments) == 0x79c && offsetof(Character, attachments[0].item_type) == 0x7a0,
              "phoenix_rust: Character");
static_assert(offsetof(ai_state, mode) == 0 && offsetof(ai_state, submode) == 4 && offsetof(ai_state, owner) == 0x50
              && offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68
              && offsetof(ai_state, cast_point) == 0x70 && offsetof(ai_state, cast_arg) == 0x7c
              && offsetof(ai_state, emerge_move) == 0x1b4 && offsetof(ai_state, disable_timer) == 0x1c0,
              "phoenix_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, state) == 0x20, "phoenix_rust: living_combat");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4 && offsetof(char_info, moves) == 0x60,
              "phoenix_rust: char_info");
static_assert(offsetof(move_info, action) == 0 && offsetof(move_info, anim_file) == 8 && offsetof(move_info, next) == 0x50,
              "phoenix_rust: move_info");
static_assert(offsetof(effect_object, handle) == 0x90 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, source) == 0xc8 && offsetof(effect_object, owner) == 0xd0, "phoenix_rust: effect_object");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, distance) == 0x98, "phoenix_rust: spell_info");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14, "phoenix_rust: Player");
static_assert(sizeof(phoenix_boss) == 0x5f8 && offsetof(phoenix_boss, offense_points) == 0x28
              && offsetof(phoenix_boss, attacks) == 0x140 && offsetof(phoenix_boss, cur_attack) == 0x500
              && offsetof(phoenix_boss, pending_submode) == 0x508 && offsetof(phoenix_boss, dive_point) == 0x50c
              && offsetof(phoenix_boss, flags) == 0x518 && offsetof(phoenix_boss, threat) == 0x51c
              && offsetof(phoenix_boss, target_handle) == 0x594 && offsetof(phoenix_boss, ground_effect) == 0x5a0
              && offsetof(phoenix_boss, timer_c0) == 0x5a4 && offsetof(phoenix_boss, saved_move) == 0x5bc
              && offsetof(phoenix_boss, flinch_status) == 0x5c0 && offsetof(phoenix_boss, flinch_area) == 0x5d8,
              "phoenix_rust: phoenix_boss");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, flags) == 0x10 && sizeof(serpent_offense_point) == 0x1c && sizeof(matrix) == 0x24
              && sizeof(loco_blend_set) == 0x14 && sizeof(GameTimer) == 4, "phoenix_rust: small records");
#pragma clang diagnostic pop
#endif

#ifndef RUST_PHOENIX_RETIRED   // round 7: link-build --retire phoenix defines none of these (src/rust/notes/retire.md)
// The twelve ai_state members' C++ bodies (game/unnamed_phoenix_0x497ac0.cpp under RUST_PHOENIX).
struct ai_state_px_cpp : ai_state {
    void cpp_phoenix_set_dive_point();
    bool cpp_phoenix_reposition_update();
    void cpp_phoenix_wander_update();
    void cpp_phoenix_end_move_3a();
    void cpp_phoenix_end_move_3b();
    bool cpp_phoenix_seat_rider();
    void cpp_phoenix_boss_load();
    void cpp_phoenix_ai_idle();
    int  cpp_phoenix_choose_attack();
    void cpp_phoenix_ai_frame();
    void cpp_phoenix_stage_transition_move();
    void cpp_phoenix_check_stage();
};

// The free functions' C++ bodies.
void cpp_cmd_phoenix_stage();
void cpp_cmd_phoenix_unlink();
Character *cpp_phoenix_find_rider();
void cpp_cmd_phoenix_solo();
void cpp_cmd_phoenix_combat();
void cpp_phoenix_timer_c4_set_random(int lo, int hi);
void cpp_phoenix_rider_set_flinch(move_info *moves);
void cpp_phoenix_set_stage1_anims(Character *c);
void cpp_phoenix_setup_anims_wrapper(Character *c);
void cpp_phoenix_setup_anims(Character *c);
void cpp_phoenix_unload();
void cpp_phoenix_timer_c0_set_random(int lo, int hi);
int  cpp_phoenix_pick_weighted_move(boss_target *list, int count, int cur_target, bool exclude_cur, bool far_only);
int  cpp_phoenix_threat_find(int handle);
bool cpp_phoenix_get_attack_range(Character *c, float *out);
bool cpp_phoenix_cast_special(Character *c, int anim);
void cpp_phoenix_special_strike(Character *boss, Character *target);
move_info *cpp_phoenix_select_ranged_move(Character *c);
void cpp_phoenix_anim_remap_in(Character *c, int *anims);
void cpp_phoenix_anim_remap_out(Character *c, int *anims);
void cpp_phoenix_set_foot_anims(Character *c);
void cpp_phoenix_script_hook(Character *c);
void cpp_phoenix_dismount(Character *c);
void cpp_phoenix_set_ride_anims(Character *c);
void cpp_phoenix_set_solo(Character *rider);
void cpp_phoenix_evaluate_target(Character *boss, boss_target *t);
#endif // RUST_PHOENIX_RETIRED

// The Rust exports (src/rust/pathfinding/src/phoenix.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_cmd_phoenix_stage();
void rs_cmd_phoenix_unlink();
Character *rs_phoenix_find_rider();
void rs_cmd_phoenix_solo();
void rs_cmd_phoenix_combat();
void rs_phoenix_set_dive_point(ai_state *self_);
bool rs_phoenix_reposition_update(ai_state *self_);
void rs_phoenix_wander_update(ai_state *self_);
void rs_phoenix_timer_c4_set_random(int lo, int hi);
void rs_phoenix_end_move_3a(ai_state *self_);
void rs_phoenix_end_move_3b(ai_state *self_);
bool rs_phoenix_seat_rider(ai_state *self_);
void rs_phoenix_boss_load(ai_state *self_);
void rs_phoenix_rider_set_flinch(move_info *moves);
void rs_phoenix_set_stage1_anims(Character *c);
void rs_phoenix_setup_anims_wrapper(Character *c);
void rs_phoenix_setup_anims(Character *c);
void rs_phoenix_unload();
void rs_phoenix_ai_idle(ai_state *self_);
int  rs_phoenix_choose_attack(ai_state *self_);
void rs_phoenix_timer_c0_set_random(int lo, int hi);
int  rs_phoenix_pick_weighted_move(boss_target *list, int count, int cur_target, bool exclude_cur, bool far_only);
int  rs_phoenix_threat_find(int handle);
void rs_phoenix_ai_frame(ai_state *self_);
void rs_phoenix_stage_transition_move(ai_state *self_);
void rs_phoenix_check_stage(ai_state *self_);
bool rs_phoenix_get_attack_range(Character *c, float *out);
bool rs_phoenix_cast_special(Character *c, int anim);
void rs_phoenix_special_strike(Character *boss, Character *target);
move_info *rs_phoenix_select_ranged_move(Character *c);
void rs_phoenix_anim_remap_in(Character *c, int *anims);
void rs_phoenix_anim_remap_out(Character *c, int *anims);
void rs_phoenix_set_foot_anims(Character *c);
void rs_phoenix_script_hook(Character *c);
void rs_phoenix_dismount(Character *c);
void rs_phoenix_set_ride_anims(Character *c);
void rs_phoenix_set_solo(Character *rider);
void rs_phoenix_evaluate_target(Character *boss, boss_target *t);

// One Rust call counter per function, in address order (the glue's names follow it).
#define RS_PX_COUNTERS 38
extern unsigned long long rs_phoenix_counters[RS_PX_COUNTERS];
}

#endif
