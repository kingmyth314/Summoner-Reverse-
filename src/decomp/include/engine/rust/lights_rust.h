// engine/rust/lights_rust.h - the Rust port, round 10 (2026-12-18): the module lights (vsdk/unnamed_lights_0x51e070.cpp,
// vsdk/unnamed_attached_lights_0x51fb10.cpp, vsdk/unnamed_ca_render_0x520420.cpp). Not original code. Notes:
// src/rust/notes/lights.md.
//
// With RUST_LIGHTS the units' 33 ported functions keep their C++ bodies: the free functions as cpp_<name>, the members
// as members of the *_lights_cpp classes below (rename windows in the units); modern/rust_lights.cpp defines the public
// names. The Rust (src/rust/pathfinding/src/lights.rs) reads the units' records at the 64-bit offsets asserted here.
#ifndef ENGINE_RUST_LIGHTS_RUST_H
#define ENGINE_RUST_LIGHTS_RUST_H

#include <stddef.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/character.h"

// The functions in lights.rs's order (C_*): X(id, name, compared in check mode, one call in N after the first 2000).
#define LIGHTS_FUNCTIONS(X)                                         \
    X(RESET_ALL, "light_reset_all", 1, 1)                           \
    X(SET_ALL_ENABLED, "light_set_all_enabled", 1, 5)               \
    X(TRANSFORM_TO_INSTANCE, "light_transform_to_instance", 1, 61)  \
    X(SET_AMBIENT, "light_set_ambient", 1, 1)                       \
    X(CREATE_POINT, "light_create_point", 1, 7)                     \
    X(GET, "light_get", 1, 61)                                      \
    X(ALLOC, "light_alloc", 1, 7)                                   \
    X(CREATE_SPOT, "light_create_spot", 1, 1)                       \
    X(DELETE, "light_delete", 1, 7)                                 \
    X(SET_SPOT_ANGLES, "light_set_spot_angles", 1, 1)               \
    X(COLLECT_ENABLED, "lights_collect_enabled", 1, 13)             \
    X(SELECT_NEAREST, "lights_select_nearest", 1, 13)               \
    X(COMPARE_BRIGHTNESS, "light_compare_brightness", 1, 257)       \
    X(POP_SELECTION, "lights_pop_selection", 1, 13)                 \
    X(TRANSFORM_SELECTION, "lights_transform_selection", 1, 13)     \
    X(SHADE_POINT, "lights_shade_point", 1, 1021)                   \
    X(SAMPLE_BITMAP, "light_sample_projected_bitmap", 1, 61)        \
    X(SHADE_VERTICES, "lights_shade_vertices", 1, 127)              \
    X(SET_MAX_PER_OBJECT, "lights_set_max_per_object", 1, 1)        \
    X(SET_DETAIL_FLAG, "lights_set_detail_flag", 1, 1)              \
    X(SET_DYNAMIC_ENABLED, "lights_set_dynamic_enabled", 1, 1)      \
    X(ENV_MAP_UV, "gr_env_map_uv", 1, 13)                           \
    X(TRACK_RELOCATE, "vfx_light_track::relocate", 1, 1)            \
    X(CREATE_LIGHT, "vfx_light_desc::create_light", 1, 1)           \
    X(FREE_LIGHT, "vfx_light_desc::free_light", 1, 1)               \
    X(UPDATE_LIGHT, "vfx_light_desc::update_light", 1, 3)           \
    X(SAMPLE, "vfx_light_desc::sample", 1, 3)                       \
    X(INIT_SLOTS, "attached_lights_init_slots", 1, 1)               \
    X(CLEAR_SLOTS, "attached_lights_clear_slots", 1, 1)             \
    X(ATTACHED_CREATE, "attached_light_create", 1, 1)               \
    X(ATTACHED_FREE, "attached_light_free", 1, 1)                   \
    X(ATTACHED_RESET, "attached_light::reset", 1, 1)                \
    X(RENDER, "character_instance::render", 0, 1)

enum {
#define LIGHTS_ID(id, name, checked, every) LIGHTS_F_##id,
    LIGHTS_FUNCTIONS(LIGHTS_ID)
#undef LIGHTS_ID
    LIGHTS_F_COUNT,
    LIGHTS_E_TABLE_FULL = LIGHTS_F_COUNT,
    LIGHTS_C_COUNT
};

// The C++ bodies (the units' windows).
void cpp_light_reset_all();
void cpp_light_set_all_enabled(bool on);
void cpp_light_transform_to_instance(light *l);
void cpp_light_set_ambient(float r, float g, float b);
int cpp_light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b,
                           bool dynamic);
light *cpp_light_get(int index);
int cpp_light_alloc();
int cpp_light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                          float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient);
void cpp_light_delete(int index);
void cpp_light_set_spot_angles(int index, float a, float b);
void cpp_lights_collect_enabled();
int cpp_lights_select_nearest(int a, const vector3 *pos, float radius);
int cpp_light_compare_brightness(const void *a, const void *b);
void cpp_lights_pop_selection();
void cpp_lights_transform_selection();
void cpp_lights_shade_point(light *l, vector3 *color, const vector3 *pos, const vector3 *normal, bool world);
vector3 cpp_light_sample_projected_bitmap(float u, float v, int bm);
void cpp_lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                               bool dynamic_only, int colour);
void cpp_lights_set_max_per_object(int n);
void cpp_lights_set_detail_flag(bool on);
void cpp_lights_set_dynamic_enabled(bool on);
void cpp_gr_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *normal);
void cpp_attached_lights_init_slots();
void cpp_attached_lights_clear_slots();
int cpp_attached_light_create(const vector3 *pos, float intensity, float range_near, float range_far, float r, float g,
                              float b);
