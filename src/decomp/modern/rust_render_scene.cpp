// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module render_scene (the scene:
// game/unnamed_render_scene_0x481680.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without
// RUST_RENDER_SCENE. Not original code. Notes: src/rust/notes/render_scene.md.
//
// The public names of the unit's 77 functions are defined here (the unit's own bodies are cpp_<name> under
// RUST_RENDER_SCENE, include/engine/rust/render_scene_rust.h). --rust: each forwards to the Rust export
// rs_render_scene_<name>. Check build (--rust-check), the outermost call only (the depth guard):
// - compared (Rust first, the snapshot written back, the C++, the results and the bytes compared; the game keeps the
//   C++'s): the fog, fade, tint, layer and vis-set setters and getters; levelrender_fade_occluders and
//   levelrender_add_lobjs (all level objects' flags, render records and lamp glows, the entry pool and the lists);
//   levelrender_build_draw_lists (the same, and every active object's flags); the entry builders, the sort, the light
//   ranking, the label placing, levelrender_effect_apply_vis, levelrender_draw_speech_text; and
//   level_set_current_layer and detail_apply_level_settings when the call does not change the camera mode.
// - trace-only (they draw, move particles, create lights, read files or allocate): the rest. They run the C++, whose
//   calls to the unit's other functions are compared as outermost calls.
// No function of the unit draws a random number itself. Differences go to experimental.log ("rust render_scene: <name>
// differs ..."), with counters every 5 s and at exit ([Debug] ExperimentalLog=1).
#if defined(RUST_RENDER_SCENE) && !defined(RUST_RENDER_SCENE_RETIRED)

#include <stdio.h>
#include <stdlib.h>
#include <new>
#include <string.h>
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "engine/s3d/s3d.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/effects/fx.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/unnamed_lamp_glow_0x4c0a40.h"
#include "engine/rendering/unnamed_shadows_0x4a37d0.h"
#include "levelscripts/conversation.h"
#include "levelscripts/level_scripts.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "engine/rust/render_scene_rust.h"
#define RG_SNAP_RANGES 2048
#define RG_SNAP_BYTES (1 << 19)
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_cmd_lod_dist, F_cmd_main_lod_dist, F_cmd_render_level, F_cmd_render_characters, F_cmd_render_effects,
    F_cmd_set_fog, F_character_draw_overhead_bitmap, F_char_fog_set, F_char_fog_disable, F_char_fog_get_far,
    F_cmd_Cull_ground, F_cmd_Cull_ground_too, F_levelrender_fade_out_start, F_levelrender_fade_reset,
    F_hover_tint_active, F_hover_tint_set_object, F_hover_tint_set_character, F_level_set_current_layer,
    F_levelrender_render_scene, F_levelrender_fog_enable, F_levelrender_fade_occluders, F_levelrender_fog_disable,
    F_levelrender_setup_level_lights, F_levelrender_build_draw_lists, F_levelrender_add_character,
    F_levelrender_add_bone_attachment, F_levelrender_push_attachment, F_levelrender_add_items,
    F_levelrender_add_containers, F_levelrender_add_lobjs, F_levelrender_add_lobj, F_levelrender_add_effects,
    F_levelrender_effect_apply_vis, F_levelrender_add_effect_entry, F_lamp_glows_draw, F_lamp_glow_update_lobjs,
    F_lamp_glow_update_effects, F_levelrender_sort_back_to_front, F_levelrender_draw_health_bars,
    F_overhead_label_slots_expire, F_levelrender_draw_speech_text, F_overhead_label_place,
    F_levelrender_draw_name_labels, F_levelrender_draw_float_text, F_levelrender_draw_speaker_icons,
    F_levelrender_draw_list, F_levelrender_rank_light, F_levelrender_lobj_collect_projections,
    F_levelrender_level_load, F_detail_levels_parse_table, F_levelrender_apply_lobj_detail_flag,
    F_levelrender_level_unload, F_levelrender_clear_draw_lists, F_fog_set_distances, F_fog_set_level_default,
    F_fog_restore_level_default, F_levelrender_get_flag_22fb6f7, F_fog_get_near_current, F_fog_get_far_current,
    F_level_vis_load, F_level_vis_parse, F_level_vis_reset, F_fog_set_high_camera_default,
    F_fog_set_low_camera_default, F_fog_set_color, F_fog_set_layer, F_level_vis_force_begin,
    F_level_vis_invalidate, F_level_vis_force_reset, F_level_vis_force_add, F_level_vis_force_end,
    F_fog_layer_set_snow, F_fog_layer_snow_allowed, F_fx_draw_flagged_particles, F_overhead_label_slots_clear,
    F_options_apply_detail, F_detail_apply_level_settings,
};
static const char *const fn_names[RS_RENDER_SCENE_COUNT] = {
    "cmd_lod_dist", "cmd_main_lod_dist", "cmd_render_level", "cmd_render_characters", "cmd_render_effects",
    "cmd_set_fog", "character_draw_overhead_bitmap", "char_fog_set", "char_fog_disable", "char_fog_get_far",
    "cmd_Cull_ground", "cmd_Cull_ground_too", "levelrender_fade_out_start", "levelrender_fade_reset",
    "hover_tint_active", "hover_tint_set_object", "hover_tint_set_character", "level_set_current_layer",
    "levelrender_render_scene", "levelrender_fog_enable", "levelrender_fade_occluders", "levelrender_fog_disable",
    "levelrender_setup_level_lights", "levelrender_build_draw_lists", "levelrender_add_character",
    "levelrender_add_bone_attachment", "levelrender_push_attachment", "levelrender_add_items",
    "levelrender_add_containers", "levelrender_add_lobjs", "levelrender_add_lobj", "levelrender_add_effects",
    "levelrender_effect_apply_vis", "levelrender_add_effect_entry", "lamp_glows_draw", "lamp_glow_update_lobjs",
    "lamp_glow_update_effects", "levelrender_sort_back_to_front", "levelrender_draw_health_bars",
    "overhead_label_slots_expire", "levelrender_draw_speech_text", "overhead_label_place",
    "levelrender_draw_name_labels", "levelrender_draw_float_text", "levelrender_draw_speaker_icons",
    "levelrender_draw_list", "levelrender_rank_light", "levelrender_lobj_collect_projections",
    "levelrender_level_load", "detail_levels_parse_table", "levelrender_apply_lobj_detail_flag",
    "levelrender_level_unload", "levelrender_clear_draw_lists", "fog_set_distances", "fog_set_level_default",
    "fog_restore_level_default", "levelrender_get_flag_22fb6f7", "fog_get_near_current", "fog_get_far_current",
    "level_vis_load", "level_vis_parse", "level_vis_reset", "fog_set_high_camera_default",
    "fog_set_low_camera_default", "fog_set_color", "fog_set_layer", "level_vis_force_begin",
    "level_vis_invalidate", "level_vis_force_reset", "level_vis_force_add", "level_vis_force_end",
    "fog_layer_set_snow", "fog_layer_snow_allowed", "fx_draw_flagged_particles", "overhead_label_slots_clear",
    "options_apply_detail", "detail_apply_level_settings",
};
// 1 = compared (two of them only for the calls that keep the camera mode: above).
static const unsigned char fn_checked[RS_RENDER_SCENE_COUNT] = {
    0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0,
    1, 0, 1, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
    1, 0, 1,
};
RG_COUNTERS(RS_RENDER_SCENE_COUNT);
RG_MODULE(M, "render_scene", RS_RENDER_SCENE_COUNT, fn_names, rs_render_scene_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_RENDER_SCENE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

// The check build's high-water mark of the entry pool over all frames (D27750): the most bytes asked for in this build's
// entry sizes, and the same frame's entries in Sum.exe's sizes (16 / 76 / 28), against Sum.exe's pool of 0xc800 bytes.
static long long pool_high, pool_high_orig;
static int pool_high_entries, pool_frames_over_old, pool_frames_over_orig;
static const char *pool_extra()
{
    static char s[256];
    if (!check)
        return NULL;
    snprintf(s, sizeof s, "; entry pool high water %lld bytes, %d entries, %lld bytes in Sum.exe's sizes (its pool 51200); frames over "
             "51200: %d, over Sum.exe's limit: %d", pool_high, pool_high_entries, pool_high_orig, pool_frames_over_old,
             pool_frames_over_orig);
    return s;
}
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", pool_extra()); }

void rust_render_scene_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust render_scene: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", pool_extra());
}
void rust_render_scene_level_loaded() {}

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
// The planted faults of the acceptance (link-build --define RENDER_SCENE_PLANT_DRAW / RENDER_SCENE_PLANT_SORT; never in a
// normal build), read by render_scene.rs: 1 = the level objects are drawn with an alpha one lower (levelrender_draw_list:
// GrTrace's "level" record); 2 = a level object's sort key is depth plus radius (levelrender_add_lobj: seen only where
// objects fade or an object lies within 20 m of the projection limit, else only by check mode).
extern const int render_scene_plant;
#if defined(RENDER_SCENE_PLANT_DRAW)
const int render_scene_plant = 1;
#elif defined(RENDER_SCENE_PLANT_SORT)
const int render_scene_plant = 2;
#else
const int render_scene_plant = 0;
#endif

