// engine/rust/render_scene_rust.h - the Rust port, round 10 (docs/future/rust-port.md, src/rust/notes/render_scene.md,
// 2026-12-18): the scene (game/unnamed_render_scene_0x481680.cpp) also written in Rust
// (src/rust/pathfinding/src/render_scene.rs), for the 64-bit player build only. Not original source. Used only with
// RUST_RENDER_SCENE (tools/link-build.mjs --rust / --rust-check, clang x64).
//
// With RUST_RENDER_SCENE each of the unit's 77 functions sits in a window that renames its definition to cpp_<name>; the
// calls inside the bodies keep the public names, which modern/rust_render_scene.cpp defines (forwarding to the Rust
// export rs_render_scene_<name>, or with RUST_RENDER_SCENE_CHECK running both sides for the compared functions). The
// data stays C++'s; the Rust reaches it by its plain names. Every call out of the unit goes through the glue's extern "C"
// shims render_scene_cb_*. The asserts hold the byte offsets the Rust uses (64-bit); render_scene.rs has the same numbers.
#ifndef ENGINE_RUST_RENDER_SCENE_RUST_H
#define ENGINE_RUST_RENDER_SCENE_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/os/memory.h"
#include "vsdk/parse/parse.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/conversation.h"
#include "summoner/player/player.h"
#include "summoner/summoner.h"

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(obj) == 0xa8 && offsetof(obj, next) == 0x8 && offsetof(obj, type) == 0x18
              && offsetof(obj, pos) == 0x1c && offsetof(obj, orient) == 0x48 && offsetof(obj, handle) == 0x90
              && offsetof(obj, obj_flags) == 0x94 && offsetof(obj, bound_radius) == 0x98,
              "render_scene_rust: obj");
static_assert(sizeof(Character) == 0x828 && offsetof(Character, flags) == 0x340
              && offsetof(Character, info) == 0x788 && offsetof(Character, instance) == 0x328
              && offsetof(Character, hp) == 0x65c && offsetof(Character, ai) == 0x348
              && offsetof(Character, cutscene_object) == 0x744 && offsetof(Character, ground_lobj) == 0x6ec
              && offsetof(Character, ground_face) == 0x6ee && offsetof(Character, prop_tag) == 0x790
              && offsetof(Character, equipment) == 0x7c8 && offsetof(Character, num_attachments) == 0x798
              && offsetof(Character, attachments) == 0x79c && offsetof(Character, light_level) == 0x81c
              && offsetof(Character, live_next) == 0x330 && offsetof(Character, hp_text_timer) == 0x75c
              && offsetof(Character, hp_overflow) == 0x754 && offsetof(Character, pos_mod_text_timer) == 0x760
              && offsetof(Character, pos_mod_text) == 0x758 && offsetof(Character, float_text) == 0x764
              && offsetof(Character, float_text_rgb) == 0x775 && offsetof(Character, float_text_scale) == 0x778
              && offsetof(Character, name) == 0x308,
              "render_scene_rust: Character");
static_assert(sizeof(ai_state) == 0x260 && offsetof(ai_state, flags) == 0x58,
              "render_scene_rust: ai_state");
static_assert(sizeof(item_obj) == 0xc8 && offsetof(item_obj, item) == 0xa8
              && offsetof(item_obj, in_container) == 0xb8 && offsetof(item_obj, ground_face) == 0xc0,
              "render_scene_rust: item_obj");
static_assert(sizeof(container) == 0x138 && offsetof(container, num_items) == 0x128
              && offsetof(container, items) == 0xa8 && offsetof(container, mesh_item_type) == 0x130,
              "render_scene_rust: container");
static_assert(sizeof(item_info) == 0x18 && offsetof(item_info, type) == 0x8,
              "render_scene_rust: item_info");
static_assert(sizeof(ItemType) == 0x148 && offsetof(ItemType, name) == 0x0 && offsetof(ItemType, mesh) == 0x18,
              "render_scene_rust: ItemType");
