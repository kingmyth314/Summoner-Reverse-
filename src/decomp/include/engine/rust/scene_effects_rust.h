// engine/rust/scene_effects_rust.h - the Rust port, round 10 (docs/future/rust-port.md, src/rust/notes/scene_effects.md,
// 2026-12-18): the shadows, decals, projectors, lamp glows and snow (game/unnamed_shadows_0x4a37d0.cpp,
// unnamed_shadow_table_0x487440.cpp, unnamed_decals_0x4bbe80.cpp, unnamed_projectors_0x4c0250.cpp,
// unnamed_lamp_glow_0x4c0a40.cpp, unnamed_snow_0x4946a0.cpp) also written in Rust (src/rust/pathfinding/src/
// scene_effects.rs), for the 64-bit player build only. Not original source. Used only with RUST_SCENE_EFFECTS
// (tools/link-build.mjs --rust / --rust-check, clang x64) and by tools/rust-scene_effects-difftest.mjs.
//
// With RUST_SCENE_EFFECTS each ported function's C++ body sits in a window of its unit: a free function becomes
// cpp_<name>, a member the cpp_<name> of a reference class below (derived from the public class, no data of its own:
// src/rust/notes/README.md, "Shared helpers"). One window renames only the class: s3d_geom_block::read, whose body calls
// File::read. modern/rust_scene_effects.cpp defines the public names.
#ifndef ENGINE_RUST_SCENE_EFFECTS_RUST_H
#define ENGINE_RUST_SCENE_EFFECTS_RUST_H

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "engine/s3d/s3d.h"
#include "engine/rendering/levelrender.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/unnamed_shadows_0x4a37d0.h"
#include "engine/rendering/unnamed_shadow_table_0x487440.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_lamp_glow_0x4c0a40.h"
#include "engine/rendering/unnamed_snow_0x4946a0.h"

struct pf_vis_node;
class Character;
class TextFile;
class File;

// ---- The C++ reference bodies (the six units under RUST_SCENE_EFFECTS) ---------------------------------------------------
void cpp_frame_sleep_when_inactive(int active, int a);
void cpp_pf_debug_search_step(float sx, float sy, float gx, float gy, pf_vis_node *to, pf_vis_node *from, int unused, float range);
void cpp_obstacles_debug_render();
void cpp_cmd_obstacle_height_offset();
void cpp_shadow_list_clear();
void cpp_shadow_record_add(const vector3 *pos, const matrix *orient, float fov, float near_dist, float far_dist, int bitmap,
                           const shadow_frame *frame, bool full_alpha);