#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_process_command(int types) { process_command(types); }
void render_scene_cb_print(const char *s) { print_to_console(s, 0); }
#endif
int render_scene_cb_mp_state() { return mp_netgame.state; }
unsigned render_scene_cb_cutscene_flags() { return cutscene_data->flags; }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *render_scene_cb_cutscene_script_table() { return cutscene_script_table(); }
#endif
const char *render_scene_cb_level_filename() { return level_filename; }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool render_scene_cb_game_is_paused() { return game_is_paused(); }
bool render_scene_cb_conversation_idle() { return conversation_active.is_idle(); }
bool render_scene_cb_has_speaker(const char *name) { return conversation_db.has_speaker(name); }
void *render_scene_cb_find_speaker(const char *name) { return conversation_db.find_speaker(name); }
void render_scene_cb_camera_set_mode(int mode) { game_camera.set_mode(mode); }
void *render_scene_cb_living_from_handle(int h) { return living_from_handle(h); }
void *render_scene_cb_player_from_handle(int h) { return player_from_handle(h); }
bool render_scene_cb_char_in_view(Character *c, float scale) { return c->is_in_view(scale); }
bool render_scene_cb_char_dead_type(Character *c) { return c->is_dead_type(); }
ubyte render_scene_cb_char_fade_alpha(Character *c) { return c->get_move_fade_alpha(); }
float render_scene_cb_char_shown_height(Character *c) { return c->shown_height(); }
int render_scene_cb_char_team(Character *c) { return c->get_team(); }
int render_scene_cb_char_max_stat(Character *c, int stat) { return c->get_max_stat(stat); }
void render_scene_cb_char_display_name(Character *c, char *out) { c->get_display_name(out); }
#endif
const char *render_scene_cb_char_model_prefix(Character *c) { return c->hero_model_prefix(); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool render_scene_cb_char_servant_disguise(Character *c) { return character_wearing_servant_disguise(c); }
bool render_scene_cb_item_in_view(item_obj *o) { return o->is_in_view(); }
bool render_scene_cb_container_in_view(container *o) { return o->is_in_view(); }
void render_scene_cb_inst_bounding_sphere(character_instance *i, vector3 *c, float *r) { i->get_bounding_sphere(c, r); }
void render_scene_cb_inst_bone_world(character_instance *i, int bone, matrix *o, vector3 *p, matrix *out_o, vector3 *out_p)
{
    i->get_bone_world_transform(bone, o, p, out_o, out_p);
}
void render_scene_cb_inst_bone(character_instance *i, vector3 *p, matrix *o, int bone) { i->get_bone_transform(p, o, bone); }
int render_scene_cb_inst_mesh_tag(character_instance *i, const char *name) { return i->character->find_mesh_tag(name); }
void render_scene_cb_inst_render(character_instance *i, vector3 *p, matrix *o, gr_light_desc *l) { i->render(p, o, l); }
void *render_scene_cb_multi_appearance(char_info *info) { return charinfo_get_multi_appearance(info); }
void render_scene_cb_light_desc_reset(gr_light_desc *l) { l->reset(); }
void render_scene_cb_ca_set_mesh(void *mesh) { ca_render_set_mesh(mesh); }
void render_scene_cb_ca_render_mesh(vector3 *p, matrix *o, gr_light_desc *l) { ca_render_mesh(p, o, l); }
void render_scene_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
int render_scene_cb_timer_elapsed_ms(GameTimer *t) { return t->GetElapsedTime(); }
bool render_scene_cb_timer_elapsed(GameTimer *t) { return t->elapsed(); }
void *render_scene_cb_effect_base(int id) { return effect_get_base(id); }
void render_scene_cb_vfx_setup_state(ubyte *alpha, vfx_instance *vi) { vfx_instance__setup_render_state(alpha, vi); }
void render_scene_cb_vfx_reset_state() { vfx_render_state_reset(); }
void render_scene_cb_vfx_render_node(vfx_instance *vi, vfx_node_ref *r, const vector3 *p, const matrix *o) { vi->render_node(r, p, o); }
void render_scene_cb_vif_bounds(vfx_desc21c *rec, vector3 *c, float *r) { vif_record_get_bounds(rec, c, r); }
#endif
void render_scene_cb_vif_update(vfx_inst21c *em, vfx_desc21c *rec, const vector3 *p, const matrix *o, int unk0c)
{
    vif_emitter_update(em, rec, 1, p, o, unk0c);
}
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_vif_draw(vfx_inst21c *em, vfx_desc21c *rec) { vif_draw_particles(em, rec); }
void *render_scene_cb_door_from_lobj(lobj *l) { return door_from_lobj(l); }
void render_scene_cb_raycast(int index, lobj_ray *ray, lobj_hit *hit) { lobj_raycast(index, ray, hit, 1); }
void *render_scene_cb_vis_record_find(const char *name) { return level_vis_record_find(name); }
int render_scene_cb_glow_add(const vector3 *p, float r) { return lamp_glow_add(p, r); }
void render_scene_cb_glow_set(int g, const vector3 *p, float r) { lamp_glow_set(g, p, r); }
void render_scene_cb_glow_draw(int g) { lamp_glow_draw(g); }
void render_scene_cb_glow_fade_out(int g, float t) { lamp_glow_fade_out(g, t); }
void render_scene_cb_glow_fade_in(int g, float t) { lamp_glow_fade_in(g, t); }
void render_scene_cb_glow_forget() { lamp_glow_forget(); }
void *render_scene_cb_level_light_get(int i) { return level_light_get(i); }
#endif
int render_scene_cb_light_create_point(const vector3 *p, float range_near, float range_far, float intensity, float r, float g, float b)
{
    return light_create_point(p, range_near, range_far, intensity, r, g, b, 1);
}
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_light_delete(int h) { light_delete(h); }
void render_scene_cb_level_lights_setup() { level_lights_setup(); }
void render_scene_cb_lights_detail(bool on) { lights_set_detail_flag(on); }
void render_scene_cb_lights_dynamic(bool on) { lights_set_dynamic_enabled(on); }
void render_scene_cb_lights_max(int n) { lights_set_max_per_object(n); }
#endif
void render_scene_cb_shadows_draw_characters(int count, levelrender_entry **list)
{
    shadows_draw_characters(&levelrender_eye_pos, &levelrender_eye_orient, count, list);
}
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_shadows_render() { shadows_render(); }
#endif
void render_scene_cb_shadow_collect(lobj *l, shadow_record **recs, int *count) { shadow_collect_for_lobj(l, recs, count); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int render_scene_cb_decals_collect(lobj *l, projector_record **recs, int *count) { return decals_collect_for_lobj(l, recs, count); }
void render_scene_cb_project_records(int index, projector_record **recs, int count) { lobj_project_records(index, recs, count); }
void render_scene_cb_decals_draw(int index, const vector3 *verts) { decals_draw_for_lobj(index, verts); }
void render_scene_cb_decals_recycle() { decals_recycle_unused(); }
void render_scene_cb_decals_reset() { decals_reset(); }
void render_scene_cb_face_marks_init() { lobj_face_marks_init(); }
void render_scene_cb_face_marks_clear() { lobj_face_marks_clear(); }
void render_scene_cb_snow_render() { snow_render(); }
#endif
// The back end by gr_screen.mode (the 64-bit build runs 0x68, the OpenGL slot, where vk_dispatch.cpp chooses).
void render_scene_cb_draw_lobj(int mode, lobj *l, int alpha, unsigned n, attached_light **lights)
{
    switch (mode) {
    case 0x68:
        levelrender_draw_list_opengl(l, alpha, n, lights);
        break;
    case 0x67:
        levelrender_draw_list_glide(l, alpha, n, lights);
        break;
    case 0x66:
        levelrender_draw_list_d3d(l, alpha, n, lights);
        break;
    }
}
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_create_vertex_buffer() { levelrender_create_vertex_buffer(); }
void render_scene_cb_free_vertex_buffer() { levelrender_free_d3d_vertex_buffer(); }
#endif
void render_scene_cb_mempool_level(bool on) { set_current_mempool(on ? &level_mempool : NULL); }
void *render_scene_cb_new_lobj_states(int n) { return new lobj_render_state[n]; }
void *render_scene_cb_new_lobj_glows(int n) { return new lobj_glow_ref[n]; }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_strip_ext(char *out, const char *name) { file_strip_ext(out, name); }
#endif
void render_scene_cb_tf_ctor(TextFile *tf) { new (tf) TextFile(); }
void render_scene_cb_tf_dtor(TextFile *tf) { tf->~TextFile(); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int render_scene_cb_tf_open(TextFile *tf, const char *name, int path) { return tf->Open(name, path); }
void render_scene_cb_tf_close(TextFile *tf) { tf->Close(); }
bool render_scene_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
bool render_scene_cb_tf_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
void render_scene_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
#endif
void render_scene_cb_tf_string(TextFile *tf, char *out, int size) { tf->ParseString(out, size, '"', '"'); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float render_scene_cb_tf_float(TextFile *tf) { return tf->ParseFloat(); }
void render_scene_cb_bm_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
void render_scene_cb_bm_reduce(bool on) { bm_set_reduce_textures(on); }
#endif
void render_scene_cb_gr_rotate_vertex(gr_vertex *v, const vector3 *p) { gr_rotate_vertex(v, p); }
void render_scene_cb_gr_project_vertex(gr_vertex *v) { gr_project_vertex(v); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool render_scene_cb_gr_cull_sphere(const vector3 *p, float r, bool ignore_far) { return gr_cull_sphere(p, r, ignore_far); }
bool render_scene_cb_gr_cull_box(vector3 *a, vector3 *b) { return gr_cull_bounding_box(a, b); }
void render_scene_cb_gr_get_eye(vector3 *p, matrix *o) { gr_get_eye(p, o); }
void render_scene_cb_gr_get_view_fov(float *h, float *v) { gr_get_view_fov(h, v); }
void render_scene_cb_gr_get_clip(int *x, int *y, int *w, int *h) { gr_get_clip(x, y, w, h); }
void render_scene_cb_gr_reset_clip() { gr::reset_clip(); }
int render_scene_cb_gr_screen_width() { return gr_screen_width(); }
int render_scene_cb_gr_screen_height() { return gr_screen_height(); }
void render_scene_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
#endif
void render_scene_cb_gr_set_tint(bool on, float r, float g, float b) { gr_set_tint(on, r, g, b); }
void render_scene_cb_gr_set_fog(bool on, int r, int g, int b, float n, float f) { gr_set_fog(on, r, g, b, n, f); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_gr_set_far_clip(float d) { gr_set_far_clip(d); }
float render_scene_cb_gr_scale_by_far_clip(float d) { return gr_scale_by_far_clip(d); }
void render_scene_cb_gr_bitmap(int bm, int x, int y) { gr_bitmap(bm, x, y, gr_bitmap_wrap_mode); }
#endif
void render_scene_cb_gr_rect(int x, int y, int w, int h) { gr_rect(x, y, w, h, gr_rect_mode, 1.0f); }
void render_scene_cb_gr_string(int x, int y, const char *s) { gr_string(x, y, s, -1, gr_string_mode); }
void render_scene_cb_gr_string_size(int *w, int *h, const char *s) { gr_get_string_size(w, h, s, -1, -1); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_gr_set_texture(int bm) { gr_set_texture(bm, -1); }
void render_scene_cb_gr_line_quad_3d(const vector3 *a, const vector3 *b, float width) { gr_line_quad_3d(a, b, width, gr_mode_line_quad); }
void render_scene_cb_gr_start_instance(const vector3 *p, const matrix *o, int lighting) { gr_start_instance(p, o, lighting); }
void render_scene_cb_gr_stop_instance() { gr_stop_instance(); }
void render_scene_cb_gr_zbuffer_clear() { gr_zbuffer_clear(1); }
void render_scene_cb_gr_poly_flush() { gr_poly_buffer_flush(); }
#endif
void render_scene_cb_gr_set_antialias(bool on) { gr_set_antialias(on); }
#ifndef RUST_RENDER_SCENE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void render_scene_cb_gr_set_gamma(float g) { gr_set_gamma(g); }
#endif
} // extern "C"

// ---- The public names -------------------------------------------------------------------------------------------------

#ifndef RUST_RENDER_SCENE_CHECK

void cmd_lod_dist() { rs_render_scene_cmd_lod_dist(); }
void cmd_main_lod_dist() { rs_render_scene_cmd_main_lod_dist(); }
void cmd_render_level() { rs_render_scene_cmd_render_level(); }
void cmd_render_characters() { rs_render_scene_cmd_render_characters(); }
void cmd_render_effects() { rs_render_scene_cmd_render_effects(); }
void cmd_set_fog() { rs_render_scene_cmd_set_fog(); }
void character_draw_overhead_bitmap(Character *c, int bm) { rs_render_scene_character_draw_overhead_bitmap(c, bm); }
void char_fog_set(float near_dist, float far_dist) { rs_render_scene_char_fog_set(near_dist, far_dist); }
void char_fog_disable() { rs_render_scene_char_fog_disable(); }
float char_fog_get_far() { return rs_render_scene_char_fog_get_far(); }
void cmd_Cull_ground() { rs_render_scene_cmd_Cull_ground(); }
void cmd_Cull_ground_too() { rs_render_scene_cmd_Cull_ground_too(); }
void levelrender_fade_out_start() { rs_render_scene_levelrender_fade_out_start(); }
void levelrender_fade_reset() { rs_render_scene_levelrender_fade_reset(); }
bool hover_tint_active() { return rs_render_scene_hover_tint_active(); }
void hover_tint_set_object(obj *o, float r, float g, float b) { rs_render_scene_hover_tint_set_object(o, r, g, b); }
void hover_tint_set_character(lobj *l, float r, float g, float b) { rs_render_scene_hover_tint_set_character(l, r, g, b); }
void level_set_current_layer(int layer) { rs_render_scene_level_set_current_layer(layer); }
void levelrender_render_scene() { rs_render_scene_levelrender_render_scene(); }
void levelrender_fog_enable() { rs_render_scene_levelrender_fog_enable(); }
void levelrender_fade_occluders(s3d_vis_set **sets, int count) { rs_render_scene_levelrender_fade_occluders(sets, count); }
void levelrender_fog_disable() { rs_render_scene_levelrender_fog_disable(); }
void levelrender_setup_level_lights() { rs_render_scene_levelrender_setup_level_lights(); }
void levelrender_build_draw_lists() { rs_render_scene_levelrender_build_draw_lists(); }
void levelrender_add_character(Character *c) { rs_render_scene_levelrender_add_character(c); }
void levelrender_add_bone_attachment(Character *c, ItemType *item, int tag) { rs_render_scene_levelrender_add_bone_attachment(c, item, tag); }
void levelrender_push_attachment(ItemType *item, Character *c, const vector3 *pos, const matrix *orient, ubyte alpha, float light) { rs_render_scene_levelrender_push_attachment(item, c, pos, orient, alpha, light); }
void levelrender_add_items(item_obj *it) { rs_render_scene_levelrender_add_items(it); }
void levelrender_add_containers(container *ct) { rs_render_scene_levelrender_add_containers(ct); }
void levelrender_add_lobjs(s3d_vis_set **sets, int count) { rs_render_scene_levelrender_add_lobjs(sets, count); }
void levelrender_add_lobj(lobj *l, int index) { rs_render_scene_levelrender_add_lobj(l, index); }
void levelrender_add_effects(s3d_vis_set **sets, int count) { rs_render_scene_levelrender_add_effects(sets, count); }
void levelrender_effect_apply_vis(effect_object *fx, s3d_vis_set **sets, int count) { rs_render_scene_levelrender_effect_apply_vis(fx, sets, count); }
bool levelrender_add_effect_entry(vector3 pos, float cull_radius, float sort_radius, effect_object *fx, int kind, int index, void *inst, int cull) { return rs_render_scene_levelrender_add_effect_entry(&pos, cull_radius, sort_radius, fx, kind, index, inst, cull); }
void lamp_glows_draw() { rs_render_scene_lamp_glows_draw(); }
void lamp_glow_update_lobjs() { rs_render_scene_lamp_glow_update_lobjs(); }
void lamp_glow_update_effects() { rs_render_scene_lamp_glow_update_effects(); }
void levelrender_sort_back_to_front(int count, levelrender_entry **list) { rs_render_scene_levelrender_sort_back_to_front(count, list); }
void levelrender_draw_health_bars(levelrender_entry *e) { rs_render_scene_levelrender_draw_health_bars(e); }
void overhead_label_slots_expire() { rs_render_scene_overhead_label_slots_expire(); }
void levelrender_draw_speech_text(character_speech_record *s) { rs_render_scene_levelrender_draw_speech_text(s); }
void overhead_label_place(int x, int y, int h, int *side, int *row) { rs_render_scene_overhead_label_place(x, y, h, side, row); }
void levelrender_draw_name_labels() { rs_render_scene_levelrender_draw_name_labels(); }
void levelrender_draw_float_text(levelrender_entry *e) { rs_render_scene_levelrender_draw_float_text(e); }
void levelrender_draw_speaker_icons() { rs_render_scene_levelrender_draw_speaker_icons(); }
void levelrender_draw_list(int count, levelrender_entry **list, bool sorted) { rs_render_scene_levelrender_draw_list(count, list, sorted); }
void levelrender_rank_light(lobj *l, attached_light *light, unsigned int *count, float *weights, attached_light **lights) { rs_render_scene_levelrender_rank_light(l, light, count, weights, lights); }
unsigned int levelrender_lobj_collect_projections(int index) { return rs_render_scene_levelrender_lobj_collect_projections(index); }
int levelrender_level_load() { return rs_render_scene_levelrender_level_load(); }
void detail_levels_parse_table() { rs_render_scene_detail_levels_parse_table(); }
void levelrender_apply_lobj_detail_flag() { rs_render_scene_levelrender_apply_lobj_detail_flag(); }
void levelrender_level_unload() { rs_render_scene_levelrender_level_unload(); }
void levelrender_clear_draw_lists() { rs_render_scene_levelrender_clear_draw_lists(); }
void fog_set_distances(float near_dist, float far_dist) { rs_render_scene_fog_set_distances(near_dist, far_dist); }
void fog_set_level_default(float a, float b) { rs_render_scene_fog_set_level_default(a, b); }
void fog_restore_level_default() { rs_render_scene_fog_restore_level_default(); }
bool levelrender_get_flag_22fb6f7() { return rs_render_scene_levelrender_get_flag_22fb6f7(); }
float fog_get_near_current() { return rs_render_scene_fog_get_near_current(); }
float fog_get_far_current() { return rs_render_scene_fog_get_far_current(); }
int level_vis_load(const char *level_name) { return rs_render_scene_level_vis_load(level_name); }
void level_vis_parse(TextFile *tf) { rs_render_scene_level_vis_parse(tf); }
void level_vis_reset() { rs_render_scene_level_vis_reset(); }
void fog_set_high_camera_default() { rs_render_scene_fog_set_high_camera_default(); }
void fog_set_low_camera_default() { rs_render_scene_fog_set_low_camera_default(); }
void fog_set_color(int r, int g, int b) { rs_render_scene_fog_set_color(r, g, b); }
void fog_set_layer(int layer, float a, float b, int r, int g, int bl) { rs_render_scene_fog_set_layer(layer, a, b, r, g, bl); }
void level_vis_force_begin() { rs_render_scene_level_vis_force_begin(); }
void level_vis_invalidate() { rs_render_scene_level_vis_invalidate(); }
void level_vis_force_reset() { rs_render_scene_level_vis_force_reset(); }
void level_vis_force_add(const char *name) { rs_render_scene_level_vis_force_add(name); }
void level_vis_force_end() { rs_render_scene_level_vis_force_end(); }
void fog_layer_set_snow(int layer, bool snow) { rs_render_scene_fog_layer_set_snow(layer, snow); }
bool fog_layer_snow_allowed(int layer) { return rs_render_scene_fog_layer_snow_allowed(layer); }
void fx_draw_flagged_particles() { rs_render_scene_fx_draw_flagged_particles(); }
void overhead_label_slots_clear() { rs_render_scene_overhead_label_slots_clear(); }
void options_apply_detail() { rs_render_scene_options_apply_detail(); }
void detail_apply_level_settings() { rs_render_scene_detail_apply_level_settings(); }
#else // RUST_RENDER_SCENE_CHECK

// The trace-only functions: the C++ alone (its calls to the unit's public names are compared below).
void cmd_lod_dist() { RG_TRACE_ONLY(&M, F_cmd_lod_dist, cpp_cmd_lod_dist()); }
void cmd_main_lod_dist() { RG_TRACE_ONLY(&M, F_cmd_main_lod_dist, cpp_cmd_main_lod_dist()); }
void cmd_render_level() { RG_TRACE_ONLY(&M, F_cmd_render_level, cpp_cmd_render_level()); }
void cmd_render_characters() { RG_TRACE_ONLY(&M, F_cmd_render_characters, cpp_cmd_render_characters()); }
void cmd_render_effects() { RG_TRACE_ONLY(&M, F_cmd_render_effects, cpp_cmd_render_effects()); }
void cmd_set_fog() { RG_TRACE_ONLY(&M, F_cmd_set_fog, cpp_cmd_set_fog()); }
void character_draw_overhead_bitmap(Character *c, int bm) { RG_TRACE_ONLY(&M, F_character_draw_overhead_bitmap, cpp_character_draw_overhead_bitmap(c, bm)); }
void cmd_Cull_ground() { RG_TRACE_ONLY(&M, F_cmd_Cull_ground, cpp_cmd_Cull_ground()); }
void cmd_Cull_ground_too() { RG_TRACE_ONLY(&M, F_cmd_Cull_ground_too, cpp_cmd_Cull_ground_too()); }
void levelrender_fog_enable() { RG_TRACE_ONLY(&M, F_levelrender_fog_enable, cpp_levelrender_fog_enable()); }
void levelrender_fog_disable() { RG_TRACE_ONLY(&M, F_levelrender_fog_disable, cpp_levelrender_fog_disable()); }
void levelrender_setup_level_lights() { RG_TRACE_ONLY(&M, F_levelrender_setup_level_lights, cpp_levelrender_setup_level_lights()); }
void levelrender_add_effects(s3d_vis_set **sets, int count) { RG_TRACE_ONLY(&M, F_levelrender_add_effects, cpp_levelrender_add_effects(sets, count)); }
void lamp_glows_draw() { RG_TRACE_ONLY(&M, F_lamp_glows_draw, cpp_lamp_glows_draw()); }
void lamp_glow_update_lobjs() { RG_TRACE_ONLY(&M, F_lamp_glow_update_lobjs, cpp_lamp_glow_update_lobjs()); }
void lamp_glow_update_effects() { RG_TRACE_ONLY(&M, F_lamp_glow_update_effects, cpp_lamp_glow_update_effects()); }
void levelrender_draw_health_bars(levelrender_entry *e) { RG_TRACE_ONLY(&M, F_levelrender_draw_health_bars, cpp_levelrender_draw_health_bars(e)); }
void levelrender_draw_name_labels() { RG_TRACE_ONLY(&M, F_levelrender_draw_name_labels, cpp_levelrender_draw_name_labels()); }
void levelrender_draw_float_text(levelrender_entry *e) { RG_TRACE_ONLY(&M, F_levelrender_draw_float_text, cpp_levelrender_draw_float_text(e)); }
void levelrender_draw_speaker_icons() { RG_TRACE_ONLY(&M, F_levelrender_draw_speaker_icons, cpp_levelrender_draw_speaker_icons()); }
void levelrender_draw_list(int count, levelrender_entry **list, bool sorted) { RG_TRACE_ONLY(&M, F_levelrender_draw_list, cpp_levelrender_draw_list(count, list, sorted)); }
unsigned int levelrender_lobj_collect_projections(int index) { RG_TRACE_ONLY(&M, F_levelrender_lobj_collect_projections, cpp_levelrender_lobj_collect_projections(index)); }
int levelrender_level_load() { RG_TRACE_ONLY(&M, F_levelrender_level_load, cpp_levelrender_level_load()); }
void detail_levels_parse_table() { RG_TRACE_ONLY(&M, F_detail_levels_parse_table, cpp_detail_levels_parse_table()); }
void levelrender_level_unload() { RG_TRACE_ONLY(&M, F_levelrender_level_unload, cpp_levelrender_level_unload()); }
int level_vis_load(const char *level_name) { RG_TRACE_ONLY(&M, F_level_vis_load, cpp_level_vis_load(level_name)); }
void level_vis_parse(TextFile *tf) { RG_TRACE_ONLY(&M, F_level_vis_parse, cpp_level_vis_parse(tf)); }
void fx_draw_flagged_particles() { RG_TRACE_ONLY(&M, F_fx_draw_flagged_particles, cpp_fx_draw_flagged_particles()); }
void options_apply_detail() { RG_TRACE_ONLY(&M, F_options_apply_detail, cpp_options_apply_detail()); }
static void pool_mark()
{
    long long used = levelrender_entry_pool_cursor - levelrender_entry_pool, orig = 0;
    levelrender_entry **const l[3] = { levelrender_attach_list, levelrender_opaque_list, levelrender_sort_list };
    const int n[3] = { levelrender_attach_count, levelrender_opaque_count, levelrender_sort_count };
    for (int i = 0; i < 3; i++)
        for (int j = 0; j < n[i]; j++)
            orig += l[i][j]->type == LRE_ATTACHMENT ? 0x4c : l[i][j]->type == LRE_EFFECT ? 0x1c : 0x10;
    if (used > pool_high)
        pool_high = used;
    if (orig > pool_high_orig)
        pool_high_orig = orig;
    if (n[0] + n[1] + n[2] > pool_high_entries)
        pool_high_entries = n[0] + n[1] + n[2];
    pool_frames_over_old += used > 0xc800;
    pool_frames_over_orig += orig > 0xc800;
}
void levelrender_render_scene()
{
    M.cpp[F_levelrender_render_scene]++;
    cpp_levelrender_render_scene();
    pool_mark();
}
static rg_snapshot snap;

// One comparison: BEGIN(f), the ranges, RUN(rust, c++), END.
#define CK_BEGIN(f) \
    rg_check k;     \
    rg_begin(&k, &M, f); \
    rg_snap_clear(&snap)
#define CK_SIDES(rside, cside) \
    rg_snap_save(&snap);     \
    rside;                   \
    rg_snap_mid(&snap);      \
    M.cpp[k.f]++;            \
    cside
#define CK_END()                         \
    rg_snap_compare(&snap, &k, true);    \
    if (rg_end(&k))                      \
        rg_log_diff(&k, "compared calls):%s", k.why)

// The unit's small state: everything its setters write.
static void snap_state()
{
    RG_SNAP_VAR(&snap, fog_far_distance);
    RG_SNAP_VAR(&snap, fog_near_distance);
    RG_SNAP_VAR(&snap, fog_level_far_distance);
    RG_SNAP_VAR(&snap, fog_level_near_distance);
    RG_SNAP_VAR(&snap, level_current_layer);
    RG_SNAP_VAR(&snap, level_rendered_layer);
    RG_SNAP_VAR(&snap, levelrender_fade_alpha);
    RG_SNAP_VAR(&snap, levelrender_fade_in);
    RG_SNAP_VAR(&snap, Cull_ground);
    RG_SNAP_VAR(&snap, hover_tint_obj);
    RG_SNAP_VAR(&snap, hover_tint_obj_r);
    RG_SNAP_VAR(&snap, hover_tint_obj_g);
    RG_SNAP_VAR(&snap, hover_tint_obj_b);
    RG_SNAP_VAR(&snap, hover_tint_char);
    RG_SNAP_VAR(&snap, hover_tint_char_r);
    RG_SNAP_VAR(&snap, hover_tint_char_g);
    RG_SNAP_VAR(&snap, hover_tint_char_b);
    RG_SNAP_VAR(&snap, fog_color_r);
    RG_SNAP_VAR(&snap, fog_color_g);
    RG_SNAP_VAR(&snap, fog_color_b);
    RG_SNAP_VAR(&snap, char_fog_near);
    RG_SNAP_VAR(&snap, char_fog_far);
    RG_SNAP_VAR(&snap, char_fog_near_sq);
    RG_SNAP_VAR(&snap, char_fog_far_sq);
    RG_SNAP_VAR(&snap, char_fog_enabled);
    RG_SNAP_VAR(&snap, fog_level_default_set);
    RG_SNAP_VAR(&snap, levelrender_layer_fog_applied);
    RG_SNAP_VAR(&snap, level_layer_fog_near);
    RG_SNAP_VAR(&snap, level_layer_fog_far);
    RG_SNAP_VAR(&snap, level_layer_fog_r);
    RG_SNAP_VAR(&snap, level_layer_fog_g);
    RG_SNAP_VAR(&snap, level_layer_fog_b);
    RG_SNAP_VAR(&snap, level_layer_snow);
    RG_SNAP_VAR(&snap, level_vis_force_list);
    RG_SNAP_VAR(&snap, level_vis_force_count);
    RG_SNAP_VAR(&snap, level_vis_forced);
    RG_SNAP_VAR(&snap, level_vis_cache_key);
    RG_SNAP_VAR(&snap, level_vis_dirty);
    RG_SNAP_VAR(&snap, levelrender_attach_count);
    RG_SNAP_VAR(&snap, levelrender_sort_count);
    RG_SNAP_VAR(&snap, Gr_level_fog_multiplier);
    RG_SNAP_VAR(&snap, Small_mesh_threshold);
    RG_SNAP_VAR(&snap, game_camera.high_view_suppressed);
}
static void snap_labels()
{
    RG_SNAP_VAR(&snap, overhead_label_slot_used);
    RG_SNAP_VAR(&snap, overhead_label_slot_owner);
    RG_SNAP_VAR(&snap, overhead_label_positions);
}
// What the next `entries` pushes can write: the counts, the cursor, the pool after the cursor and the lists' tails.
static void snap_lists(int entries)
{
    RG_SNAP_VAR(&snap, levelrender_attach_count);
    RG_SNAP_VAR(&snap, levelrender_sort_count);
    RG_SNAP_VAR(&snap, levelrender_opaque_count);
    RG_SNAP_VAR(&snap, levelrender_entry_pool_cursor);
    RG_SNAP_VAR(&snap, lamp_glows_pending);
    long long left = levelrender_entry_pool + LEVELRENDER_POOL_SIZE - levelrender_entry_pool_cursor;
    if (left <= 0)
        return;
    long long room = (long long)(LEVELRENDER_POOL_SIZE / sizeof(levelrender_entry));
    long long bytes = (long long)entries * sizeof(levelrender_attach_entry);
    rg_snap_add(&snap, "entry pool", levelrender_entry_pool_cursor, (size_t)(bytes < left ? bytes : left));
    struct { const char *name; levelrender_entry **list; int count; } l[3] = {
        { "attach list", levelrender_attach_list, levelrender_attach_count },
        { "sort list", levelrender_sort_list, levelrender_sort_count },
        { "opaque list", levelrender_opaque_list, levelrender_opaque_count },
    };
    for (int i = 0; i < 3; i++) {
        long long n = room - l[i].count < entries ? room - l[i].count : entries;
        if (n > 0)
            rg_snap_add(&snap, l[i].name, l[i].list + l[i].count, (size_t)n * sizeof(levelrender_entry *));
    }
}
static void snap_glows() { rg_snap_add(&snap, "lamp_glows", lamp_glows, lamp_glow_count * sizeof(lamp_glow)); }

// Every level object's flags and render record (too many for named ranges): the same save / restore / compare.
struct lobj_side {
    struct rec { unsigned flags, st_flags; int timer; };
    rec *s0, *first;
    int cap, n;
    void read(rec *r)
    {
        for (int i = 0; i < n; i++) {
            r[i].flags = lobjs[i].flags;
            r[i].st_flags = levelrender_lobj_states[i].flags;
            r[i].timer = levelrender_lobj_states[i].timer.value;
        }
    }
    void save()
    {
        n = levelrender_lobj_states ? num_lobjs : 0;
        if (n > cap) {
            cap = n + 1024;
            s0 = (rec *)realloc(s0, cap * sizeof(rec));
            first = (rec *)realloc(first, cap * sizeof(rec));
        }
        read(s0);
    }
    void mid()
    {
        read(first);
        for (int i = 0; i < n; i++) {
            lobjs[i].flags = s0[i].flags;
            levelrender_lobj_states[i].flags = s0[i].st_flags;
            levelrender_lobj_states[i].timer.value = s0[i].timer;
        }
    }
    void compare(rg_check *k)
    {
        for (int i = 0; i < n; i++) {
            const rec &r = first[i];
            if (r.flags != lobjs[i].flags || r.st_flags != levelrender_lobj_states[i].flags
                || r.timer != levelrender_lobj_states[i].timer.value) {
                rg_note(k, " lobj %d flags rs %x cpp %x, state rs %x/%d cpp %x/%d;", i, r.flags, lobjs[i].flags, r.st_flags,
                        r.timer, levelrender_lobj_states[i].flags, levelrender_lobj_states[i].timer.value);
                return;
            }
        }
    }
};
static lobj_side side;

// A setter or getter whose writes are all in snap_state().
#define CK_STATE_VOID(F, name, params, args)                                \
    void name params                                                        \
    {                                                                       \
        RG_NESTED(&M, F, cpp_##name args);                                  \
        CK_BEGIN(F);                                                        \
        snap_state();                                                       \
        CK_SIDES(rs_render_scene_##name args, cpp_##name args);             \
        CK_END();                                                           \
    }
#define CK_GET(F, type, ck, name, params, args)                             \
    type name params                                                        \
    {                                                                       \
        RG_NESTED(&M, F, cpp_##name args);                                  \
        rg_check k;                                                         \
        rg_begin(&k, &M, F);                                                \
        type r = rs_render_scene_##name args;                               \
        M.cpp[F]++;                                                         \
        type v = cpp_##name args;                                           \
        ck(&k, "result", r, v);                                             \
        if (rg_end(&k))                                                     \
            rg_log_diff(&k, "compared calls):%s", k.why);                   \
        return v;                                                           \
    }
CK_STATE_VOID(F_char_fog_set, char_fog_set, (float near_dist, float far_dist), (near_dist, far_dist))
CK_STATE_VOID(F_char_fog_disable, char_fog_disable, (), ())
CK_STATE_VOID(F_levelrender_fade_out_start, levelrender_fade_out_start, (), ())
CK_STATE_VOID(F_levelrender_fade_reset, levelrender_fade_reset, (), ())
CK_STATE_VOID(F_hover_tint_set_object, hover_tint_set_object, (obj *o, float r, float g, float b), (o, r, g, b))
CK_STATE_VOID(F_hover_tint_set_character, hover_tint_set_character, (lobj *l, float r, float g, float b), (l, r, g, b))
CK_STATE_VOID(F_fog_set_distances, fog_set_distances, (float near_dist, float far_dist), (near_dist, far_dist))
CK_STATE_VOID(F_fog_set_level_default, fog_set_level_default, (float a, float b), (a, b))
CK_STATE_VOID(F_fog_restore_level_default, fog_restore_level_default, (), ())
CK_STATE_VOID(F_fog_set_high_camera_default, fog_set_high_camera_default, (), ())
CK_STATE_VOID(F_fog_set_low_camera_default, fog_set_low_camera_default, (), ())
CK_STATE_VOID(F_fog_set_color, fog_set_color, (int r, int g, int b), (r, g, b))
CK_STATE_VOID(F_fog_set_layer, fog_set_layer, (int layer, float a, float b, int r, int g, int bl), (layer, a, b, r, g, bl))
CK_STATE_VOID(F_fog_layer_set_snow, fog_layer_set_snow, (int layer, bool snow), (layer, snow))
CK_STATE_VOID(F_level_vis_force_begin, level_vis_force_begin, (), ())
CK_STATE_VOID(F_level_vis_invalidate, level_vis_invalidate, (), ())
CK_STATE_VOID(F_level_vis_force_reset, level_vis_force_reset, (), ())
CK_STATE_VOID(F_level_vis_force_add, level_vis_force_add, (const char *name), (name))
CK_STATE_VOID(F_level_vis_force_end, level_vis_force_end, (), ())
CK_STATE_VOID(F_levelrender_clear_draw_lists, levelrender_clear_draw_lists, (), ())
CK_GET(F_char_fog_get_far, float, rg_ck_f, char_fog_get_far, (), ())
CK_GET(F_hover_tint_active, bool, rg_ck_i, hover_tint_active, (), ())
CK_GET(F_levelrender_get_flag_22fb6f7, bool, rg_ck_i, levelrender_get_flag_22fb6f7, (), ())
CK_GET(F_fog_get_near_current, float, rg_ck_f, fog_get_near_current, (), ())
CK_GET(F_fog_get_far_current, float, rg_ck_f, fog_get_far_current, (), ())
CK_GET(F_fog_layer_snow_allowed, bool, rg_ck_i, fog_layer_snow_allowed, (int layer), (layer))

// Compared when the call leaves the camera mode alone (camera::set_mode moves the camera and its history).
void level_set_current_layer(int layer)
{
    const int F = F_level_set_current_layer;
    bool returns = (layer == level_rendered_layer && levelrender_layer_fog_applied) || !(game_camera.flags & CAMF_FOLLOW_VIEW)
                   || (game_camera.flags & 8) || (unsigned)level_layer_vis_flags[layer] > 1;
    if (!returns)
        RG_TRACE_ONLY(&M, F, cpp_level_set_current_layer(layer));
    RG_NESTED(&M, F, cpp_level_set_current_layer(layer));
    CK_BEGIN(F);
    snap_state();
    CK_SIDES(rs_render_scene_level_set_current_layer(layer), cpp_level_set_current_layer(layer));
    CK_END();
}
void detail_apply_level_settings()
{
    const int F = F_detail_apply_level_settings;
    if (game_camera.high_view_requested)
        RG_TRACE_ONLY(&M, F, cpp_detail_apply_level_settings());
    RG_NESTED(&M, F, cpp_detail_apply_level_settings());
    CK_BEGIN(F);
    snap_state();
    CK_SIDES(rs_render_scene_detail_apply_level_settings(), cpp_detail_apply_level_settings());
    CK_END();
}
void level_vis_reset()
{
    const int F = F_level_vis_reset;
    RG_NESTED(&M, F, cpp_level_vis_reset());
    CK_BEGIN(F);
    RG_SNAP_VAR(&snap, level_layer_vis_flags);
    RG_SNAP_VAR(&snap, level_num_vis_sets);
    RG_SNAP_VAR(&snap, level_vis_set_lists);
    RG_SNAP_VAR(&snap, level_layer_vis);
    CK_SIDES(rs_render_scene_level_vis_reset(), cpp_level_vis_reset());
    CK_END();
}
void levelrender_apply_lobj_detail_flag()
{
    const int F = F_levelrender_apply_lobj_detail_flag;
    if (!levelrender_lobj_states)      // the level's load, before the render records: lobj_side cannot read them
        RG_TRACE_ONLY(&M, F, cpp_levelrender_apply_lobj_detail_flag());
    RG_NESTED(&M, F, cpp_levelrender_apply_lobj_detail_flag());
    CK_BEGIN(F);
    side.save();
    CK_SIDES(rs_render_scene_levelrender_apply_lobj_detail_flag(); side.mid(), cpp_levelrender_apply_lobj_detail_flag());
    side.compare(&k);
    CK_END();
}
void levelrender_fade_occluders(s3d_vis_set **sets, int count)
{
    const int F = F_levelrender_fade_occluders;
    RG_NESTED(&M, F, cpp_levelrender_fade_occluders(sets, count));
    CK_BEGIN(F);
    side.save();
    CK_SIDES(rs_render_scene_levelrender_fade_occluders(sets, count); side.mid(),
             cpp_levelrender_fade_occluders(sets, count));
    side.compare(&k);
    CK_END();
}
#define ALL_ENTRIES (LEVELRENDER_POOL_SIZE / (int)sizeof(levelrender_entry))
void levelrender_add_lobjs(s3d_vis_set **sets, int count)
{
    const int F = F_levelrender_add_lobjs;
    RG_NESTED(&M, F, cpp_levelrender_add_lobjs(sets, count));
    CK_BEGIN(F);
    snap_lists(ALL_ENTRIES);
    snap_glows();
    side.save();
    CK_SIDES(rs_render_scene_levelrender_add_lobjs(sets, count); side.mid(), cpp_levelrender_add_lobjs(sets, count));
    side.compare(&k);
    CK_END();
}
void levelrender_add_lobj(lobj *l, int index)
{
    const int F = F_levelrender_add_lobj;
    RG_NESTED(&M, F, cpp_levelrender_add_lobj(l, index));
    CK_BEGIN(F);
    snap_lists(1);
    snap_glows();
    CK_SIDES(rs_render_scene_levelrender_add_lobj(l, index), cpp_levelrender_add_lobj(l, index));
    CK_END();
}
void levelrender_build_draw_lists()
{
    const int F = F_levelrender_build_draw_lists;
    int n = 0;
    for (obj *o = obj_active_list.next; o != &obj_active_list; o = o->next)
        n++;
    if (2 * n + 16 > RG_SNAP_RANGES)
        RG_TRACE_ONLY(&M, F, cpp_levelrender_build_draw_lists());
    RG_NESTED(&M, F, cpp_levelrender_build_draw_lists());
    CK_BEGIN(F);
    snap_lists(ALL_ENTRIES);
    for (obj *o = obj_active_list.next; o != &obj_active_list; o = o->next) {
        rg_snap_add(&snap, "obj_flags", &o->obj_flags, sizeof o->obj_flags);
        if (o->type >= 4 && o->type <= 10)
            rg_snap_add(&snap, "ai.flags", &((Character *)o)->ai.flags, sizeof(int));
    }
    CK_SIDES(rs_render_scene_levelrender_build_draw_lists(), cpp_levelrender_build_draw_lists());
    CK_END();
}
// The builders levelrender_build_draw_lists calls: compared inside it (nested), or alone when called from elsewhere.
#define CK_BUILD(F, entries, name, params, args, object)                    \
    void name params                                                        \
    {                                                                       \
        RG_NESTED(&M, F, cpp_##name args);                                  \
        CK_BEGIN(F);                                                        \
        snap_lists(entries);                                                \
        rg_snap_add(&snap, "obj_flags", &(object)->obj_flags, sizeof(int)); \
        CK_SIDES(rs_render_scene_##name args, cpp_##name args);             \
        CK_END();                                                           \
    }
CK_BUILD(F_levelrender_add_character, 16, levelrender_add_character, (Character *c), (c), c)
CK_BUILD(F_levelrender_add_bone_attachment, 1, levelrender_add_bone_attachment, (Character *c, ItemType *item, int tag), (c, item, tag), c)
CK_BUILD(F_levelrender_add_items, 1, levelrender_add_items, (item_obj *it), (it), it)
CK_BUILD(F_levelrender_add_containers, 1, levelrender_add_containers, (container *ct), (ct), ct)
void levelrender_push_attachment(ItemType *item, Character *c, const vector3 *pos, const matrix *orient, ubyte alpha, float light)
{
    const int F = F_levelrender_push_attachment;
    RG_NESTED(&M, F, cpp_levelrender_push_attachment(item, c, pos, orient, alpha, light));
    CK_BEGIN(F);
    snap_lists(1);
    CK_SIDES(rs_render_scene_levelrender_push_attachment(item, c, pos, orient, alpha, light),
             cpp_levelrender_push_attachment(item, c, pos, orient, alpha, light));
    CK_END();
}
bool levelrender_add_effect_entry(vector3 pos, float cull_radius, float sort_radius, effect_object *fx, int kind, int index,
                                  void *inst, int cull)
{
    const int F = F_levelrender_add_effect_entry;
    RG_NESTED(&M, F, cpp_levelrender_add_effect_entry(pos, cull_radius, sort_radius, fx, kind, index, inst, cull));
    CK_BEGIN(F);
    snap_lists(1);
    bool r, v;
    CK_SIDES(r = rs_render_scene_levelrender_add_effect_entry(&pos, cull_radius, sort_radius, fx, kind, index, inst, cull),
             v = cpp_levelrender_add_effect_entry(pos, cull_radius, sort_radius, fx, kind, index, inst, cull));
    rg_ck_i(&k, "result", r, v);
    CK_END();
    return v;
}
void levelrender_effect_apply_vis(effect_object *fx, s3d_vis_set **sets, int count)
{
    const int F = F_levelrender_effect_apply_vis;
    vfx_base *base = effect_get_base(fx->instance->id_bits >> 9);
    if (base->num_emitters + base->num_nodes + base->num_desc21c > RG_SNAP_RANGES)
        RG_TRACE_ONLY(&M, F, cpp_levelrender_effect_apply_vis(fx, sets, count));
    RG_NESTED(&M, F, cpp_levelrender_effect_apply_vis(fx, sets, count));
    CK_BEGIN(F);
    for (int i = 0; i < base->num_emitters; i++)
        rg_snap_add(&snap, "emitter vis_flags", &base->emitters[i].vis_flags, 4);
    for (int i = 0; i < base->num_nodes; i++)
        rg_snap_add(&snap, "node vis_flags", &base->node_descs[i].vis_flags, 2);
    for (int i = 0; i < base->num_desc21c; i++)
        rg_snap_add(&snap, "particle vis_flags", &base->descs21c[i].vis_flags, 2);
    CK_SIDES(rs_render_scene_levelrender_effect_apply_vis(fx, sets, count), cpp_levelrender_effect_apply_vis(fx, sets, count));
    CK_END();
}
void levelrender_sort_back_to_front(int count, levelrender_entry **list)
{
    const int F = F_levelrender_sort_back_to_front;
    RG_NESTED(&M, F, cpp_levelrender_sort_back_to_front(count, list));
    CK_BEGIN(F);
    if (count > 0)
        rg_snap_add(&snap, "list", list, count * sizeof(levelrender_entry *));
    CK_SIDES(rs_render_scene_levelrender_sort_back_to_front(count, list), cpp_levelrender_sort_back_to_front(count, list));
    CK_END();
}
void levelrender_rank_light(lobj *l, attached_light *light, unsigned int *count, float *weights, attached_light **lights)
{
    const int F = F_levelrender_rank_light;
    RG_NESTED(&M, F, cpp_levelrender_rank_light(l, light, count, weights, lights));
    CK_BEGIN(F);
    rg_snap_add(&snap, "count", count, sizeof *count);
    rg_snap_add(&snap, "weights", weights, 16 * sizeof *weights);
    rg_snap_add(&snap, "lights", lights, 16 * sizeof *lights);
    CK_SIDES(rs_render_scene_levelrender_rank_light(l, light, count, weights, lights),
             cpp_levelrender_rank_light(l, light, count, weights, lights));
    CK_END();
}
void overhead_label_slots_expire()
{
    const int F = F_overhead_label_slots_expire;
    RG_NESTED(&M, F, cpp_overhead_label_slots_expire());
    CK_BEGIN(F);
    snap_labels();
    CK_SIDES(rs_render_scene_overhead_label_slots_expire(), cpp_overhead_label_slots_expire());
    CK_END();
}
void overhead_label_slots_clear()
{
    const int F = F_overhead_label_slots_clear;
    RG_NESTED(&M, F, cpp_overhead_label_slots_clear());
    CK_BEGIN(F);
    snap_labels();
    CK_SIDES(rs_render_scene_overhead_label_slots_clear(), cpp_overhead_label_slots_clear());
    CK_END();
}
void overhead_label_place(int x, int y, int h, int *out_side, int *out_row)
{
    const int F = F_overhead_label_place;
    RG_NESTED(&M, F, cpp_overhead_label_place(x, y, h, out_side, out_row));
    CK_BEGIN(F);
    rg_snap_add(&snap, "side", out_side, sizeof(int));
    rg_snap_add(&snap, "row", out_row, sizeof(int));
    CK_SIDES(rs_render_scene_overhead_label_place(x, y, h, out_side, out_row), cpp_overhead_label_place(x, y, h, out_side, out_row));
    CK_END();
}
void levelrender_draw_speech_text(character_speech_record *s)
{
    const int F = F_levelrender_draw_speech_text;
    RG_NESTED(&M, F, cpp_levelrender_draw_speech_text(s));
    CK_BEGIN(F);
    snap_labels();
    CK_SIDES(rs_render_scene_levelrender_draw_speech_text(s), cpp_levelrender_draw_speech_text(s));
    CK_END();
}

#endif // RUST_RENDER_SCENE_CHECK
#endif // RUST_RENDER_SCENE
