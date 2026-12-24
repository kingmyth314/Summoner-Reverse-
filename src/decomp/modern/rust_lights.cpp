// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module lights (the lights:
// vsdk/unnamed_lights_0x51e070.cpp, vsdk/unnamed_attached_lights_0x51fb10.cpp, vsdk/unnamed_ca_render_0x520420.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LIGHTS. Not original code. Notes: src/rust/notes/lights.md.
//
// With RUST_LIGHTS the units' 33 ported functions keep their C++ bodies (engine/rust/lights_rust.h). This file defines the
// public names and the shims the Rust calls.
//
// --rust: each public name forwards to the Rust export rs_lights_<name> (src/rust/pathfinding/src/lights.rs). The hot ones
// (lights_shade_vertices, lights_shade_point) are tail calls: one jump more than plain for a C++ caller.
//
// --rust-check: an outermost compared call saves what it can write, runs the Rust, writes the saved state back, runs the
// C++ (the game goes on with the C++ state and result) and compares. 32 functions are compared;
// character_instance::render is trace-only (it draws, and sets the current instance).
// Sampling: each function compares its first 2,000 outermost calls, then one in N, N per function in LIGHTS_FUNCTIONS
// (lights_shade_point 1,021, lights_shade_vertices 127; primes, so that a mesh's period does not hide a vertex).
// [Debug] RustLightsCheckEvery=N sets one N for every function (1: every call). The calls between run the C++ alone behind
// one decrement, before the depth guard's atomics.
// What a nested call can write outside the snapshot: compute_bone_matrix fills the owner's bone cache (a memo of the same
// values), light_sample_projected_bitmap locks a bitmap that has no pixels yet (the second side finds them).
#if defined(RUST_LIGHTS) && !defined(RUST_LIGHTS_RETIRED)

#include <string.h>
#include <stdio.h>
#include "engine/rust/lights_rust.h"
#include "experimental/experimental.h"

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

extern "C" {
#ifndef RUST_LIGHTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void lights_cb_quat_to_matrix_b(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
int lights_cb_bm_get_data(int bm, ubyte **data, ubyte **palette) { return bm_get_data(bm, (void **)data, (void **)palette); }
int lights_cb_bm_lock(int bm, ubyte **data, ubyte **palette) { return bm_lock(bm, data, palette); }
void lights_cb_bm_unlock(int bm) { bm_unlock(bm); }
#endif
void lights_cb_bm_size(int bm, int *w, int *h)
{
    int num_pixels, num_levels;
    bm_get_mipmap_info(bm, w, h, &num_pixels, &num_levels);
}
#ifndef RUST_LIGHTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
short lights_cb_channel_eval(vfx_channel *c, int frame) { return c->eval(frame); }
void lights_cb_header_relocate(vfx_light_track *t, char *header_base, char *base) { t->header.relocate(header_base, base); }
void lights_cb_vec_channel_relocate(vfx_vec_channel *c, char *base) { c->relocate(base); }
int lights_cb_bits_get(BitArray *bits, int bit) { return bits->get(bit); }
#endif
void lights_cb_bone_matrix(character_instance *owner, int bone, matrix43 *out) { *out = owner->compute_bone_matrix(bone); }
#ifndef RUST_LIGHTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void lights_cb_setup_matrices_b(character_instance *ci) { ci->setup_matrices_b(); }
void lights_cb_render_set_instance(ca_character *character, character_instance *ci) { ca_render_set_instance(character, ci); }
void lights_cb_render_set_mesh(void *mesh) { ca_render_set_mesh(mesh); }
void lights_cb_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light) { ca_render_mesh(pos, orient, light); }
#endif
}

// tools/rust-lights-difftest.mjs compiles the shims above with LIGHTS_DIFFTEST and defines the public names itself.
#ifndef LIGHTS_DIFFTEST

// The snapshot holds the whole table (64,000 bytes) for the functions that change its lists.
#define RG_SNAP_BYTES 98304
#include "engine/rust/rust_glue.h"

// ---- The module ---------------------------------------------------------------------------------------------------------

#define LIGHTS_NAME(id, name, checked, every) name,
static const char *const fn_names[LIGHTS_F_COUNT] = { LIGHTS_FUNCTIONS(LIGHTS_NAME) };
#undef LIGHTS_NAME
#define LIGHTS_CHECKED(id, name, checked, every) checked,
static const unsigned char fn_checked[LIGHTS_F_COUNT] = { LIGHTS_FUNCTIONS(LIGHTS_CHECKED) };
#undef LIGHTS_CHECKED