void cpp_shadows_render();
void cpp_shadow_render_on_face(blob_shadow *s, lobj *l, s3d_face *face);
gr_vertex *cpp_shadow_project_face(lobj *l, s3d_face *face, blob_shadow *s, const vector3 *points, int *count);
void cpp_shadow_transform_to_lobj(blob_shadow *s, lobj *l);
int  cpp_shadow_collect_for_lobj(lobj *l, shadow_record **list, int *count);
int  cpp_lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach_only);
class vector2_se_cpp : public vector2 {
public:
    static bool cpp_nearly_equal(const vector2_se_cpp *a, const vector2_se_cpp *b);
    vector3 cpp_to_vector3() const;
};
void cpp_shadow_get_character_anchor(Character *c, vector3 *pos, matrix *orient);
void cpp_shadows_parse_table();
void cpp_shadow_draw_character(Character *c, float radius, const vector3 *offset);
void cpp_shadows_draw_characters(const vector3 *eye_pos, const matrix *eye_orient, int count, levelrender_entry **list);
void cpp_move_target_set_bitmap(int bm);
void cpp_move_target_draw_decal();
void cpp_place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h);
void cpp_decal_build_clip_planes(decal_record *d, const vector3 *pos, const vector3 *u, const vector3 *v);
class decal_record_se_cpp : public decal_record {
public:
    void cpp_set_frame(const plane &p);
    void cpp_set_u_axis(float scale);
    void cpp_set_v_axis(float scale);
};
int  cpp_decal_place(int bitmap, const vector3 *pos, const vector3 *u, const vector3 *v, int ms, bool lit, int colour, float depth);
void cpp_decal_recycle(decal_record *d, decal_node *n);
void cpp_decals_reset();
void cpp_decals_draw_for_lobj(int lobj_index, const vector3 *verts);
int  cpp_decals_collect_for_lobj(lobj *lo, projector_record **out, int *count);
void cpp_decals_recycle_unused();
class s3d_geom_block_se_cpp : public s3d_geom_block {
public:
    void cpp_clear();
    void read(File *f);   // class rename only
};
void cpp_projector_collect_lobj_faces(s3d_geom_block *bsp, geom_bsp_node *node, int lobj_index, projector_record *rec);
class projector_record_se_cpp : public projector_record {
public:
    void cpp_clear_planes();
    void cpp_set(const vector3 *pos, float radius, const plane &p);
    void cpp_add_plane(const plane &p);
    void cpp_to_lobj_space(lobj *lo);
    void cpp_test_bounds(lobj *lo);
};
void cpp_lobj_project_records(int lobj_index, projector_record **recs, unsigned int count);
void cpp_lobj_face_marks_init();
void cpp_lobj_face_marks_clear();
void cpp_lamp_glow_load();
int  cpp_lamp_glow_add(const vector3 *pos, float radius);
void cpp_lamp_glow_forget();
void cpp_lamp_glow_set(int index, const vector3 *pos, float radius);
void cpp_lamp_glow_draw(int index);
void cpp_lamp_glow_fade_out(int index, float frametime);
void cpp_lamp_glow_fade_in(int index, float frametime);
snow_flake *cpp_snow_cell_alloc();
void cpp_snow_cell_free(snow_flake *block);
class snow_cell_se_cpp : public snow_cell {
public:
    void cpp_reset();
    void cpp_fill();
    void cpp_fill_count(int n);
    bool cpp_update();
};
void cpp_snow_start();
void cpp_snow_stop();
void cpp_snow_update(float frametime);
void cpp_snow_render();
void cpp_cmd_snow();
void cpp_cmd_snow_render();

// ---- The Rust (src/rust/pathfinding/src/scene_effects.rs and scene_effects/) -------------------------------------------------
#define RS_SCENE_EFFECTS_COUNT 61
extern "C" {
extern unsigned long long rs_scene_effects_counters[RS_SCENE_EFFECTS_COUNT];
extern gr_vertex rs_scene_effects_shadow_verts[32];
void rs_scene_effects_frame_sleep_when_inactive(int active);
void rs_scene_effects_pf_debug_search_step();
void rs_scene_effects_obstacles_debug_render();
void rs_scene_effects_cmd_obstacle_height_offset();
void rs_scene_effects_shadow_list_clear();
void rs_scene_effects_shadow_record_add(const vector3 *pos, const matrix *orient, float fov, float near_dist, float far_dist,
                                        int bitmap, const shadow_frame *frame, bool full_alpha);
void rs_scene_effects_shadows_render();
void rs_scene_effects_shadow_render_on_face(blob_shadow *s, lobj *l, s3d_face *face);
gr_vertex *rs_scene_effects_shadow_project_face(lobj *l, s3d_face *face, blob_shadow *s, const vector3 *points, int *count);
void rs_scene_effects_shadow_transform_to_lobj(blob_shadow *s, lobj *l);
int  rs_scene_effects_shadow_collect_for_lobj(lobj *l, shadow_record **list, int *count);
int  rs_scene_effects_lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *stage, bool attach_only);
bool rs_scene_effects_v2_nearly_equal(const vector2 *a, const vector2 *b);
void rs_scene_effects_v2_to_vector3(const vector2 *v, vector3 *out);
void rs_scene_effects_shadow_get_character_anchor(Character *c, vector3 *pos, matrix *orient);
void rs_scene_effects_shadows_parse_table(TextFile *tf);
void rs_scene_effects_shadow_draw_character(Character *c);
void rs_scene_effects_shadows_draw_characters(int count, levelrender_entry **list);
void rs_scene_effects_move_target_set_bitmap(int bm);
void rs_scene_effects_move_target_draw_decal();
void rs_scene_effects_place_ground_decal(int bm, const vector3 *pos, float yaw, float w, float h);
void rs_scene_effects_decal_build_clip_planes(decal_record *d, const vector3 *pos, const vector3 *u, const vector3 *v);
void rs_scene_effects_decal_set_frame(decal_record *d, const plane *p);
void rs_scene_effects_decal_set_u_axis(decal_record *d, float scale);
void rs_scene_effects_decal_set_v_axis(decal_record *d, float scale);
int  rs_scene_effects_decal_place(int bitmap, const vector3 *pos, const vector3 *u, const vector3 *v, int ms, bool lit,
                                  int colour, float depth);