static_assert(sizeof(char_info) == 0x488 && offsetof(char_info, species) == 0x20
              && offsetof(char_info, icon_height) == 0x30c && offsetof(char_info, prop_tag_bones) == 0x200
              && offsetof(char_info, vfx) == 0x18 && offsetof(char_info, flags) == 0x300
              && offsetof(char_info, alt_parent) == 0x320 && offsetof(char_info, alt_textures) == 0x310,
              "render_scene_rust: char_info");
static_assert(sizeof(character_instance) == 0xe8 && offsetof(character_instance, character) == 0x40
              && offsetof(character_instance, _unkb4) == 0xcc,
              "render_scene_rust: character_instance");
static_assert(sizeof(vim) == 0x68 && offsetof(vim, center) == 0x50 && offsetof(vim, radius) == 0x5c,
              "render_scene_rust: vim");
static_assert(sizeof(lobj) == 0x90 && offsetof(lobj, mesh) == 0x8 && offsetof(lobj, flags) == 0x10
              && offsetof(lobj, pos) == 0x28 && offsetof(lobj, orient) == 0x34
              && offsetof(lobj, centre) == 0x58 && offsetof(lobj, bbox_min) == 0x64
              && offsetof(lobj, bbox_max) == 0x70,
              "render_scene_rust: lobj");
static_assert(sizeof(s3d_geometry) == 0x88 && offsetof(s3d_geometry, _unk30) == 0x4c
              && offsetof(s3d_geometry, vertices) == 0x10,
              "render_scene_rust: s3d_geometry");
static_assert(sizeof(lobj_render_state) == 0xc && offsetof(lobj_render_state, seethru) == 0x0
              && offsetof(lobj_render_state, flags) == 0x4 && offsetof(lobj_render_state, timer) == 0x8,
              "render_scene_rust: lobj_render_state");
static_assert(sizeof(lobj_glow_ref) == 0x4 && offsetof(lobj_glow_ref, glow) == 0x0
              && offsetof(lobj_glow_ref, occluder) == 0x2,
              "render_scene_rust: lobj_glow_ref");
static_assert(sizeof(levelrender_entry) == 0x18 && offsetof(levelrender_entry, type) == 0x0
              && offsetof(levelrender_entry, lobj) == 0x2 && offsetof(levelrender_entry, depth) == 0x4
              && offsetof(levelrender_entry, dist) == 0x8 && offsetof(levelrender_entry, object) == 0x10,
              "render_scene_rust: levelrender_entry");
static_assert(sizeof(levelrender_attach_entry) == 0x60 && offsetof(levelrender_attach_entry, character) == 0x18
              && offsetof(levelrender_attach_entry, item) == 0x20
              && offsetof(levelrender_attach_entry, light) == 0x28
              && offsetof(levelrender_attach_entry, pos) == 0x2c
              && offsetof(levelrender_attach_entry, orient) == 0x38,
              "render_scene_rust: levelrender_attach_entry");
static_assert(sizeof(levelrender_effect_entry) == 0x28 && offsetof(levelrender_effect_entry, fx) == 0x18
              && offsetof(levelrender_effect_entry, ref) == 0x20,
              "render_scene_rust: levelrender_effect_entry");
static_assert(sizeof(vfx_node_ref) == 0x8 && offsetof(vfx_node_ref, index) == 0x0
              && offsetof(vfx_node_ref, kind) == 0x2 && offsetof(vfx_node_ref, inst) == 0x4,
              "render_scene_rust: vfx_node_ref");
static_assert(sizeof(door_info) == 0x98 && offsetof(door_info, closed_pos) == 0xc
              && offsetof(door_info, open_pos) == 0x28 && offsetof(door_info, state) == 0x54,
              "render_scene_rust: door_info");
static_assert(sizeof(effect_object) == 0x130 && offsetof(effect_object, fx_next) == 0xa8
              && offsetof(effect_object, bits) == 0xd8 && offsetof(effect_object, instance) == 0xb8
              && offsetof(effect_object, kind) == 0xc0 && offsetof(effect_object, owner) == 0xd0
              && offsetof(effect_object, timer) == 0xf8 && offsetof(effect_object, trail_bitmap) == 0xd4
              && offsetof(effect_object, start) == 0x104 && offsetof(effect_object, radius) == 0x100,
              "render_scene_rust: effect_object");
