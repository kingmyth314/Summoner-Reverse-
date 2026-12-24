// engine/rust/objects_rust.h - the Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/objects.md and
// objects-design.md, 2026-12-14): game/objects.cpp also written in Rust (src/rust/pathfinding/src/objects.rs), for the
// 64-bit player build only. Not original source. Used only with RUST_OBJECTS (tools/link-build.mjs --rust /
// --rust-check, clang x64).
//
// Rust owns the unit's data: obj_slots, obj_used_list, obj_free_list, obj_slots_unk_9438a8, num_objects,
// obj_handle_next, obj_handle_max, objects_initialized and the storage of item_obj_pool (1000 records and one spare,
// constructed by the glue with placement new before main). The C++ unit does not define them under RUST_OBJECTS;
// objects.h's extern declarations resolve to the Rust's #[no_mangle] statics. obj_active_list stays C++.
//
// With RUST_OBJECTS each of the 27 ported functions sits in a window that renames its definition to cpp_<name>; the
// member functions become members of the reference classes below (the shared window device, src/rust/notes/README.md).
// modern/rust_objects.cpp defines the public names (forwarding to rs_<name>, or with RUST_OBJECTS_CHECK comparing).
#ifndef ENGINE_RUST_OBJECTS_RUST_H
#define ENGINE_RUST_OBJECTS_RUST_H

#include <stddef.h>
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/rendering/levelrender.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "summoner/player/player.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
// The 64-bit numbers objects.rs uses (the same ones are const asserts there).
static_assert(sizeof(obj) == 168 && offsetof(obj, next) == 8 && offsetof(obj, prev) == 16 && offsetof(obj, type) == 24
              && offsetof(obj, pos) == 28 && offsetof(obj, centre_offset) == 52 && offsetof(obj, start_navpoint) == 64
              && offsetof(obj, orient) == 72 && offsetof(obj, handle) == 144 && offsetof(obj, obj_flags) == 148
              && offsetof(obj, net_handle) == 156, "objects_rust: obj");
static_assert(sizeof(obj_slot) == 24 && offsetof(obj_slot, next) == 0 && offsetof(obj_slot, prev) == 8
              && offsetof(obj_slot, object) == 16, "objects_rust: obj_slot");
static_assert(sizeof(item_obj) == 200 && alignof(item_obj) == 8 && offsetof(item_obj, item) == 168
              && offsetof(item_obj, count) == 176 && offsetof(item_obj, level_item) == 180
              && offsetof(item_obj, in_container) == 184 && offsetof(item_obj, ground_face) == 192, "objects_rust: item_obj");
static_assert(sizeof(container) == 312 && offsetof(container, items) == 168 && offsetof(container, num_items) == 296
              && offsetof(container, mesh_item_type) == 304, "objects_rust: container");
static_assert(sizeof(matrix) == 36 && sizeof(vector3) == 12, "objects_rust: matrix");
static_assert(offsetof(Character, live_next) == 816 && offsetof(Character, live_prev) == 824
              && offsetof(Character, instance) == 808 && offsetof(Character, flags) == 832
              && offsetof(Character, loco_anims) == 1552 && offsetof(Character, anim_stand) == 1552
              && offsetof(Character, anim_ready) == 1564 && offsetof(Character, anim_run_hurt) == 1596
              && offsetof(Character, loco_blend) == 1804 && offsetof(Character, info) == 1928
              && offsetof(Character, anim_lod_counter) == 2072, "objects_rust: Character");
static_assert(offsetof(character_instance, action_anim) == 112, "objects_rust: character_instance");
static_assert(offsetof(item_info, type) == 8 && offsetof(ItemType, name) == 0 && offsetof(ItemType, mesh) == 24
              && sizeof(ItemType) == 328 && offsetof(vim, center) == 80 && offsetof(vim, radius) == 92, "objects_rust: items");
static_assert(sizeof(lobj) == 144 && offsetof(lobj, flags) == 16, "objects_rust: lobj");
static_assert(sizeof(lobj_ray) == 76 && offsetof(lobj_ray, start) == 0 && offsetof(lobj_ray, dir) == 12
              && offsetof(lobj_ray, _unk18) == 24 && offsetof(lobj_ray, flags) == 28 && offsetof(lobj_ray, require_flags) == 32
              && offsetof(lobj_ray, exclude_flags) == 36 && sizeof(lobj_hit) == 44 && offsetof(lobj_hit, num_hits) == 0
              && offsetof(lobj_hit, t) == 4 && offsetof(lobj_hit, face) == 36, "objects_rust: lobj_ray / lobj_hit");