void rs_scene_effects_decal_recycle(decal_record *d, decal_node *n);
void rs_scene_effects_decals_reset();
void rs_scene_effects_decals_draw_for_lobj(int lobj_index, const vector3 *verts);
int  rs_scene_effects_decals_collect_for_lobj(lobj *lo, projector_record **out, int *count);
void rs_scene_effects_decals_recycle_unused();
void rs_scene_effects_geom_block_clear(s3d_geom_block *b);
void rs_scene_effects_geom_block_read(s3d_geom_block *b, File *f);
void rs_scene_effects_projector_collect_lobj_faces(s3d_geom_block *bsp, geom_bsp_node *node, int lobj_index, projector_record *rec);
void rs_scene_effects_projector_clear_planes(projector_record *p);
void rs_scene_effects_projector_set(projector_record *p, const vector3 *pos, float radius, const plane *pl);
void rs_scene_effects_projector_add_plane(projector_record *p, const plane *pl);
void rs_scene_effects_projector_to_lobj_space(projector_record *p, lobj *lo);
void rs_scene_effects_projector_test_bounds(projector_record *p, lobj *lo);
void rs_scene_effects_lobj_project_records(int lobj_index, projector_record **recs, unsigned int count);
void rs_scene_effects_lobj_face_marks_init();
void rs_scene_effects_lobj_face_marks_clear();
void rs_scene_effects_lamp_glow_load();
int  rs_scene_effects_lamp_glow_add(const vector3 *pos, float radius);
void rs_scene_effects_lamp_glow_forget();
void rs_scene_effects_lamp_glow_set(int index, const vector3 *pos, float radius);
void rs_scene_effects_lamp_glow_draw(int index);
void rs_scene_effects_lamp_glow_fade_out(int index, float frametime);
void rs_scene_effects_lamp_glow_fade_in(int index, float frametime);
snow_flake *rs_scene_effects_snow_cell_alloc();
void rs_scene_effects_snow_cell_free(snow_flake *block);
void rs_scene_effects_snow_cell_reset(snow_cell *c);
void rs_scene_effects_snow_cell_fill(snow_cell *c);
void rs_scene_effects_snow_cell_fill_count(snow_cell *c, int n);
bool rs_scene_effects_snow_cell_update(snow_cell *c);
void rs_scene_effects_snow_start();
void rs_scene_effects_snow_stop();
void rs_scene_effects_snow_update(float frametime);
void rs_scene_effects_snow_render();
void rs_scene_effects_cmd_snow();
void rs_scene_effects_cmd_snow_render();
}

// The function numbers (the Rust's F_*), and the layouts the Rust mirrors.
enum {
    F_FRAME_SLEEP, F_PF_DEBUG_STEP, F_OBSTACLES_DEBUG, F_CMD_OBSTACLE, F_SHADOW_LIST_CLEAR, F_SHADOW_RECORD_ADD,
    F_SHADOWS_RENDER, F_SHADOW_RENDER_ON_FACE, F_SHADOW_PROJECT_FACE, F_SHADOW_TRANSFORM, F_SHADOW_COLLECT, F_RAYCAST_LISTS,
    F_V2_NEARLY_EQUAL, F_V2_TO_VECTOR3, F_SHADOW_ANCHOR, F_SHADOWS_PARSE, F_SHADOW_DRAW_CHARACTER, F_SHADOWS_DRAW_CHARACTERS,
    F_MOVE_TARGET_SET, F_MOVE_TARGET_DRAW, F_PLACE_GROUND_DECAL, F_DECAL_BUILD, F_DECAL_SET_FRAME, F_DECAL_SET_U,
    F_DECAL_SET_V, F_DECAL_PLACE, F_DECAL_RECYCLE, F_DECALS_RESET, F_DECALS_DRAW, F_DECALS_COLLECT, F_DECALS_RECYCLE_UNUSED,
    F_GEOM_CLEAR, F_GEOM_READ, F_PROJ_COLLECT, F_PROJ_CLEAR, F_PROJ_SET, F_PROJ_ADD_PLANE, F_PROJ_TO_LOBJ,
    F_PROJ_TEST_BOUNDS, F_LOBJ_PROJECT, F_MARKS_INIT, F_MARKS_CLEAR, F_GLOW_LOAD, F_GLOW_ADD, F_GLOW_FORGET, F_GLOW_SET,
    F_GLOW_DRAW, F_GLOW_FADE_OUT, F_GLOW_FADE_IN, F_SNOW_ALLOC, F_SNOW_FREE, F_SNOW_RESET, F_SNOW_FILL, F_SNOW_FILL_COUNT,
    F_SNOW_CELL_UPDATE, F_SNOW_START, F_SNOW_STOP, F_SNOW_UPDATE, F_SNOW_RENDER, F_CMD_SNOW, F_CMD_SNOW_RENDER, F_COUNT
};
static_assert(F_COUNT == RS_SCENE_EFFECTS_COUNT, "scene_effects_rust: the function table");

