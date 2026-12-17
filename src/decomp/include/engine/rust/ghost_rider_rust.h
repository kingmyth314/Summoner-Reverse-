// engine/rust/ghost_rider_rust.h - the Rust port, round 1 (docs/future/rust-port.md, src/rust/notes/ghost_rider.md,
// 2026-12-13): the Ghost (Undead) Rider unit (game/unnamed_ghost_rider_0x4b9e70.cpp) also written in Rust
// (src/rust/pathfinding/src/ghost_rider.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_GHOST_RIDER (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_GHOST_RIDER each of the unit's 39 functions (all but the static initialisers) sits in a window that
// renames its definition to cpp_<name>; the calls inside the bodies keep the public names, which
// modern/rust_ghost_rider.cpp defines (forwarding to the Rust export rs_<name>, or with RUST_GHOST_RIDER_CHECK running
// both sides for the check-mode functions). The eight ai_state members cannot be renamed inside ai_state (ai.h is
// shared), so their C++ bodies become members of ai_state_gr_cpp below, a struct derived from ai_state with no data
// of its own: the glue calls them as static_cast<ai_state_gr_cpp *>(this)->cpp_<name>().
//
// The globals stay C++'s; the Rust reaches them by their plain names (ghost, ghost_move_*, ghost_mount, ghost_loaded,
// living_list, cur_character, arg_type, command_argument_int). Everything the Rust calls in other C++ goes through
// the extern "C" shims rs_cb_gr_* in modern/rust_ghost_rider.cpp. The Rust reads Character, ai_state, living_combat,
// char_info and character_instance through byte offsets; the asserts below hold those numbers (64-bit), and
// ghost_rider.rs carries the same ones.
#ifndef ENGINE_RUST_GHOST_RIDER_RUST_H
#define ENGINE_RUST_GHOST_RIDER_RUST_H

#include <stddef.h>
#include "engine/ai/boss_ai.h"
#include "engine/ai/ai.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/rendering/levelrender.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, obj_flags) == 0x94
              && offsetof(Character, instance) == 0x328 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348
              && offsetof(Character, combat) == 0x5a8 && offsetof(Character, loco_anims) == 0x610
              && offsetof(Character, anim_tripped_liedown) == 0x648 && offsetof(Character, hp) == 0x65c
              && offsetof(Character, layer) == 0x6f0 && offsetof(Character, mount_link) == 0x74c
              && offsetof(Character, mount_flags) == 0x750 && offsetof(Character, info) == 0x788
              && offsetof(Character, num_attachments) == 0x798 && offsetof(Character, attachments) == 0x79c,
              "ghost_rider_rust: Character");
static_assert(offsetof(ai_state, submode) == 4 && offsetof(ai_state, owner) == 0x50 && offsetof(ai_state, flags) == 0x58
              && offsetof(ai_state, target) == 0x68 && offsetof(ai_state, group) == 0x1c8, "ghost_rider_rust: ai_state");
static_assert(offsetof(living_combat, target) == 8 && offsetof(living_combat, state) == 0x20, "ghost_rider_rust: living_combat");
static_assert(offsetof(ai_group, count) == 0 && offsetof(ai_group, members) == 4, "ghost_rider_rust: ai_group");
static_assert(offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4
              && offsetof(char_info, default_weapons) == 0x16e, "ghost_rider_rust: char_info");
static_assert(offsetof(character_instance, character) == 0x40, "ghost_rider_rust: character_instance");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, dir) == 0xc && offsetof(lobj_ray, _unk18) == 0x18
              && offsetof(lobj_ray, flags) == 0x1c && offsetof(lobj_ray, require_flags) == 0x20
              && offsetof(lobj_ray, exclude_flags) == 0x24 && offsetof(lobj_ray, min_radius) == 0x30
              && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4, "ghost_rider_rust: lobj_ray / lobj_hit");
static_assert(sizeof(ghost_boss) == 0x608 && offsetof(ghost_boss, offense_points) == 0x28
              && offsetof(ghost_boss, attacks) == 0x140 && offsetof(ghost_boss, cur_move) == 0x500
              && offsetof(ghost_boss, threat) == 0x510 && offsetof(ghost_boss, target) == 0x588
              && offsetof(ghost_boss, target_timer) == 0x58c && offsetof(ghost_boss, summon_timer) == 0x59c
              && offsetof(ghost_boss, bone_servants) == 0x5a4 && offsetof(ghost_boss, summon_pos) == 0x5c4
              && offsetof(ghost_boss, hits) == 0x5d4, "ghost_rider_rust: ghost_boss");
static_assert(sizeof(boss_attack) == 0x20 && sizeof(boss_threat) == 0x18 && sizeof(boss_target) == 0x18
              && offsetof(boss_target, flags) == 0x10 && sizeof(boss_offense_point) == 0x1c && sizeof(matrix) == 0x24
              && sizeof(loco_blend_set) == 0x14 && sizeof(GameTimer) == 4, "ghost_rider_rust: small records");
#pragma clang diagnostic pop
#endif

