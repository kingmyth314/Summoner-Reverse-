// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module engine_misc (console, anim_track,
// bezier, bitarray, floatmath, ix, lfsr, movement, perlin, vif) for tools/link-build.mjs --rust / --rust-check. Empty
// without RUST_ENGINE_MISC. Not original code. Notes: src/rust/notes/engine_misc.md.
//
// - The public names of the ported functions (the units' bodies are the C++ references: engine/rust/engine_misc_rust.h):
//   --rust forwards each to rs_engine_misc_* (src/rust/pathfinding/src/engine_misc.rs); --rust-check runs the Rust,
//   then the C++ on the snapshot's restored state, compares, and returns the C++'s result (rust_glue.h).
// - The shims engine_misc_cb_* the Rust calls for other units' C++.
// - EM_SHIMS_ONLY (the difftest): only the shims.
#if defined(RUST_ENGINE_MISC) && !defined(RUST_ENGINE_MISC_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <new>
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/ix.h"
#include "vsdk/math/bezier.h"
#include "vsdk/math/unnamed_floatmath_0x542500.h"
#include "vsdk/math/unnamed_perlin_0x546d00.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/console.h"
#include "vsdk/os/key.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/frametime.h"
#include "vsdk/ui/ui.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/linefile.h"
#include "summoner/unnamed_input_0x4343a0.h"
#include "engine/rust/engine_misc_rust.h"
#define RG_SNAP_BYTES 0x50000
#include "engine/rust/rust_glue.h"

// ---- The shims: other units' C++ for the Rust ------------------------------------------------------------------------
extern "C" {
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float engine_misc_cb_cquat_dot(const cquat *a, const cquat *b) { return cquat_dot(a, b); }
#endif
void engine_misc_cb_cquat_log_of_delta(const cquat *a, const cquat *b, cquat *out) { *out = cquat_log_of_delta(a, b); }
void engine_misc_cb_cquat_exp(const cquat *q, cquat *out) { *out = q->exp(); }
void engine_misc_cb_cquat_multiply(const cquat *a, const cquat *b, cquat *out) { *out = a->multiply(*b); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_cquat_squad(quaternion *out, const cquat *a, const cquat *b, const cquat *c, const cquat *d, float t)
{
    cquat_squad(out, a, b, c, d, t);
}
void engine_misc_cb_cquat_slerp(cquat *out, const cquat *a, const cquat *b, float t) { cquat_slerp(out, a, b, t); }
void engine_misc_cb_vector3_normalize(vector3 *v) { v->normalize(); }
void engine_misc_cb_vector3_zero(vector3 *v) { v->zero(); }
void engine_misc_cb_vector3_random_unit_vector(vector3 *v) { v->random_unit_vector(); }
void engine_misc_cb_vector3_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
#endif
void engine_misc_cb_vector3_unrotated(const vector3 *v, const matrix *m, vector3 *out) { *out = v->unrotated(*m); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_project_onto_plane(vector3 *out, const vector3 *v, const vector3 *n, const vector3 *p)
{
    project_onto_plane(out, v, n, p);
}
void engine_misc_cb_bbox_from_points(vector3 *mn, vector3 *mx, const vector3 *a, const vector3 *b) { bbox_from_points(mn, mx, a, b); }
void engine_misc_cb_bbox_expand_by_vector(vector3 *mn, vector3 *mx, const vector3 *d) { bbox_expand_by_vector(mn, mx, d); }
#endif
void engine_misc_cb_matrix_mul(const matrix *a, const matrix *b, matrix *out) { *out = *a * *b; }
void engine_misc_cb_matrix_from_angles(matrix *out, float p, float b, float h) { new (out) matrix(p, b, h); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_matrix_orthogonalize(matrix *m) { m->orthogonalize(); }
void engine_misc_cb_matrix_make_identity(matrix *m) { m->make_identity(); }
#endif
void engine_misc_cb_matrix43_from(matrix43 *out, const vector3 *pos, const matrix *orient) { new (out) matrix43(*pos, *orient); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_matrix43_get_rotation(const matrix43 *m, matrix *out) { m->get_rotation(out); }
#endif
void engine_misc_cb_compute_bone_matrix(character_instance *ci, int bone, matrix43 *out) { *out = ci->compute_bone_matrix(bone); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float engine_misc_cb_key_down_time(int key) { return key_down_time(key); }
#endif
int engine_misc_cb_key_is_down(int key) { return (int)key_is_down(key); }
int engine_misc_cb_text_box_focused() { return ui_current_gadget && ui_current_gadget->get_type() == 6; }
void engine_misc_cb_spline_construct(spline *s, int n, const vector3 *pts) { new (s) spline(n, pts); }
int engine_misc_cb_gr_point_fog_value(int value, const vector3 *pos) { return gr_get_point_fog_value(value, pos); }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
void engine_misc_cb_gr_set_texture(int bm, int bm2) { gr_set_texture(bm, bm2); }
#endif
void engine_misc_cb_gr_bitmap_3d(vector3 *pos, float angle, float size, int additive)
{
    if (additive)
        gr_bitmap_3d(pos, angle, size, gr_mode_particle_additive);
    else
        gr_bitmap_3d(pos, angle, size, gr_mode_particle_alpha);
}
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int engine_misc_cb_bm_load(const char *name, int path_id, int flag) { return bm_load(name, path_id, flag); }
void *engine_misc_cb_operator_new(size_t n) { return operator new(n); }
#endif
void engine_misc_cb_operator_delete(void *p) { delete (char *)p; }
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *engine_misc_cb_file_get_full_dir(int path_id, char *out) { return file_get_full_dir(path_id, out); }
LineFile *engine_misc_cb_linefile_open(const char *name, int size) { return LineFile_open(name, size); }
#endif
int engine_misc_cb_linefile_read_line(LineFile *lf, char *buf, int n) { return lf->read_line(buf, n) != NULL; }
void engine_misc_cb_linefile_close_delete(LineFile *lf)
{
    lf->close();
    delete lf;
}
#ifndef RUST_ENGINE_MISC_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void engine_misc_cb_trim_whitespace(char *dest, const char *src, int max) { trim_whitespace(dest, src, max); }
#endif
int engine_misc_cb_execute_command_line(const char *line) { return execute_command_line(line); }
char *engine_misc_cb_string_buffer() { return string_buffer; }
}

#ifndef EM_SHIMS_ONLY

// ---- The Rust exports ------------------------------------------------------------------------------------------------
extern "C" {
void rs_engine_misc_set_command_line(char *line);
void rs_engine_misc_print_to_console(const char *text, int flags);
void rs_engine_misc_get_token();
void rs_engine_misc_init_char_types(int arg);
void rs_engine_misc_console_set_font(int font);
void rs_engine_misc_load_script(const char *name);
void rs_engine_misc_calc_pos_controls(anim_track *t, int key);
void rs_engine_misc_calc_rot_tangents(anim_track *t, int key, bool loop);
void rs_engine_misc_calc_scale_controls(anim_track *t, int key);
void rs_engine_misc_eval_scale_bezier(anim_track *t, vector3 *out, int k0, int k1, float f);
void rs_engine_misc_get_rot_time_range(anim_track *t, int *first, int *last);
void rs_engine_misc_init_tangents(anim_track *t, bool loop);
void rs_engine_misc_get_position(anim_track *t, int time, vector3 *out);
void rs_engine_misc_get_rotation(anim_track *t, int time, bool squad, quaternion *out);
void rs_engine_misc_get_scale(anim_track *t, int time, vector3 *out);
float rs_engine_misc_tcb_ease(float t, float ease_from, float ease_to);
void rs_engine_misc_track_relocate(anim_track *t, char *base);
int rs_engine_misc_factorial(int n);
void rs_engine_misc_bezier_set_points(bezier *s, int n, vector3 **pts);
float rs_engine_misc_bezier_blend(bezier *s, int i, int n, float t);
void rs_engine_misc_bezier_eval(bezier *s, vector3 *out, float t);
void rs_engine_misc_spline_set_points(spline *s, int n, const vector3 *pts);
void rs_engine_misc_spline_eval(spline *s, vector3 *out, float t);
int rs_engine_misc_bitarray_get(BitArray *b, int bit);
void rs_engine_misc_bitarray_free(BitArray *b);
float rs_engine_misc_frand();
float rs_engine_misc_frand_range(float lo, float hi);
float rs_engine_misc_atan2_fast(float y, float x);
float rs_engine_misc_cross_2d(float ax, float ay, float bx, float by);
bool rs_engine_misc_ix_ray_polygon(ix_hit *out, const vector3 *p, const vector3 *d, const vector3 *q, const vector3 *n);
bool rs_engine_misc_ix_point_in_polygon(const vector3 *p, int n, vector3 **verts, plane *pl);
bool rs_engine_misc_ix_sphere_polygon_plane(vector3 *out, const vector3 *p0, const vector3 *d, float r, const vector3 *n,
                                            const vector3 *pp, float *t, float *span);
bool rs_engine_misc_ix_sphere_polygon_edge(vector3 *hit, const vector3 *p0, const vector3 *d, float r, const vector3 *a,
                                           const vector3 *b, float *t, float best);
bool rs_engine_misc_ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r, int n, vector3 **verts,
                                      float *t);
bool rs_engine_misc_ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out);
bool rs_engine_misc_ix_linesegment_boundingbox(const vector3 *mn, const vector3 *mx, const vector3 *a, const vector3 *b,
                                               vector3 *out);
int rs_engine_misc_ix_slab_clip(const vector3 *mn, const vector3 *mx, const vector3 *p);
bool rs_engine_misc_seg2d_intersect(const vector2 *a, const vector2 *b, const vector2 *c, const vector2 *d);
float rs_engine_misc_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest);
void rs_engine_misc_lfsr_set_key(unsigned int *regs, const unsigned int *key);
void rs_engine_misc_lfsr_get_key(unsigned int *regs, unsigned int *key);
void rs_engine_misc_lfsr_crypt(unsigned int *regs, void *buf, int len);
void rs_engine_misc_movement_init(float max_vel, float max_rotvel, float a3, float a4);
void rs_engine_misc_movement_read_controls(vector3 *pos, matrix *orient, float dt);
void rs_engine_misc_smooth_approach_exp(float tau, float target, float current, float dt, float *oc, float *od);
void rs_engine_misc_perlin_init();
void rs_engine_misc_perlin_normalize2(float *v);
void rs_engine_misc_perlin_normalize3(float *v);
float rs_engine_misc_perlin_noise3(const vector3 *v);
void rs_engine_misc_vif_compact_particles();
void rs_engine_misc_vif_emitter_spawn_point(vector3 *out, const vif_spawn_path *path, float t);
void rs_engine_misc_vif_records_reset();
void rs_engine_misc_vif_reset_all();
void rs_engine_misc_vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos,
                                       const matrix *orient, int unk0c);
void rs_engine_misc_vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec);
vfx_inst21c *rs_engine_misc_vif_instantiate_level(vfx_desc21c *desc, bool level);
void rs_engine_misc_vif_record_release(vfx_inst21c *em, vfx_desc21c *desc);
void rs_engine_misc_vif_record_get_bounds(vfx_desc21c *rec, vector3 *centre, float *radius);
void rs_engine_misc_vif_desc_relocate(vfx_desc21c *d, char *base);
void rs_engine_misc_vif_desc_load_bitmap(vfx_desc21c *d, int flag);
float rs_engine_misc_vif_curve__evaluate(const vif_curve *c, float t, bool reciprocal);
void rs_engine_misc_reloc_ptr(void *p, char *base);
extern unsigned long long rs_engine_misc_counters[];
}

