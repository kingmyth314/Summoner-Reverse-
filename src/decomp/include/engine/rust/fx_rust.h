// engine/rust/fx_rust.h - the Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/fx.md, 2026-12-15): the
// effects unit (game/unnamed_fx_0x489c40.cpp) also written in Rust (src/rust/pathfinding/src/fx.rs), for the 64-bit
// player build only. Not original source. Used only with RUST_FX (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_FX 54 of the unit's functions sit in a window that renames their definition to cpp_<name>; the calls
// inside the bodies keep the public names, which modern/rust_fx.cpp defines (forwarding to the Rust export
// rs_fx_<name>, or with RUST_FX_CHECK running both sides for the check-mode functions). Left in C++: the
// effect_object constructor, destructor and virtual deinit, the static initialisers of fx_active_list and fx_pool,
// and the two empty hooks fx_link_hook / fx_summon_hook. The unit's ported functions are all free functions, so no
// derived class.
//
// The data stays C++'s; the Rust reaches it by its plain names. Every call out of the unit goes through the extern "C"
// shims rs_fx_cb_* of the glue, except the C runtime's strcmp, _stricmp and printf. The asserts below hold the byte
// offsets the Rust uses (64-bit); fx.rs carries the same numbers.
#ifndef ENGINE_RUST_FX_RUST_H
#define ENGINE_RUST_FX_RUST_H

#include <stddef.h>
#include "engine/effects/fx.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/spells/spells.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/character_instance.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(effect_object) == 0x130 && offsetof(effect_object, type) == 0x18
              && offsetof(effect_object, pos) == 0x1c && offsetof(effect_object, centre_offset) == 0x34
              && offsetof(effect_object, orient) == 0x48 && offsetof(effect_object, handle) == 0x90
              && offsetof(effect_object, obj_flags) == 0x94 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, fx_prev) == 0xb0 && offsetof(effect_object, instance) == 0xb8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, spell) == 0xc4
              && offsetof(effect_object, source) == 0xc8 && offsetof(effect_object, caster) == 0xcc
              && offsetof(effect_object, owner) == 0xd0 && offsetof(effect_object, trail_bitmap) == 0xd4
              && offsetof(effect_object, bits) == 0xd8 && offsetof(effect_object, target) == 0xdc
              && offsetof(effect_object, hit_handles) == 0xe0 && offsetof(effect_object, timer) == 0xf8
              && offsetof(effect_object, sound) == 0xfc && offsetof(effect_object, radius) == 0x100
              && offsetof(effect_object, start) == 0x104 && offsetof(effect_object, aim) == 0x110
              && offsetof(effect_object, avoid_area) == 0x11c && offsetof(effect_object, spell_effect) == 0x128,
              "fx_rust: effect_object");
static_assert(sizeof(fx_char_link) == 0x28 && offsetof(fx_char_link, prev) == 0x8 && offsetof(fx_char_link, fx) == 0x10
              && offsetof(fx_char_link, _unk0c) == 0x18 && offsetof(fx_char_link, character) == 0x20,
              "fx_rust: fx_char_link");
static_assert(sizeof(Character) == 0x828 && offsetof(Character, type) == 0x18 && offsetof(Character, pos) == 0x1c
              && offsetof(Character, centre_offset) == 0x34 && offsetof(Character, orient) == 0x48
              && offsetof(Character, handle) == 0x90 && offsetof(Character, instance) == 0x328
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, flags) == 0x340
              && offsetof(Character, level) == 0x664 && offsetof(Character, layer) == 0x6f0
              && offsetof(Character, info) == 0x788 && offsetof(Character, prop_tag) == 0x790
              && offsetof(Character, equipment) == 0x7c8, "fx_rust: Character");
static_assert(offsetof(char_info, size) == 0xe4 && offsetof(char_info, prop_tag_bones) == 0x200, "fx_rust: char_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, kind) == 0x8 && offsetof(ItemType, animation) == 0x20
              && offsetof(ItemType, slot) == 0x2c && offsetof(ItemType, charge_effect) == 0x90
              && offsetof(item_charge_effect, _unk0c) == 0xc && offsetof(item_info, type) == 0x8,
              "fx_rust: ItemType / item_info / item_charge_effect");
static_assert(offsetof(character_instance, _unkb4) == 0xcc && offsetof(character_instance, character) == 0x40,
              "fx_rust: character_instance");
static_assert(offsetof(vfx_instance, category) == 0x8 && offsetof(vfx_instance, time) == 0x10
              && offsetof(vfx_instance, length) == 0x14 && offsetof(vfx_instance, nodes) == 0x18
              && offsetof(vfx_instance, emitters) == 0x20 && offsetof(fx_rec98, glow) == 0x8c
              && offsetof(fx_rec98, next) == 0x90 && offsetof(fx_recb0, num_live) == 0x96
              && offsetof(fx_recb0, next) == 0xa8, "fx_rust: vfx_instance / fx_rec98 / fx_recb0");
