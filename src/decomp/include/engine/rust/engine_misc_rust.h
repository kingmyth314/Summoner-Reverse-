// engine/rust/engine_misc_rust.h - the Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the module
// engine_misc (vsdk/console.cpp, vsdk/unnamed_anim_track_0x550660.cpp, vsdk/unnamed_bezier_0x558a30.cpp,
// vsdk/unnamed_bitarray_0x55bd80.cpp, vsdk/unnamed_floatmath_0x542500.cpp, vsdk/unnamed_ix_0x53ac20.cpp,
// vsdk/unnamed_lfsr_0x559db0.cpp, vsdk/unnamed_movement_0x531d20.cpp, vsdk/unnamed_perlin_0x546d00.cpp,
// vsdk/unnamed_vif_0x5329f0.cpp) also written in Rust (src/rust/pathfinding/src/engine_misc.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_ENGINE_MISC (tools/link-build.mjs --rust / --rust-check, clang
// x64). Notes: src/rust/notes/engine_misc.md.
//
// The window device (src/rust/notes/README.md, "Shared helpers"): with RUST_ENGINE_MISC each unit #defines the class
// name to the data-less derived class below (members) or the function name to its cpp_ name (free functions) around
// each ported definition, so the unchanged body becomes the C++ reference body; the public names are defined by
// modern/rust_engine_misc.cpp. Without RUST_ENGINE_MISC the units' preprocessed text is unchanged.
//
// console.cpp's two ported static functions (set_command_line, get_token) are called by C++ that stays C++
// (execute_command_line, process_command): under the define their declarations name the glue's public
// engine_misc_set_command_line / engine_misc_get_token, and the reference bodies lose `static` (cpp_engine_misc_*).
// The tokenizer's file statics stay console.cpp's; engine_misc_console_statics hands their addresses to the glue.
//
// ABI of the Rust exports (rs_engine_misc_*): `this` first, a by-value struct argument by pointer, a struct result
// through an out pointer as the last argument.
#ifndef ENGINE_RUST_ENGINE_MISC_RUST_H
#define ENGINE_RUST_ENGINE_MISC_RUST_H

#include <stddef.h>
#include "vsdk/math/vector.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/math/bezier.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/vfile/file.h"

#ifdef _WIN64
// The 64-bit layouts the Rust mirrors assume (src/rust/pathfinding/src/engine_misc.rs asserts the same numbers).
static_assert(sizeof(vector3) == 12 && sizeof(matrix) == 36 && sizeof(matrix43) == 48 && sizeof(quaternion) == 16 &&
                  sizeof(cquat) == 8 && sizeof(plane) == 16 && sizeof(ix_ray) == 24,
              "engine_misc_rust: math sizes");
static_assert(sizeof(anim_track) == 0x2c && offsetof(anim_track, pos_keys) == 8 && offsetof(anim_track, scale_aux_b) == 0x28,
              "engine_misc_rust: anim_track");
static_assert(sizeof(anim_pos_key) == 0x28 && sizeof(anim_rot_key) == 0x14 && offsetof(anim_rot_key, tangent) == 0xc,
              "engine_misc_rust: anim keys");
static_assert(sizeof(bezier) == 0xf4 && sizeof(spline) == 0x10c && offsetof(spline, num_points) == 0x108,
              "engine_misc_rust: bezier / spline");
static_assert(sizeof(BitArray) == 0xc && sizeof(lfsr_cipher) == 0xc, "engine_misc_rust: BitArray / lfsr_cipher");
static_assert(sizeof(vif_particle) == 0x30 && offsetof(vif_particle, next) == 0x1c && offsetof(vif_particle, prev) == 0x20,
              "engine_misc_rust: vif_particle");
static_assert(sizeof(vfx_inst21c) == 0xe8 && offsetof(vfx_inst21c, live) == 0x80 && offsetof(vfx_inst21c, free) == 0xb0 &&
                  offsetof(vfx_inst21c, next) == 0xe0 && offsetof(vfx_inst21c, ci) == 0x6c,
              "engine_misc_rust: vfx_inst21c");
static_assert(sizeof(vfx_desc21c) == 0x21c && offsetof(vfx_desc21c, force_curve) == 0x90 &&
                  offsetof(vfx_desc21c, path) == 0x158 && offsetof(vfx_desc21c, bitmap_name) == 0x70,
              "engine_misc_rust: vfx_desc21c");
static_assert(sizeof(vif_curve) == 0x64 && sizeof(vif_spawn_path) == 0xc4, "engine_misc_rust: vif curves");
#endif

// ---- The reference classes and names (the units' bodies under RUST_ENGINE_MISC) -------------------------------------