static_assert(sizeof(vfx_instance) == 0x48 && offsetof(vfx_instance, id_bits) == 0x0
              && offsetof(vfx_instance, render_alpha) == 0x4 && offsetof(vfx_instance, nodes) == 0x18
              && offsetof(vfx_instance, insts21c) == 0x24 && offsetof(vfx_instance, emitters) == 0x20
              && offsetof(vfx_instance, pos) == 0x30 && offsetof(vfx_instance, _unk3c) == 0x3c
              && offsetof(vfx_instance, _unk0c) == 0xc,
              "render_scene_rust: vfx_instance");
static_assert(sizeof(vfx_base) == 0x58 && offsetof(vfx_base, node_descs) == 0x20
              && offsetof(vfx_base, name) == 0x0 && offsetof(vfx_base, descs21c) == 0x2c
              && offsetof(vfx_base, emitters) == 0x28 && offsetof(vfx_base, num_emitters) == 0x8
              && offsetof(vfx_base, num_nodes) == 0x4 && offsetof(vfx_base, num_desc21c) == 0x16
              && offsetof(vfx_base, num_tags) == 0x10 && offsetof(vfx_base, tags) == 0x3c
              && offsetof(vfx_base, pos) == 0x48,
              "render_scene_rust: vfx_base");
static_assert(sizeof(vfx_node_desc) == 0xa8 && offsetof(vfx_node_desc, vis_flags) == 0x18
              && offsetof(vfx_node_desc, pos) == 0x1c && offsetof(vfx_node_desc, cull_radius) == 0x2c
              && offsetof(vfx_node_desc, glow_radius) == 0x28 && offsetof(vfx_node_desc, flags) == 0x18,
              "render_scene_rust: vfx_node_desc");
static_assert(sizeof(vfx_desc21c) == 0x21c && offsetof(vfx_desc21c, vis_flags) == 0x6a,
              "render_scene_rust: vfx_desc21c");
static_assert(sizeof(vfx_emitter_desc) == 0xe8 && offsetof(vfx_emitter_desc, centre) == 0x3c
              && offsetof(vfx_emitter_desc, radius) == 0x48 && offsetof(vfx_emitter_desc, vis_flags) == 0x28,
              "render_scene_rust: vfx_emitter_desc");
static_assert(sizeof(fx_rec98) == 0x98 && offsetof(fx_rec98, next) == 0x90 && offsetof(fx_rec98, glow) == 0x8c,
              "render_scene_rust: fx_rec98");
static_assert(sizeof(vfx_inst21c) == 0xe8 && offsetof(vfx_inst21c, flags) == 0x68
              && offsetof(vfx_inst21c, next) == 0xe0,
              "render_scene_rust: vfx_inst21c");
static_assert(sizeof(fx_recb0) == 0xb0 && offsetof(fx_recb0, next) == 0xa8,
              "render_scene_rust: fx_recb0");
static_assert(sizeof(vfx_base_tag) == 0x14 && offsetof(vfx_base_tag, name) == 0x0
              && offsetof(vfx_base_tag, count) == 0xc && offsetof(vfx_base_tag, refs) == 0x10,
              "render_scene_rust: vfx_base_tag");
static_assert(sizeof(s3d_vis_set) == 0x18 && offsetof(s3d_vis_set, name) == 0x0
              && offsetof(s3d_vis_set, count) == 0x8 && offsetof(s3d_vis_set, indices) == 0x10,
              "render_scene_rust: s3d_vis_set");
static_assert(sizeof(Player) == 0x1a0 && offsetof(Player, _unk18) == 0x28 && offsetof(Player, _unk1c) == 0x2c,
              "render_scene_rust: Player");
static_assert(sizeof(fx_char_link) == 0x28 && offsetof(fx_char_link, next) == 0x0
              && offsetof(fx_char_link, fx) == 0x10 && offsetof(fx_char_link, character) == 0x20,
              "render_scene_rust: fx_char_link");
