// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module scene_effects (the blob shadows,
// decals, projectors, lamp glows and snow: game/unnamed_shadows_0x4a37d0.cpp, unnamed_shadow_table_0x487440.cpp,
// unnamed_decals_0x4bbe80.cpp, unnamed_projectors_0x4c0250.cpp, unnamed_lamp_glow_0x4c0a40.cpp, unnamed_snow_0x4946a0.cpp)
// for tools/link-build.mjs --rust / --rust-check. Empty without RUST_SCENE_EFFECTS. Not original code.
// Notes: src/rust/notes/scene_effects.md.
//
// --rust: each public name forwards to the Rust export rs_scene_effects_<name>.
//
// --rust-check: an outermost call of a compared function saves what it can write, runs the Rust, writes the saved state
// back, runs the C++ (the game goes on with the C++ state and result) and compares. A call made while a comparison runs
// goes to the C++ body (the depth guard). Trace-only (the C++ alone, 13; fn_checked): what draws (obstacles_debug_render,
// shadows_render, shadow_render_on_face, decals_draw_for_lobj, lamp_glow_draw, snow_render), loads (lamp_glow_load,
// snow_start: a bitmap; s3d_geom_block::read: memory and the file), sleeps (frame_sleep_when_inactive) or reads the console
// (the three commands). Inside their C++ bodies the compared callees are called by their public names, so they are
// compared there (shadow_transform_to_lobj and shadow_project_face under shadows_render, for example).
// No sampling: every outermost call is compared (the counts per run are in the notes).
//
// Not covered by the snapshots: the bone cache of a character_instance (get_bone_transform fills it; a second call finds
// it filled and gives the same value), and the function-local statics of the C++ (shadow_project_face's vertex buffer is
// handled in its wrapper, projector_collect_lobj_faces' single-face word is written before each read).
#ifdef RUST_SCENE_EFFECTS
#ifndef RUST_SCENE_EFFECTS_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/scene_effects.rs, the public names tools/retire-aliases/scene_effects.txt

#define RG_SNAP_BYTES (96 * 1024)   // snow_update: the flake pool is 51,200 bytes
#include <string.h>
#include <stdio.h>
#include "engine/rust/scene_effects_rust.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "summoner/player/player.h"
#include "levelscripts/savegame.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_lights_0x51e070.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "experimental/experimental.h"
#include "engine/rust/rust_glue.h"

static_assert(sizeof(pf_edge) == 24 && sizeof(pf_wall) == 32 && sizeof(pf_cell) == 48 && offsetof(pf_cell, edges) == 8
              && offsetof(pf_cell, next) == 40 && sizeof(pf_vis_node) == 64 && PF_MAX_LAYERS == 20, "scene_effects: the nav records");
static_assert(sizeof(avoid_seg_ref) == 32 && offsetof(avoid_seg_ref, normal) == 20 && sizeof(avoid_corner) == 96
              && offsetof(avoid_corner, offset) == 16 && offsetof(avoid_seglist, segs) == 0x18 && offsetof(avoid_seglist, corners) == 0x3d8
              && sizeof(avoid_seglist) == 0xf28 && AVOID_NUM_SEGLISTS == 14, "scene_effects: the avoidance lists");
static_assert(offsetof(s3d_level, meshes) == 64 && offsetof(s3d_level, num_meshes) == 56,
              "scene_effects: level_s3d");
static_assert(ARG_NONE == 1 && ARG_FLOAT == 0x10 && ARG_TRUE == 0x40 && ARG_FALSE == 0x80, "scene_effects: console arguments");
static_assert(sizeof(shadow_entries) == 0xaf * 0x50 && sizeof(lobj_face_mark_offsets) == 16000 && sizeof(lamp_glows) == 300 * 0x18,
              "scene_effects: the tables");

// ---- The shims ----------------------------------------------------------------------------------------------------------

static inline gr::Mode mode_of(unsigned v)
{
    gr::Mode m;
    m.value = (gr_mode)v;
    return m;
}