RG_COUNTERS(LIGHTS_F_COUNT);
RG_MODULE(M, "lights", LIGHTS_F_COUNT, fn_names, rs_lights_counters, fn_checked);

#ifdef RUST_LIGHTS_CHECK
static const bool check_build = true;
#define LIGHTS_FIRST 2000
#define LIGHTS_EVERY(id, name, checked, every) every,
static unsigned every_n[LIGHTS_F_COUNT] = { LIGHTS_FUNCTIONS(LIGHTS_EVERY) };
#undef LIGHTS_EVERY
#define LIGHTS_ONE(id, name, checked, every) 1,
static unsigned left[LIGHTS_F_COUNT] = { LIGHTS_FUNCTIONS(LIGHTS_ONE) };   // calls until the next comparison
#undef LIGHTS_ONE
static unsigned compared[LIGHTS_F_COUNT];                                  // up to LIGHTS_FIRST
#else
static const bool check_build = false;
#endif

static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[120];
    snprintf(extra, sizeof extra, "; events (Rust): light table full %llu", rs_lights_counters[LIGHTS_E_TABLE_FULL]);
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_lights_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
#ifdef RUST_LIGHTS_CHECK
    {
        int n = exp_ini_int("Debug", "RustLightsCheckEvery", 0);
        if (n > 0)
            for (int f = 0; f < LIGHTS_F_COUNT; f++)
                every_n[f] = n;
        exp_log("rust lights: check mode (--rust-check): the first %d outermost calls of each of the 32 compared functions, "
                "then one in N (lights_shade_point %u, lights_shade_vertices %u), run the Rust and the C++; the C++ result "
                "is used; character_instance::render runs the C++ alone",
                LIGHTS_FIRST, every_n[LIGHTS_F_SHADE_POINT], every_n[LIGHTS_F_SHADE_VERTICES]);
    }
#else
        exp_log("rust lights: --rust: the %d ported functions of the lights run in Rust", LIGHTS_F_COUNT);
#endif
        break;
    case 2:
        report("5 s");
        break;
    }
}
void rust_lights_level_loaded() {}

// Planted faults for the acceptance runs (link-build --define NAME, with --rust or --rust-check; never in a build that is
// kept): LIGHTS_PLANT_SHADE flips a bit of every shaded vertex's blue; LIGHTS_PLANT_INSTANCE moves the first selected
// light by half a unit in the instance's frame (characters and effect meshes only).
#ifdef LIGHTS_PLANT_SHADE
static void plant_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                                 bool dynamic_only, int colour)
{
    rs_lights_shade_vertices(r, g, b, pos, normal, dynamic, dynamic_only, colour);
    *b ^= 1;
}
#define rs_lights_shade_vertices plant_shade_vertices
#endif
#ifdef LIGHTS_PLANT_INSTANCE
static void plant_transform_selection()
{
    rs_lights_transform_selection();
    int d = lights_selection_depth - 1;
    if (gr_instance_depth && lights_selection_counts[d] > 0)
        lights_selection[d][0]->inst_pos.x += 0.5f;
}
#define rs_lights_transform_selection plant_transform_selection
#endif

#ifndef RUST_LIGHTS_CHECK

// ---- --rust: the Rust alone ---------------------------------------------------------------------------------------------