// ---- The module record -----------------------------------------------------------------------------------------------
enum {
    F_SET_COMMAND_LINE, F_GET_NEXT_CHAR, F_PRINT_TO_CONSOLE, F_GET_TOKEN, F_SKIP_WHITESPACE, F_MAKE_LOWERCASE_TOKEN,
    F_READ_WORD, F_READ_QUOTED_STRING, F_INIT_CHAR_TYPES, F_BUILD_CHAR_TYPES, F_CONSOLE_SET_FONT, F_LOAD_SCRIPT,
    F_CALC_POS_CONTROLS, F_CALC_ROT_TANGENTS, F_CALC_SCALE_CONTROLS, F_EVAL_SCALE_BEZIER, F_GET_ROT_TIME_RANGE,
    F_INIT_TANGENTS, F_GET_POSITION, F_EVAL_POS_BEZIER, F_GET_ROTATION, F_INTERP_ROTATION, F_GET_SCALE, F_TCB_EASE,
    F_TRACK_RELOCATE, F_FACTORIAL, F_BEZIER_SET_POINTS, F_BEZIER_BLEND, F_BEZIER_EVAL, F_SPLINE_SET_POINTS,
    F_SPLINE_EVAL, F_BITARRAY_GET, F_BITARRAY_FREE, F_FRAND, F_FRAND_RANGE, F_ATAN2_FAST, F_CROSS_2D,
    F_IX_RAY_POLYGON, F_IX_POINT_IN_POLYGON, F_IX_SPHERE_POLYGON_PLANE, F_IX_SPHERE_POLYGON_EDGE, F_IX_SPHERE_POLYGON,
    F_IX_RAY_PLANE, F_IX_LINESEGMENT_BOUNDINGBOX, F_IX_SLAB_CLIP, F_SEG2D_INTERSECT, F_IX_POINT_LINESEGMENT,
    F_LFSR_SET_KEY, F_LFSR_GET_KEY, F_LFSR_CRYPT, F_MOVEMENT_INIT, F_MOVEMENT_READ_CONTROLS, F_SMOOTH_APPROACH_EXP,
    F_PERLIN_INIT, F_PERLIN_NORMALIZE2, F_PERLIN_NORMALIZE3, F_PERLIN_NOISE3, F_VIF_COMPACT_PARTICLES,
    F_VIF_EMITTER_SPAWN_POINT, F_VIF_RECORDS_RESET, F_VIF_RESET_ALL, F_VIF_EMITTER_UPDATE, F_VIF_DRAW_PARTICLES,
    F_VIF_INSTANTIATE_LEVEL, F_VIF_RECORD_RELEASE, F_VIF_RECORD_GET_BOUNDS, F_VIF_DESC_RELOCATE, F_VIF_DESC_LOAD_BITMAP,
    F_VIF_CURVE_EVALUATE, F_RELOC_PTR, F_COUNT
};
static const char *const fn_names[F_COUNT] = {
    "set_command_line", "get_next_char", "print_to_console", "get_token", "skip_whitespace", "make_lowercase_token",
    "read_word", "read_quoted_string", "init_char_types", "build_char_types", "console_set_font", "load_script",
    "anim_track::calc_pos_controls", "anim_track::calc_rot_tangents", "anim_track::calc_scale_controls",
    "anim_track::eval_scale_bezier", "anim_track::get_rot_time_range", "anim_track::init_tangents",
    "anim_track::get_position", "anim_track_eval_pos_bezier", "anim_track::get_rotation", "anim_track_interp_rotation",
    "anim_track::get_scale", "tcb_ease", "anim_track::relocate", "factorial", "bezier::set_points", "bezier::blend",
    "bezier::eval", "spline::set_points", "spline::eval", "BitArray::get", "BitArray::free", "frand", "frand_range",
    "atan2_fast", "cross_2d", "ix_ray_polygon", "ix_point_in_polygon", "ix_sphere_polygon_plane",
    "ix_sphere_polygon_edge", "ix_sphere_polygon", "ix_ray_plane", "ix_linesegment_boundingbox", "ix_slab_clip",
    "seg2d_intersect", "ix_point_linesegment", "lfsr_cipher::set_key", "lfsr_cipher::get_key", "lfsr_cipher::crypt",
    "movement_init", "movement_read_controls", "smooth_approach_exp", "perlin_init", "perlin_normalize2",
    "perlin_normalize3", "perlin_noise3", "vif_compact_particles", "vif_emitter_spawn_point", "vif_records_reset",
    "vif_reset_all", "vif_emitter_update", "vif_draw_particles", "vif_instantiate_level", "vif_record_release",
    "vif_record_get_bounds", "vfx_desc21c::relocate", "vfx_desc21c::load_bitmap", "vif_curve__evaluate", "reloc_ptr",
};
// 1 = compared in the check build; 0 = trace-only (outside state: files, allocation, drawing, the key timers). The
// Rust-internal helpers (get_next_char ... build_char_types, the two anim_track statics) have no public name: they are
// compared through their callers and marked 1.
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,      // console: load_script trace-only (files, commands)
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,   // anim_track
    1, 1, 1, 1, 1, 1,                        // bezier
    1, 0,                                    // BitArray: free (operator delete)
    1, 1, 1, 1,                              // floatmath
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1,            // ix
    1, 1, 1,                                 // lfsr
    1, 0, 1,                                 // movement: read_controls (key_down_time keeps per-key state)
    1, 1, 1, 1,                              // perlin
    1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1,   // vif: draw (gr), instantiate (new, printf), load_bitmap (bm_load)
};
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "engine_misc", F_COUNT, fn_names, rs_engine_misc_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_ENGINE_MISC_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_engine_misc_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust engine_misc: %s", check ? "check mode (--rust-check; the hot functions sampled: the first 2000 calls, then 1 in 64)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_engine_misc_level_loaded() {}