extern "C" {
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_timer_wait(int ms) { timer_wait(ms); }
#endif
const vector3 *scene_effects_cb_hero(int *layer) { *layer = cur_character->layer; return &cur_character->pos; }
const pf_cell *scene_effects_cb_pf_cells(int size, int layer) { return pf_graphs[size][layer].cells; }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const vector2 *scene_effects_cb_avoid_axis(avoid_seglist *sl, int corner) { return avoid_record_axis_at(sl, corner); }
void scene_effects_cb_line_3d_world(const vector3 *a, const vector3 *b, unsigned mode) { gr_line_3d_world(a, b, mode_of(mode)); }
void scene_effects_cb_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void scene_effects_cb_set_texture(int bm, int bm2) { gr_set_texture(bm, bm2); }
void scene_effects_cb_process_command(int types) { process_command(types); }
void scene_effects_cb_print(const char *text) { print_to_console(text, 0); }
#endif
void scene_effects_cb_printf_ss(const char *fmt, const char *a, const char *b)
{
    sprintf(string_buffer, fmt, a, b);
    print_to_console(string_buffer, 0);
}
void scene_effects_cb_printf_f(const char *fmt, float f)
{
    sprintf(string_buffer, fmt, f);
    print_to_console(string_buffer, 0);
}
int scene_effects_cb_touches(int n, const vector3 *pts, const plane *planes, int num) { return polygon_touches_planes(n, pts, planes, num, 0); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int scene_effects_cb_clip(int n, const vector3 *pts, vector3 *out, const plane *planes, int num) { return polygon_clip_to_planes(n, pts, out, planes, num); }
#endif
void scene_effects_cb_poly_begin() { gr_poly_begin(0, 0, 0, 0, 0); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_poly_vertex(gr_vertex *v) { gr_poly_vertex(v); }
#endif
void scene_effects_cb_poly_texture(unsigned mode, int bm, ubyte rgb, ubyte a) { gr_poly_set_texture(mode_of(mode), bm, rgb, rgb, rgb, a, 0); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_poly_uv(float u, float v)
{
#ifdef SCENE_EFFECTS_FAULT_UV           // planted fault (acceptance): the blob shadows' texture is shifted; GrTrace sees it
    u += 0.001f;
#endif
    gr_poly_uv(u, v);
}
void scene_effects_cb_poly_alpha(ubyte a) { gr_poly_alpha(a); }
#endif
void scene_effects_cb_poly_end() { gr_poly_end(); }
void scene_effects_cb_rotate_vertex(gr_vertex *v, const vector3 *p) { gr_rotate_vertex(v, p); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_offset_depth(gr_vertex *v, float d) { gr_offset_point_depth(v, d); }
void scene_effects_cb_rotate_vertices(gr_vertex *v, const vector3 *p, int n) { gr_rotate_vertices(v, p, n); }
#endif
void scene_effects_cb_poly(int n, gr_vertex **verts, unsigned mode) { gr_poly(n, verts, mode_of(mode), 0, 0); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_poly_flush() { gr_poly_buffer_flush(); }
#endif
void scene_effects_cb_bitmap_3d(vector3 *pos, float angle, float size, unsigned mode) { gr_bitmap_3d(pos, angle, size, mode_of(mode)); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
door_info *scene_effects_cb_door_from_lobj(lobj *l) { return door_from_lobj(l); }
#endif
bool scene_effects_cb_two_stage_open(lobj *l)
{
    bool open, locked;
    savegame_state.two_stage_get(&open, &locked, l);
    return open;
}
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int scene_effects_cb_timer_elapsed(GameTimer *t) { return t->GetElapsedTime(); }
void scene_effects_cb_timer_set(GameTimer *t, int ms) { t->SetTimeout(ms); }
void scene_effects_cb_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
void scene_effects_cb_quat_to_matrix(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
void scene_effects_cb_matrix_from_angles(matrix *m, float p, float b, float h) { m->set_from_angles(p, b, h); }
float scene_effects_cb_fog_far() { return fog_get_far_current(); }
int scene_effects_cb_lobj_count() { return lobj_get_count(); }
lobj *scene_effects_cb_lobj_from_index(int i) { return lobj_from_index(i); }
void scene_effects_cb_lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear) { lobj_raycast(i, ray, hit, clear); }
void scene_effects_cb_root_bone(Character *c, vector3 *pos, matrix *orient)
{ c->instance->get_bone_transform(pos, orient, c->instance->character->mesh->skin->root_bone); }
#endif
const vector3 *scene_effects_cb_char_pos(Character *c) { return &c->pos; }
int scene_effects_cb_char_species(Character *c) { return c->info->species; }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
bool scene_effects_cb_char_mode6(Character *c) { return c->ai.is_mode(6, -1); }
#endif
int scene_effects_cb_char_type(Character *c) { return c->type; }
const char *scene_effects_cb_char_mesh_name(Character *c) { return c->instance->character->name; }
bool scene_effects_cb_no_shadow(const char *mesh)
{
    int info = charinfo_find_by_name(mesh);
    return info >= 0 && (char_infos[info].flags & CIF_NO_SHADOW);
}
int scene_effects_cb_shadow_sizes()
{
    static int sized = -1;     // as the C++'s own (K272, opt-in)
    if (sized < 0)
        sized = exp_fix_opt_in("ShadowSizes");
    return sized;
}
int scene_effects_cb_stricmp(const char *a, const char *b) { return _stricmp(a, b); }
// The conditions of move_target_draw_decal, in its order.
bool scene_effects_cb_move_target(vector3 *out)
{
    return cur_character->ai.is_traveling_sub0() && cur_character->ai.goals[0].priority == 999999
           && cur_character->ai.path_get_destination(out);
}
int scene_effects_cb_tf_open(TextFile *tf) { return tf->Open("shadows.tbl", PATH_ANY); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_tf_expect(TextFile *tf, const char *s) { tf->Expect(s); }
bool scene_effects_cb_tf_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
#endif
void scene_effects_cb_tf_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float scene_effects_cb_tf_float(TextFile *tf)
{
    float f = tf->ParseFloat();
#ifdef SCENE_EFFECTS_FAULT_TABLE        // planted fault (acceptance): shadows.tbl's numbers; only the check mode sees it, and
    f *= 1.01f;                        // GrTrace with [Fixes] ShadowSizes=1
#endif
    return f;
}
void scene_effects_cb_tf_close(TextFile *tf) { tf->Close(); }
#endif
void scene_effects_cb_lights_select(const vector3 *pos, float radius) { lights_select_nearest(-1, pos, radius); }
void scene_effects_cb_lights_shade(gr_vertex *v, const vector3 *pos, const vector3 *normal, int colour)
{ lights_shade_vertices(&v->r, &v->g, &v->b, pos, normal, 1, 0, colour); }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_lights_pop() { lights_pop_selection(); }
unsigned scene_effects_cb_file_uint(File *f) { return f->read_uint(0, 0); }
#endif
void scene_effects_cb_file_read(File *f, void *buf, int len) { f->read(buf, len, 0, 0); }
void *scene_effects_cb_new_bytes(unsigned n) { return new ubyte[n]; }
ushort *scene_effects_cb_new_ushorts(unsigned n) { return new ushort[n]; }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int scene_effects_cb_bm_load(const char *name) { return bm_load(name, -1, -1); }
float scene_effects_cb_frand() { return frand(); }
float scene_effects_cb_frand_range(float lo, float hi) { return frand_range(lo, hi); }
void scene_effects_cb_random_unit_vector(vector3 *v) { v->random_unit_vector(); }
bool scene_effects_cb_cull_box(vector3 *mins, vector3 *maxs) { return gr_cull_bounding_box(mins, maxs); }
#endif
void scene_effects_cb_view(vector3 *pos, vector3 *fvec) { *pos = camera_view_pos; *fvec = camera_view_orient.fvec; }
#ifndef RUST_SCENE_EFFECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void scene_effects_cb_view_fov(float *h, float *v) { gr_get_view_fov(h, v); }
#endif
}

// ---- The module and its report ----------------------------------------------------------------------------------------------

static const char *const fn_names[F_COUNT] = {
    "frame_sleep_when_inactive", "pf_debug_search_step", "obstacles_debug_render", "cmd_obstacle_height_offset",
    "shadow_list_clear", "shadow_record_add", "shadows_render", "shadow_render_on_face", "shadow_project_face",
    "shadow_transform_to_lobj", "shadow_collect_for_lobj", "lobj_raycast_draw_lists", "vector2::nearly_equal",
    "vector2::to_vector3", "shadow_get_character_anchor", "shadows_parse_table", "shadow_draw_character",
    "shadows_draw_characters", "move_target_set_bitmap", "move_target_draw_decal", "place_ground_decal",
    "decal_build_clip_planes", "decal_record::set_frame", "decal_record::set_u_axis", "decal_record::set_v_axis",
    "decal_place", "decal_recycle", "decals_reset", "decals_draw_for_lobj", "decals_collect_for_lobj",
    "decals_recycle_unused", "s3d_geom_block::clear", "s3d_geom_block::read", "projector_collect_lobj_faces",
    "projector_record::clear_planes", "projector_record::set", "projector_record::add_plane",
    "projector_record::to_lobj_space", "projector_record::test_bounds", "lobj_project_records", "lobj_face_marks_init",
    "lobj_face_marks_clear", "lamp_glow_load", "lamp_glow_add", "lamp_glow_forget", "lamp_glow_set", "lamp_glow_draw",
    "lamp_glow_fade_out", "lamp_glow_fade_in", "snow_cell_alloc", "snow_cell_free", "snow_cell::reset", "snow_cell::fill",
    "snow_cell::fill_count", "snow_cell::update", "snow_start", "snow_stop", "snow_update", "snow_render", "cmd_snow",
    "cmd_snow_render"
};
static const unsigned char fn_checked[F_COUNT] = {
    0, 1, 0, 0,  1, 1, 0, 0, 1,  1, 1, 1, 1,  1, 1, 1, 1,  1, 1, 1, 1,  1, 1, 1, 1,  1, 1, 1, 0, 1,  1, 1, 0, 1,
    1, 1, 1,  1, 1, 1, 1,  1, 0, 1, 1, 1, 0,  1, 1, 1, 1, 1, 1,  1, 1, 0, 1, 1, 0, 0,  0
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "scene_effects", F_COUNT, fn_names, rs_scene_effects_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_SCENE_EFFECTS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_scene_effects_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust scene_effects: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_scene_effects_level_loaded() {}

// For the differential test (tools/rust-scene_effects-difftest.mjs).
void rust_scene_effects_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                        unsigned long long *diffs)
{
    *rust = rs_scene_effects_counters[f];
    *cpp = cpp_calls[f];
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
}
const char *rust_scene_effects_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : "?"; }
bool rust_scene_effects_function_checked(int f) { return fn_checked[f] != 0; }
// While > 0 every public name runs its C++ body alone (rg_nested).
void rust_scene_effects_test_depth(int d) { M.depth += d; }

// ---- The public names -------------------------------------------------------------------------------------------------------

#ifndef RUST_SCENE_EFFECTS_CHECK

#define SE_TRACE(F, RS, CPP) { RS; }
#define SE_TRACE_R(F, RS, CPP) { return RS; }
#define SE_CK(F, RANGES, RS, CPP) { RS; }
#define SE_CK_R(F, T, CK, RANGES, RS, CPP) { return RS; }

#else

static rg_snapshot snap;
#define SE_LOG(k) do { if (rg_end(&k)) rg_log_diff(&k, "compared calls):%s", k.why); } while (0)
#define SE_TRACE(F, RS, CPP) { RG_TRACE_ONLY(&M, F, CPP); }
#define SE_CK(F, RANGES, RS, CPP)                                                                                      \
    {                                                                                                                  \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        RANGES;                                                                                                        \
        rg_snap_save(&snap);                                                                                           \
        RS;                                                                                                            \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        CPP;                                                                                                           \
        rg_snap_compare(&snap, &k, true);                                                                              \
        SE_LOG(k);                                                                                                     \
    }
#define SE_CK_R(F, T, CK, RANGES, RS, CPP)                                                                             \
    {                                                                                                                  \
        RG_NESTED(&M, F, CPP);                                                                                         \
        rg_check k;                                                                                                    \
        rg_begin(&k, &M, F);                                                                                           \
        rg_snap_clear(&snap);                                                                                          \
        RANGES;                                                                                                        \
        rg_snap_save(&snap);                                                                                           \
        T r = RS;                                                                                                      \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
        T v = CPP;                                                                                                     \
        CK(&k, "result", r, v);                                                                                        \
        rg_snap_compare(&snap, &k, true);                                                                              \
        SE_LOG(k);                                                                                                     \
        return v;                                                                                                      \
    }

#define ADD(p, n) rg_snap_add(&snap, #p, (void *)(p), (n))
#define VAR(v) RG_SNAP_VAR(&snap, v)
static void snap_shadows()
{
    VAR(blob_shadows);
    VAR(num_blob_shadows);
}
static void snap_decals()
{
    VAR(decal_records);
    VAR(decal_nodes);
    VAR(decal_free);
    VAR(decal_active);
    VAR(decal_age);
}
static void snap_list(projector_record **list, int *count, int most)
{
    int room = (unsigned)*count < 0x40 ? 0x40 - *count : 0;
    ADD(list + *count, (size_t)(most < room ? most : room) * sizeof *list);
    ADD(count, sizeof *count);
}
static void snap_record(projector_record *rec)
{
    rg_snap_add(&snap, "record", rec, rec->shadow ? sizeof(shadow_record) : sizeof(projector_record));
}
static void snap_ray(lobj_ray *ray, lobj_hit *hit, int *index, bool *stage)
{
    ADD(ray, sizeof *ray);
    ADD(hit, sizeof *hit);
    ADD(index, sizeof *index);
    ADD(stage, 1);
    VAR(lobj_last_hit_index);
}
static void snap_glow(int i) { ADD(lamp_glows + i, sizeof(lamp_glow)); }
static void snap_flakes(snow_cell *c)
{
    ADD(c->flakes, SNOW_FLAKES * sizeof(snow_flake));
    rg_snap_rand(&snap);
}
static void snap_snow()
{
    VAR(snow_cell_records);
    VAR(snow_cells);
    VAR(snow_cell_pool);
    VAR(snow_cell_used);
    VAR(snow_grid_x);
    VAR(snow_grid_z);
    VAR(snow_base_y);
    VAR(snow_camera_y);
    VAR(snow_reset_cells);
    VAR(snow_scroll_row);
    VAR(snow_scroll_accum);
    rg_snap_rand(&snap);
}
#endif

#define REF_PROJ RG_CPP_REF(projector_record_se_cpp, this)
#define REF_DECAL RG_CPP_REF(decal_record_se_cpp, this)
#define REF_GEOM RG_CPP_REF(s3d_geom_block_se_cpp, this)
#define REF_CELL RG_CPP_REF(snow_cell_se_cpp, this)

// game/unnamed_shadows_0x4a37d0.cpp
void frame_sleep_when_inactive(int active, int a)
SE_TRACE(F_FRAME_SLEEP, rs_scene_effects_frame_sleep_when_inactive(active), cpp_frame_sleep_when_inactive(active, a))
void pf_debug_search_step(float sx, float sy, float gx, float gy, pf_vis_node *to, pf_vis_node *from, int unused, float range)
SE_CK(F_PF_DEBUG_STEP, , rs_scene_effects_pf_debug_search_step(), cpp_pf_debug_search_step(sx, sy, gx, gy, to, from, unused, range))
void obstacles_debug_render() SE_TRACE(F_OBSTACLES_DEBUG, rs_scene_effects_obstacles_debug_render(), cpp_obstacles_debug_render())
void cmd_obstacle_height_offset() SE_TRACE(F_CMD_OBSTACLE, rs_scene_effects_cmd_obstacle_height_offset(), cpp_cmd_obstacle_height_offset())
void shadow_list_clear() SE_CK(F_SHADOW_LIST_CLEAR, snap_shadows(), rs_scene_effects_shadow_list_clear(), cpp_shadow_list_clear())
void shadow_record_add(const vector3 *pos, const matrix *orient, float fov, float near_dist, float far_dist, int bitmap,
                       const shadow_frame *frame, bool full_alpha)
SE_CK(F_SHADOW_RECORD_ADD, snap_shadows(),
      rs_scene_effects_shadow_record_add(pos, orient, fov, near_dist, far_dist, bitmap, frame, full_alpha),
      cpp_shadow_record_add(pos, orient, fov, near_dist, far_dist, bitmap, frame, full_alpha))
void shadows_render() SE_TRACE(F_SHADOWS_RENDER, rs_scene_effects_shadows_render(), cpp_shadows_render())
void shadow_render_on_face(blob_shadow *s, lobj *l, s3d_face *face)
SE_TRACE(F_SHADOW_RENDER_ON_FACE, rs_scene_effects_shadow_render_on_face(s, l, face), cpp_shadow_render_on_face(s, l, face))
gr_vertex *shadow_project_face(lobj *l, s3d_face *face, blob_shadow *s, const vector3 *points, int *count)
#ifndef RUST_SCENE_EFFECTS_CHECK
{ return rs_scene_effects_shadow_project_face(l, face, s, points, count); }
#else
{
    // Both sides have their own vertex buffer (the C++'s a function-local static, known from its first result). The
    // Rust's starts as a copy of the C++'s, so fields neither writes (colours, screen positions: stale from the last
    // face) compare equal, and every byte of the 32 vertices is compared after the call.
    static gr_vertex *cpp_verts;
    RG_NESTED(&M, F_SHADOW_PROJECT_FACE, cpp_shadow_project_face(l, face, s, points, count));
    rg_check k;
    rg_begin(&k, &M, F_SHADOW_PROJECT_FACE);
    const size_t size = sizeof(gr_vertex) * 32;
    if (cpp_verts)
        memcpy((void *)rs_scene_effects_shadow_verts, (void *)cpp_verts, size);
    else
        memset((void *)rs_scene_effects_shadow_verts, 0, size);
    int rn = *count;
    gr_vertex *r = rs_scene_effects_shadow_project_face(l, face, s, points, &rn);
    M.cpp[F_SHADOW_PROJECT_FACE]++;
    gr_vertex *v = cpp_shadow_project_face(l, face, s, points, count);
    if (v)
        cpp_verts = v;
    rg_ck_i(&k, "count", rn, *count);
    rg_ck_i(&k, "drawn", r != NULL, v != NULL);
    if (cpp_verts)
        rg_ck_floats(&k, "verts", (const float *)rs_scene_effects_shadow_verts, (const float *)cpp_verts, (int)(size / 4));
    SE_LOG(k);
    return v;
}
#endif
void shadow_transform_to_lobj(blob_shadow *s, lobj *l)
SE_CK(F_SHADOW_TRANSFORM, ADD(s, sizeof *s), rs_scene_effects_shadow_transform_to_lobj(s, l), cpp_shadow_transform_to_lobj(s, l))
int shadow_collect_for_lobj(lobj *l, shadow_record **list, int *count)
SE_CK_R(F_SHADOW_COLLECT, int, rg_ck_i, VAR(blob_shadows); snap_list((projector_record **)list, count, MAX_BLOB_SHADOWS),
        rs_scene_effects_shadow_collect_for_lobj(l, list, count), cpp_shadow_collect_for_lobj(l, list, count))
int lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach_only)
SE_CK_R(F_RAYCAST_LISTS, int, rg_ck_i, snap_ray(ray, hit, index, blocked),
        rs_scene_effects_lobj_raycast_draw_lists(ray, hit, index, blocked, attach_only),
        cpp_lobj_raycast_draw_lists(ray, hit, index, blocked, attach_only))
bool vector2::nearly_equal(const vector2 *a, const vector2 *b)
SE_CK_R(F_V2_NEARLY_EQUAL, bool, rg_ck_i, , rs_scene_effects_v2_nearly_equal(a, b),
        vector2_se_cpp::cpp_nearly_equal(static_cast<const vector2_se_cpp *>(a), static_cast<const vector2_se_cpp *>(b)))
static inline vector3 rs_to_vector3(const vector2 *v)
{
    vector3 r;
    rs_scene_effects_v2_to_vector3(v, &r);
    return r;
}
static inline void ck_v3(rg_check *k, const char *what, const vector3 &r, const vector3 &v) { rg_ck_floats(k, what, &r.x, &v.x, 3); }
vector3 vector2::to_vector3() const
SE_CK_R(F_V2_TO_VECTOR3, vector3, ck_v3, , rs_to_vector3(this), static_cast<const vector2_se_cpp *>(this)->cpp_to_vector3())

// game/unnamed_shadow_table_0x487440.cpp
void shadow_get_character_anchor(Character *c, vector3 *pos, matrix *orient)
SE_CK(F_SHADOW_ANCHOR, ADD(pos, sizeof *pos); ADD(orient, sizeof *orient), rs_scene_effects_shadow_get_character_anchor(c, pos, orient),
      cpp_shadow_get_character_anchor(c, pos, orient))
void shadows_parse_table()
#ifndef RUST_SCENE_EFFECTS_CHECK
{
    TextFile tf;
    rs_scene_effects_shadows_parse_table(&tf);
}
#else
{
    // The C++ first (the real parse), then the Rust on a second TextFile over the restored table.
    RG_NESTED(&M, F_SHADOWS_PARSE, cpp_shadows_parse_table());
    rg_check k;
    rg_begin(&k, &M, F_SHADOWS_PARSE);
    rg_snap_clear(&snap);
    VAR(shadow_entries);
    VAR(shadows_num_entries);
    rg_snap_save(&snap);
    M.cpp[F_SHADOWS_PARSE]++;
    cpp_shadows_parse_table();
    rg_snap_mid(&snap);
    {
        TextFile tf;
        rs_scene_effects_shadows_parse_table(&tf);
    }
    rg_snap_compare(&snap, &k, false);
    rg_snap_copy_in(&snap, snap.first);   // the C++'s table stays
    SE_LOG(k);
}
#endif
void shadow_draw_character(Character *c, float radius, const vector3 *offset)
SE_CK(F_SHADOW_DRAW_CHARACTER, snap_shadows(), rs_scene_effects_shadow_draw_character(c), cpp_shadow_draw_character(c, radius, offset))
void shadows_draw_characters(const vector3 *eye_pos, const matrix *eye_orient, int count, levelrender_entry **list)
SE_CK(F_SHADOWS_DRAW_CHARACTERS, snap_shadows(), rs_scene_effects_shadows_draw_characters(count, list),
      cpp_shadows_draw_characters(eye_pos, eye_orient, count, list))
void move_target_set_bitmap(int bm)
SE_CK(F_MOVE_TARGET_SET, VAR(move_target_bm), rs_scene_effects_move_target_set_bitmap(bm), cpp_move_target_set_bitmap(bm))
void move_target_draw_decal()
SE_CK(F_MOVE_TARGET_DRAW, snap_decals(), rs_scene_effects_move_target_draw_decal(), cpp_move_target_draw_decal())
void place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h)
SE_CK(F_PLACE_GROUND_DECAL, snap_decals(), rs_scene_effects_place_ground_decal(bm, pos, yaw, w, h), cpp_place_ground_decal(bm, pos, yaw, w, h))

// game/unnamed_decals_0x4bbe80.cpp
void decal_build_clip_planes(decal_record *d, const vector3 *pos, const vector3 *u, const vector3 *v)
SE_CK(F_DECAL_BUILD, ADD(d, sizeof *d), rs_scene_effects_decal_build_clip_planes(d, pos, u, v), cpp_decal_build_clip_planes(d, pos, u, v))
void decal_record::set_frame(const plane &p)
SE_CK(F_DECAL_SET_FRAME, ADD(this, sizeof *this), rs_scene_effects_decal_set_frame(this, &p), REF_DECAL->cpp_set_frame(p))
void decal_record::set_u_axis(float scale)
SE_CK(F_DECAL_SET_U, ADD(this, sizeof *this), rs_scene_effects_decal_set_u_axis(this, scale), REF_DECAL->cpp_set_u_axis(scale))
void decal_record::set_v_axis(float scale)
SE_CK(F_DECAL_SET_V, ADD(this, sizeof *this), rs_scene_effects_decal_set_v_axis(this, scale), REF_DECAL->cpp_set_v_axis(scale))
int decal_place(int bitmap, const vector3 *pos, const vector3 *u, const vector3 *v, int ms, bool lit, int colour, float depth)
#ifndef RUST_SCENE_EFFECTS_CHECK
{ return rs_scene_effects_decal_place(bitmap, pos, u, v, ms, lit, colour, depth); }
#else
// (written out: the parameter v)
{
    RG_NESTED(&M, F_DECAL_PLACE, cpp_decal_place(bitmap, pos, u, v, ms, lit, colour, depth));
    rg_check k;
    rg_begin(&k, &M, F_DECAL_PLACE);
    rg_snap_clear(&snap);
    snap_decals();
    rg_snap_save(&snap);
    int ri = rs_scene_effects_decal_place(bitmap, pos, u, v, ms, lit, colour, depth);
    rg_snap_mid(&snap);
    M.cpp[F_DECAL_PLACE]++;
    int ci = cpp_decal_place(bitmap, pos, u, v, ms, lit, colour, depth);
    rg_ck_i(&k, "result", ri, ci);
    rg_snap_compare(&snap, &k, true);
    SE_LOG(k);
    return ci;
}
#endif
void decal_recycle(decal_record *d, decal_node *n)
SE_CK(F_DECAL_RECYCLE, snap_decals(), rs_scene_effects_decal_recycle(d, n), cpp_decal_recycle(d, n))
void decals_reset() SE_CK(F_DECALS_RESET, snap_decals(), rs_scene_effects_decals_reset(), cpp_decals_reset())
void decals_draw_for_lobj(int lobj_index, const vector3 *verts)
SE_TRACE(F_DECALS_DRAW, rs_scene_effects_decals_draw_for_lobj(lobj_index, verts), cpp_decals_draw_for_lobj(lobj_index, verts))
int decals_collect_for_lobj(lobj *lo, projector_record **out, int *count)
SE_CK_R(F_DECALS_COLLECT, int, rg_ck_i, VAR(decal_records); snap_list(out, count, MAX_DECALS),
        rs_scene_effects_decals_collect_for_lobj(lo, out, count), cpp_decals_collect_for_lobj(lo, out, count))
void decals_recycle_unused()
SE_CK(F_DECALS_RECYCLE_UNUSED, snap_decals(), rs_scene_effects_decals_recycle_unused(), cpp_decals_recycle_unused())
void s3d_geom_block::clear()
SE_CK(F_GEOM_CLEAR, ADD(this, sizeof *this), rs_scene_effects_geom_block_clear(this), REF_GEOM->cpp_clear())
void s3d_geom_block::read(File *f) SE_TRACE(F_GEOM_READ, rs_scene_effects_geom_block_read(this, f), REF_GEOM->read(f))

// game/unnamed_projectors_0x4c0250.cpp
void projector_collect_lobj_faces(s3d_geom_block *bsp, geom_bsp_node *node, int lobj_index, projector_record *rec)
SE_CK(F_PROJ_COLLECT, snap_record(rec); VAR(lobj_face_marks), rs_scene_effects_projector_collect_lobj_faces(bsp, node, lobj_index, rec),
      cpp_projector_collect_lobj_faces(bsp, node, lobj_index, rec))
void projector_record::clear_planes()
SE_CK(F_PROJ_CLEAR, ADD(this, sizeof *this), rs_scene_effects_projector_clear_planes(this), REF_PROJ->cpp_clear_planes())
void projector_record::set(const vector3 *pos, float radius, const plane &p)
SE_CK(F_PROJ_SET, ADD(this, sizeof *this), rs_scene_effects_projector_set(this, pos, radius, &p), REF_PROJ->cpp_set(pos, radius, p))
void projector_record::add_plane(const plane &p)
SE_CK(F_PROJ_ADD_PLANE, ADD(this, sizeof *this), rs_scene_effects_projector_add_plane(this, &p), REF_PROJ->cpp_add_plane(p))
void projector_record::to_lobj_space(lobj *lo)
SE_CK(F_PROJ_TO_LOBJ, ADD(this, sizeof *this), rs_scene_effects_projector_to_lobj_space(this, lo), REF_PROJ->cpp_to_lobj_space(lo))
void projector_record::test_bounds(lobj *lo)
SE_CK(F_PROJ_TEST_BOUNDS, ADD(this, sizeof *this), rs_scene_effects_projector_test_bounds(this, lo), REF_PROJ->cpp_test_bounds(lo))
void lobj_project_records(int lobj_index, projector_record **recs, unsigned int count)
SE_CK(F_LOBJ_PROJECT, VAR(blob_shadows); VAR(decal_records); VAR(lobj_face_marks),
      rs_scene_effects_lobj_project_records(lobj_index, recs, count), cpp_lobj_project_records(lobj_index, recs, count))
void lobj_face_marks_init()
SE_CK(F_MARKS_INIT, VAR(lobj_face_mark_offsets), rs_scene_effects_lobj_face_marks_init(), cpp_lobj_face_marks_init())
void lobj_face_marks_clear()
SE_CK(F_MARKS_CLEAR, VAR(lobj_face_marks), rs_scene_effects_lobj_face_marks_clear(), cpp_lobj_face_marks_clear())

// game/unnamed_lamp_glow_0x4c0a40.cpp
void lamp_glow_load() SE_TRACE(F_GLOW_LOAD, rs_scene_effects_lamp_glow_load(), cpp_lamp_glow_load())
int lamp_glow_add(const vector3 *pos, float radius)
SE_CK_R(F_GLOW_ADD, int, rg_ck_i, snap_glow(lamp_glow_count); VAR(lamp_glow_count), rs_scene_effects_lamp_glow_add(pos, radius),
        cpp_lamp_glow_add(pos, radius))
void lamp_glow_forget() SE_CK(F_GLOW_FORGET, VAR(lamp_glow_count), rs_scene_effects_lamp_glow_forget(), cpp_lamp_glow_forget())
void lamp_glow_set(int index, const vector3 *pos, float radius)
SE_CK(F_GLOW_SET, snap_glow(index), rs_scene_effects_lamp_glow_set(index, pos, radius), cpp_lamp_glow_set(index, pos, radius))
void lamp_glow_draw(int index) SE_TRACE(F_GLOW_DRAW, rs_scene_effects_lamp_glow_draw(index), cpp_lamp_glow_draw(index))
void lamp_glow_fade_out(int index, float frametime)
SE_CK(F_GLOW_FADE_OUT, snap_glow(index), rs_scene_effects_lamp_glow_fade_out(index, frametime), cpp_lamp_glow_fade_out(index, frametime))
void lamp_glow_fade_in(int index, float frametime)
SE_CK(F_GLOW_FADE_IN, snap_glow(index), rs_scene_effects_lamp_glow_fade_in(index, frametime), cpp_lamp_glow_fade_in(index, frametime))

// game/unnamed_snow_0x4946a0.cpp
snow_flake *snow_cell_alloc()
SE_CK_R(F_SNOW_ALLOC, snow_flake *, rg_ck_p, VAR(snow_cell_used), rs_scene_effects_snow_cell_alloc(), cpp_snow_cell_alloc())
void snow_cell_free(snow_flake *block)
SE_CK(F_SNOW_FREE, VAR(snow_cell_used), rs_scene_effects_snow_cell_free(block), cpp_snow_cell_free(block))
void snow_cell::reset() SE_CK(F_SNOW_RESET, ADD(this, sizeof *this), rs_scene_effects_snow_cell_reset(this), REF_CELL->cpp_reset())
void snow_cell::fill() SE_CK(F_SNOW_FILL, snap_flakes(this), rs_scene_effects_snow_cell_fill(this), REF_CELL->cpp_fill())
void snow_cell::fill_count(int n)
SE_CK(F_SNOW_FILL_COUNT, snap_flakes(this), rs_scene_effects_snow_cell_fill_count(this, n), REF_CELL->cpp_fill_count(n))
bool snow_cell::update()
SE_CK_R(F_SNOW_CELL_UPDATE, bool, rg_ck_i, ADD(this, sizeof *this); VAR(snow_cell_used), rs_scene_effects_snow_cell_update(this),
        REF_CELL->cpp_update())
void snow_start() SE_TRACE(F_SNOW_START, rs_scene_effects_snow_start(), cpp_snow_start())
void snow_stop() SE_CK(F_SNOW_STOP, VAR(snow_active), rs_scene_effects_snow_stop(), cpp_snow_stop())
void snow_update(float frametime)
SE_CK(F_SNOW_UPDATE, if (snow_active && Snow_enabled) snap_snow(), rs_scene_effects_snow_update(frametime), cpp_snow_update(frametime))
void snow_render() SE_TRACE(F_SNOW_RENDER, rs_scene_effects_snow_render(), cpp_snow_render())
void cmd_snow() SE_TRACE(F_CMD_SNOW, rs_scene_effects_cmd_snow(), cpp_cmd_snow())
void cmd_snow_render() SE_TRACE(F_CMD_SNOW_RENDER, rs_scene_effects_cmd_snow_render(), cpp_cmd_snow_render())

#endif // RUST_SCENE_EFFECTS_RETIRED
#endif // RUST_SCENE_EFFECTS