static_assert(sizeof(character_speech_record) == 0x108 && offsetof(character_speech_record, speaker) == 0x100
              && offsetof(character_speech_record, text) == 0x0,
              "render_scene_rust: character_speech_record");
static_assert(sizeof(attached_light) == 0x98 && offsetof(attached_light, type) == 0x0
              && offsetof(attached_light, pos) == 0x14 && offsetof(attached_light, world_pos) == 0x20
              && offsetof(attached_light, r) == 0x2c && offsetof(attached_light, g) == 0x30
              && offsetof(attached_light, b) == 0x34 && offsetof(attached_light, intensity) == 0x38
              && offsetof(attached_light, has_range) == 0x48 && offsetof(attached_light, range_near) == 0x4c
              && offsetof(attached_light, range_far) == 0x50 && offsetof(attached_light, _unk55) == 0x55,
              "render_scene_rust: attached_light");
static_assert(sizeof(lobj_ray) == 0x4c && offsetof(lobj_ray, start) == 0x0 && offsetof(lobj_ray, dir) == 0xc
              && offsetof(lobj_ray, _unk18) == 0x18 && offsetof(lobj_ray, flags) == 0x1c
              && offsetof(lobj_ray, require_flags) == 0x20 && offsetof(lobj_ray, exclude_flags) == 0x24
              && offsetof(lobj_ray, min_radius) == 0x30,
              "render_scene_rust: lobj_ray");
static_assert(sizeof(lobj_hit) == 0x2c && offsetof(lobj_hit, num_hits) == 0x0,
              "render_scene_rust: lobj_hit");
static_assert(sizeof(gr_light_desc) == 0x28 && offsetof(gr_light_desc, _unk00) == 0x0
              && offsetof(gr_light_desc, _unk04) == 0x4 && offsetof(gr_light_desc, _unk08) == 0x8
              && offsetof(gr_light_desc, appearance) == 0x10 && offsetof(gr_light_desc, f14) == 0x18
              && offsetof(gr_light_desc, tint) == 0x1c && offsetof(gr_light_desc, model_prefix) == 0x20,
              "render_scene_rust: gr_light_desc");
static_assert(sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, x) == 0x0 && offsetof(gr_vertex, sx) == 0xc
              && offsetof(gr_vertex, sy) == 0x10 && offsetof(gr_vertex, flags) == 0x19,
              "render_scene_rust: gr_vertex");
static_assert(sizeof(camera) == 0x2b8 && offsetof(camera, view_pos) == 0x288 && offsetof(camera, flags) == 0xc
              && offsetof(camera, elevation) == 0x198 && offsetof(camera, high_view_requested) == 0x9
              && offsetof(camera, high_view_suppressed) == 0x8,
              "render_scene_rust: camera");
static_assert(sizeof(conversation_speaker) == 0x30 && offsetof(conversation_speaker, flags) == 0x8,
              "render_scene_rust: conversation_speaker");
static_assert(sizeof(Mempool) == 0x20 && offsetof(Mempool, offset) == 0xc,
              "render_scene_rust: Mempool");
static_assert(sizeof(TextFile) == 0x58 && offsetof(TextFile, buffer) == 0x0,
              "render_scene_rust: TextFile");
static_assert(sizeof(detail_level) == 0x28 && offsetof(detail_level, fog_multiplier) == 0x20
              && offsetof(detail_level, unlock_medium) == 0x24 && offsetof(detail_level, unlock_high) == 0x25
              && offsetof(detail_level, small_mesh_culling) == 0x26,
              "render_scene_rust: detail_level");
static_assert(sizeof(level_layer_vis_rec) == 0x18 && offsetof(level_layer_vis_rec, count) == 0x0
              && offsetof(level_layer_vis_rec, sets) == 0x8 && offsetof(level_layer_vis_rec, sets_high) == 0x10,
              "render_scene_rust: level_layer_vis_rec");