#ifndef RUST_ENGINE_MISC_CHECK
// ---- --rust: the public names forward to the Rust ------------------------------------------------------------------------
void engine_misc_set_command_line(char *line) { rs_engine_misc_set_command_line(line); }
void print_to_console(const char *text, int flags) { rs_engine_misc_print_to_console(text, flags); }
void engine_misc_get_token() { rs_engine_misc_get_token(); }
void init_char_types(int arg) { rs_engine_misc_init_char_types(arg); }
void console_set_font(int font) { rs_engine_misc_console_set_font(font); }
void load_script(const char *name) { rs_engine_misc_load_script(name); }
void anim_track::calc_pos_controls(int key) { rs_engine_misc_calc_pos_controls(this, key); }
void anim_track::calc_rot_tangents(int key, bool loop) { rs_engine_misc_calc_rot_tangents(this, key, loop); }
void anim_track::calc_scale_controls(int key) { rs_engine_misc_calc_scale_controls(this, key); }
void anim_track::eval_scale_bezier(vector3 *out, int k0, int k1, float t) { rs_engine_misc_eval_scale_bezier(this, out, k0, k1, t); }
void anim_track::get_rot_time_range(int *first, int *last) { rs_engine_misc_get_rot_time_range(this, first, last); }
void anim_track::init_tangents(bool loop) { rs_engine_misc_init_tangents(this, loop); }
vector3 anim_track::get_position(int time)
{
    vector3 v;
    rs_engine_misc_get_position(this, time, &v);
    return v;
}
quaternion anim_track::get_rotation(int time, bool squad)
{
    quaternion q;
    rs_engine_misc_get_rotation(this, time, squad, &q);
    return q;
}
vector3 anim_track::get_scale(int time)
{
    vector3 v;
    rs_engine_misc_get_scale(this, time, &v);
    return v;
}
float tcb_ease(float t, float ease_from, float ease_to) { return rs_engine_misc_tcb_ease(t, ease_from, ease_to); }
void anim_track::relocate(char *base) { rs_engine_misc_track_relocate(this, base); }
int factorial(int n) { return rs_engine_misc_factorial(n); }
void bezier::set_points(int n, vector3 **pts) { rs_engine_misc_bezier_set_points(this, n, pts); }
float bezier::blend(int i, int n, float t) { return rs_engine_misc_bezier_blend(this, i, n, t); }
void bezier::eval(vector3 *out, float t) { rs_engine_misc_bezier_eval(this, out, t); }
void spline::set_points(int n, const vector3 *pts) { rs_engine_misc_spline_set_points(this, n, pts); }
void spline::eval(vector3 *out, float t) { rs_engine_misc_spline_eval(this, out, t); }
int BitArray::get(int bit) { return rs_engine_misc_bitarray_get(this, bit); }
void BitArray::free() { rs_engine_misc_bitarray_free(this); }
float frand() { return rs_engine_misc_frand(); }
float frand_range(float lo, float hi) { return rs_engine_misc_frand_range(lo, hi); }
float atan2_fast(float y, float x) { return rs_engine_misc_atan2_fast(y, x); }
float cross_2d(float ax, float ay, float bx, float by) { return rs_engine_misc_cross_2d(ax, ay, bx, by); }
bool ix_ray_polygon(ix_hit *out, const vector3 *p, const vector3 *d, const vector3 *q, const vector3 *n)
{
    return rs_engine_misc_ix_ray_polygon(out, p, d, q, n);
}
bool ix_point_in_polygon(const vector3 *p, int n, vector3 **verts, plane *pl) { return rs_engine_misc_ix_point_in_polygon(p, n, verts, pl); }
bool ix_sphere_polygon_plane(vector3 *out, const vector3 *p0, const vector3 *d, float r, const vector3 *n, const vector3 *pp,
                             float *t, float *span)
{
    return rs_engine_misc_ix_sphere_polygon_plane(out, p0, d, r, n, pp, t, span);
}
bool ix_sphere_polygon_edge(vector3 *hit, const vector3 *p0, const vector3 *d, float r, const vector3 *a, const vector3 *b,
                            float *t, float best)
{
    return rs_engine_misc_ix_sphere_polygon_edge(hit, p0, d, r, a, b, t, best);
}
bool ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r, int n, vector3 **verts, float *t)
{
    return rs_engine_misc_ix_sphere_polygon(hit, p0, d, r, n, verts, t);
}
bool ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out) { return rs_engine_misc_ix_ray_plane(ray, pl, out); }
bool ix_linesegment_boundingbox(const vector3 *mn, const vector3 *mx, const vector3 *a, const vector3 *b, vector3 *out)
{
    return rs_engine_misc_ix_linesegment_boundingbox(mn, mx, a, b, out);
}
int ix_slab_clip(const vector3 *mn, const vector3 *mx, const vector3 *p) { return rs_engine_misc_ix_slab_clip(mn, mx, p); }
bool seg2d_intersect(const vector2 *a, const vector2 *b, vector2 c, vector2 d) { return rs_engine_misc_seg2d_intersect(a, b, &c, &d); }
float ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    return rs_engine_misc_ix_point_linesegment(p, a, b, closest);
}
void lfsr_cipher::set_key(const unsigned int *key) { rs_engine_misc_lfsr_set_key(regs, key); }
void lfsr_cipher::get_key(unsigned int *key) { rs_engine_misc_lfsr_get_key(regs, key); }
void lfsr_cipher::crypt(void *buf, int len) { rs_engine_misc_lfsr_crypt(regs, buf, len); }
void movement_init(float max_vel, float max_rotvel, float a3, float a4) { rs_engine_misc_movement_init(max_vel, max_rotvel, a3, a4); }
void movement_read_controls(vector3 *pos, matrix *orient, float dt) { rs_engine_misc_movement_read_controls(pos, orient, dt); }
void smooth_approach_exp(float tau, float target, float current, float dt, float *oc, float *od)
{
    rs_engine_misc_smooth_approach_exp(tau, target, current, dt, oc, od);
}
void perlin_init() { rs_engine_misc_perlin_init(); }
void perlin_normalize2(float v[2]) { rs_engine_misc_perlin_normalize2(v); }
void perlin_normalize3(float v[3]) { rs_engine_misc_perlin_normalize3(v); }
float perlin_noise3(vector3 vec) { return rs_engine_misc_perlin_noise3(&vec); }
void vif_compact_particles() { rs_engine_misc_vif_compact_particles(); }
void vif_emitter_spawn_point(vector3 *out, const vif_spawn_path *path, float t) { rs_engine_misc_vif_emitter_spawn_point(out, path, t); }
void vif_records_reset() { rs_engine_misc_vif_records_reset(); }
void vif_reset_all() { rs_engine_misc_vif_reset_all(); }
void vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos, const matrix *orient, int unk0c)
{
    rs_engine_misc_vif_emitter_update(em, rec, flag, pos, orient, unk0c);
}
void vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec) { rs_engine_misc_vif_draw_particles(em, rec); }
vfx_inst21c *vif_instantiate_level(vfx_desc21c *desc, bool level) { return rs_engine_misc_vif_instantiate_level(desc, level); }
void vif_record_release(vfx_inst21c *em, vfx_desc21c *desc) { rs_engine_misc_vif_record_release(em, desc); }
void vif_record_get_bounds(vfx_desc21c *rec, vector3 *centre, float *radius) { rs_engine_misc_vif_record_get_bounds(rec, centre, radius); }
void vfx_desc21c::relocate(char *header_base) { rs_engine_misc_vif_desc_relocate(this, header_base); }
void vfx_desc21c::load_bitmap(int flag) { rs_engine_misc_vif_desc_load_bitmap(this, flag); }
float vif_curve__evaluate(const vif_curve *c, float t, bool reciprocal) { return rs_engine_misc_vif_curve__evaluate(c, t, reciprocal); }
void reloc_ptr(void *p, char *base) { rs_engine_misc_reloc_ptr(p, base); }