static_assert(offsetof(Player, next) == 0 && offsetof(Player, handle) == 20, "objects_rust: Player");
static_assert(sizeof(character_speech_record) == 264 && offsetof(character_speech_record, speaker) == 256
              && offsetof(character_speech_record, time_left) == 260 && sizeof(spell_cooldown) == 12
              && offsetof(spell_cooldown, timer) == 8, "objects_rust: speech / cooldowns");
static_assert(CF_ANIM_LOD == 0x8000000 && CF_ANIM_LOD_PREV == 0x10000000 && NUM_LOCO_ANIMS == 18
              && MAX_CHARACTER_SPEECH == 16 && MAX_SPELL_COOLDOWNS == 100, "objects_rust: constants");
#pragma clang diagnostic pop
#endif

// The member functions' C++ bodies (game/objects.cpp under RUST_OBJECTS).
struct obj_ob_cpp : obj {
    void cpp_link_new(int type);
    bool cpp_is_living();
    bool cpp_is_dead_type();
};
struct item_obj_ob_cpp : item_obj {
    int  cpp_is_gold();
    bool cpp_is_in_view();
};
struct container_ob_cpp : container {
    bool cpp_is_in_view();
    void cpp_add_item(item_obj *it);
    void cpp_remove_item(item_obj *it);
    void cpp_clear();
    item_obj *cpp_get_item(int i);
};

// The free functions' C++ bodies.
void cpp_living_entities_update_footsteps();
void cpp_objects_init();
int  cpp_obj_create(obj *o);
int  cpp_obj_handle_base_next();
void cpp_objects_free_all_thunk();
void cpp_objects_free_all();
item_obj *cpp_item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer);
container *cpp_level_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer);
obj *cpp_obj_from_handle(int handle);
Character *cpp_living_from_handle(int handle);
int  cpp_handle_to_index(int handle);
void cpp_objects_reset();
void cpp_living_entity_level_start();
void cpp_objects_do_frame();
void cpp_objects_delete_marked();
void cpp_living_entities_move_all();
void cpp_objects_update_frame();

// The Rust exports (src/rust/pathfinding/src/objects.rs). Members take the object as `self_`.
extern "C" {
void rs_living_entities_update_footsteps();
void rs_objects_init();
void rs_obj_link_new(obj *self_, int type);
int  rs_obj_create(obj *o);
int  rs_obj_handle_base_next();
void rs_objects_free_all_thunk();
void rs_objects_free_all();
bool rs_obj_is_living(obj *self_);
bool rs_obj_is_dead_type(obj *self_);
item_obj *rs_item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer);
container *rs_level_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer);
int  rs_item_obj_is_gold(item_obj *self_);
bool rs_item_obj_is_in_view(item_obj *self_);
bool rs_container_is_in_view(container *self_);
void rs_container_add_item(container *self_, item_obj *it);
void rs_container_remove_item(container *self_, item_obj *it);
void rs_container_clear(container *self_);
item_obj *rs_container_get_item(container *self_, int i);
obj *rs_obj_from_handle(int handle);
Character *rs_living_from_handle(int handle);
int  rs_handle_to_index(int handle);
void rs_objects_reset();
void rs_living_entity_level_start();
void rs_objects_do_frame();
void rs_objects_delete_marked();
void rs_living_entities_move_all();
void rs_objects_update_frame();
void rs_obj_dtor(obj *self_);   // obj::~obj (0x469b40, empty); called only under RUST_OBJECTS_RETIRED

// One counter per function in the order above, then the events (objects.rs).
#define RS_OB_FUNCS 27
#define RS_OB_COUNTERS 29
extern unsigned long long rs_objects_counters[RS_OB_COUNTERS];
// The Rust's sizes of the data it owns (objects.rs, LAYOUT): obj_slots, item_obj_pool (with the spare record),
// sizeof(obj_slot), sizeof(item_obj), the pool's records; the glue compares them with the C++'s at the first frame.
extern const long long rs_objects_layout[5];
}

#endif