#ifdef _WIN64
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(s3d_face) == 0x14 && sizeof(gr_vertex) == 0x30 && offsetof(gr_vertex, _unk1a) == 0x1a
              && offsetof(gr_vertex, u) == 0x1c && offsetof(gr_vertex, r) == 0x2c, "scene_effects_rust: face, vertex");
static_assert(offsetof(s3d_geometry, vertices) == 16 && offsetof(s3d_geometry, num_faces) == 48 && offsetof(s3d_geometry, faces) == 56
              && offsetof(s3d_geometry, _unk30) == 76 && offsetof(s3d_geometry, block) == 88 && offsetof(s3d_geom_block, _unk04) == 8
              && offsetof(s3d_geom_block, _unk08) == 16 && offsetof(s3d_geom_block, _unk10) == 24, "scene_effects_rust: geometry");
static_assert(sizeof(lobj) == 144 && offsetof(lobj, mesh) == 8 && offsetof(lobj, flags) == 16 && offsetof(lobj, pos) == 40
              && offsetof(lobj, orient) == 52 && offsetof(lobj, centre) == 88, "scene_effects_rust: lobj");
static_assert(offsetof(projector_record, radius) == 4 && offsetof(projector_record, planes) == 0x14
              && offsetof(projector_record, local_pos) == 0x74 && offsetof(projector_record, local_planes) == 0x80,
              "scene_effects_rust: projector_record");
static_assert(sizeof(shadow_record) == 0x1a0 && offsetof(shadow_record, lobj_list) == 0xe0 && offsetof(shadow_record, frame) == 0x13c
              && sizeof(blob_shadow) == 0x218 && offsetof(blob_shadow, tan_fov) == 0x30 && offsetof(blob_shadow, bitmap) == 0x3c
              && offsetof(blob_shadow, local_pos) == 0x44 && offsetof(blob_shadow, proj) == 0x78, "scene_effects_rust: blob_shadow");
static_assert(sizeof(decal_record) == 0x130 && offsetof(decal_record, next) == 0x28 && offsetof(decal_record, colour) == 0x38
              && offsetof(decal_record, proj) == 0x40 && offsetof(decal_record, u_plane) == 0x120
              && offsetof(decal_record, v_scale) == 0x12c && sizeof(decal_node) == 16, "scene_effects_rust: decal_record");
static_assert(sizeof(levelrender_entry) == 24 && offsetof(levelrender_entry, lobj) == 2 && offsetof(levelrender_entry, dist) == 8
              && offsetof(levelrender_entry, object) == 16 && LRE_CHARACTER == 0 && LRE_LOBJ == 1, "scene_effects_rust: draw entry");
static_assert(offsetof(lobj_ray, min_radius) == 0x30 && offsetof(lobj_hit, _unk20) == 0x20 && offsetof(lobj_hit, _unk28) == 0x28,
              "scene_effects_rust: ray and hit");
static_assert(offsetof(door_info, _unk08) == 8 && offsetof(door_info, closed_pos) == 0xc && offsetof(door_info, closed_orient) == 0x18
              && offsetof(door_info, open_pos) == 0x28 && offsetof(door_info, open_orient) == 0x34 && offsetof(door_info, timer) == 0x44
              && offsetof(door_info, state) == 0x54, "scene_effects_rust: door_info");
static_assert(sizeof(snow_cell) == 16 && offsetof(snow_cell, flakes) == 8 && offsetof(snow_flake, dir) == 0xc,
              "scene_effects_rust: snow");
#pragma clang diagnostic pop
#endif

#endif