#else // RUST_ENGINE_MISC_CHECK
// ---- --rust-check: the Rust, then the C++ on the restored state; the C++'s result is returned ---------------------------
static rg_snapshot snap;
// Sampling of the hot functions (vecquat's scheme): the first em_first calls of each compared function, then one in
// em_every. EM_CHECK_FIRST / EM_CHECK_EVERY (environment) change it (the difftest's check-wrapper test uses 1 / all).
static unsigned long long seen[F_COUNT];
static unsigned long long em_first = 2000, em_every = 64;
static bool em_inited;
static bool sample(int f)
{
    if (!em_inited) {
        em_inited = true;
        if (const char *s = getenv("EM_CHECK_FIRST"))
            em_first = strtoull(s, NULL, 10);
        if (const char *s = getenv("EM_CHECK_EVERY"))
            em_every = strtoull(s, NULL, 10);
        if (!em_every)
            em_every = 1;
    }
    unsigned long long n = seen[f]++;
    return n < em_first || (n - em_first) % em_every == 0;
}
#define EM_BEGIN(F, cpp_expr)                                                                                          \
    RG_NESTED(&M, F, cpp_expr);                                                                                        \
    if (!sample(F))                                                                                                    \
        RG_TRACE_ONLY(&M, F, cpp_expr);                                                                                \
    rg_check k;                                                                                                        \
    rg_begin(&k, &M, F);                                                                                               \
    rg_snap_clear(&snap)
#define EM_MID() do { rg_snap_save(&snap); } while (0)
#define EM_SWITCH(F) do { rg_snap_mid(&snap); M.cpp[F]++; } while (0)
// rg_snap_compare with NaN-equal 32-bit words (two NaNs of different payload count as equal, as rg_feq does for
// results: the payload depends on SSE operand order, which neither compiler promises; found by the check-wrapper test).
static void em_snap_compare(rg_snapshot *s, rg_check *c)
{
    if (s->overflow != s->overflow0)
        rg_note(c, " snapshot full;");
    for (int i = 0; i < s->nr; i++) {
        const rg_snapshot::range &g = s->r[i];
        const unsigned char *a = s->first + g.off, *b = (const unsigned char *)g.p;
        if (!memcmp(a, b, g.n))
            continue;
        size_t o = 0;
        for (; o + 4 <= g.n; o += 4) {
            unsigned x, y;
            memcpy(&x, a + o, 4);
            memcpy(&y, b + o, 4);
            if (x != y && !(rg_is_nan_bits(x) && rg_is_nan_bits(y)))
                break;
        }
        if (o + 4 <= g.n || memcmp(a + o, b + o, g.n - o)) {
            unsigned x = 0, y = 0;
            memcpy(&x, a + o, g.n - o >= 4 ? 4 : g.n - o);
            memcpy(&y, b + o, g.n - o >= 4 ? 4 : g.n - o);
            rg_note(c, " %s +0x%x rs %08x cpp %08x;", g.name, (unsigned)o, x, y);
        }
    }
    if (s->with_rand)
        rg_rand_compare(&s->rnd, c, true);
}
#define EM_END()                                                                                                       \
    do {                                                                                                               \
        em_snap_compare(&snap, &k);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)
static void ck_v3(rg_check *k, const char *what, const vector3 &a, const vector3 &b) { rg_ck_floats(k, what, &a.x, &b.x, 3); }

// console
static engine_misc_console_vars cv;
static void console_snap()
{
    if (!cv.token)
        engine_misc_console_statics(&cv);
    rg_snap_add(&snap, "command_line_cursor", cv.command_line_cursor, sizeof(*cv.command_line_cursor));
    rg_snap_add(&snap, "token", cv.token, 128);
    rg_snap_add(&snap, "token_write_ptr", cv.token_write_ptr, sizeof(*cv.token_write_ptr));
    rg_snap_add(&snap, "token_type", cv.token_type, sizeof(int));
    rg_snap_add(&snap, "current_char", cv.current_char, 1);
    rg_snap_add(&snap, "lowercase_token", cv.lowercase_token, 128);
}
void engine_misc_set_command_line(char *line)
{
    EM_BEGIN(F_SET_COMMAND_LINE, cpp_engine_misc_set_command_line(line));
    console_snap();
    EM_MID();
    rs_engine_misc_set_command_line(line);
    EM_SWITCH(F_SET_COMMAND_LINE);
    cpp_engine_misc_set_command_line(line);
    EM_END();
}
void engine_misc_get_token()
{
    EM_BEGIN(F_GET_TOKEN, cpp_engine_misc_get_token());
    console_snap();
    EM_MID();
    rs_engine_misc_get_token();
    EM_SWITCH(F_GET_TOKEN);
    cpp_engine_misc_get_token();
    EM_END();
}
void print_to_console(const char *text, int flags)
{
    EM_BEGIN(F_PRINT_TO_CONSOLE, cpp_print_to_console(text, flags));
    EM_MID();
    rs_engine_misc_print_to_console(text, flags);
    EM_SWITCH(F_PRINT_TO_CONSOLE);
    cpp_print_to_console(text, flags);
    EM_END();
}
void init_char_types(int arg)
{
    EM_BEGIN(F_INIT_CHAR_TYPES, cpp_init_char_types(arg));
    if (!cv.token)
        engine_misc_console_statics(&cv);
    rg_snap_add(&snap, "char_types", cv.char_types, 256 * sizeof(int));
    rg_snap_add(&snap, "current_char", cv.current_char, 1);
    EM_MID();
    rs_engine_misc_init_char_types(arg);
    EM_SWITCH(F_INIT_CHAR_TYPES);
    cpp_init_char_types(arg);
    EM_END();
}
void console_set_font(int font)
{
    EM_BEGIN(F_CONSOLE_SET_FONT, cpp_console_set_font(font));
    if (!cv.token)
        engine_misc_console_statics(&cv);
    rg_snap_add(&snap, "console_font", cv.console_font, sizeof(int));
    EM_MID();
    rs_engine_misc_console_set_font(font);
    EM_SWITCH(F_CONSOLE_SET_FONT);
    cpp_console_set_font(font);
    EM_END();
}
void load_script(const char *name) { RG_TRACE_ONLY(&M, F_LOAD_SCRIPT, cpp_load_script(name)); }