static_assert(sizeof(s3d_level) == 0x170 && offsetof(s3d_level, filename) == 0x20
              && offsetof(s3d_level, num_meshes) == 0x38 && offsetof(s3d_level, meshes) == 0x40
              && offsetof(s3d_level, num_vis_sets) == 0x88 && offsetof(s3d_level, vis_sets) == 0x90,
              "render_scene_rust: s3d_level");
static_assert(sizeof(Summoner_options) >= 0x35 && offsetof(__typeof__(Summoner_options), detail_14) == 0x14
              && offsetof(__typeof__(Summoner_options), detail_18) == 0x18 && offsetof(__typeof__(Summoner_options), texture_quality) == 0x1c
              && offsetof(__typeof__(Summoner_options), lightmaps_off) == 0x20 && offsetof(__typeof__(Summoner_options), cfg_21) == 0x21
              && offsetof(__typeof__(Summoner_options), detail_24) == 0x24 && offsetof(__typeof__(Summoner_options), fog_quality) == 0x28
              && offsetof(__typeof__(Summoner_options), antialias) == 0x2c && offsetof(__typeof__(Summoner_options), gamma_correction) == 0x30
              && offsetof(__typeof__(Summoner_options), cfg_34) == 0x34, "render_scene_rust: Summoner_options");
static_assert(offsetof(gr__Screen, max_w) == 0x4 && offsetof(gr__Screen, max_h) == 0x8 && offsetof(gr__Screen, mode) == 0xc
              && offsetof(gr__Screen, offset_y) == 0x30 && offsetof(gr__Screen, clip_height) == 0x38
              && offsetof(gr__Screen, fog_far) == 0x6c, "render_scene_rust: gr_screen (the rest: the glue)");
static_assert(LEVELRENDER_POOL_SIZE == 2 * 0xc800 && LEVELRENDER_POOL_SIZE / sizeof(levelrender_entry) >= 0xc800 / 0x10
              && LEVELRENDER_POOL_SIZE / sizeof(levelrender_attach_entry) >= 0xc800 / 0x4c
              && LEVELRENDER_POOL_SIZE / sizeof(levelrender_effect_entry) >= 0xc800 / 0x1c,
              "render_scene_rust: the entry pool holds at least as many entries of each kind as Sum.exe's");
#pragma clang diagnostic pop
#endif

// The function order of the counters (address order); the Rust's C_* constants follow it.
#define RS_RENDER_SCENE_COUNT 77

