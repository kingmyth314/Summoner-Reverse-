// engine/rust/gametarget_rust.h - the Rust port, round 2 (docs/future/rust-port.md, src/rust/notes/gametarget.md,
// 2026-12-13): the world mouse unit (game/gametarget.cpp) also written in Rust (src/rust/pathfinding/src/gametarget.rs),
// for the 64-bit player build only. Not original source. Used only with RUST_GAMETARGET (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// With RUST_GAMETARGET each of the unit's 22 compiled functions sits in a window that renames its definition to
// cpp_<name>; the calls inside the bodies keep the public names, which modern/rust_gametarget.cpp defines (forwarding
// to the Rust export rs_<name>, or with RUST_GAMETARGET_CHECK running both sides for the compared functions). The
// unit has no member functions. The static initialisers of its two GameTimers stay C++.
//
// The data stays C++'s (the unit's .data / .bss globals by their plain names), with one exception: the three
// function-local statics of world_mouse_frame (hit_pos, pick_index, hit_face) and pick_test_character's
// click_radius_fix have no linkage, so the Rust keeps its own copies (hit_pos etc. as Rust statics; the ClickRadius key
// through a glue shim that reads it once). Only one side's world_mouse_frame ever runs in a build (it is trace-only in
// check mode), so the two copies never disagree.
//
// Everything the Rust calls in other C++ goes through the extern "C" shims rs_cb_gt_* in modern/rust_gametarget.cpp.
// The Rust reads Character, obj, item_obj, container, lobj, lc_entry, Player, mp_player, camera, spell_info,
// skill_info, char_info, door_info and the ray records through byte offsets; the asserts below hold those numbers
// (64-bit), and gametarget.rs carries the same ones.
#ifndef ENGINE_RUST_GAMETARGET_RUST_H
#define ENGINE_RUST_GAMETARGET_RUST_H

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/ix.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/spells/spells.h"
#include "levelscripts/level_scripts.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(obj) == 0xa8 && offsetof(obj, next) == 8 && offsetof(obj, type) == 0x18 && offsetof(obj, pos) == 0x1c
              && offsetof(obj, centre_offset) == 0x34 && offsetof(obj, handle) == 0x90 && offsetof(obj, obj_flags) == 0x94
              && offsetof(obj, net_handle) == 0x9c, "gametarget_rust: obj");
static_assert(sizeof(Character) == 0x828 && offsetof(Character, name) == 0x308 && offsetof(Character, live_next) == 0x330
              && offsetof(Character, flags) == 0x340 && offsetof(Character, ai) == 0x348 && offsetof(Character, combat) == 0x5a8
              && offsetof(Character, hp) == 0x65c && offsetof(Character, info) == 0x788, "gametarget_rust: Character");
static_assert(offsetof(ai_state, flags) == 0x58 && offsetof(ai_state, target) == 0x68
              && offsetof(living_combat, chain_count) == 0x2c, "gametarget_rust: ai_state / living_combat");
static_assert(offsetof(item_obj, item) == 0xa8 && offsetof(item_obj, count) == 0xb0 && offsetof(item_info, type) == 8
              && offsetof(ItemType, mesh) == 0x18 && offsetof(vim, center) == 0x50 && offsetof(vim, radius) == 0x5c
              && offsetof(container, user) == 0x12c && offsetof(container, lock) == 0x134, "gametarget_rust: items");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, name) == 0 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 0x10
              && offsetof(lobj, pos) == 0x28 && offsetof(s3d_geometry, faces) == 0x38 && sizeof(s3d_face) == 0x14
              && offsetof(s3d_level, meshes) == 0x40 && sizeof(lobj_render_state) == 0xc
              && offsetof(lobj_render_state, flags) == 4, "gametarget_rust: lobj");
static_assert(sizeof(lc_entry) == 0x110 && offsetof(lc_entry, object) == 0 && offsetof(lc_entry, name) == 8
              && offsetof(lc_entry, flags) == 0x108 && offsetof(lc_entry, gold) == 0x10c, "gametarget_rust: lc_entry");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 0x14 && offsetof(Player, flags) == 0x18
              && offsetof(Player, mp_owner) == 0x20 && offsetof(Player, default_chain) == 0x19c
              && offsetof(mp_player, flags) == 0x18 && offsetof(mp_player, id) == 0x24, "gametarget_rust: Player");
static_assert(offsetof(camera, flags) == 0xc && offsetof(camera, wanted_dir) == 0x16c && offsetof(camera, elevation) == 0x198
              && offsetof(camera, view_pos) == 0x288, "gametarget_rust: camera");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, distance) == 0x98 && offsetof(spell_info, flags) == 0x9c
              && offsetof(spell_info, damage_type) == 0xa0 && sizeof(skill_info) == 0x48 && offsetof(skill_info, name) == 0,
              "gametarget_rust: spell_info / skill_info");
