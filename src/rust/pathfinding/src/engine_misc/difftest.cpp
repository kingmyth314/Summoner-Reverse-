// The engine_misc module's differential test (Rust port round 7, 2026-12-16; src/rust/notes/engine_misc.md). Built by
// tools/rust-engine_misc-difftest.mjs with the ten C++ units as the plain 64-bit build compiles them (console.cpp with
// RUST_ENGINE_MISC: its reference bodies, the public names forwarded below), the vector, quaternion and matrix units,
// the glue's shims (EM_SHIMS_ONLY) and the Rust module alone. Each row runs a function on random inputs through the
// C++ and the Rust from the same state and compares every output bit for bit (NaN equal to NaN).
//
//   rust-engine_misc-difftest.exe [cases (20000)] [seed (1)]      EM_ONLY=<row> runs one row.
// Not original code.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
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
#include "vsdk/os/console.h"
#include "vsdk/os/key.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/frametime.h"
#include "vsdk/ui/ui.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/linefile.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "summoner/unnamed_input_0x4343a0.h"
#include "engine/rust/engine_misc_rust.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
void smooth_approach_exp(float tau, float target, float current, float dt, float *out_current, float *out_delta);
void vif_records_reset();
void vif_reset_all();

// ---- The Rust exports ---------------------------------------------------------------------------------------------------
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
bool rs_engine_misc_ix_sphere_polygon(vector3 *hit, const vector3 *p0, const vector3 *d, float r, int n, vector3 **verts, float *t);
bool rs_engine_misc_ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out);
bool rs_engine_misc_ix_linesegment_boundingbox(const vector3 *mn, const vector3 *mx, const vector3 *a, const vector3 *b, vector3 *out);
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
void rs_engine_misc_vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos, const matrix *orient, int unk0c);
void rs_engine_misc_vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec);
vfx_inst21c *rs_engine_misc_vif_instantiate_level(vfx_desc21c *desc, bool level);
void rs_engine_misc_vif_record_release(vfx_inst21c *em, vfx_desc21c *desc);
void rs_engine_misc_vif_record_get_bounds(vfx_desc21c *rec, vector3 *centre, float *radius);
void rs_engine_misc_vif_desc_relocate(vfx_desc21c *d, char *base);
void rs_engine_misc_vif_desc_load_bitmap(vfx_desc21c *d, int flag);
float rs_engine_misc_vif_curve__evaluate(const vif_curve *c, float t, bool reciprocal);
void rs_engine_misc_reloc_ptr(void *p, char *base);
}

// ---- console.cpp's public names (the unit is compiled with RUST_ENGINE_MISC: its bodies are the cpp_ references) --------
#ifndef EM_CHECK_WRAPPER
void engine_misc_set_command_line(char *line) { cpp_engine_misc_set_command_line(line); }
void engine_misc_get_token() { cpp_engine_misc_get_token(); }
void print_to_console(const char *text, int flags) { cpp_print_to_console(text, flags); }
void init_char_types(int arg) { cpp_init_char_types(arg); }
void console_set_font(int font) { cpp_console_set_font(font); }
void load_script(const char *name) { cpp_load_script(name); }
#else
extern "C" void engine_misc_check_totals(unsigned long long *checks, unsigned long long *diffs);
#endif

// ---- Stand-ins for the rest of the game ------------------------------------------------------------------------------------
char string_buffer[4096];
float reported_frametime = 1.0f / 30.0f;
ui_gadget *ui_current_gadget;
static int test_gadget_type;
int ui_gadget::get_type() { return test_gadget_type; }
static float key_times[256];
static int key_downs[256];
float key_down_time(int key) { return key_times[key & 0xff]; }
bool key_is_down(int key) { return key_downs[key & 0xff] != 0; }
matrix43 character_instance::compute_bone_matrix(int bone)
{
    matrix43 m;
    unsigned s = (unsigned)(size_t)this * 2654435761u + (unsigned)bone * 40503u;
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 3; j++) {
            s = s * 1103515245u + 12345u;
            m.m[i][j] = (float)((int)(s >> 8) % 2000 - 1000) / 250.0f;
        }
    return m;
}
// The gr calls, logged (vif_draw_particles).
static unsigned gr_log_hash;
static int gr_log_n;
static void gr_log(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        gr_log_hash = (gr_log_hash ^ b[i]) * 16777619u;
    gr_log_n++;
}
void gr_set_color(int r, int g, int b, int a) { int v[4] = { r, g, b, a }; gr_log(v, sizeof v); }
void gr_set_texture(int bm, int bm2) { int v[2] = { bm, bm2 }; gr_log(v, sizeof v); }
bool gr_bitmap_3d(vector3 *pos, float angle, float size, gr::Mode mode)
{
    float v[5] = { pos->x, pos->y, pos->z, angle, size };
    gr_log(v, sizeof v);
    gr_log(&mode, sizeof mode);
    return true;
}
int bm_load(const char *name, int path_id, int unk)
{
    unsigned h = 5381;
    for (const char *p = name; p && *p; p++)
        h = h * 33 + (unsigned char)*p;
    if (unk == 7)
        return 0;   // the retry path
    return (int)(h % 1000) + unk * 3 + path_id;
}
// LineFile and the files of load_script.
static const char *script_lines[16];
static int script_n, script_at;
static char script_opened[1024];
LineFile *LineFile_open(const char *name, int buffer_size)
{
    strncpy(script_opened, name, sizeof script_opened - 1);
    if (strstr(name, "missing"))
        return NULL;
    script_at = 0;
    return (LineFile *)operator new(64);
}
char *LineFile::read_line(char *buf, int size)
{
    if (script_at >= script_n)
        return NULL;
    strncpy(buf, script_lines[script_at++], size - 1);
    buf[size - 1] = 0;
    return buf;
}
void LineFile::close() {}
LineFile::~LineFile() {}
char *file_get_full_dir(int path_id, char *out)
{
    strcpy(out, "C:\\game");
    return out;
}
void trim_whitespace(char *dest, const char *src, int max_length)
{
    while (*src == ' ')
        src++;
    size_t n = strlen(src);
    while (n && src[n - 1] == ' ')
        n--;
    memmove(dest, src, n);
    dest[n] = 0;
}
void *NoRlsAllocPool::Alloc(int n) { return malloc(n); }
// The clip unit's box helpers (ix_sphere_polygon's swept box): the box of two points, grown by a vector. Without them
// (link stubs) the box stayed empty and the row never reached a hit (the first mutant run, 2026-12-16).
void bbox_from_points(vector3 *mins, vector3 *maxs, const vector3 *a, const vector3 *b)
{
    mins->x = a->x < b->x ? a->x : b->x, maxs->x = a->x < b->x ? b->x : a->x;
    mins->y = a->y < b->y ? a->y : b->y, maxs->y = a->y < b->y ? b->y : a->y;
    mins->z = a->z < b->z ? a->z : b->z, maxs->z = a->z < b->z ? b->z : a->z;
}
void bbox_expand_by_vector(vector3 *mins, vector3 *maxs, const vector3 *d)
{
    if (d->x < 0) mins->x += d->x; else maxs->x += d->x;
    if (d->y < 0) mins->y += d->y; else maxs->y += d->y;
    if (d->z < 0) mins->z += d->z; else maxs->z += d->z;
}

// A console command that logs its calls (load_script runs it).
static unsigned cmd_log_hash;
static int cmd_log_n;
static void cmd_emtest()
{
    if (calling_a_command_function) {
        cmd_log_n++;
        for (const char *p = rest_of_command_line; *p; p++)
            cmd_log_hash = (cmd_log_hash ^ (unsigned char)*p) * 16777619u;
    }
}
static console_command ccmd_emtest("emtest", "difftest", cmd_emtest);