// The C++ bodies (the unit under RUST_RENDER_SCENE).
void cpp_cmd_lod_dist();
void cpp_cmd_main_lod_dist();
void cpp_cmd_render_level();
void cpp_cmd_render_characters();
void cpp_cmd_render_effects();
void cpp_cmd_set_fog();
void cpp_character_draw_overhead_bitmap(Character *c, int bm);
void cpp_char_fog_set(float near_dist, float far_dist);
void cpp_char_fog_disable();
float cpp_char_fog_get_far();
void cpp_cmd_Cull_ground();
void cpp_cmd_Cull_ground_too();
void cpp_levelrender_fade_out_start();
void cpp_levelrender_fade_reset();
bool cpp_hover_tint_active();
void cpp_hover_tint_set_object(obj *o, float r, float g, float b);
void cpp_hover_tint_set_character(lobj *l, float r, float g, float b);
void cpp_level_set_current_layer(int layer);
void cpp_levelrender_render_scene();
void cpp_levelrender_fog_enable();
void cpp_levelrender_fade_occluders(s3d_vis_set **sets, int count);
void cpp_levelrender_fog_disable();
void cpp_levelrender_setup_level_lights();
void cpp_levelrender_build_draw_lists();
void cpp_levelrender_add_character(Character *c);
void cpp_levelrender_add_bone_attachment(Character *c, ItemType *item, int tag);
void cpp_levelrender_push_attachment(ItemType *item, Character *c, const vector3 *pos, const matrix *orient, ubyte alpha, float light);
void cpp_levelrender_add_items(item_obj *it);
void cpp_levelrender_add_containers(container *ct);
void cpp_levelrender_add_lobjs(s3d_vis_set **sets, int count);
void cpp_levelrender_add_lobj(lobj *l, int index);
void cpp_levelrender_add_effects(s3d_vis_set **sets, int count);
void cpp_levelrender_effect_apply_vis(effect_object *fx, s3d_vis_set **sets, int count);
bool cpp_levelrender_add_effect_entry(vector3 pos, float cull_radius, float sort_radius, effect_object *fx, int kind, int index, void *inst, int cull);
void cpp_lamp_glows_draw();
void cpp_lamp_glow_update_lobjs();
void cpp_lamp_glow_update_effects();
void cpp_levelrender_sort_back_to_front(int count, levelrender_entry **list);
void cpp_levelrender_draw_health_bars(levelrender_entry *e);
void cpp_overhead_label_slots_expire();
void cpp_levelrender_draw_speech_text(character_speech_record *s);
void cpp_overhead_label_place(int x, int y, int h, int *side, int *row);
void cpp_levelrender_draw_name_labels();
void cpp_levelrender_draw_float_text(levelrender_entry *e);
void cpp_levelrender_draw_speaker_icons();
void cpp_levelrender_draw_list(int count, levelrender_entry **list, bool sorted);
void cpp_levelrender_rank_light(lobj *l, attached_light *light, unsigned int *count, float *weights, attached_light **lights);
unsigned int cpp_levelrender_lobj_collect_projections(int index);
int cpp_levelrender_level_load();
void cpp_detail_levels_parse_table();
void cpp_levelrender_apply_lobj_detail_flag();
void cpp_levelrender_level_unload();
void cpp_levelrender_clear_draw_lists();
void cpp_fog_set_distances(float near_dist, float far_dist);
void cpp_fog_set_level_default(float a, float b);
void cpp_fog_restore_level_default();
bool cpp_levelrender_get_flag_22fb6f7();
float cpp_fog_get_near_current();
float cpp_fog_get_far_current();
int cpp_level_vis_load(const char *level_name);
void cpp_level_vis_parse(TextFile *tf);
void cpp_level_vis_reset();
void cpp_fog_set_high_camera_default();
void cpp_fog_set_low_camera_default();
void cpp_fog_set_color(int r, int g, int b);
void cpp_fog_set_layer(int layer, float a, float b, int r, int g, int bl);
void cpp_level_vis_force_begin();
void cpp_level_vis_invalidate();
void cpp_level_vis_force_reset();
void cpp_level_vis_force_add(const char *name);
void cpp_level_vis_force_end();
void cpp_fog_layer_set_snow(int layer, bool snow);
bool cpp_fog_layer_snow_allowed(int layer);
void cpp_fx_draw_flagged_particles();
void cpp_overhead_label_slots_clear();
void cpp_options_apply_detail();
void cpp_detail_apply_level_settings();