void cpp_attached_light_free(int index);
// The members (README, "C++ member functions"). relocate keeps its name: its body calls the channels' relocate.
struct vfx_light_track_lights_cpp : vfx_light_track {
    void relocate(char *header_base, char *base);
};
struct vfx_light_desc_lights_cpp : vfx_light_desc {
    void cpp_create_light(vfx_light_track *track, bool no_light);
    void cpp_free_light();
    void cpp_update_light(void *track, float t, const vector3 *offset, const matrix *orient);
    void cpp_sample(void *track, float t);
};
struct attached_light_lights_cpp : attached_light {
    void cpp_reset();
};
struct character_instance_lights_cpp : character_instance {
    void cpp_render(vector3 *pos, matrix *orient, gr_light_desc *light);
};

// The Rust.
extern "C" {
extern unsigned long long rs_lights_counters[LIGHTS_C_COUNT];
void rs_lights_reset_all();
void rs_lights_set_all_enabled(bool on);
void rs_lights_transform_to_instance(light *l);
void rs_lights_set_ambient(float r, float g, float b);
int rs_lights_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b,
                           bool dynamic);
light *rs_lights_get(int index);
int rs_lights_alloc();
int rs_lights_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                          float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient);
void rs_lights_delete(int index);
void rs_lights_set_spot_angles(int index, float a, float b);
void rs_lights_collect_enabled();
int rs_lights_select_nearest(int a, const vector3 *pos, float radius);
int rs_lights_compare_brightness(const void *a, const void *b);
void rs_lights_pop_selection();
void rs_lights_transform_selection();
void rs_lights_shade_point(light *l, vector3 *color, const vector3 *pos, const vector3 *normal, bool world);
void rs_lights_sample_projected_bitmap(float u, float v, int bm, vector3 *out);
void rs_lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                              bool dynamic_only, int colour);
void rs_lights_set_max_per_object(int n);
void rs_lights_set_detail_flag(bool on);
void rs_lights_set_dynamic_enabled(bool on);
void rs_lights_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *normal);
void rs_lights_track_relocate(vfx_light_track *t, char *header_base, char *base);
void rs_lights_create_light(vfx_light_desc *d, vfx_light_track *t, bool no_light);
void rs_lights_free_light(vfx_light_desc *d);
void rs_lights_update_light(vfx_light_desc *d, void *track, float t, const vector3 *offset, const matrix *orient);
void rs_lights_sample(vfx_light_desc *d, void *track, float t);
void rs_lights_init_slots();
void rs_lights_clear_slots();
int rs_lights_attached_create(const vector3 *pos, float intensity, float range_near, float range_far, float r, float g,
                              float b);
void rs_lights_attached_free(int index);
void rs_lights_attached_reset(attached_light *a);
void rs_lights_ci_render(character_instance *ci, vector3 *pos, matrix *orient, gr_light_desc *light);
}

// The layouts lights.rs reads (64-bit build). The vfx records are the same in every build (vfx.h's LAYOUT_CHECKs).
#ifdef _WIN64
static_assert(sizeof(light) == 160 && offsetof(light, pos) == 20 && offsetof(light, dir) == 32
              && offsetof(light, angle_a) == 44 && offsetof(light, inner) == 52 && offsetof(light, r) == 60
              && offsetof(light, inst_pos) == 72 && offsetof(light, inst_dir) == 84 && offsetof(light, inner_sq) == 96
              && offsetof(light, cos_a) == 104 && offsetof(light, bitmap) == 112 && offsetof(light, orient) == 116
              && offsetof(light, sort_key) == 152, "lights.rs light");
static_assert(sizeof(attached_light) == 0x98 && offsetof(attached_light, pos) == 0x14 && offsetof(attached_light, r) == 0x2c
              && offsetof(attached_light, intensity) == 0x38 && offsetof(attached_light, has_range) == 0x48
              && offsetof(attached_light, range_near) == 0x4c && offsetof(attached_light, _unk54) == 0x54,
              "lights.rs attached_light");
static_assert(offsetof(vfx_light_track, pos) == 0x10 && offsetof(vfx_light_track, range) == 0x34
              && offsetof(vfx_light_track, r) == 0x40 && offsetof(vfx_light_track, b) == 0x58
              && offsetof(vfx_light_track, on) == 0x64, "lights.rs vfx_light_track");
static_assert(offsetof(vfx_light_desc, pos) == 8 && offsetof(vfx_light_desc, offset) == 0x14
              && offsetof(vfx_light_desc, r) == 0x20 && offsetof(vfx_light_desc, range) == 0x24, "lights.rs vfx_light_desc");
static_assert(sizeof(gr_light_desc) == 40 && offsetof(gr_light_desc, tint) == 28, "lights.rs gr_light_desc");
static_assert(offsetof(character_instance, character) == 64 && offsetof(character_instance, tint_r) == 225
              && offsetof(character_instance, tint_b) == 227, "lights.rs character_instance");
static_assert(offsetof(ca_character, mesh) == 888 && offsetof(ca_mesh, vim) == 48 && offsetof(ca_mesh, shadow) == 56,
              "lights.rs ca_character, ca_mesh");
static_assert(BM_FORMAT_8_PALETTED == 1 && BM_FORMAT_565 == 3 && BM_FORMAT_4444 == 4 && BM_FORMAT_1555 == 5
              && BM_FORMAT_888 == 6 && BM_FORMAT_8888 == 7, "lights.rs BM_*");
#endif

#endif