// anim_track
#define AT_REF RG_CPP_REF(anim_track_em_cpp, this)
void anim_track::calc_pos_controls(int key)
{
    EM_BEGIN(F_CALC_POS_CONTROLS, AT_REF->calc_pos_controls(key));
    rg_snap_add(&snap, "pos_control_b", pos_control_b(key), sizeof(vector3));
    rg_snap_add(&snap, "pos_control_a", pos_control_a(key), sizeof(vector3));
    EM_MID();
    rs_engine_misc_calc_pos_controls(this, key);
    EM_SWITCH(F_CALC_POS_CONTROLS);
    AT_REF->calc_pos_controls(key);
    EM_END();
}
void anim_track::calc_rot_tangents(int key, bool loop)
{
    EM_BEGIN(F_CALC_ROT_TANGENTS, AT_REF->calc_rot_tangents(key, loop));
    rg_snap_add(&snap, "rot_inner_a", rot_inner_a(key), sizeof(cquat));
    rg_snap_add(&snap, "rot_inner_b", rot_inner_b(key), sizeof(cquat));
    EM_MID();
    rs_engine_misc_calc_rot_tangents(this, key, loop);
    EM_SWITCH(F_CALC_ROT_TANGENTS);
    AT_REF->calc_rot_tangents(key, loop);
    EM_END();
}
void anim_track::calc_scale_controls(int key)
{
    EM_BEGIN(F_CALC_SCALE_CONTROLS, AT_REF->calc_scale_controls(key));
    rg_snap_add(&snap, "scale_control_b", scale_control_b(key), sizeof(vector3));
    rg_snap_add(&snap, "scale_control_a", scale_control_a(key), sizeof(vector3));
    EM_MID();
    rs_engine_misc_calc_scale_controls(this, key);
    EM_SWITCH(F_CALC_SCALE_CONTROLS);
    AT_REF->calc_scale_controls(key);
    EM_END();
}
void anim_track::eval_scale_bezier(vector3 *out, int k0, int k1, float t)
{
    EM_BEGIN(F_EVAL_SCALE_BEZIER, AT_REF->eval_scale_bezier(out, k0, k1, t));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_MID();
    rs_engine_misc_eval_scale_bezier(this, out, k0, k1, t);
    EM_SWITCH(F_EVAL_SCALE_BEZIER);
    AT_REF->eval_scale_bezier(out, k0, k1, t);
    EM_END();
}
void anim_track::get_rot_time_range(int *first, int *last)
{
    EM_BEGIN(F_GET_ROT_TIME_RANGE, AT_REF->get_rot_time_range(first, last));
    rg_snap_add(&snap, "first", first, sizeof(int));
    rg_snap_add(&snap, "last", last, sizeof(int));
    EM_MID();
    rs_engine_misc_get_rot_time_range(this, first, last);
    EM_SWITCH(F_GET_ROT_TIME_RANGE);
    AT_REF->get_rot_time_range(first, last);
    EM_END();
}
void anim_track::init_tangents(bool loop)
{
    size_t need = (size_t)num_pos_keys * (sizeof(anim_pos_key) + 2 * sizeof(vector3)) + (size_t)num_rot_keys * 2 * sizeof(cquat) +
                  (size_t)num_scale_keys * (sizeof(anim_pos_key) + 2 * sizeof(vector3));
    if (need > RG_SNAP_BYTES / 2)
        RG_TRACE_ONLY(&M, F_INIT_TANGENTS, AT_REF->init_tangents(loop));   // too large for the snapshot: the C++ alone
    EM_BEGIN(F_INIT_TANGENTS, AT_REF->init_tangents(loop));
    rg_snap_add(&snap, "pos_keys", pos_keys, num_pos_keys * sizeof(anim_pos_key));
    rg_snap_add(&snap, "pos_aux_a", pos_aux_a, num_pos_keys * sizeof(vector3));
    rg_snap_add(&snap, "pos_aux_b", pos_aux_b, num_pos_keys * sizeof(vector3));
    rg_snap_add(&snap, "rot_aux_a", rot_aux_a, num_rot_keys * sizeof(cquat));
    rg_snap_add(&snap, "rot_aux_b", rot_aux_b, num_rot_keys * sizeof(cquat));
    rg_snap_add(&snap, "scale_keys", scale_keys, num_scale_keys * sizeof(anim_pos_key));
    rg_snap_add(&snap, "scale_aux_a", scale_aux_a, num_scale_keys * sizeof(vector3));
    rg_snap_add(&snap, "scale_aux_b", scale_aux_b, num_scale_keys * sizeof(vector3));
    EM_MID();
    rs_engine_misc_init_tangents(this, loop);
    EM_SWITCH(F_INIT_TANGENTS);
    AT_REF->init_tangents(loop);
    EM_END();
}
vector3 anim_track::get_position(int time)
{
    EM_BEGIN(F_GET_POSITION, AT_REF->get_position(time));
    EM_MID();
    vector3 r;
    rs_engine_misc_get_position(this, time, &r);
    EM_SWITCH(F_GET_POSITION);
    vector3 v = AT_REF->get_position(time);
    ck_v3(&k, "result", r, v);
    EM_END();
    return v;
}
quaternion anim_track::get_rotation(int time, bool squad)
{
    EM_BEGIN(F_GET_ROTATION, AT_REF->get_rotation(time, squad));
    EM_MID();
    quaternion r;
    rs_engine_misc_get_rotation(this, time, squad, &r);
    EM_SWITCH(F_GET_ROTATION);
    quaternion v = AT_REF->get_rotation(time, squad);
    rg_ck_floats(&k, "result", &r.x, &v.x, 4);
    EM_END();
    return v;
}
vector3 anim_track::get_scale(int time)
{
    EM_BEGIN(F_GET_SCALE, AT_REF->get_scale(time));
    EM_MID();
    vector3 r;
    rs_engine_misc_get_scale(this, time, &r);
    EM_SWITCH(F_GET_SCALE);
    vector3 v = AT_REF->get_scale(time);
    ck_v3(&k, "result", r, v);
    EM_END();
    return v;
}
float tcb_ease(float t, float ease_from, float ease_to)
{
    EM_BEGIN(F_TCB_EASE, cpp_tcb_ease(t, ease_from, ease_to));
    EM_MID();
    float r = rs_engine_misc_tcb_ease(t, ease_from, ease_to);
    EM_SWITCH(F_TCB_EASE);
    float v = cpp_tcb_ease(t, ease_from, ease_to);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
void anim_track::relocate(char *base)
{
    EM_BEGIN(F_TRACK_RELOCATE, AT_REF->relocate(base));
    rg_snap_add(&snap, "track", this, sizeof(anim_track));
    EM_MID();
    rs_engine_misc_track_relocate(this, base);
    EM_SWITCH(F_TRACK_RELOCATE);
    AT_REF->relocate(base);
    EM_END();
}

// bezier
int factorial(int n)
{
    EM_BEGIN(F_FACTORIAL, cpp_factorial(n));
    EM_MID();
    int r = rs_engine_misc_factorial(n);
    EM_SWITCH(F_FACTORIAL);
    int v = cpp_factorial(n);
    rg_ck_i(&k, "result", r, v);
    EM_END();
    return v;
}
void bezier::set_points(int n, vector3 **pts)
{
    EM_BEGIN(F_BEZIER_SET_POINTS, RG_CPP_REF(bezier_em_cpp, this)->set_points(n, pts));
    rg_snap_add(&snap, "bezier", this, sizeof(bezier));
    EM_MID();
    rs_engine_misc_bezier_set_points(this, n, pts);
    EM_SWITCH(F_BEZIER_SET_POINTS);
    RG_CPP_REF(bezier_em_cpp, this)->set_points(n, pts);
    EM_END();
}
float bezier::blend(int i, int n, float t)
{
    EM_BEGIN(F_BEZIER_BLEND, RG_CPP_REF(bezier_em_cpp, this)->blend(i, n, t));
    EM_MID();
    float r = rs_engine_misc_bezier_blend(this, i, n, t);
    EM_SWITCH(F_BEZIER_BLEND);
    float v = RG_CPP_REF(bezier_em_cpp, this)->blend(i, n, t);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
void bezier::eval(vector3 *out, float t)
{
    EM_BEGIN(F_BEZIER_EVAL, RG_CPP_REF(bezier_em_cpp, this)->eval(out, t));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_MID();
    rs_engine_misc_bezier_eval(this, out, t);
    EM_SWITCH(F_BEZIER_EVAL);
    RG_CPP_REF(bezier_em_cpp, this)->eval(out, t);
    EM_END();
}
void spline::set_points(int n, const vector3 *pts)
{
    EM_BEGIN(F_SPLINE_SET_POINTS, RG_CPP_REF(spline_em_cpp, this)->set_points(n, pts));
    rg_snap_add(&snap, "spline", this, sizeof(spline));
    EM_MID();
    rs_engine_misc_spline_set_points(this, n, pts);
    EM_SWITCH(F_SPLINE_SET_POINTS);
    RG_CPP_REF(spline_em_cpp, this)->set_points(n, pts);
    EM_END();
}
void spline::eval(vector3 *out, float t)
{
    EM_BEGIN(F_SPLINE_EVAL, RG_CPP_REF(spline_em_cpp, this)->eval(out, t));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_MID();
    rs_engine_misc_spline_eval(this, out, t);
    EM_SWITCH(F_SPLINE_EVAL);
    RG_CPP_REF(spline_em_cpp, this)->eval(out, t);
    EM_END();
}

// BitArray
int BitArray::get(int bit)
{
    EM_BEGIN(F_BITARRAY_GET, RG_CPP_REF(BitArray_em_cpp, this)->get(bit));
    EM_MID();
    int r = rs_engine_misc_bitarray_get(this, bit);
    EM_SWITCH(F_BITARRAY_GET);
    int v = RG_CPP_REF(BitArray_em_cpp, this)->get(bit);
    rg_ck_i(&k, "result", r, v);
    EM_END();
    return v;
}
void BitArray::free() { RG_TRACE_ONLY(&M, F_BITARRAY_FREE, RG_CPP_REF(BitArray_em_cpp, this)->free()); }

// floatmath
float frand()
{
    EM_BEGIN(F_FRAND, cpp_frand());
    rg_snap_rand(&snap);
    EM_MID();
    float r = rs_engine_misc_frand();
    EM_SWITCH(F_FRAND);
    float v = cpp_frand();
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
float frand_range(float lo, float hi)
{
    EM_BEGIN(F_FRAND_RANGE, cpp_frand_range(lo, hi));
    rg_snap_rand(&snap);
    EM_MID();
    float r = rs_engine_misc_frand_range(lo, hi);
    EM_SWITCH(F_FRAND_RANGE);
    float v = cpp_frand_range(lo, hi);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
float atan2_fast(float y, float x)
{
    EM_BEGIN(F_ATAN2_FAST, cpp_atan2_fast(y, x));
    EM_MID();
    float r = rs_engine_misc_atan2_fast(y, x);
    EM_SWITCH(F_ATAN2_FAST);
    float v = cpp_atan2_fast(y, x);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
float cross_2d(float ax, float ay, float bx, float by)
{
    EM_BEGIN(F_CROSS_2D, cpp_cross_2d(ax, ay, bx, by));
    EM_MID();
    float r = rs_engine_misc_cross_2d(ax, ay, bx, by);
    EM_SWITCH(F_CROSS_2D);
    float v = cpp_cross_2d(ax, ay, bx, by);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}

// ix
#define EM_CK_BOOL(call_rs, call_cpp)                                                                                  \
    EM_MID();                                                                                                          \
    bool r = call_rs;                                                                                                  \
    EM_SWITCH(k.f);                                                                                                    \
    bool v = call_cpp;                                                                                                 \
    rg_ck_i(&k, "result", r, v);                                                                                       \
    EM_END();                                                                                                          \
    return v
bool ix_ray_polygon(ix_hit *out, const vector3 *p, const vector3 *d, const vector3 *q, const vector3 *n)
{
    EM_BEGIN(F_IX_RAY_POLYGON, cpp_ix_ray_polygon(out, p, d, q, n));
    rg_snap_add(&snap, "out", out, sizeof(ix_hit));
    EM_CK_BOOL(rs_engine_misc_ix_ray_polygon(out, p, d, q, n), cpp_ix_ray_polygon(out, p, d, q, n));
}
bool ix_point_in_polygon(const vector3 *p, int n, vector3 **verts, plane *pl)
{
    EM_BEGIN(F_IX_POINT_IN_POLYGON, cpp_ix_point_in_polygon(p, n, verts, pl));
    EM_CK_BOOL(rs_engine_misc_ix_point_in_polygon(p, n, verts, pl), cpp_ix_point_in_polygon(p, n, verts, pl));
}
bool ix_sphere_polygon_plane(vector3 *out, const vector3 *p0, const vector3 *d, float r_, const vector3 *n, const vector3 *pp,
                             float *t, float *span)
{
    EM_BEGIN(F_IX_SPHERE_POLYGON_PLANE, cpp_ix_sphere_polygon_plane(out, p0, d, r_, n, pp, t, span));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    rg_snap_add(&snap, "t", t, sizeof(float));
    rg_snap_add(&snap, "span", span, sizeof(float));
    EM_CK_BOOL(rs_engine_misc_ix_sphere_polygon_plane(out, p0, d, r_, n, pp, t, span),
               cpp_ix_sphere_polygon_plane(out, p0, d, r_, n, pp, t, span));
}
bool ix_sphere_polygon_edge(vector3 *hit, const vector3 *p0, const vector3 *d, float r_, const vector3 *a, const vector3 *b,
                            float *t, float best)
{
    EM_BEGIN(F_IX_SPHERE_POLYGON_EDGE, cpp_ix_sphere_polygon_edge(hit, p0, d, r_, a, b, t, best));
    rg_snap_add(&snap, "hit", hit, sizeof(vector3));
    rg_snap_add(&snap, "t", t, sizeof(float));
    EM_CK_BOOL(rs_engine_misc_ix_sphere_polygon_edge(hit, p0, d, r_, a, b, t, best),
               cpp_ix_sphere_polygon_edge(hit, p0, d, r_, a, b, t, best));
}
bool ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r_, int n, vector3 **verts, float *t)
{
    EM_BEGIN(F_IX_SPHERE_POLYGON, cpp_ix_sphere_polygon(hit, p0, d, r_, n, verts, t));
    rg_snap_add(&snap, "hit", hit, sizeof(vector3));
    rg_snap_add(&snap, "t", t, sizeof(float));
    EM_CK_BOOL(rs_engine_misc_ix_sphere_polygon(hit, p0, d, r_, n, verts, t), cpp_ix_sphere_polygon(hit, p0, d, r_, n, verts, t));
}
bool ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out)
{
    EM_BEGIN(F_IX_RAY_PLANE, cpp_ix_ray_plane(ray, pl, out));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_CK_BOOL(rs_engine_misc_ix_ray_plane(ray, pl, out), cpp_ix_ray_plane(ray, pl, out));
}
bool ix_linesegment_boundingbox(const vector3 *mn, const vector3 *mx, const vector3 *a, const vector3 *b, vector3 *out)
{
    EM_BEGIN(F_IX_LINESEGMENT_BOUNDINGBOX, cpp_ix_linesegment_boundingbox(mn, mx, a, b, out));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_CK_BOOL(rs_engine_misc_ix_linesegment_boundingbox(mn, mx, a, b, out), cpp_ix_linesegment_boundingbox(mn, mx, a, b, out));
}
int ix_slab_clip(const vector3 *mn, const vector3 *mx, const vector3 *p)
{
    EM_BEGIN(F_IX_SLAB_CLIP, cpp_ix_slab_clip(mn, mx, p));
    EM_MID();
    int r = rs_engine_misc_ix_slab_clip(mn, mx, p);
    EM_SWITCH(F_IX_SLAB_CLIP);
    int v = cpp_ix_slab_clip(mn, mx, p);
    rg_ck_i(&k, "result", r, v);
    EM_END();
    return v;
}
bool seg2d_intersect(const vector2 *a, const vector2 *b, vector2 c, vector2 d)
{
    EM_BEGIN(F_SEG2D_INTERSECT, cpp_seg2d_intersect(a, b, c, d));
    EM_CK_BOOL(rs_engine_misc_seg2d_intersect(a, b, &c, &d), cpp_seg2d_intersect(a, b, c, d));
}
float ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    EM_BEGIN(F_IX_POINT_LINESEGMENT, cpp_ix_point_linesegment(p, a, b, closest));
    rg_snap_add(&snap, "closest", closest, sizeof(vector3));
    EM_MID();
    float r = rs_engine_misc_ix_point_linesegment(p, a, b, closest);
    EM_SWITCH(F_IX_POINT_LINESEGMENT);
    float v = cpp_ix_point_linesegment(p, a, b, closest);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}

// lfsr_cipher
void lfsr_cipher::set_key(const unsigned int *key)
{
    EM_BEGIN(F_LFSR_SET_KEY, RG_CPP_REF(lfsr_cipher_em_cpp, this)->set_key(key));
    rg_snap_add(&snap, "regs", regs, sizeof(regs));
    EM_MID();
    rs_engine_misc_lfsr_set_key(regs, key);
    EM_SWITCH(F_LFSR_SET_KEY);
    RG_CPP_REF(lfsr_cipher_em_cpp, this)->set_key(key);
    EM_END();
}
void lfsr_cipher::get_key(unsigned int *key)
{
    EM_BEGIN(F_LFSR_GET_KEY, RG_CPP_REF(lfsr_cipher_em_cpp, this)->get_key(key));
    rg_snap_add(&snap, "key", key, 3 * sizeof(unsigned int));
    EM_MID();
    rs_engine_misc_lfsr_get_key(regs, key);
    EM_SWITCH(F_LFSR_GET_KEY);
    RG_CPP_REF(lfsr_cipher_em_cpp, this)->get_key(key);
    EM_END();
}
void lfsr_cipher::crypt(void *buf, int len)
{
    if (len < 0 || (size_t)len > RG_SNAP_BYTES / 2)
        RG_TRACE_ONLY(&M, F_LFSR_CRYPT, RG_CPP_REF(lfsr_cipher_em_cpp, this)->crypt(buf, len));
    EM_BEGIN(F_LFSR_CRYPT, RG_CPP_REF(lfsr_cipher_em_cpp, this)->crypt(buf, len));
    rg_snap_add(&snap, "regs", regs, sizeof(regs));
    rg_snap_add(&snap, "buf", buf, (size_t)len);
    EM_MID();
    rs_engine_misc_lfsr_crypt(regs, buf, len);
    EM_SWITCH(F_LFSR_CRYPT);
    RG_CPP_REF(lfsr_cipher_em_cpp, this)->crypt(buf, len);
    EM_END();
}

// movement
extern float movement_rot_tau, movement_tau;
extern vector3 movement_max_vel, movement_max_rotvel, movement_rotvel, movement_turn_rate, movement_velocity, movement_turn_target;
extern bool movement_inited;
void movement_init(float max_vel, float max_rotvel, float a3, float a4)
{
    EM_BEGIN(F_MOVEMENT_INIT, cpp_movement_init(max_vel, max_rotvel, a3, a4));
    RG_SNAP_VAR(&snap, movement_max_vel);
    RG_SNAP_VAR(&snap, movement_max_rotvel);
    RG_SNAP_VAR(&snap, movement_rotvel);
    RG_SNAP_VAR(&snap, movement_turn_rate);
    RG_SNAP_VAR(&snap, movement_velocity);
    RG_SNAP_VAR(&snap, movement_turn_target);
    RG_SNAP_VAR(&snap, movement_tau);
    RG_SNAP_VAR(&snap, movement_rot_tau);
    RG_SNAP_VAR(&snap, movement_inited);
    EM_MID();
    rs_engine_misc_movement_init(max_vel, max_rotvel, a3, a4);
    EM_SWITCH(F_MOVEMENT_INIT);
    cpp_movement_init(max_vel, max_rotvel, a3, a4);
    EM_END();
}
void movement_read_controls(vector3 *pos, matrix *orient, float dt)
{
    RG_TRACE_ONLY(&M, F_MOVEMENT_READ_CONTROLS, cpp_movement_read_controls(pos, orient, dt));
}
void smooth_approach_exp(float tau, float target, float current, float dt, float *oc, float *od)
{
    EM_BEGIN(F_SMOOTH_APPROACH_EXP, cpp_smooth_approach_exp(tau, target, current, dt, oc, od));
    rg_snap_add(&snap, "out_current", oc, sizeof(float));
    rg_snap_add(&snap, "out_delta", od, sizeof(float));
    EM_MID();
    rs_engine_misc_smooth_approach_exp(tau, target, current, dt, oc, od);
    EM_SWITCH(F_SMOOTH_APPROACH_EXP);
    cpp_smooth_approach_exp(tau, target, current, dt, oc, od);
    EM_END();
}

// perlin
static void perlin_snap()
{
    RG_SNAP_VAR(&snap, perlin_needs_init);
    RG_SNAP_VAR(&snap, perlin_perm);
    RG_SNAP_VAR(&snap, perlin_g1);
    RG_SNAP_VAR(&snap, perlin_g2);
    RG_SNAP_VAR(&snap, perlin_g3);
    rg_snap_rand(&snap);
}
void perlin_init()
{
    EM_BEGIN(F_PERLIN_INIT, cpp_perlin_init());
    perlin_snap();
    EM_MID();
    rs_engine_misc_perlin_init();
    EM_SWITCH(F_PERLIN_INIT);
    cpp_perlin_init();
    EM_END();
}
void perlin_normalize2(float v[2])
{
    EM_BEGIN(F_PERLIN_NORMALIZE2, cpp_perlin_normalize2(v));
    rg_snap_add(&snap, "v", v, 2 * sizeof(float));
    EM_MID();
    rs_engine_misc_perlin_normalize2(v);
    EM_SWITCH(F_PERLIN_NORMALIZE2);
    cpp_perlin_normalize2(v);
    EM_END();
}
void perlin_normalize3(float v[3])
{
    EM_BEGIN(F_PERLIN_NORMALIZE3, cpp_perlin_normalize3(v));
    rg_snap_add(&snap, "v", v, 3 * sizeof(float));
    EM_MID();
    rs_engine_misc_perlin_normalize3(v);
    EM_SWITCH(F_PERLIN_NORMALIZE3);
    cpp_perlin_normalize3(v);
    EM_END();
}
float perlin_noise3(vector3 vec)
{
    EM_BEGIN(F_PERLIN_NOISE3, cpp_perlin_noise3(vec));
    if (perlin_needs_init)
        perlin_snap();
    EM_MID();
    float r = rs_engine_misc_perlin_noise3(&vec);
    EM_SWITCH(F_PERLIN_NOISE3);
    float v = cpp_perlin_noise3(vec);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}

// vif
static void vif_snap_all()
{
    RG_SNAP_VAR(&snap, vif_records);
    RG_SNAP_VAR(&snap, vif_particles);
    RG_SNAP_VAR(&snap, vif_particle_top);
    RG_SNAP_VAR(&snap, vif_data_top);
    RG_SNAP_VAR(&snap, vif_record_list);
    RG_SNAP_VAR(&snap, vif_particle_half);
    RG_SNAP_VAR(&snap, vif_particle_used);
}
void vif_compact_particles()
{
    EM_BEGIN(F_VIF_COMPACT_PARTICLES, cpp_vif_compact_particles());
    vif_snap_all();
    EM_MID();
    rs_engine_misc_vif_compact_particles();
    EM_SWITCH(F_VIF_COMPACT_PARTICLES);
    cpp_vif_compact_particles();
    EM_END();
}
void vif_emitter_spawn_point(vector3 *out, const vif_spawn_path *path, float t)
{
    EM_BEGIN(F_VIF_EMITTER_SPAWN_POINT, cpp_vif_emitter_spawn_point(out, path, t));
    rg_snap_add(&snap, "out", out, sizeof(vector3));
    EM_MID();
    rs_engine_misc_vif_emitter_spawn_point(out, path, t);
    EM_SWITCH(F_VIF_EMITTER_SPAWN_POINT);
    cpp_vif_emitter_spawn_point(out, path, t);
    EM_END();
}
void vif_records_reset()
{
    EM_BEGIN(F_VIF_RECORDS_RESET, cpp_vif_records_reset());
    RG_SNAP_VAR(&snap, vif_records);
    EM_MID();
    rs_engine_misc_vif_records_reset();
    EM_SWITCH(F_VIF_RECORDS_RESET);
    cpp_vif_records_reset();
    EM_END();
}
void vif_reset_all()
{
    EM_BEGIN(F_VIF_RESET_ALL, cpp_vif_reset_all());
    vif_snap_all();
    EM_MID();
    rs_engine_misc_vif_reset_all();
    EM_SWITCH(F_VIF_RESET_ALL);
    cpp_vif_reset_all();
    EM_END();
}
// The record's particles (the record's own range, static half or heap) and the record itself; the rand state.
static void vif_snap_record(vfx_inst21c *em)
{
    rg_snap_add(&snap, "record", em, sizeof(vfx_inst21c));
    if (em->particles && em->count)
        rg_snap_add(&snap, "particles", em->particles, em->count * sizeof(vif_particle));
}
void vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos, const matrix *orient, int unk0c)
{
    if ((size_t)em->count * sizeof(vif_particle) > RG_SNAP_BYTES / 2)   // too large for the snapshot: the C++ alone
        RG_TRACE_ONLY(&M, F_VIF_EMITTER_UPDATE, cpp_vif_emitter_update(em, rec, flag, pos, orient, unk0c));
    EM_BEGIN(F_VIF_EMITTER_UPDATE, cpp_vif_emitter_update(em, rec, flag, pos, orient, unk0c));
    vif_snap_record(em);
    rg_snap_rand(&snap);
    EM_MID();
    rs_engine_misc_vif_emitter_update(em, rec, flag, pos, orient, unk0c);
    EM_SWITCH(F_VIF_EMITTER_UPDATE);
    cpp_vif_emitter_update(em, rec, flag, pos, orient, unk0c);
    EM_END();
}
void vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec) { RG_TRACE_ONLY(&M, F_VIF_DRAW_PARTICLES, cpp_vif_draw_particles(em, rec)); }
vfx_inst21c *vif_instantiate_level(vfx_desc21c *desc, bool level)
{
    RG_TRACE_ONLY(&M, F_VIF_INSTANTIATE_LEVEL, cpp_vif_instantiate_level(desc, level));
}
void vif_record_release(vfx_inst21c *em, vfx_desc21c *desc)
{
    if ((size_t)em->count * sizeof(vif_particle) > RG_SNAP_BYTES / 2)
        RG_TRACE_ONLY(&M, F_VIF_RECORD_RELEASE, cpp_vif_record_release(em, desc));
    EM_BEGIN(F_VIF_RECORD_RELEASE, cpp_vif_record_release(em, desc));
    RG_SNAP_VAR(&snap, vif_records);
    RG_SNAP_VAR(&snap, vif_record_list);
    RG_SNAP_VAR(&snap, vif_data_top);
    vif_snap_record(em);
    EM_MID();
    rs_engine_misc_vif_record_release(em, desc);
    EM_SWITCH(F_VIF_RECORD_RELEASE);
    cpp_vif_record_release(em, desc);
    EM_END();
}
void vif_record_get_bounds(vfx_desc21c *rec, vector3 *centre, float *radius)
{
    EM_BEGIN(F_VIF_RECORD_GET_BOUNDS, cpp_vif_record_get_bounds(rec, centre, radius));
    rg_snap_add(&snap, "centre", centre, sizeof(vector3));
    rg_snap_add(&snap, "radius", radius, sizeof(float));
    EM_MID();
    rs_engine_misc_vif_record_get_bounds(rec, centre, radius);
    EM_SWITCH(F_VIF_RECORD_GET_BOUNDS);
    cpp_vif_record_get_bounds(rec, centre, radius);
    EM_END();
}
void vfx_desc21c::relocate(char *header_base)
{
    EM_BEGIN(F_VIF_DESC_RELOCATE, RG_CPP_REF(vfx_desc21c_em_cpp, this)->relocate(header_base));
    rg_snap_add(&snap, "desc", this, sizeof(vfx_desc21c));
    EM_MID();
    rs_engine_misc_vif_desc_relocate(this, header_base);
    EM_SWITCH(F_VIF_DESC_RELOCATE);
    RG_CPP_REF(vfx_desc21c_em_cpp, this)->relocate(header_base);
    EM_END();
}
void vfx_desc21c::load_bitmap(int flag) { RG_TRACE_ONLY(&M, F_VIF_DESC_LOAD_BITMAP, RG_CPP_REF(vfx_desc21c_em_cpp, this)->load_bitmap(flag)); }
float vif_curve__evaluate(const vif_curve *c, float t, bool reciprocal)
{
    EM_BEGIN(F_VIF_CURVE_EVALUATE, cpp_vif_curve__evaluate(c, t, reciprocal));
    EM_MID();
    float r = rs_engine_misc_vif_curve__evaluate(c, t, reciprocal);
    EM_SWITCH(F_VIF_CURVE_EVALUATE);
    float v = cpp_vif_curve__evaluate(c, t, reciprocal);
    rg_ck_f(&k, "result", r, v);
    EM_END();
    return v;
}
void reloc_ptr(void *p, char *base)
{
    EM_BEGIN(F_RELOC_PTR, cpp_reloc_ptr(p, base));
    rg_snap_add(&snap, "slot", p, 4);   // a PTR32 slot in the 64-bit build
    EM_MID();
    rs_engine_misc_reloc_ptr(p, base);
    EM_SWITCH(F_RELOC_PTR);
    cpp_reloc_ptr(p, base);
    EM_END();
}
#ifdef EM_CHECK_WRAPPER
// The difftest's check-wrapper test (not in the game): the glue's own counts.
extern "C" void engine_misc_check_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = 0;
    *diffs = 0;
    for (int f = 0; f < F_COUNT; f++) {
        *checks += M.checks[f];
        *diffs += M.diffs[f];
        if (M.diffs[f])
            fprintf(stderr, "glue: %s differs in %llu of %llu compared calls\n", fn_names[f], M.diffs[f], M.checks[f]);
    }
}
#endif
#endif // RUST_ENGINE_MISC_CHECK

#endif // !EM_SHIMS_ONLY
#endif // RUST_ENGINE_MISC