#ifndef RUST_GHOST_RIDER_RETIRED   // round 7: link-build --retire ghost_rider defines none of these (src/rust/notes/retire.md)
// The eight ai_state members' C++ bodies (game/unnamed_ghost_rider_0x4b9e70.cpp under RUST_GHOST_RIDER).
struct ai_state_gr_cpp : ai_state {
    void cpp_ghost_rider_boss_load();
    bool cpp_ghost_seat_rider();
    void cpp_ghost_ai_idle();
    void cpp_ghost_wander_update();
    bool cpp_ghost_wander_start();
    int  cpp_ghost_choose_attack();
    void cpp_ghost_ai_frame();
    void cpp_ghost_update_stage();
};

// The free functions' C++ bodies.
void cpp_cmd_ghost_stage();
void cpp_cmd_ghost_unlink();
void cpp_cmd_ghost_combat();
Character *cpp_ghost_find_rider();
void cpp_cmd_ghost_solo();
void cpp_ghost_find_floor_below(Character *unused, int layer, vector3 *pos);
void cpp_ghost_timer_set_random(int min_ms, int max_ms);
void cpp_ghost_set_stage1_anims(Character *c);
void cpp_ghost_setup_anims_unmounted(Character *c);
void cpp_ghost_setup_anims(Character *c);
void cpp_ghost_init_move_ptrs();
void cpp_ghost_unload();
void cpp_ghost_script_hook(Character *c);
void cpp_ghost_timer2_set_random(int min_ms, int max_ms);
void cpp_ghost_update_attack_points(Character *c);
void cpp_ghost_choose_move_target(Character *boss);
void cpp_ghost_anim_remap_in(Character *c, int *anims);
void cpp_ghost_anim_remap_out(Character *c, int *anims);
void cpp_ghost_set_foot_anims(Character *c);
void cpp_ghost_dismount(Character *c);
void cpp_ghost_set_ride_anims(Character *c);
bool cpp_ghost_cast_special(Character *c, int anim);
void cpp_ghost_fire_attack(Character *boss, Character *target);
void cpp_ghost_target_flags(Character *boss, boss_target *t);
int  cpp_ghost_is_own_move(Character *c);
bool cpp_ghost_attack_test(Character *c);
bool cpp_ghost_point_in_attack_cone(Character *c, boss_attack *move);
void cpp_ghost_resolve_hit(Character *c);
void cpp_ghost_revive_minions();
void cpp_ghost_set_solo(Character *rider);
void cpp_ghost_minions_deactivate();
#endif // RUST_GHOST_RIDER_RETIRED

// The Rust exports (src/rust/pathfinding/src/ghost_rider.rs). The members take the ai_state as `self_`.
extern "C" {
void rs_cmd_ghost_stage();
void rs_cmd_ghost_unlink();
void rs_cmd_ghost_combat();
Character *rs_ghost_find_rider();
void rs_cmd_ghost_solo();
void rs_ghost_find_floor_below(Character *unused, int layer, vector3 *pos);
void rs_ghost_rider_boss_load(ai_state *self_);
void rs_ghost_timer_set_random(int min_ms, int max_ms);
void rs_ghost_set_stage1_anims(Character *c);
void rs_ghost_setup_anims_unmounted(Character *c);
void rs_ghost_setup_anims(Character *c);
void rs_ghost_init_move_ptrs();
void rs_ghost_unload();
void rs_ghost_script_hook(Character *c);
bool rs_ghost_seat_rider(ai_state *self_);
void rs_ghost_ai_idle(ai_state *self_);
void rs_ghost_wander_update(ai_state *self_);
bool rs_ghost_wander_start(ai_state *self_);
int  rs_ghost_choose_attack(ai_state *self_);
void rs_ghost_timer2_set_random(int min_ms, int max_ms);
void rs_ghost_update_attack_points(Character *c);
void rs_ghost_choose_move_target(Character *boss);
void rs_ghost_ai_frame(ai_state *self_);
void rs_ghost_update_stage(ai_state *self_);
void rs_ghost_anim_remap_in(Character *c, int *anims);
void rs_ghost_anim_remap_out(Character *c, int *anims);
void rs_ghost_set_foot_anims(Character *c);
void rs_ghost_dismount(Character *c);
void rs_ghost_set_ride_anims(Character *c);
bool rs_ghost_cast_special(Character *c, int anim);
void rs_ghost_fire_attack(Character *boss, Character *target);
void rs_ghost_target_flags(Character *boss, boss_target *t);
int  rs_ghost_is_own_move(Character *c);
bool rs_ghost_attack_test(Character *c);
bool rs_ghost_point_in_attack_cone(Character *c, boss_attack *move);
void rs_ghost_resolve_hit(Character *c);
void rs_ghost_revive_minions();
void rs_ghost_set_solo(Character *rider);
void rs_ghost_minions_deactivate();

// One Rust call counter per function, in address order (the glue's names follow it).
#define RS_GR_COUNTERS 39
extern unsigned long long rs_ghost_rider_counters[RS_GR_COUNTERS];
}

#endif