void light_reset_all() { rs_lights_reset_all(); }
void light_set_all_enabled(bool on) { rs_lights_set_all_enabled(on); }
void light_transform_to_instance(light *l) { rs_lights_transform_to_instance(l); }
void light_set_ambient(float r, float g, float b) { rs_lights_set_ambient(r, g, b); }
int light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b, bool dynamic)
{
    return rs_lights_create_point(pos, inner, outer, intensity, r, g, b, dynamic);
}
light *light_get(int index) { return rs_lights_get(index); }
int light_alloc() { return rs_lights_alloc(); }
int light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                      float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient)
{
    return rs_lights_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, dynamic, bm, orient);
}
void light_delete(int index) { rs_lights_delete(index); }
void light_set_spot_angles(int index, float a, float b) { rs_lights_set_spot_angles(index, a, b); }
void lights_collect_enabled() { rs_lights_collect_enabled(); }
int lights_select_nearest(int a, const vector3 *pos, float radius) { return rs_lights_select_nearest(a, pos, radius); }
int light_compare_brightness(const void *a, const void *b) { return rs_lights_compare_brightness(a, b); }
void lights_pop_selection() { rs_lights_pop_selection(); }
void lights_transform_selection() { rs_lights_transform_selection(); }
void lights_shade_point(light *l, vector3 *color, const vector3 *pos, const vector3 *normal, bool world)
{
    rs_lights_shade_point(l, color, pos, normal, world);
}
vector3 light_sample_projected_bitmap(float u, float v, int bm)
{
    vector3 c;
    rs_lights_sample_projected_bitmap(u, v, bm, &c);
    return c;
}
void lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                           bool dynamic_only, int colour)
{
    rs_lights_shade_vertices(r, g, b, pos, normal, dynamic, dynamic_only, colour);
}
void lights_set_max_per_object(int n) { rs_lights_set_max_per_object(n); }
void lights_set_detail_flag(bool on) { rs_lights_set_detail_flag(on); }
void lights_set_dynamic_enabled(bool on) { rs_lights_set_dynamic_enabled(on); }
void gr_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *normal) { rs_lights_env_map_uv(u, v, pos, normal); }
void vfx_light_track::relocate(char *header_base, char *base) { rs_lights_track_relocate(this, header_base, base); }
void vfx_light_desc::create_light(vfx_light_track *track, bool no_light) { rs_lights_create_light(this, track, no_light); }
void vfx_light_desc::free_light() { rs_lights_free_light(this); }
void vfx_light_desc::update_light(void *track, float t, const vector3 *offset, const matrix *orient)
{
    rs_lights_update_light(this, track, t, offset, orient);
}
void vfx_light_desc::sample(void *track, float t) { rs_lights_sample(this, track, t); }
void attached_lights_init_slots() { rs_lights_init_slots(); }
void attached_lights_clear_slots() { rs_lights_clear_slots(); }
int attached_light_create(const vector3 *pos, float intensity, float range_near, float range_far, float r, float g, float b)
{
    return rs_lights_attached_create(pos, intensity, range_near, range_far, r, g, b);
}
void attached_light_free(int index) { rs_lights_attached_free(index); }
void attached_light::reset() { rs_lights_attached_reset(this); }
void character_instance::render(vector3 *pos, matrix *orient, gr_light_desc *light) { rs_lights_ci_render(this, pos, orient, light); }

#else // RUST_LIGHTS_CHECK

// ---- --rust-check: both sides, compared -------------------------------------------------------------------------------

static rg_snapshot snap;