// ---- Random inputs ---------------------------------------------------------------------------------------------------
static unsigned long long rng = 1;
static unsigned rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return (unsigned)(rng >> 16); }
static int irange(int lo, int hi) { return lo + (int)(rnd() % (unsigned)(hi - lo + 1)); }
static float frnd(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static float fspecial()
{
    switch (rnd() % 40) {
    case 0: return 0.0f;
    case 1: return -0.0f;
    case 2: return NAN;
    case 3: return INFINITY;
    case 4: return 1e-20f;
    case 5: return 3e30f;
    case 6: return (float)irange(-5, 5);
    case 7: return frnd(-1e4f, 1e4f);
    }
    return frnd(-10.0f, 10.0f);
}
static vector3 v3rnd() { return vector3(fspecial(), fspecial(), fspecial()); }
static vector3 v3sane(float r = 10.0f) { return vector3(frnd(-r, r), frnd(-r, r), frnd(-r, r)); }
static bool feq(float a, float b)
{
    unsigned x, y;
    memcpy(&x, &a, 4);
    memcpy(&y, &b, 4);
    return x == y || (a != a && b != b);
}
static bool v3eq(const vector3 &a, const vector3 &b) { return feq(a.x, b.x) && feq(a.y, b.y) && feq(a.z, b.z); }
// Byte compare where 4-byte words that are both NaN floats count as equal.
static bool memeq_nan(const void *a, const void *b, size_t n)
{
    const unsigned char *p = (const unsigned char *)a, *q = (const unsigned char *)b;
    size_t i = 0;
    for (; i + 4 <= n; i += 4) {
        float x, y;
        memcpy(&x, p + i, 4);
        memcpy(&y, q + i, 4);
        if (memcmp(p + i, q + i, 4) && !(x != x && y != y))
            return false;
    }
    return memcmp(p + i, q + i, n - i) == 0;
}
static void rand_seed(unsigned s)
{
    repro_rand_state st = { s, 0, 0 };
    repro_rand_set(&st);
}
static unsigned rand_state()
{
    repro_rand_state st;
    repro_rand_get(&st);
    return st.holdrand;
}

// A low arena (PTR32 fields need addresses below 4 GB).
static unsigned char *arena, *arena_top;
static void *low_alloc(size_t n)
{
    if (!arena) {
        for (size_t a = 0x10000000; !arena && a < 0x70000000; a += 0x1000000)
            arena = (unsigned char *)VirtualAlloc((void *)a, 64 << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        arena_top = arena;
    }
    n = (n + 15) & ~(size_t)15;
    void *p = arena_top;
    arena_top += n;
    if (arena_top > arena + (64 << 20)) {
        fprintf(stderr, "arena full\n");
        exit(3);
    }
    return p;
}
static void low_reset() { arena_top = arena; }

// ---- The rows ------------------------------------------------------------------------------------------------------------
static int cases_n = 20000;
static const char *only;
static int total_diffs;
static int row_diffs, row_cases;
static const char *row_name;
static char first_diff[300];
static bool row_on(const char *name)
{
    return !only || !strcmp(only, name);
}
static void row_begin(const char *name)
{
    row_name = name;
    row_diffs = row_cases = 0;
    first_diff[0] = 0;
}
static void row_check(bool same, const char *fmt = "", ...)
{
    row_cases++;
    if (!same) {
        if (!row_diffs) {
            va_list ap;
            va_start(ap, fmt);
            vsnprintf(first_diff, sizeof first_diff, fmt, ap);
            va_end(ap);
        }
        row_diffs++;
    }
}
static void row_end()
{
    fprintf(stderr, "%-32s %7d cases %7d differences%s%s\n", row_name, row_cases, row_diffs, row_diffs ? "  first: " : "", first_diff);
    total_diffs += row_diffs;
}
#define ROW(name) for (bool _r = row_on(name) && (row_begin(name), true); _r; _r = false, row_end())

// console
static engine_misc_console_vars cv;
struct console_state {
    const char *cursor;
    char token[128], lower[128];
    char *wp;
    int type;
    char cc;
};
static void cs_save(console_state *s)
{
    s->cursor = *cv.command_line_cursor;
    memcpy(s->token, cv.token, 128);
    memcpy(s->lower, cv.lowercase_token, 128);
    s->wp = *cv.token_write_ptr;
    s->type = *cv.token_type;
    s->cc = *cv.current_char;
}
static void cs_load(const console_state *s)
{
    *cv.command_line_cursor = s->cursor;
    memcpy(cv.token, s->token, 128);
    memcpy(cv.lowercase_token, s->lower, 128);
    *cv.token_write_ptr = s->wp;
    *cv.token_type = s->type;
    *cv.current_char = s->cc;
}
static bool cs_eq(const console_state *a, const console_state *b)
{
    return a->cursor == b->cursor && !memcmp(a->token, b->token, 128) && !memcmp(a->lower, b->lower, 128) && a->wp == b->wp &&
           a->type == b->type && a->cc == b->cc;
}
static void random_line(char *buf, int maxlen)
{
    static const char set[] = "abcXYZ019 .-+_\"\t,;:$?!=/\\()AqZ";
    int n = irange(0, maxlen);
    for (int i = 0; i < n; i++)
        buf[i] = set[rnd() % (sizeof set - 1)];
    buf[n] = 0;
}
static void test_console()
{
    engine_misc_console_statics(&cv);
    ROW("init_char_types") {
        for (int c = 0; c < 200; c++) {
            int before[256];
            for (int i = 0; i < 256; i++)
                cv.char_types[i] = before[i] = irange(0, 4);
            *cv.current_char = 'q';
            *cv.char_types_initialized = (c % 10) == 0;
            init_char_types(c);
            int a[256];
            memcpy(a, cv.char_types, sizeof a);
            char ac = *cv.current_char;
            memcpy(cv.char_types, before, sizeof before);
            *cv.current_char = 'q';
            rs_engine_misc_init_char_types(c);
            row_check(!memcmp(a, cv.char_types, sizeof a) && ac == *cv.current_char, "case %d", c);
        }
        *cv.char_types_initialized = false;
    }
    cpp_init_char_types(0);
    ROW("console_set_font") {
        for (int c = 0; c < 100; c++) {
            int f = (int)rnd();
            *cv.console_font = 1;
            console_set_font(f);
            int a = *cv.console_font;
            *cv.console_font = 1;
            rs_engine_misc_console_set_font(f);
            row_check(a == *cv.console_font);
        }
    }
    ROW("print_to_console") {
        for (int c = 0; c < 100; c++) {
            int f0 = *cv.console_font;
            print_to_console("x", c);
            int a = *cv.console_font;
            *cv.console_font = f0;
            rs_engine_misc_print_to_console("x", c);
            row_check(a == *cv.console_font);
        }
    }
    static char line[200], line2[200];
    ROW("set_command_line") {
        for (int c = 0; c < cases_n / 10; c++) {
            random_line(line, 100);
            console_state s0, a, b;
            cs_save(&s0);
            engine_misc_set_command_line(line);
            cs_save(&a);
            cs_load(&s0);
            rs_engine_misc_set_command_line(line);
            cs_save(&b);
            row_check(cs_eq(&a, &b), "line '%s'", line);
        }
    }
    ROW("get_token") {
        for (int c = 0; c < cases_n / 10; c++) {
            random_line(line, 100);
            strcpy(line2, line);
            console_state s0, a, b;
            cs_save(&s0);
            bool same = true;
            // the whole line token by token, the two sides alternately on the same state
            cpp_engine_misc_set_command_line(line);
            for (int k = 0; k < 60 && same; k++) {
                console_state before;
                cs_save(&before);
                engine_misc_get_token();
                cs_save(&a);
                cs_load(&before);
                rs_engine_misc_get_token();
                cs_save(&b);
                same = cs_eq(&a, &b);
                if (a.type == TOKEN_END)
                    break;
            }
            row_check(same, "line '%s'", line2);
            cs_load(&s0);
        }
    }
    ROW("load_script") {
        static const char *pool[] = { "emtest a b", "// emtest no", "/* start", "emtest inside", "end */", "  emtest   x  ",
                                      "", "nosuchcommand 1", "emtest \"q q\"", "/* a */", "emtest z" };
        for (int c = 0; c < 300; c++) {
            script_n = irange(0, 12);
            for (int i = 0; i < script_n; i++)
                script_lines[i] = pool[rnd() % (sizeof pool / sizeof pool[0])];
            const char *name = (c % 7) == 0 ? "missing.x" : (c % 3) ? "test.vcs" : "dir.name/sub";
            cmd_log_hash = 0;
            cmd_log_n = 0;
            memset(string_buffer, 0, 256);
            load_script(name);
            unsigned h = cmd_log_hash;
            int n = cmd_log_n;
            char sb[256], op[1024];
            memcpy(sb, string_buffer, sizeof sb);
            strcpy(op, script_opened);
            cmd_log_hash = 0;
            cmd_log_n = 0;
            memset(string_buffer, 0, 256);
            rs_engine_misc_load_script(name);
            row_check(h == cmd_log_hash && n == cmd_log_n && !memcmp(sb, string_buffer, sizeof sb) && !strcmp(op, script_opened),
                      "case %d", c);
        }
    }
}

// anim_track
struct track_set {
    anim_track t;
};
static void make_track(anim_track *t, int np, int nr, int ns, bool sane)
{
    memset(t, 0, sizeof *t);
    t->num_pos_keys = (ushort)np;
    t->num_rot_keys = (ushort)nr;
    t->num_scale_keys = (ushort)ns;
    anim_pos_key *pk = (anim_pos_key *)low_alloc((np + 1) * sizeof(anim_pos_key));
    anim_rot_key *rk = (anim_rot_key *)low_alloc((nr + 2) * sizeof(anim_rot_key));
    anim_pos_key *sk = (anim_pos_key *)low_alloc((ns + 1) * sizeof(anim_pos_key));
    int time = irange(-100, 100);
    for (int i = 0; i < np + 1; i++) {
        time += irange(sane ? 1 : 0, 400);
        pk[i].time = time;
        pk[i].pos = sane ? v3sane() : v3rnd();
        pk[i].in = sane ? v3sane() : v3rnd();
        pk[i].out = sane ? v3sane() : v3rnd();
    }
    time = irange(-100, 100);
    for (int i = 0; i < nr + 2; i++) {
        time += irange(sane ? 1 : 0, 400);
        rk[i].time = time;
        float x = frnd(-1, 1), y = frnd(-1, 1), z = frnd(-1, 1), w = frnd(-1, 1);
        float l = sqrtf(x * x + y * y + z * z + w * w) + 1e-3f;
        rk[i].q.x = (short)(x / l * 16383);
        rk[i].q.y = (short)(y / l * 16383);
        rk[i].q.z = (short)(z / l * 16383);
        rk[i].q.w = (short)(w / l * 16383);
        for (int j = 0; j < 3; j++)
            rk[i].tangent[j] = (signed char)irange(-127, 127);
        rk[i].ease_in = (signed char)irange(sane ? 0 : -127, 127);
        rk[i].ease_out = (signed char)irange(sane ? 0 : -127, 127);
    }
    time = irange(-100, 100);
    for (int i = 0; i < ns + 1; i++) {
        time += irange(sane ? 1 : 0, 400);
        sk[i].time = time;
        sk[i].pos = sane ? v3sane() : v3rnd();
        sk[i].in = v3sane();
        sk[i].out = v3sane();
    }
    t->pos_keys = pk;
    t->rot_keys = rk;
    t->scale_keys = sk;
    t->pos_aux_a = (vector3 *)low_alloc((np + 1) * sizeof(vector3));
    t->pos_aux_b = (vector3 *)low_alloc((np + 1) * sizeof(vector3));
    t->rot_aux_a = (cquat *)low_alloc((nr + 2) * sizeof(cquat));
    t->rot_aux_b = (cquat *)low_alloc((nr + 2) * sizeof(cquat));
    t->scale_aux_a = (vector3 *)low_alloc((ns + 1) * sizeof(vector3));
    t->scale_aux_b = (vector3 *)low_alloc((ns + 1) * sizeof(vector3));
    for (int i = 0; i < nr + 2; i++) {
        t->rot_aux_a[i] = rk[(i + 1) % (nr + 2)].q;
        t->rot_aux_b[i] = rk[(i + 2) % (nr + 2)].q;
    }
}
// A deep copy (the arrays copied into the arena).
static void copy_track(anim_track *dst, const anim_track *s)
{
    *dst = *s;
    int np = s->num_pos_keys + 1, nr = s->num_rot_keys + 2, ns = s->num_scale_keys + 1;
#define CP(f, n, T) do { dst->f = (T *)low_alloc((n) * sizeof(T)); memcpy(dst->f, s->f, (n) * sizeof(T)); } while (0)
    CP(pos_keys, np, anim_pos_key);
    CP(rot_keys, nr, anim_rot_key);
    CP(scale_keys, ns, anim_pos_key);
    CP(pos_aux_a, np, vector3);
    CP(pos_aux_b, np, vector3);
    CP(rot_aux_a, nr, cquat);
    CP(rot_aux_b, nr, cquat);
    CP(scale_aux_a, ns, vector3);
    CP(scale_aux_b, ns, vector3);
#undef CP
}
static bool tracks_eq(const anim_track *a, const anim_track *b)
{
    int np = a->num_pos_keys + 1, nr = a->num_rot_keys + 2, ns = a->num_scale_keys + 1;
    return memeq_nan(a->pos_keys, b->pos_keys, np * sizeof(anim_pos_key)) && memeq_nan(a->rot_keys, b->rot_keys, nr * sizeof(anim_rot_key)) &&
           memeq_nan(a->scale_keys, b->scale_keys, ns * sizeof(anim_pos_key)) && memeq_nan(a->pos_aux_a, b->pos_aux_a, np * 12) &&
           memeq_nan(a->pos_aux_b, b->pos_aux_b, np * 12) && !memcmp(a->rot_aux_a, b->rot_aux_a, nr * 8) &&
           !memcmp(a->rot_aux_b, b->rot_aux_b, nr * 8) && memeq_nan(a->scale_aux_a, b->scale_aux_a, ns * 12) &&
           memeq_nan(a->scale_aux_b, b->scale_aux_b, ns * 12);
}
static void test_anim()
{
    ROW("tcb_ease") {
        for (int c = 0; c < cases_n; c++) {
            float t = (c % 9) == 0 ? (float)(c % 2) : (rnd() % 7 ? frnd(0, 1) : fspecial());
            float a = rnd() % 5 ? frnd(0, 1) : fspecial(), b = rnd() % 5 ? frnd(0, 1) : fspecial();
            float x = tcb_ease(t, a, b), y = rs_engine_misc_tcb_ease(t, a, b);
            row_check(feq(x, y), "%a %a %a: %a %a", t, a, b, x, y);
        }
    }
    const char *rows[] = { "anim_track::get_position", "anim_track::get_scale", "anim_track::get_rotation", "anim_track::eval_scale_bezier",
                           "anim_track::get_rot_time_range", "anim_track::calc_pos_controls", "anim_track::calc_scale_controls",
                           "anim_track::calc_rot_tangents", "anim_track::init_tangents", "anim_track::relocate" };
    for (int r = 0; r < 10; r++) {
        ROW(rows[r]) {
            for (int c = 0; c < cases_n / 20; c++) {
                low_reset();
                bool sane = rnd() % 4 != 0;
                int np = irange(r == 0 ? 0 : 1, 10), nr = irange(r == 2 ? 0 : 2, 10), ns = irange(r == 1 ? 0 : 1, 10);
                anim_track t, u;
                make_track(&t, np, nr, ns, sane);
                copy_track(&u, &t);
                bool loop = rnd() & 1;
                switch (r) {
                case 0:
                case 1:
                case 2:
                    for (int k = 0; k < 20; k++) {
                        int lo = t.pos_keys[0].time - 50, hi = t.pos_keys[np > 0 ? np - 1 : 0].time + 50;
                        if (r == 1)
                            lo = t.scale_keys[0].time - 50, hi = t.scale_keys[ns > 0 ? ns - 1 : 0].time + 50;
                        if (r == 2)
                            lo = t.rot_keys[0].time - 50, hi = t.rot_keys[nr > 0 ? nr - 1 : 0].time + 50;
                        int time = irange(lo, hi);
                        if (r == 0) {
                            vector3 x = t.get_position(time), y;
                            rs_engine_misc_get_position(&t, time, &y);
                            row_check(v3eq(x, y), "np %d time %d", np, time);
                        } else if (r == 1) {
                            vector3 x = t.get_scale(time), y;
                            rs_engine_misc_get_scale(&t, time, &y);
                            row_check(v3eq(x, y), "ns %d time %d", ns, time);
                        } else {
                            quaternion x = t.get_rotation(time, loop), y;
                            rs_engine_misc_get_rotation(&t, time, loop, &y);
                            row_check(feq(x.x, y.x) && feq(x.y, y.y) && feq(x.z, y.z) && feq(x.w, y.w), "nr %d time %d squad %d", nr, time, loop);
                        }
                    }
                    break;
                case 3: {
                    int k0 = irange(-1, ns - 1), k1 = irange(0, ns);
                    float f = rnd() % 5 ? frnd(0, 1) : fspecial();
                    vector3 x(1, 2, 3), y(1, 2, 3);
                    t.eval_scale_bezier(&x, k0, k1, f);
                    rs_engine_misc_eval_scale_bezier(&t, &y, k0, k1, f);
                    row_check(v3eq(x, y), "k0 %d k1 %d f %a", k0, k1, f);
                    break;
                }
                case 4: {
                    int a = 7, b = 8, x = 7, y = 8;
                    t.get_rot_time_range(&a, &b);
                    rs_engine_misc_get_rot_time_range(&t, &x, &y);
                    row_check(a == x && b == y);
                    break;
                }
                case 5:
                case 6:
                case 7: {
                    int key = irange(0, (r == 5 ? np : r == 6 ? ns : nr) - 1);
                    if (r == 5) {
                        t.calc_pos_controls(key);
                        rs_engine_misc_calc_pos_controls(&u, key);
                    } else if (r == 6) {
                        t.calc_scale_controls(key);
                        rs_engine_misc_calc_scale_controls(&u, key);
                    } else {
                        t.calc_rot_tangents(key, loop);
                        rs_engine_misc_calc_rot_tangents(&u, key, loop);
                    }
                    row_check(tracks_eq(&t, &u), "key %d n %d/%d/%d", key, np, nr, ns);
                    break;
                }
                case 8:
                    t.init_tangents(loop);
                    rs_engine_misc_init_tangents(&u, loop);
                    row_check(tracks_eq(&t, &u), "n %d/%d/%d loop %d", np, nr, ns, loop);
                    break;
                case 9: {
                    anim_track a = t, b = t;
                    unsigned *ap = (unsigned *)&a.pos_keys;
                    for (int i = 0; i < 9; i++)
                        ap[i] = (rnd() % 4) ? rnd() & 0xffffff : 0;
                    b = a;
                    char *base = (char *)(size_t)(rnd() & 0x7ffffff0);
                    a.relocate(base);
                    rs_engine_misc_track_relocate(&b, base);
                    row_check(!memcmp(&a, &b, sizeof a));
                    break;
                }
                }
            }
        }
    }
}

// bezier
static void test_bezier()
{
    ROW("factorial") {
        for (int n = -3; n < 40; n++)
            row_check(factorial(n) == rs_engine_misc_factorial(n), "n %d", n);
    }
    ROW("bezier::set_points") {
        for (int c = 0; c < cases_n / 20; c++) {
            static vector3 pts[BEZIER_MAX_POINTS];
            vector3 *pp[BEZIER_MAX_POINTS];
            int n = irange(0, BEZIER_MAX_POINTS);
            for (int i = 0; i < n; i++) {
                pts[i] = v3rnd();
                pp[i] = (rnd() % 5) ? &pts[i] : NULL;
            }
            bezier a, b;
            for (int i = 0; i < BEZIER_MAX_POINTS; i++)
                a.points[i] = b.points[i] = vector3((float)i, 1, 2);
            a.count = b.count = 3;
            a.set_points(n, pp);
            rs_engine_misc_bezier_set_points(&b, n, pp);
            row_check(memeq_nan(&a, &b, sizeof a));
        }
    }
    ROW("bezier::blend") {
        bezier z;
        for (int c = 0; c < cases_n; c++) {
            int n = irange(-1, 14), i = irange(-1, n + 1);
            float t = rnd() % 6 ? frnd(-0.2f, 1.2f) : fspecial();
            float x = z.blend(i, n, t), y = rs_engine_misc_bezier_blend(&z, i, n, t);
            row_check(feq(x, y), "i %d n %d t %a: %a %a", i, n, t, x, y);
        }
    }
    ROW("bezier::eval") {
        for (int c = 0; c < cases_n / 10; c++) {
            bezier a;
            a.count = irange(0, BEZIER_MAX_POINTS);
            for (int i = 0; i < BEZIER_MAX_POINTS; i++)
                a.points[i] = (rnd() % 8) ? v3sane() : v3rnd();
            float t = rnd() % 6 ? frnd(0, 1) : fspecial();
            vector3 x(5, 5, 5), y(5, 5, 5);
            a.eval(&x, t);
            rs_engine_misc_bezier_eval(&a, &y, t);
            row_check(v3eq(x, y), "count %d t %a", a.count, t);
        }
    }
    ROW("spline::set_points") {
        for (int c = 0; c < cases_n / 10; c++) {
            static vector3 pts[SPLINE_MAX_POINTS + 4];
            int n = irange(1, SPLINE_MAX_POINTS + 2);
            for (int i = 0; i < n; i++)
                pts[i] = (rnd() % 6) ? v3sane() : v3rnd();
            static unsigned char ra[sizeof(spline) + 32], rb[sizeof(spline) + 32];
            memset(ra, 0x11, sizeof ra);
            memset(rb, 0x11, sizeof rb);
            spline *a = (spline *)(ra + 16), *b = (spline *)(rb + 16);
            a->set_points(n, pts);
            rs_engine_misc_spline_set_points(b, n, pts);
            row_check(memeq_nan(ra, rb, sizeof ra), "n %d", n);
        }
    }
    ROW("spline::eval") {
        for (int c = 0; c < cases_n / 4; c++) {
            static vector3 pts[SPLINE_MAX_POINTS];
            int n = irange(2, SPLINE_MAX_POINTS);
            for (int i = 0; i < n; i++)
                pts[i] = v3sane();
            spline s;
            s.set_points(n, pts);
            if (c % 50 == 0)
                s.num_points = 0;
            float t = rnd() % 8 ? frnd(0, (float)n + 0.5f) : fspecial();
            if (!(t >= -0.99f && t < 1e6f))
                t = 0.5f;   // the C++ reads before the array for t <= -1 (callers pass t >= 0)
            vector3 x(5, 5, 5), y(5, 5, 5);
            s.eval(&x, t);
            rs_engine_misc_spline_eval(&s, &y, t);
            row_check(v3eq(x, y), "n %d t %a", n, t);
        }
    }
}

// BitArray, floatmath, lfsr
static void test_small()
{
    ROW("BitArray::get") {
        unsigned char *buf = (unsigned char *)low_alloc(64);
        for (int i = 0; i < 64; i++)
            buf[i] = (unsigned char)rnd();
        BitArray b;
        b.data = (char *)buf;
        b.num_bytes = 64;
        for (int bit = 0; bit < 512; bit++)
            row_check(b.get(bit) == rs_engine_misc_bitarray_get(&b, bit), "bit %d", bit);
        b.data = NULL;
    }
    ROW("BitArray::free") {
        for (int c = 0; c < 100; c++) {
            BitArray a, b;
            bool own = rnd() & 1;
            a.data = (char *)operator new(16);
            b.data = (char *)operator new(16);
            a.num_bytes = b.num_bytes = 16;
            a.owned = b.owned = own;
            char *pa = a.data, *pb = b.data;
            if (c % 9 == 0)
                a.data = b.data = NULL;
            a.free();
            rs_engine_misc_bitarray_free(&b);
            row_check((a.data == NULL) == (b.data == NULL) && (a.data == NULL || (a.data == pa && b.data == pb)), "own %d", own);
            if (!own) {
                operator delete(pa);
                operator delete(pb);
            }
            a.data = b.data = NULL;
        }
    }
    ROW("frand") {
        for (int c = 0; c < cases_n; c++) {
            unsigned s = rnd();
            rand_seed(s);
            float x = frand();
            unsigned sx = rand_state();
            rand_seed(s);
            float y = rs_engine_misc_frand();
            row_check(feq(x, y) && sx == rand_state());
        }
    }
    ROW("frand_range") {
        for (int c = 0; c < cases_n; c++) {
            unsigned s = rnd();
            float lo = fspecial(), hi = fspecial();
            rand_seed(s);
            float x = frand_range(lo, hi);
            unsigned sx = rand_state();
            rand_seed(s);
            float y = rs_engine_misc_frand_range(lo, hi);
            row_check(feq(x, y) && sx == rand_state(), "%a %a", lo, hi);
        }
    }
    ROW("atan2_fast") {
        for (int c = 0; c < cases_n; c++) {
            float y = fspecial(), x = (c % 13 == 0) ? 0.0f : fspecial();
            float a = atan2_fast(y, x), b = rs_engine_misc_atan2_fast(y, x);
            row_check(feq(a, b), "%a %a: %a %a", y, x, a, b);
        }
    }
    ROW("cross_2d") {
        for (int c = 0; c < cases_n; c++) {
            float a = fspecial(), b = fspecial(), d = fspecial(), e = fspecial();
            row_check(feq(cross_2d(a, b, d, e), rs_engine_misc_cross_2d(a, b, d, e)));
        }
    }
    ROW("lfsr_cipher::set_key") {
        for (int c = 0; c < 1000; c++) {
            unsigned key[3] = { rnd() % 3 ? rnd() : 0, rnd() % 3 ? rnd() : 0, rnd() % 3 ? rnd() : 0 };
            lfsr_cipher a, b;
            a.set_key(key);
            rs_engine_misc_lfsr_set_key(b.regs, key);
            row_check(!memcmp(a.regs, b.regs, 12));
        }
    }
    ROW("lfsr_cipher::get_key") {
        for (int c = 0; c < 1000; c++) {
            lfsr_cipher a;
            a.regs[0] = rnd(), a.regs[1] = rnd(), a.regs[2] = rnd();
            unsigned x[3] = { 1, 2, 3 }, y[3] = { 1, 2, 3 };
            a.get_key(x);
            rs_engine_misc_lfsr_get_key(a.regs, y);
            row_check(!memcmp(x, y, 12));
        }
    }
    ROW("lfsr_cipher::crypt") {
        for (int c = 0; c < 2000; c++) {
            lfsr_cipher a, b;
            unsigned key[3] = { rnd(), rnd(), rnd() };
            a.set_key(key);
            b = a;
            unsigned char x[64], y[64];
            for (int i = 0; i < 64; i++)
                x[i] = y[i] = (unsigned char)rnd();
            int len = irange(0, 64);
            a.crypt(x, len);
            rs_engine_misc_lfsr_crypt(b.regs, y, len);
            row_check(!memcmp(x, y, 64) && !memcmp(a.regs, b.regs, 12), "len %d", len);
        }
    }
}

// ix
static vector3 vsane(float r = 20.0f) { return (rnd() % 30) ? v3sane(r) : v3rnd(); }
static void test_ix()
{
    ROW("ix_ray_polygon") {
        for (int c = 0; c < cases_n; c++) {
            vector3 p = vsane(), d = vsane(), q = vsane(), n = vsane(1);
            ix_hit a = { vector3(1, 1, 1), 2 }, b = a;
            bool x = ix_ray_polygon(&a, &p, &d, &q, &n), y = rs_engine_misc_ix_ray_polygon(&b, &p, &d, &q, &n);
            row_check(x == y && v3eq(a.pos, b.pos) && feq(a.t, b.t));
        }
    }
    ROW("ix_point_in_polygon") {
        for (int c = 0; c < cases_n; c++) {
            vector3 v[6], *vp[6];
            int n = irange(3, 6);
            for (int i = 0; i < n; i++) {
                v[i] = vsane(5);
                if (rnd() % 4 == 0)
                    v[i].x = v[0].x + frnd(-1e-4f, 1e-4f);
                vp[i] = &v[i];
            }
            plane pl;
            pl.normal = vsane(1);
            pl.d = frnd(-5, 5);
            vector3 p = vsane(5);
            row_check(ix_point_in_polygon(&p, n, vp, &pl) == rs_engine_misc_ix_point_in_polygon(&p, n, vp, &pl), "n %d", n);
        }
    }
    ROW("ix_sphere_polygon_plane") {
        for (int c = 0; c < cases_n; c++) {
            vector3 p0 = vsane(), d = vsane(), n = vsane(1), pp = vsane();
            float r = frnd(0, 3);
            vector3 a(1, 2, 3), b(1, 2, 3);
            float ta = 5, tb = 5, sa = 6, sb = 6;
            bool x = ix_sphere_polygon_plane(&a, &p0, &d, r, &n, &pp, &ta, &sa);
            bool y = rs_engine_misc_ix_sphere_polygon_plane(&b, &p0, &d, r, &n, &pp, &tb, &sb);
            row_check(x == y && v3eq(a, b) && feq(ta, tb) && feq(sa, sb));
        }
    }
    ROW("ix_sphere_polygon_edge") {
        for (int c = 0; c < cases_n; c++) {
            vector3 p0 = vsane(5), d = vsane(5), a0 = vsane(5), b0 = (c % 11 == 0) ? a0 : vsane(5);
            if (c % 7 == 0)
                d = (b0 - a0) * frnd(-2, 2);
            float r = frnd(0, 3), best = (rnd() % 4) ? 3.4028235e38f : frnd(0, 1);
            vector3 a(1, 2, 3), b(1, 2, 3);
            float ta = 5, tb = 5;
            bool x = ix_sphere_polygon_edge(&a, &p0, &d, r, &a0, &b0, &ta, best);
            bool y = rs_engine_misc_ix_sphere_polygon_edge(&b, &p0, &d, r, &a0, &b0, &tb, best);
            row_check(x == y && v3eq(a, b) && feq(ta, tb), "case %d", c);
        }
    }
    ROW("ix_sphere_polygon") {
        for (int c = 0; c < cases_n / 4; c++) {
            vector3 v[6], *vp[6];
            int n = irange(1, 6);
            for (int i = 0; i < n; i++)
                v[i] = v3sane(2), vp[i] = &v[i];
            // mostly moves that pass near the polygon (hits at every t in 0..1), some anywhere
            vector3 p0 = vsane(4), target = v3sane(2), d = (rnd() % 4) ? (target - p0) * frnd(0.5f, 1.5f) : vsane(4);
            float r = frnd(0, 1.5f);
            vector3 a(1, 2, 3), b(1, 2, 3);
            float ta = 5, tb = 5;
            bool x = ix_sphere_polygon(&a, &p0, &d, r, n, vp, &ta);
            bool y = rs_engine_misc_ix_sphere_polygon(&b, &p0, &d, r, n, vp, &tb);
            row_check(x == y && v3eq(a, b) && feq(ta, tb));
        }
    }
    ROW("ix_ray_plane") {
        for (int c = 0; c < cases_n; c++) {
            ix_ray ray = { vsane(), vsane(1) };
            plane pl;
            pl.normal = vsane(1);
            pl.d = fspecial();
            vector3 a(1, 2, 3), b(1, 2, 3);
            bool x = ix_ray_plane(&ray, &pl, &a), y = rs_engine_misc_ix_ray_plane(&ray, &pl, &b);
            row_check(x == y && v3eq(a, b));
        }
    }
    ROW("ix_linesegment_boundingbox") {
        for (int c = 0; c < cases_n; c++) {
            vector3 mn = vsane(5), mx = mn + vector3(frnd(0, 5), frnd(0, 5), frnd(0, 5)), p = vsane(8), q = vsane(8);
            vector3 a(1, 2, 3), b(1, 2, 3);
            bool x = ix_linesegment_boundingbox(&mn, &mx, &p, &q, &a), y = rs_engine_misc_ix_linesegment_boundingbox(&mn, &mx, &p, &q, &b);
            row_check(x == y && v3eq(a, b));
        }
    }
    ROW("ix_slab_clip") {
        for (int c = 0; c < cases_n; c++) {
            vector3 mn = vsane(5), mx = vsane(5), p = vsane(8);
            row_check(ix_slab_clip(&mn, &mx, &p) == rs_engine_misc_ix_slab_clip(&mn, &mx, &p));
        }
    }
    ROW("seg2d_intersect") {
        for (int c = 0; c < cases_n; c++) {
            vector2 a(frnd(-5, 5), frnd(-5, 5)), b(frnd(-5, 5), frnd(-5, 5)), cc(frnd(-5, 5), frnd(-5, 5)), d(frnd(-5, 5), frnd(-5, 5));
            if (c % 9 == 0)
                d = cc + (b - a);
            if (c % 13 == 0)
                a.x = fspecial();
            row_check(seg2d_intersect(&a, &b, cc, d) == rs_engine_misc_seg2d_intersect(&a, &b, &cc, &d));
        }
    }
    ROW("ix_point_linesegment") {
        for (int c = 0; c < cases_n; c++) {
            vector3 p = vsane(), a0 = vsane(), b0 = (c % 10 == 0) ? a0 : vsane();
            vector3 a(1, 2, 3), b(1, 2, 3);
            float x = ix_point_linesegment(&p, &a0, &b0, &a), y = rs_engine_misc_ix_point_linesegment(&p, &a0, &b0, &b);
            row_check(feq(x, y) && v3eq(a, b));
        }
    }
}

// movement
extern float movement_rot_tau, movement_tau;
extern vector3 movement_max_vel, movement_max_rotvel, movement_rotvel, movement_turn_rate, movement_velocity, movement_turn_target;
extern bool movement_inited, Allow_movement_vel_change;
struct mv_state {
    float rt, t;
    vector3 a, b, c, d, e, f;
    bool i;
};
static void mv_save(mv_state *s)
{
    memset(s, 0, sizeof *s);
    mv_state v = { movement_rot_tau, movement_tau, movement_max_vel, movement_max_rotvel, movement_rotvel, movement_turn_rate,
           movement_velocity, movement_turn_target, movement_inited };
    s->rt = v.rt, s->t = v.t, s->a = v.a, s->b = v.b, s->c = v.c, s->d = v.d, s->e = v.e, s->f = v.f, s->i = v.i;
}
static void mv_load(const mv_state *s)
{
    movement_rot_tau = s->rt, movement_tau = s->t, movement_max_vel = s->a, movement_max_rotvel = s->b, movement_rotvel = s->c;
    movement_turn_rate = s->d, movement_velocity = s->e, movement_turn_target = s->f, movement_inited = s->i;
}
static void test_movement()
{
    ROW("movement_init") {
        for (int c = 0; c < 1000; c++) {
            mv_state s0, a, b;
            mv_save(&s0);
            float p[4] = { fspecial(), fspecial(), fspecial(), fspecial() };
            movement_init(p[0], p[1], p[2], p[3]);
            mv_save(&a);
            mv_load(&s0);
            rs_engine_misc_movement_init(p[0], p[1], p[2], p[3]);
            mv_save(&b);
            row_check(memeq_nan(&a, &b, sizeof a));
        }
    }
    ROW("smooth_approach_exp") {
        for (int c = 0; c < cases_n; c++) {
            float tau = (c % 9 == 0) ? frnd(0, 2e-4f) : frnd(0, 2), tg = fspecial(), cu = fspecial(), dt = frnd(0, 0.2f);
            float a1 = 1, a2 = 2, b1 = 1, b2 = 2;
            bool nul = (c % 5) == 0;
            smooth_approach_exp(tau, tg, cu, dt, &a1, nul ? NULL : &a2);
            rs_engine_misc_smooth_approach_exp(tau, tg, cu, dt, &b1, nul ? NULL : &b2);
            row_check(feq(a1, b1) && feq(a2, b2));
        }
    }
    ROW("movement_read_controls") {
        static ui_gadget *g = (ui_gadget *)calloc(1, 0x1000);
        for (int c = 0; c < cases_n / 10; c++) {
            for (int i = 0; i < 256; i++) {
                key_times[i] = (rnd() % 3) ? 0.0f : frnd(0, 1);
                key_downs[i] = (rnd() % 4) == 0;
            }
            ui_current_gadget = (c % 8 == 0) ? g : NULL;
            test_gadget_type = (c % 16 == 0) ? 6 : 1;
            Allow_movement_vel_change = (c % 3) != 0;
            movement_init(frnd(1, 20), frnd(0.1f, 2), frnd(0, 0.3f), frnd(0, 0.3f));
            movement_rotvel = v3sane(1);
            movement_turn_rate = v3sane(1);
            mv_state s0, a, b;
            mv_save(&s0);
            vector3 pa = v3sane(), pb = pa;
            matrix ma(frnd(-3, 3), frnd(-3, 3), frnd(-3, 3)), mb = ma;
            float dt = frnd(0, 0.1f);
            movement_read_controls(&pa, &ma, dt);
            mv_save(&a);
            mv_load(&s0);
            rs_engine_misc_movement_read_controls(&pb, &mb, dt);
            mv_save(&b);
            row_check(memeq_nan(&a, &b, sizeof a) && v3eq(pa, pb) && memeq_nan(&ma, &mb, sizeof ma), "case %d", c);
        }
        ui_current_gadget = NULL;
    }
}

// perlin
struct perlin_state {
    int ni;
    int perm[PERLIN_B + PERLIN_B + 2];
    float g1[PERLIN_B + PERLIN_B + 2], g2[PERLIN_B + PERLIN_B + 2][2], g3[PERLIN_B + PERLIN_B + 2][3];
};
static void ps_save(perlin_state *s)
{
    s->ni = perlin_needs_init;
    memcpy(s->perm, perlin_perm, sizeof s->perm);
    memcpy(s->g1, perlin_g1, sizeof s->g1);
    memcpy(s->g2, perlin_g2, sizeof s->g2);
    memcpy(s->g3, perlin_g3, sizeof s->g3);
}
static void ps_load(const perlin_state *s)
{
    perlin_needs_init = s->ni;
    memcpy(perlin_perm, s->perm, sizeof s->perm);
    memcpy(perlin_g1, s->g1, sizeof s->g1);
    memcpy(perlin_g2, s->g2, sizeof s->g2);
    memcpy(perlin_g3, s->g3, sizeof s->g3);
}
static void test_perlin()
{
    static perlin_state s0, a, b;
    ROW("perlin_init") {
        for (int c = 0; c < 50; c++) {
            unsigned s = rnd();
            ps_save(&s0);
            rand_seed(s);
            perlin_init();
            unsigned ra = rand_state();
            ps_save(&a);
            ps_load(&s0);
            rand_seed(s);
            rs_engine_misc_perlin_init();
            ps_save(&b);
            row_check(memeq_nan(&a, &b, sizeof a) && ra == rand_state());
        }
    }
    ROW("perlin_normalize2") {
        for (int c = 0; c < cases_n; c++) {
            float x[2] = { fspecial(), fspecial() }, y[2] = { x[0], x[1] };
            perlin_normalize2(x);
            rs_engine_misc_perlin_normalize2(y);
            row_check(feq(x[0], y[0]) && feq(x[1], y[1]));
        }
    }
    ROW("perlin_normalize3") {
        for (int c = 0; c < cases_n; c++) {
            float x[3] = { fspecial(), fspecial(), fspecial() }, y[3] = { x[0], x[1], x[2] };
            perlin_normalize3(x);
            rs_engine_misc_perlin_normalize3(y);
            row_check(feq(x[0], y[0]) && feq(x[1], y[1]) && feq(x[2], y[2]));
        }
    }
    ROW("perlin_noise3") {
        for (int c = 0; c < cases_n; c++) {
            if (c % 2000 == 0) {
                perlin_needs_init = 1;   // the lazy init, from both sides
                unsigned s = rnd();
                ps_save(&s0);
                rand_seed(s);
                vector3 v = v3sane(100);
                float x = perlin_noise3(v);
                ps_save(&a);
                ps_load(&s0);
                rand_seed(s);
                float y = rs_engine_misc_perlin_noise3(&v);
                ps_save(&b);
                row_check(feq(x, y) && memeq_nan(&a, &b, sizeof a), "init");
                continue;
            }
            vector3 v = (rnd() % 10) ? v3sane(300) : v3rnd();
            float x = perlin_noise3(v), y = rs_engine_misc_perlin_noise3(&v);
            row_check(feq(x, y), "%a %a %a", v.x, v.y, v.z);
        }
    }
}

// vif
struct vif_state {
    vif_particle parts[2][VIF_MAX_PARTICLES];
    vfx_inst21c recs[VIF_NUM_RECORDS];
    vif_particle *top;
    int data_top;
    vfx_inst21c *list;
    int half, used;
};
static void vs_save(vif_state *s)
{
    memcpy(s->parts, vif_particles, sizeof s->parts);
    memcpy(s->recs, vif_records, sizeof s->recs);
    s->top = vif_particle_top, s->data_top = vif_data_top, s->list = vif_record_list, s->half = vif_particle_half;
    s->used = vif_particle_used;
}
static void vs_load(const vif_state *s)
{
    memcpy(vif_particles, s->parts, sizeof s->parts);
    memcpy(vif_records, s->recs, sizeof s->recs);
    vif_particle_top = s->top, vif_data_top = s->data_top, vif_record_list = s->list, vif_particle_half = s->half;
    vif_particle_used = s->used;
}
static bool vs_eq(const vif_state *a, const vif_state *b)
{
    return memeq_nan(a->parts, b->parts, sizeof a->parts) && memeq_nan(a->recs, b->recs, sizeof a->recs) && a->top == b->top &&
           a->data_top == b->data_top && a->list == b->list && a->half == b->half && a->used == b->used;
}
static void rand_curve(vif_curve *c, bool positive)
{
    c->count = (unsigned char)irange(rnd() % 10 ? 1 : 0, 12);
    float t = frnd(-1, 1);
    for (int i = 0; i < 12; i++) {
        c->values[i] = (rnd() % 8) ? frnd(positive ? 0.01f : -3.0f, 3.0f) : 0.0f;
        t += frnd(0, 2);
        c->times[i] = t;
    }
}
static vfx_desc21c *rand_desc()
{
    vfx_desc21c *d = (vfx_desc21c *)low_alloc(sizeof(vfx_desc21c));
    memset(d, 0, sizeof *d);
    d->pos = v3sane(5);
    d->orient = matrix(frnd(-3, 3), frnd(-3, 3), frnd(-3, 3));
    d->size = frnd(0.1f, 2);
    d->spread_x = frnd(0, 3);
    d->spread_y = frnd(0, 3);
    d->speed = frnd(-2, 2);
    d->speed_spread = (rnd() & 1) ? 0.0f : frnd(0, 1);
    d->time_a = frnd(0.1f, 3);
    d->time_b = frnd(0, 1);
    d->size_in = frnd(0, 0.5f);
    d->size_out = frnd(0.5f, 1);
    d->alpha_in = frnd(0, 0.5f);
    d->alpha_out = frnd(0.5f, 1);
    d->alpha = frnd(0, 1);
    d->count = (ushort)irange(1, 120);
    d->vis_flags = (ushort)(rnd() & 0x3fff);
    d->bitmap = irange(0, 50);
    d->attract_offset = v3sane(3);
    d->force_dir = v3sane(1);
    rand_curve(&d->force_curve, false);
    rand_curve(&d->interval_curve, true);
    d->path.count = (unsigned char)irange(1, 12);
    float t = frnd(-1, 1);
    for (int i = 0; i < 12; i++) {
        d->path.points[i] = v3sane(5);
        t += frnd(0.1f, 2);
        d->path.times[i] = t;
    }
    return d;
}
static vfx_desc21c *descs[24];
static void vif_populate()
{
    vif_reset_all();
    low_reset();
    for (int i = 0; i < 24; i++)
        descs[i] = rand_desc();
    int n = irange(0, 60);
    for (int i = 0; i < n; i++) {
        vfx_desc21c *d = descs[rnd() % 24];
        vfx_inst21c *r = vif_instantiate_level(d, (rnd() % 5) == 0);
        if (r && (rnd() % 3))
            for (int k = 0; k < irange(1, 4); k++)
                vif_emitter_update(r, d, 1, NULL, NULL, 0);
        if (r && (rnd() % 6) == 0)
            vif_record_release(r, d);
    }
}
static void test_vif()
{
    static vif_state s0, a, b;
    int nc = cases_n / 100 + 5;
    static char rowbuf[16][64];
    int rows_printed = 0;
    (void)rowbuf;
    (void)rows_printed;
    const char *names[] = { "vif_curve__evaluate", "vif_emitter_spawn_point", "vif_record_get_bounds", "reloc_ptr", "vfx_desc21c::relocate",
                            "vfx_desc21c::load_bitmap", "vif_records_reset", "vif_reset_all", "vif_compact_particles", "vif_emitter_update",
                            "vif_draw_particles", "vif_instantiate_level", "vif_record_release" };
    for (int r = 0; r < 13; r++) {
        if (only && strcmp(only, names[r]))
            continue;
        row_begin(names[r]);
        for (int c = 0; c < (r <= 5 ? cases_n / 10 : nc); c++) {
            if (r >= 6 || c % 50 == 0)
                vif_populate();
            vfx_desc21c *d = descs[rnd() % 24];
            switch (r) {
            case 0: {
                vif_curve *cv = (rnd() & 1) ? &d->force_curve : &d->interval_curve;
                float t = (rnd() % 8) ? frnd(-2, 26) : fspecial();
                bool rc = rnd() & 1;
                float x = vif_curve__evaluate(cv, t, rc), y = rs_engine_misc_vif_curve__evaluate(cv, t, rc);
                row_check(feq(x, y), "count %d t %a recip %d", cv->count, t, rc);
                break;
            }
            case 1: {
                float t = (rnd() % 8) ? frnd(-2, 26) : fspecial();
                if (t != t)
                    t = 0.5f;
                vector3 x(1, 2, 3), y(1, 2, 3);
                vif_emitter_spawn_point(&x, &d->path, t);
                rs_engine_misc_vif_emitter_spawn_point(&y, &d->path, t);
                row_check(v3eq(x, y), "count %d t %a", d->path.count, t);
                break;
            }
            case 2: {
                vector3 x(1, 2, 3), y(1, 2, 3);
                float ra = 4, rb = 4;
                vif_record_get_bounds(d, &x, &ra);
                rs_engine_misc_vif_record_get_bounds(d, &y, &rb);
                row_check(v3eq(x, y) && feq(ra, rb), "flags %x count %d", d->vis_flags, d->path.count);
                break;
            }
            case 3: {
                unsigned v = (rnd() % 3 == 0) ? 0 : (rnd() % 3 == 0) ? 0xffffffffu : rnd(), x = v, y = v;
                char *base = (char *)(size_t)(rnd() & 0x7ffffff0);
                reloc_ptr(&x, base);
                rs_engine_misc_reloc_ptr(&y, base);
                row_check(x == y);
                break;
            }
            case 4: {
                vfx_desc21c e = *d, f;
                unsigned *slots[3] = { (unsigned *)&e.name, (unsigned *)&e.parent, (unsigned *)&e.bitmap_name };
                for (int i = 0; i < 3; i++)
                    *slots[i] = (rnd() % 3 == 0) ? 0 : (rnd() % 3 == 0) ? 0xffffffffu : rnd() & 0xffff;
                f = e;
                char *base = (char *)(size_t)(rnd() & 0x7ffffff0);
                e.relocate(base);
                rs_engine_misc_vif_desc_relocate(&f, base);
                row_check(!memcmp(&e, &f, sizeof e));
                break;
            }
            case 5: {
                static char names_[3][16] = { "smoke", "fire01", "" };
                vfx_desc21c e = *d, f;
                e.bitmap_name = names_[rnd() % 3];
                f = e;
                int flag = (rnd() % 4 == 0) ? 7 : irange(-1, 3);
                e.load_bitmap(flag);
                rs_engine_misc_vif_desc_load_bitmap(&f, flag);
                row_check(e.bitmap == f.bitmap, "flag %d", flag);
                break;
            }
            case 6:
            case 7:
            case 8: {
                vs_save(&s0);
                if (r == 6) vif_records_reset(); else if (r == 7) vif_reset_all(); else vif_compact_particles();
                vs_save(&a);
                vs_load(&s0);
                if (r == 6) rs_engine_misc_vif_records_reset(); else if (r == 7) rs_engine_misc_vif_reset_all(); else rs_engine_misc_vif_compact_particles();
                vs_save(&b);
                row_check(vs_eq(&a, &b), "case %d", c);
                break;
            }
            case 9:
            case 10:
            case 12: {
                // every record in use, through both sides from the same state (heap records too: the snapshot covers
                // only the pools, so the heap particles are saved per record)
                for (int i = 0; i < VIF_NUM_RECORDS; i++) {
                    vfx_inst21c *em = &vif_records[i];
                    if (!(em->flags & 1) && (r == 12 || (rnd() % 8)))   // release only records in use (an unused one has no lists)
                        continue;
                    vfx_desc21c *dd = descs[rnd() % 24];
                    int flag = rnd() % 4 != 0;
                    float et = frnd(-1, 20);
                    int raw;
                    memcpy(&raw, &et, 4);
                    vector3 pos = v3sane(5);
                    matrix ori(frnd(-3, 3), frnd(-3, 3), frnd(-3, 3));
                    bool usepos = rnd() & 1, useori = rnd() & 1;
                    if (rnd() % 3 == 0)
                        em->flags |= 4, em->ci = (character_instance *)(size_t)(0x1000 + rnd() % 64), em->tag = (ushort)rnd();
                    size_t hp = (em->flags & 0x20) && em->particles ? em->count * sizeof(vif_particle) : 0;
                    static unsigned char heap0[120 * 48], heapa[120 * 48];
                    if (hp)
                        memcpy(heap0, em->particles, hp);
                    vs_save(&s0);
                    unsigned seed = rnd();
                    rand_seed(seed);
                    gr_log_hash = 0, gr_log_n = 0;
                    if (r == 9) vif_emitter_update(em, dd, flag, usepos ? &pos : NULL, useori ? &ori : NULL, raw);
                    else if (r == 10) vif_draw_particles(em, dd);
                    else vif_record_release(em, dd);
                    unsigned ga = gr_log_hash, rsa = rand_state();
                    int gn = gr_log_n;
                    vs_save(&a);
                    if (hp)
                        memcpy(heapa, em->particles ? (void *)em->particles : (void *)heap0, hp);
                    vif_particle *saved_parts = em->particles;
                    vs_load(&s0);
                    if (hp)
                        memcpy(em->particles, heap0, hp);
                    rand_seed(seed);
                    gr_log_hash = 0, gr_log_n = 0;
                    if (r == 9) rs_engine_misc_vif_emitter_update(em, dd, flag, usepos ? &pos : NULL, useori ? &ori : NULL, raw);
                    else if (r == 10) rs_engine_misc_vif_draw_particles(em, dd);
                    else rs_engine_misc_vif_record_release(em, dd);
                    vs_save(&b);
                    bool heap_same = !hp || r == 12 || !memcmp(heapa, em->particles, hp);
                    (void)saved_parts;
                    row_check(vs_eq(&a, &b) && ga == gr_log_hash && gn == gr_log_n && rsa == rand_state() && heap_same,
                              "record %d flags %x vis %x", i, em->flags, dd->vis_flags);
                    if (r == 12)
                        break;
                }
                break;
            }
            case 11: {
                // the next free record for a static desc (a heap one allocates on each side; compared apart from the pointer)
                bool level = (rnd() % 4) == 0;
                vs_save(&s0);
                vfx_inst21c *x = vif_instantiate_level(d, level);
                vs_save(&a);
                vs_load(&s0);
                vfx_inst21c *y = rs_engine_misc_vif_instantiate_level(d, level);
                vs_save(&b);
                if (level && x && y) {
                    // the heap particles: same structure, relative to each side's block
                    int i = (int)(x - vif_records);
                    vif_particle *pa = a.recs[i].particles, *pb = b.recs[i].particles;
                    bool same = true;
                    for (int k = 0; k < x->count && same; k++) {
                        vif_particle qa = pa[k], qb = pb[k];
                        auto rel = [&](vif_particle *p, vif_particle *base, vfx_inst21c *rr) -> long long {
                            if (p >= base && p < base + rr->count) return p - base;
                            return (long long)((char *)p - (char *)rr) + 100000;
                        };
                        same = rel(qa.next, pa, &vif_records[i]) == rel(qb.next, pb, &vif_records[i]) && rel(qa.prev, pa, &vif_records[i]) == rel(qb.prev, pb, &vif_records[i]);
                    }
                    a.recs[i].particles = b.recs[i].particles = NULL;
                    a.recs[i].free.next = b.recs[i].free.next = NULL;
                    a.recs[i].free.prev = b.recs[i].free.prev = NULL;
                    {
                        size_t o = 0;
                        const unsigned char *pa_ = (const unsigned char *)&a.recs[i], *pb_ = (const unsigned char *)&b.recs[i];
                        while (o < sizeof(vfx_inst21c) && pa_[o] == pb_[o]) o++;
                        row_check(same && vs_eq(&a, &b) && x == y, "level: same %d rec %d first diff +0x%zx", same, i, o);
                    }
                } else {
                    row_check(vs_eq(&a, &b) && x == y, "level %d", level);
                }
                break;
            }
            }
        }
        row_end();
    }
}

int main(int argc, char **argv)
{
    if (argc > 1)
        cases_n = atoi(argv[1]);
    if (argc > 2)
        rng = (unsigned long long)atoll(argv[2]) * 0x9e3779b97f4a7c15ull + 1;
    only = getenv("EM_ONLY");
    if (!freopen("NUL", "w", stdout)) {}   // the vif unit's printf (both sides) go nowhere; the rows go to stderr
    setvbuf(stderr, NULL, _IONBF, 0);
    test_console();
    test_anim();
    test_bezier();
    test_small();
    test_ix();
    test_movement();
    test_perlin();
    test_vif();
#ifdef EM_CHECK_WRAPPER
    unsigned long long gc, gd;
    engine_misc_check_totals(&gc, &gd);
    fprintf(stderr, "glue (check mode): %llu differences in %llu compared calls\n", gd, gc);
    if (gd)
        total_diffs++;
#endif
    fprintf(stderr, "total differences: %d\n", total_diffs);
    return total_diffs ? 1 : 0;
}