static_assert(offsetof(vfx_base, num_emitters) == 0x8 && offsetof(vfx_base, num_frames) == 0x12
              && offsetof(vfx_base, num_desc21c) == 0x16 && offsetof(vfx_base, flags) == 0x18
              && offsetof(vfx_base, node_descs) == 0x20 && offsetof(vfx_base, emitters) == 0x28
              && offsetof(vfx_base, descs21c) == 0x2c && offsetof(vfx_base, _unk40) == 0x40
              && sizeof(vfx_node_desc) == 0xa8 && offsetof(vfx_node_desc, flags) == 0x18
              && offsetof(vfx_node_desc, glow_radius) == 0x28 && sizeof(vfx_emitter_desc) == 0xe8
              && offsetof(vfx_emitter_desc, frames) == 0x20 && offsetof(vfx_emitter_desc, rate) == 0x24
              && sizeof(vfx_desc21c) == 0x21c && offsetof(vfx_desc21c, time_a) == 0x4c
              && offsetof(vfx_desc21c, time_b) == 0x50, "fx_rust: vfx_base and its records");
static_assert(sizeof(spell_info) == 0xa8 && offsetof(spell_info, hit_effect) == 0x28
              && offsetof(spell_info, misc_effect) == 0x48 && offsetof(spell_info, duration) == 0x8c
              && sizeof(spell_effect) == 0x34 && offsetof(spell_effect, data) == 0x4
              && offsetof(spell_cast_params, target) == 0x4, "fx_rust: spell_info / spell_effect / spell_cast_params");
static_assert(sizeof(spell_hit) == 0x60 && offsetof(spell_hit, pos) == 0x8 && offsetof(spell_hit, orient) == 0x10
              && offsetof(spell_hit, source_type) == 0x18 && offsetof(spell_hit, item) == 0x20
              && offsetof(spell_hit, power) == 0x28, "fx_rust: spell_hit (the record copy at +0x2c, D27205)");
static_assert(sizeof(attached_light) == 0x98 && sizeof(avoid_area_desc) == 0x30 && sizeof(matrix) == 0x24
              && offsetof(pf_grid_cell, num_walls) == 0x4 && offsetof(pf_grid_cell, walls) == 0x8
              && offsetof(seg2d, b) == 0x8 && sizeof(GameTimer) == 4, "fx_rust: attached_light / pf_grid_cell / seg2d");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it. Two event slots follow.
#define RS_FX_FUNCS 54
#define RS_FX_COUNT 56

// The C++ bodies (the unit under RUST_FX).
effect_object *cpp_fx_alloc();
obj *cpp_obj_from_handle_b(int handle);
int  cpp_shadow_create_blob_bitmap();
void cpp_shadows_init();
void cpp_fx_lists_init();
void cpp_fx_shutdown();
void cpp_fx_destroy_all();
void cpp_fx_level_enter();
void cpp_fx_sky_list_clear();
void cpp_fx_level_leave();
void cpp_fx_sky_list_clear_thunk();
void cpp_fx_level_restart();
void cpp_fx_frame(float frametime, bool paused);
void cpp_fx_bind_character_tags(vfx_instance *vi, character_instance *ci, int tag);
bool cpp_fx_update_instance(effect_object *fx, float frametime);
bool cpp_fx_update_missile(effect_object *fx, float frametime);
bool cpp_fx_missile_hit(effect_object *fx, float frametime);
int  cpp_fx_count_spells_1a_1d_4e();
int  cpp_fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag);
effect_object *cpp_fx_create_instance(const char *effect, int kind, const vector3 *pos, const matrix *orient, bool flag);
int  cpp_fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b);
int  cpp_fx_create_at_camera(const char *effect, bool flag);
int  cpp_fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target);
effect_object *cpp_fx_new(int kind);
int  cpp_status_effect_update_fx(int handle, int status);
int  cpp_fx_create_ground_effect(int spell, int caster, const vector3 *pos, const matrix *orient);
int  cpp_fx_create_status_effect(int handle);
int  cpp_fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params);
int  cpp_fx_create_spell_effect_near(int spell, int caster, int owner, int ms);
int  cpp_fx_create_spell_effect_facing(int spell, int caster, int target);
int  cpp_titus_rock_erupt_fx(int handle);
int  cpp_character_equip_item_fx(int handle, ItemType *type);
int  cpp_fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient);
int  cpp_summon_spawn_effect(const char *effect, const vector3 *pos, const matrix *orient, Character *c, int ms,
                             float radius, int layer);