// The due call of a function: true when it runs the C++ alone (nested in a comparison of this module). Sets the count to
// the next due call.
static bool lights_nested(int f)
{
    if (rg_nested(&M, f)) {
        left[f] = 1;        // the next outermost call compares instead
        return true;
    }
    left[f] = compared[f] < LIGHTS_FIRST ? (compared[f]++, 1) : every_n[f];
    return false;
}
// Runs `expr` (the C++ body) alone and returns, unless this call is to be compared.
#define LIGHTS_ONLY(F, expr)                                                                                             \
    do {                                                                                                                 \
        if (__builtin_expect(--left[LIGHTS_F_##F] != 0, 1)) {                                                            \
            M.cpp[LIGHTS_F_##F]++;                                                                                       \
            return expr;                                                                                                 \
        }                                                                                                                \
        if (lights_nested(LIGHTS_F_##F))                                                                                 \
            return expr;                                                                                                 \
    } while (0)

// One comparison, Rust first, over the ranges `add_ranges` puts in `snap`.
template <class FA, class FR, class FC>
static void lights_compare(int f, FA add_ranges, FR rs_side, FC cpp_side, void (*results)(rg_check *, const void *), const void *res)
{
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    add_ranges();
    rg_snap_save(&snap);
    rs_side();
    rg_snap_mid(&snap);
    M.cpp[f]++;
    cpp_side();
    if (results)
        results(&k, res);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#define LIGHTS_VOID(F, ranges, rs_call, cpp_call)                                                                        \
    lights_compare(LIGHTS_F_##F, [&]() ranges, [&]() { rs_call; }, [&]() { cpp_call; }, NULL, NULL)
struct lights_ints {
    long long rs, cpp;
};
static void ck_ints(rg_check *k, const void *p)
{
    const lights_ints *v = (const lights_ints *)p;
    rg_ck_i(k, "result", v->rs, v->cpp);
}
#define LIGHTS_INT(F, ranges, rs_call, cpp_call)                                                                         \
    lights_ints v;                                                                                                       \
    lights_compare(LIGHTS_F_##F, [&]() ranges, [&]() { v.rs = (long long)(rs_call); },                                   \
                   [&]() { v.cpp = (long long)(cpp_call); }, ck_ints, &v)

// What the functions of the table write: the records, the list head, the counts and the first two selection levels (no
// caller nests lights_select_nearest: it rebuilds level 0 and pushes level 1).
static void add_table()
{
    rg_snap_add(&snap, "lights", lights, sizeof lights);
    RG_SNAP_VAR(&snap, light_list_head);
    RG_SNAP_VAR(&snap, light_count);
    RG_SNAP_VAR(&snap, light_change_count);
}
static void add_selections()
{
    RG_SNAP_VAR(&snap, lights_selection_depth);
    RG_SNAP_VAR(&snap, lights_selection_counts);
    rg_snap_add(&snap, "lights_selection", lights_selection, 2 * sizeof lights_selection[0]);
}

void light_reset_all()
{
    LIGHTS_ONLY(RESET_ALL, cpp_light_reset_all());
    LIGHTS_VOID(RESET_ALL, { add_table(); add_selections(); }, rs_lights_reset_all(), cpp_light_reset_all());
}
void light_set_all_enabled(bool on)
{
    LIGHTS_ONLY(SET_ALL_ENABLED, cpp_light_set_all_enabled(on));
    LIGHTS_VOID(SET_ALL_ENABLED, { add_table(); }, rs_lights_set_all_enabled(on), cpp_light_set_all_enabled(on));
}
void light_transform_to_instance(light *l)
{
    LIGHTS_ONLY(TRANSFORM_TO_INSTANCE, cpp_light_transform_to_instance(l));
    LIGHTS_VOID(TRANSFORM_TO_INSTANCE, { rg_snap_add(&snap, "light", l, sizeof *l); }, rs_lights_transform_to_instance(l),
                cpp_light_transform_to_instance(l));
}
void light_set_ambient(float r, float g, float b)
{
    LIGHTS_ONLY(SET_AMBIENT, cpp_light_set_ambient(r, g, b));
    LIGHTS_VOID(SET_AMBIENT, {
        RG_SNAP_VAR(&snap, light_ambient_r); RG_SNAP_VAR(&snap, light_ambient_g); RG_SNAP_VAR(&snap, light_ambient_b);
        RG_SNAP_VAR(&snap, light_change_count);
    }, rs_lights_set_ambient(r, g, b), cpp_light_set_ambient(r, g, b));
}
// With the table full the two creators write the record before it, which the snapshot does not hold: the C++ alone.
int light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b, bool dynamic)
{
    LIGHTS_ONLY(CREATE_POINT, cpp_light_create_point(pos, inner, outer, intensity, r, g, b, dynamic));
    if (light_count >= MAX_LIGHTS)
        RG_TRACE_ONLY(&M, LIGHTS_F_CREATE_POINT, (rg_release(&M), cpp_light_create_point(pos, inner, outer, intensity, r, g, b, dynamic)));
    LIGHTS_INT(CREATE_POINT, { add_table(); }, rs_lights_create_point(pos, inner, outer, intensity, r, g, b, dynamic),
               cpp_light_create_point(pos, inner, outer, intensity, r, g, b, dynamic));
    return (int)v.cpp;
}
light *light_get(int index)
{
    LIGHTS_ONLY(GET, cpp_light_get(index));
    LIGHTS_INT(GET, {}, rs_lights_get(index), cpp_light_get(index));
    return (light *)v.cpp;
}
int light_alloc()
{
    LIGHTS_ONLY(ALLOC, cpp_light_alloc());
    LIGHTS_INT(ALLOC, { add_table(); }, rs_lights_alloc(), cpp_light_alloc());
    return (int)v.cpp;
}
int light_create_spot(const vector3 *pos, const vector3 *dir, float angle_a, float angle_b, float inner, float outer,
                      float intensity, float r, float g, float b, bool dynamic, int bm, const quaternion *orient)
{
    LIGHTS_ONLY(CREATE_SPOT, cpp_light_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, dynamic, bm, orient));
    if (light_count >= MAX_LIGHTS)
        RG_TRACE_ONLY(&M, LIGHTS_F_CREATE_SPOT, (rg_release(&M), cpp_light_create_spot(pos, dir, angle_a, angle_b, inner, outer,
                                                                                    intensity, r, g, b, dynamic, bm, orient)));
    LIGHTS_INT(CREATE_SPOT, { add_table(); },
               rs_lights_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, dynamic, bm, orient),
               cpp_light_create_spot(pos, dir, angle_a, angle_b, inner, outer, intensity, r, g, b, dynamic, bm, orient));
    return (int)v.cpp;
}
// A light of type 1 or 4 (none is ever made) unlocks its bitmap, and an index outside the table is the original's bug
// (light_create_*'s -1): the C++ alone.
void light_delete(int index)
{
    LIGHTS_ONLY(DELETE, cpp_light_delete(index));
    if (index < 0 || index >= MAX_LIGHTS || lights[index].type == 1 || lights[index].type == 4)
        RG_TRACE_ONLY(&M, LIGHTS_F_DELETE, (rg_release(&M), cpp_light_delete(index)));
    LIGHTS_VOID(DELETE, { add_table(); }, rs_lights_delete(index), cpp_light_delete(index));
}
void light_set_spot_angles(int index, float a, float b)
{
    LIGHTS_ONLY(SET_SPOT_ANGLES, cpp_light_set_spot_angles(index, a, b));
    LIGHTS_VOID(SET_SPOT_ANGLES, {
        rg_snap_add(&snap, "light", &lights[index], sizeof(light)); RG_SNAP_VAR(&snap, light_change_count);
    }, rs_lights_set_spot_angles(index, a, b), cpp_light_set_spot_angles(index, a, b));
}
void lights_collect_enabled()
{
    LIGHTS_ONLY(COLLECT_ENABLED, cpp_lights_collect_enabled());
    LIGHTS_VOID(COLLECT_ENABLED, { add_selections(); }, rs_lights_collect_enabled(), cpp_lights_collect_enabled());
}
int lights_select_nearest(int a, const vector3 *pos, float radius)
{
    LIGHTS_ONLY(SELECT_NEAREST, cpp_lights_select_nearest(a, pos, radius));
    LIGHTS_INT(SELECT_NEAREST, { add_table(); add_selections(); }, rs_lights_select_nearest(a, pos, radius),
               cpp_lights_select_nearest(a, pos, radius));
    return (int)v.cpp;
}
int light_compare_brightness(const void *a, const void *b)
{
    LIGHTS_ONLY(COMPARE_BRIGHTNESS, cpp_light_compare_brightness(a, b));
    LIGHTS_INT(COMPARE_BRIGHTNESS, {}, rs_lights_compare_brightness(a, b), cpp_light_compare_brightness(a, b));
    return (int)v.cpp;
}
void lights_pop_selection()
{
    LIGHTS_ONLY(POP_SELECTION, cpp_lights_pop_selection());
    LIGHTS_VOID(POP_SELECTION, { RG_SNAP_VAR(&snap, lights_selection_depth); }, rs_lights_pop_selection(), cpp_lights_pop_selection());
}
void lights_transform_selection()
{
    LIGHTS_ONLY(TRANSFORM_SELECTION, cpp_lights_transform_selection());
    LIGHTS_VOID(TRANSFORM_SELECTION, { rg_snap_add(&snap, "lights", lights, sizeof lights); }, rs_lights_transform_selection(),
                cpp_lights_transform_selection());
}

// The shading: no snapshot, the few bytes it writes are saved here (NaNs compare equal).
void lights_shade_point(light *l, vector3 *color, const vector3 *pos, const vector3 *normal, bool world)
{
    LIGHTS_ONLY(SHADE_POINT, cpp_lights_shade_point(l, color, pos, normal, world));
    rg_check k;
    rg_begin(&k, &M, LIGHTS_F_SHADE_POINT);
    vector3 rs(*color);
    rs_lights_shade_point(l, &rs, pos, normal, world);
    M.cpp[LIGHTS_F_SHADE_POINT]++;
    cpp_lights_shade_point(l, color, pos, normal, world);
    rg_ck_floats(&k, "colour", &rs.x, &color->x, 3);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s type %d world %d", k.why, l->type, world);
}
vector3 light_sample_projected_bitmap(float u, float v, int bm)
{
    LIGHTS_ONLY(SAMPLE_BITMAP, cpp_light_sample_projected_bitmap(u, v, bm));
    rg_check k;
    rg_begin(&k, &M, LIGHTS_F_SAMPLE_BITMAP);
    vector3 rs;
    rs_lights_sample_projected_bitmap(u, v, bm, &rs);
    M.cpp[LIGHTS_F_SAMPLE_BITMAP]++;
    vector3 c = cpp_light_sample_projected_bitmap(u, v, bm);
    rg_ck_floats(&k, "colour", &rs.x, &c.x, 3);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
void lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                           bool dynamic_only, int colour)
{
    LIGHTS_ONLY(SHADE_VERTICES, cpp_lights_shade_vertices(r, g, b, pos, normal, dynamic, dynamic_only, colour));
    rg_check k;
    rg_begin(&k, &M, LIGHTS_F_SHADE_VERTICES);
    ubyte c[3];
    int calls = lights_shade_calls, total = lights_shade_light_total;
    rs_lights_shade_vertices(&c[0], &c[1], &c[2], pos, normal, dynamic, dynamic_only, colour);
    int rs_calls = lights_shade_calls, rs_total = lights_shade_light_total;
    lights_shade_calls = calls;
    lights_shade_light_total = total;
    M.cpp[LIGHTS_F_SHADE_VERTICES]++;
    cpp_lights_shade_vertices(r, g, b, pos, normal, dynamic, dynamic_only, colour);
    rg_ck_i(&k, "r", c[0], *r);
    rg_ck_i(&k, "g", c[1], *g);
    rg_ck_i(&k, "b", c[2], *b);
    rg_ck_i(&k, "lights_shade_calls", rs_calls, lights_shade_calls);
    rg_ck_i(&k, "lights_shade_light_total", rs_total, lights_shade_light_total);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s dynamic %d only %d", k.why, dynamic, dynamic_only);
}

void lights_set_max_per_object(int n)
{
    LIGHTS_ONLY(SET_MAX_PER_OBJECT, cpp_lights_set_max_per_object(n));
    LIGHTS_VOID(SET_MAX_PER_OBJECT, { RG_SNAP_VAR(&snap, lights_max_per_object); }, rs_lights_set_max_per_object(n), cpp_lights_set_max_per_object(n));
}
void lights_set_detail_flag(bool on)
{
    LIGHTS_ONLY(SET_DETAIL_FLAG, cpp_lights_set_detail_flag(on));
    LIGHTS_VOID(SET_DETAIL_FLAG, { RG_SNAP_VAR(&snap, lights_detail_flag); }, rs_lights_set_detail_flag(on), cpp_lights_set_detail_flag(on));
}
void lights_set_dynamic_enabled(bool on)
{
    LIGHTS_ONLY(SET_DYNAMIC_ENABLED, cpp_lights_set_dynamic_enabled(on));
    LIGHTS_VOID(SET_DYNAMIC_ENABLED, { RG_SNAP_VAR(&snap, lights_dynamic_enabled); }, rs_lights_set_dynamic_enabled(on),
                cpp_lights_set_dynamic_enabled(on));
}
void gr_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *normal)
{
    LIGHTS_ONLY(ENV_MAP_UV, cpp_gr_env_map_uv(u, v, pos, normal));
    rg_check k;
    rg_begin(&k, &M, LIGHTS_F_ENV_MAP_UV);
    float ru, rv;
    rs_lights_env_map_uv(&ru, &rv, pos, normal);
    M.cpp[LIGHTS_F_ENV_MAP_UV]++;
    cpp_gr_env_map_uv(u, v, pos, normal);
    rg_ck_f(&k, "u", ru, *u);
    rg_ck_f(&k, "v", rv, *v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

// The light tracks: the record, its track (the channels cache their last key) and the attached slots.
#define LIGHTS_TRACK_RANGES(d, t)                                                                                        \
    {                                                                                                                    \
        rg_snap_add(&snap, "desc", d, sizeof(vfx_light_desc));                                                           \
        rg_snap_add(&snap, "track", t, sizeof(vfx_light_track));                                                         \
        RG_SNAP_VAR(&snap, attached_light_slots);                                                                        \
    }
#define REF_DESC RG_CPP_REF(vfx_light_desc_lights_cpp, this)

void vfx_light_track::relocate(char *header_base, char *base)
{
    LIGHTS_ONLY(TRACK_RELOCATE, RG_CPP_REF(vfx_light_track_lights_cpp, this)->relocate(header_base, base));
    LIGHTS_VOID(TRACK_RELOCATE, { rg_snap_add(&snap, "track", this, sizeof *this); }, rs_lights_track_relocate(this, header_base, base),
                RG_CPP_REF(vfx_light_track_lights_cpp, this)->relocate(header_base, base));
}
void vfx_light_desc::create_light(vfx_light_track *track, bool no_light)
{
    LIGHTS_ONLY(CREATE_LIGHT, REF_DESC->cpp_create_light(track, no_light));
    LIGHTS_VOID(CREATE_LIGHT, LIGHTS_TRACK_RANGES(this, track), rs_lights_create_light(this, track, no_light),
                REF_DESC->cpp_create_light(track, no_light));
}
void vfx_light_desc::free_light()
{
    LIGHTS_ONLY(FREE_LIGHT, REF_DESC->cpp_free_light());
    LIGHTS_VOID(FREE_LIGHT, { RG_SNAP_VAR(&snap, attached_light_slots); }, rs_lights_free_light(this), REF_DESC->cpp_free_light());
}
void vfx_light_desc::update_light(void *track, float t, const vector3 *offset, const matrix *orient)
{
    LIGHTS_ONLY(UPDATE_LIGHT, REF_DESC->cpp_update_light(track, t, offset, orient));
    LIGHTS_VOID(UPDATE_LIGHT, LIGHTS_TRACK_RANGES(this, track), rs_lights_update_light(this, track, t, offset, orient),
                REF_DESC->cpp_update_light(track, t, offset, orient));
}
void vfx_light_desc::sample(void *track, float t)
{
    LIGHTS_ONLY(SAMPLE, REF_DESC->cpp_sample(track, t));
    LIGHTS_VOID(SAMPLE, LIGHTS_TRACK_RANGES(this, track), rs_lights_sample(this, track, t), REF_DESC->cpp_sample(track, t));
}

void attached_lights_init_slots()
{
    LIGHTS_ONLY(INIT_SLOTS, cpp_attached_lights_init_slots());
    LIGHTS_VOID(INIT_SLOTS, { RG_SNAP_VAR(&snap, attached_light_slots); }, rs_lights_init_slots(), cpp_attached_lights_init_slots());
}
void attached_lights_clear_slots()
{
    LIGHTS_ONLY(CLEAR_SLOTS, cpp_attached_lights_clear_slots());
    LIGHTS_VOID(CLEAR_SLOTS, { RG_SNAP_VAR(&snap, attached_light_slots); }, rs_lights_clear_slots(), cpp_attached_lights_clear_slots());
}
int attached_light_create(const vector3 *pos, float intensity, float range_near, float range_far, float r, float g, float b)
{
    LIGHTS_ONLY(ATTACHED_CREATE, cpp_attached_light_create(pos, intensity, range_near, range_far, r, g, b));
    LIGHTS_INT(ATTACHED_CREATE, { RG_SNAP_VAR(&snap, attached_light_slots); },
               rs_lights_attached_create(pos, intensity, range_near, range_far, r, g, b),
               cpp_attached_light_create(pos, intensity, range_near, range_far, r, g, b));
    return (int)v.cpp;
}
void attached_light_free(int index)
{
    LIGHTS_ONLY(ATTACHED_FREE, cpp_attached_light_free(index));
    LIGHTS_VOID(ATTACHED_FREE, { rg_snap_add(&snap, "slot", &attached_light_slots[index], sizeof(attached_light)); },
                rs_lights_attached_free(index), cpp_attached_light_free(index));
}
// Also the constructor's body: the first calls come before main (every static above is constant-initialised).
void attached_light::reset()
{
    LIGHTS_ONLY(ATTACHED_RESET, RG_CPP_REF(attached_light_lights_cpp, this)->cpp_reset());
    LIGHTS_VOID(ATTACHED_RESET, { rg_snap_add(&snap, "slot", this, sizeof *this); }, rs_lights_attached_reset(this),
                RG_CPP_REF(attached_light_lights_cpp, this)->cpp_reset());
}

void character_instance::render(vector3 *pos, matrix *orient, gr_light_desc *light)
{
    RG_TRACE_ONLY(&M, LIGHTS_F_RENDER, RG_CPP_REF(character_instance_lights_cpp, this)->cpp_render(pos, orient, light));
}

#endif // RUST_LIGHTS_CHECK
#endif // LIGHTS_DIFFTEST
#endif // RUST_LIGHTS