static_assert(offsetof(char_info, name) == 0 && offsetof(char_info, species) == 0x20 && offsetof(char_info, size) == 0xe4,
              "gametarget_rust: char_info");
static_assert(offsetof(door_info, lock) == 0x58 && offsetof(door_info, key) == 0x5c && sizeof(((door_info *)0)->key) == 4,
              "gametarget_rust: door_info");
static_assert(sizeof(ai_service_req) == 0xc && sizeof(ix_ray) == 0x18 && sizeof(plane) == 0x10 && offsetof(plane, d) == 0xc
              && sizeof(matrix) == 0x24 && sizeof(GameTimer) == 4, "gametarget_rust: small records");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, dir) == 0xc && offsetof(lobj_ray, _unk18) == 0x18
              && offsetof(lobj_ray, flags) == 0x1c && offsetof(lobj_ray, require_flags) == 0x20
              && offsetof(lobj_ray, exclude_flags) == 0x24 && offsetof(lobj_ray, min_radius) == 0x30
              && sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, t) == 4 && offsetof(lobj_hit, face) == 0x24
              && offsetof(lobj_hit, _unk28) == 0x28, "gametarget_rust: lobj_ray / lobj_hit");
#pragma clang diagnostic pop
#endif

// The unit's C++ bodies (game/gametarget.cpp under RUST_GAMETARGET), address order.
void cpp_world_pick_set_skill_filter(int skill);
void cpp_world_pick_clear_filter();
void cpp_party_order_attack(Character *target);
int  cpp_character_can_talk_to(Character *npc);
void cpp_world_tint_gold_object();
void cpp_world_hover_tint_object(obj *o, float r, float g, float b);
void cpp_object_open_pickup(obj *o);
int  cpp_world_pick_lobj(vector3 *origin, vector3 *dir, vector3 *hit, int *face);
void cpp_world_pick_reset();
void cpp_world_pick_debug_hook(lobj *l, int face);
void cpp_world_mouse_frame(unsigned int *input, vector3 *eye);
void cpp_world_hover_tint_character(lobj *l, float r, float g, float b);
void cpp_world_pick_under_mouse(vector3 *eye, vector3 *dir, vector3 *out, unsigned int *input);
int  cpp_world_mouse_hover_target(unsigned int *input, lobj *l, lobj *door, int face, vector3 *hit, obj *picked,
                                  Character *target, bool *valid);
bool cpp_world_pick_ground_point(int ok_cursor, int bad_cursor, lobj *l, int face, vector3 *pos, bool check);
void cpp_world_click_move(unsigned int *input, vector3 *pos, lobj *l);
void cpp_object_try_unlock_or_open(lobj *l);
void cpp_container_examine(lobj *l);
void cpp_player_talk_to(Character *npc);
obj *cpp_pick_test_character(vector3 *hit);
void cpp_chain_attack_select(unsigned int *input);
void cpp_object_use_container();
void cpp_hud_set_timed_highlight(int handle);

// The Rust exports (src/rust/pathfinding/src/gametarget.rs), the same order.
#define RS_GAMETARGET_COUNT 23
extern "C" {
extern unsigned long long rs_gametarget_counters[RS_GAMETARGET_COUNT];
void rs_world_pick_set_skill_filter(int skill);
void rs_world_pick_clear_filter();
void rs_party_order_attack(Character *target);
int  rs_character_can_talk_to(Character *npc);
void rs_world_tint_gold_object();
void rs_world_hover_tint_object(obj *o, float r, float g, float b);
void rs_object_open_pickup(obj *o);
int  rs_world_pick_lobj(vector3 *origin, vector3 *dir, vector3 *hit, int *face);
void rs_world_pick_reset();
void rs_world_pick_debug_hook(lobj *l, int face);
void rs_world_mouse_frame(unsigned int *input, vector3 *eye);
void rs_world_hover_tint_character(lobj *l, float r, float g, float b);
void rs_world_pick_under_mouse(vector3 *eye, vector3 *dir, vector3 *out, unsigned int *input);
int  rs_world_mouse_hover_target(unsigned int *input, lobj *l, lobj *door, int face, vector3 *hit, obj *picked,
                                 Character *target, bool *valid);
bool rs_world_pick_ground_point(int ok_cursor, int bad_cursor, lobj *l, int face, vector3 *pos, bool check);
void rs_world_click_move(unsigned int *input, vector3 *pos, lobj *l);
void rs_object_try_unlock_or_open(lobj *l);
void rs_container_examine(lobj *l);
void rs_player_talk_to(Character *npc);
obj *rs_pick_test_character(vector3 *hit);
void rs_chain_attack_select(unsigned int *input);
void rs_object_use_container();
void rs_hud_set_timed_highlight(int handle);
}

#endif // ENGINE_RUST_GAMETARGET_RUST_H