int  cpp_fx_get_status_holder(int handle);
int  cpp_status_stone_fx(int handle);
void cpp_fx_stop_status_effects(int handle);
void cpp_fx_stop_status_aura(int handle);
int  cpp_fx_create_world(const char *effect, bool flag);
void cpp_fx_set_target(int fx, int target);
void cpp_fx_stop(int fx);
void cpp_fx_destroy(int handle);
bool cpp_fx_is_finished(int fx, float *progress);
bool cpp_fx_remove_missiles_from(int handle);
void cpp_fx_end_owned(int handle, int destroy);
attached_light *cpp_level_light_get(int i);
void cpp_fx_summon_hook_stub(int fx, int arg);
void cpp_fx_link_character_obj(effect_object *fx, Character *c, bool hook);
void cpp_fx_link_character(int fx, Character *c, bool hook);
void cpp_fx_find_spawn_point(matrix *out, Character *c, float distance);
void cpp_fx_disable_by_effect_name(const char *name);
void cpp_fx_pause_for_cutscene();
void cpp_fx_destroy_spell_effects();
void cpp_fx_resume_after_cutscene();

// The Rust exports (src/rust/pathfinding/src/fx.rs).
extern "C" {
extern unsigned long long rs_fx_counters[RS_FX_COUNT];
effect_object *rs_fx_fx_alloc();
obj *rs_fx_obj_from_handle_b(int handle);
int  rs_fx_shadow_create_blob_bitmap();
void rs_fx_shadows_init();
void rs_fx_fx_lists_init();
void rs_fx_fx_shutdown();
void rs_fx_fx_destroy_all();
void rs_fx_fx_level_enter();
void rs_fx_fx_sky_list_clear();
void rs_fx_fx_level_leave();
void rs_fx_fx_sky_list_clear_thunk();
void rs_fx_fx_level_restart();
void rs_fx_fx_frame(float frametime, bool paused);
void rs_fx_fx_bind_character_tags(vfx_instance *vi, character_instance *ci, int tag);
bool rs_fx_fx_update_instance(effect_object *fx, float frametime);
bool rs_fx_fx_update_missile(effect_object *fx, float frametime);
bool rs_fx_fx_missile_hit(effect_object *fx, float frametime);
int  rs_fx_fx_count_spells_1a_1d_4e();
int  rs_fx_fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag);
effect_object *rs_fx_fx_create_instance(const char *effect, int kind, const vector3 *pos, const matrix *orient,
                                        bool flag);
int  rs_fx_fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b);
int  rs_fx_fx_create_at_camera(const char *effect, bool flag);
int  rs_fx_fx_create_missile(int spell, const vector3 *start, const matrix *orient, int caster, int target);
effect_object *rs_fx_fx_new(int kind);
int  rs_fx_status_effect_update_fx(int handle, int status);
int  rs_fx_fx_create_ground_effect(int spell, int caster, const vector3 *pos, const matrix *orient);
int  rs_fx_fx_create_status_effect(int handle);
int  rs_fx_fx_create_spell_area(int spell, int caster, const vector3 *pos, spell_cast_params *params);
int  rs_fx_fx_create_spell_effect_near(int spell, int caster, int owner, int ms);
int  rs_fx_fx_create_spell_effect_facing(int spell, int caster, int target);
int  rs_fx_titus_rock_erupt_fx(int handle);
int  rs_fx_character_equip_item_fx(int handle, ItemType *type);
int  rs_fx_fx_create_spell_effect_at(int spell, int caster, int owner, int ms, const vector3 *pos, const matrix *orient);
int  rs_fx_summon_spawn_effect(const char *effect, const vector3 *pos, const matrix *orient, Character *c, int ms,
                               float radius, int layer);
int  rs_fx_fx_get_status_holder(int handle);
int  rs_fx_status_stone_fx(int handle);
void rs_fx_fx_stop_status_effects(int handle);
void rs_fx_fx_stop_status_aura(int handle);
int  rs_fx_fx_create_world(const char *effect, bool flag);
void rs_fx_fx_set_target(int fx, int target);
void rs_fx_fx_stop(int fx);
void rs_fx_fx_destroy(int handle);
bool rs_fx_fx_is_finished(int fx, float *progress);
bool rs_fx_fx_remove_missiles_from(int handle);
void rs_fx_fx_end_owned(int handle, int destroy);
attached_light *rs_fx_level_light_get(int i);
void rs_fx_fx_summon_hook_stub(int fx, int arg);
void rs_fx_fx_link_character_obj(effect_object *fx, Character *c, bool hook);
void rs_fx_fx_link_character(int fx, Character *c, bool hook);
void rs_fx_fx_find_spawn_point(matrix *out, Character *c, float distance);
void rs_fx_fx_disable_by_effect_name(const char *name);
void rs_fx_fx_pause_for_cutscene();
void rs_fx_fx_destroy_spell_effects();
void rs_fx_fx_resume_after_cutscene();
}

#endif