// The Rust exports (src/rust/pathfinding/src/render_scene.rs).
extern "C" {
extern unsigned long long rs_render_scene_counters[RS_RENDER_SCENE_COUNT];
void rs_render_scene_cmd_lod_dist();
void rs_render_scene_cmd_main_lod_dist();
void rs_render_scene_cmd_render_level();
void rs_render_scene_cmd_render_characters();
void rs_render_scene_cmd_render_effects();
void rs_render_scene_cmd_set_fog();
void rs_render_scene_character_draw_overhead_bitmap(Character *c, int bm);
void rs_render_scene_char_fog_set(float near_dist, float far_dist);
void rs_render_scene_char_fog_disable();
float rs_render_scene_char_fog_get_far();
void rs_render_scene_cmd_Cull_ground();
void rs_render_scene_cmd_Cull_ground_too();
void rs_render_scene_levelrender_fade_out_start();
void rs_render_scene_levelrender_fade_reset();
bool rs_render_scene_hover_tint_active();
void rs_render_scene_hover_tint_set_object(obj *o, float r, float g, float b);
void rs_render_scene_hover_tint_set_character(lobj *l, float r, float g, float b);
void rs_render_scene_level_set_current_layer(int layer);
void rs_render_scene_levelrender_render_scene();
void rs_render_scene_levelrender_fog_enable();
void rs_render_scene_levelrender_fade_occluders(s3d_vis_set **sets, int count);
void rs_render_scene_levelrender_fog_disable();
void rs_render_scene_levelrender_setup_level_lights();
void rs_render_scene_levelrender_build_draw_lists();
void rs_render_scene_levelrender_add_character(Character *c);
void rs_render_scene_levelrender_add_bone_attachment(Character *c, ItemType *item, int tag);
void rs_render_scene_levelrender_push_attachment(ItemType *item, Character *c, const vector3 *pos, const matrix *orient, ubyte alpha, float light);
void rs_render_scene_levelrender_add_items(item_obj *it);
void rs_render_scene_levelrender_add_containers(container *ct);
void rs_render_scene_levelrender_add_lobjs(s3d_vis_set **sets, int count);
void rs_render_scene_levelrender_add_lobj(lobj *l, int index);
void rs_render_scene_levelrender_add_effects(s3d_vis_set **sets, int count);
void rs_render_scene_levelrender_effect_apply_vis(effect_object *fx, s3d_vis_set **sets, int count);
bool rs_render_scene_levelrender_add_effect_entry(const vector3 *pos, float cull_radius, float sort_radius, effect_object *fx, int kind, int index, void *inst, int cull);
void rs_render_scene_lamp_glows_draw();
void rs_render_scene_lamp_glow_update_lobjs();
void rs_render_scene_lamp_glow_update_effects();
void rs_render_scene_levelrender_sort_back_to_front(int count, levelrender_entry **list);
void rs_render_scene_levelrender_draw_health_bars(levelrender_entry *e);
void rs_render_scene_overhead_label_slots_expire();
void rs_render_scene_levelrender_draw_speech_text(character_speech_record *s);
void rs_render_scene_overhead_label_place(int x, int y, int h, int *side, int *row);
void rs_render_scene_levelrender_draw_name_labels();
void rs_render_scene_levelrender_draw_float_text(levelrender_entry *e);
void rs_render_scene_levelrender_draw_speaker_icons();
void rs_render_scene_levelrender_draw_list(int count, levelrender_entry **list, bool sorted);
void rs_render_scene_levelrender_rank_light(lobj *l, attached_light *light, unsigned int *count, float *weights, attached_light **lights);
unsigned int rs_render_scene_levelrender_lobj_collect_projections(int index);
int rs_render_scene_levelrender_level_load();
void rs_render_scene_detail_levels_parse_table();
void rs_render_scene_levelrender_apply_lobj_detail_flag();
void rs_render_scene_levelrender_level_unload();
void rs_render_scene_levelrender_clear_draw_lists();
void rs_render_scene_fog_set_distances(float near_dist, float far_dist);
void rs_render_scene_fog_set_level_default(float a, float b);
void rs_render_scene_fog_restore_level_default();
bool rs_render_scene_levelrender_get_flag_22fb6f7();
float rs_render_scene_fog_get_near_current();
float rs_render_scene_fog_get_far_current();
int rs_render_scene_level_vis_load(const char *level_name);
void rs_render_scene_level_vis_parse(TextFile *tf);
void rs_render_scene_level_vis_reset();
void rs_render_scene_fog_set_high_camera_default();
void rs_render_scene_fog_set_low_camera_default();
void rs_render_scene_fog_set_color(int r, int g, int b);
void rs_render_scene_fog_set_layer(int layer, float a, float b, int r, int g, int bl);
void rs_render_scene_level_vis_force_begin();
void rs_render_scene_level_vis_invalidate();
void rs_render_scene_level_vis_force_reset();
void rs_render_scene_level_vis_force_add(const char *name);
void rs_render_scene_level_vis_force_end();
void rs_render_scene_fog_layer_set_snow(int layer, bool snow);
bool rs_render_scene_fog_layer_snow_allowed(int layer);
void rs_render_scene_fx_draw_flagged_particles();
void rs_render_scene_overhead_label_slots_clear();
void rs_render_scene_options_apply_detail();
void rs_render_scene_detail_apply_level_settings();
}

#endif