// anim_track (vsdk/unnamed_anim_track_0x550660.cpp): every member of the unit.
struct anim_track_em_cpp : ::anim_track {
    void calc_pos_controls(int key);
    void calc_rot_tangents(int key, bool loop);
    void calc_scale_controls(int key);
    void eval_scale_bezier(vector3 *out, int k0, int k1, float t);
    void get_rot_time_range(int *first, int *last);
    void init_tangents(bool loop);
    vector3 get_position(int time);
    quaternion get_rotation(int time, bool squad);
    vector3 get_scale(int time);
    void relocate(char *base);
};
float cpp_tcb_ease(float t, float ease_from, float ease_to);

// bezier unit: the members with a caller in the source (the constructors stay public).
struct bezier_em_cpp : ::bezier {
    void set_points(int n, vector3 **pts);
    float blend(int i, int n, float t);
    void eval(vector3 *out, float t);
};
struct spline_em_cpp : ::spline {
    void set_points(int n, const vector3 *pts);
    void eval(vector3 *out, float t);
};
int cpp_factorial(int n);

// BitArray: the two members with a caller (get: the vfx meshes and lights; free: the destructor).
struct BitArray_em_cpp : ::BitArray {
    int get(int bit);
    void free();
};

// floatmath.
float cpp_frand();
float cpp_frand_range(float lo, float hi);
float cpp_atan2_fast(float y, float x);
float cpp_cross_2d(float ax, float ay, float bx, float by);

// ix.
bool cpp_ix_ray_polygon(ix_hit *out, const vector3 *p, const vector3 *d, const vector3 *q, const vector3 *n);
bool cpp_ix_point_in_polygon(const vector3 *p, int n, vector3 **verts, plane *pl);
bool cpp_ix_sphere_polygon_plane(vector3 *out, const vector3 *p0, const vector3 *d, float r, const vector3 *n,
                                 const vector3 *pp, float *t, float *span);
bool cpp_ix_sphere_polygon_edge(vector3 *hit, const vector3 *p0, const vector3 *d, float r, const vector3 *a,
                                const vector3 *b, float *t, float best);
bool cpp_ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r, int n, vector3 **verts, float *t);
bool cpp_ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out);
bool cpp_ix_linesegment_boundingbox(const vector3 *min, const vector3 *max, const vector3 *a, const vector3 *b,
                                    vector3 *out);
int cpp_ix_slab_clip(const vector3 *min, const vector3 *max, const vector3 *p);
bool cpp_seg2d_intersect(const vector2 *a, const vector2 *b, vector2 c, vector2 d);
float cpp_ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest);

// lfsr_cipher.
struct lfsr_cipher_em_cpp : ::lfsr_cipher {
    void set_key(const unsigned int *key);
    void get_key(unsigned int *key);
    void crypt(void *buf, int len);
};

// movement.
void cpp_movement_init(float max_vel, float max_rotvel, float a3, float a4);
void cpp_movement_read_controls(vector3 *pos, matrix *orient, float dt);
void cpp_smooth_approach_exp(float tau, float target, float current, float dt, float *out_current, float *out_delta);

// perlin.
void cpp_perlin_init();
void cpp_perlin_normalize2(float v[2]);
void cpp_perlin_normalize3(float v[3]);
float cpp_perlin_noise3(vector3 vec);

// vif.
void cpp_vif_compact_particles();
void cpp_vif_emitter_spawn_point(vector3 *out, const vif_spawn_path *path, float t);
void cpp_vif_records_reset();
void cpp_vif_reset_all();
void cpp_vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos, const matrix *orient,
                            int unk0c);
void cpp_vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec);
vfx_inst21c *cpp_vif_instantiate_level(vfx_desc21c *desc, bool level);
void cpp_vif_record_release(vfx_inst21c *em, vfx_desc21c *desc);
void cpp_vif_record_get_bounds(vfx_desc21c *rec, vector3 *centre, float *radius);
float cpp_vif_curve__evaluate(const vif_curve *c, float t, bool reciprocal);
void cpp_reloc_ptr(void *p, char *base);
struct vfx_desc21c_em_cpp : ::vfx_desc21c {
    void relocate(char *header_base);
    void load_bitmap(int flag);
};

// console.
void engine_misc_set_command_line(char *line);      // the public names (modern/rust_engine_misc.cpp)
void engine_misc_get_token();
void cpp_engine_misc_set_command_line(char *line);  // the reference bodies (console.cpp)
void cpp_engine_misc_get_token();
void cpp_print_to_console(const char *text, int flags);
void cpp_init_char_types(int arg);
void cpp_console_set_font(int font);
void cpp_load_script(const char *name);
// The addresses of console.cpp's tokenizer statics (the data stays there).
struct engine_misc_console_vars {
    const char **command_line_cursor;
    char *token;                 // [128]
    char **token_write_ptr;
    int *token_type;
    int *char_types;             // [256]
    char *current_char;
    char *lowercase_token;       // [128]
    bool *char_types_initialized;
    int *console_font;
};
extern "C" void engine_misc_console_statics(engine_misc_console_vars *v);

#endif // ENGINE_RUST_ENGINE_MISC_RUST_H
