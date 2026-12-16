// The vfx module's differential test (Rust port round 5, 2026-12-15; src/rust/notes/vfx.md). Built by
// tools/rust-vfx-difftest.mjs with the 64-bit build's clang flags: the three units with RUST_VFX (their bodies the cpp_*
// reference functions), the glue in check mode (modern/rust_vfx.cpp with RUST_VFX_CHECK), the real vector, matrix,
// quaternion, floatmath, key-channel, material / camera, dummy, bit-array, Perlin, anim_track and attached-light units,
// and the module's Rust alone (difftest_root.rs). No game files.
//
//   rust-vfx-difftest.exe [rounds (200)] [seed (1)]
//
// Each round builds random effect bases (meshes of every kind: static, morphed, skinned, xform-animated, sprites and
// lines; emitters of both shapes with forces of both kinds; lights, dummies, cameras, vif descriptors, tags, materials;
// valid and broken key channels) in an arena below 4 GB (the PTR32 fields), random instances over them with every
// record ring, and drives every public function of the three units:
// - the 30 compared in check mode run through the check-mode glue (the Rust on the real state, the state written back,
//   the C++, then results and snapshot compared);
// - the 15 trace-only ones are compared here directly: the whole world (the arena, the units' globals, the log of the
//   renderer / light / bitmap / vif stand-ins below, the rand state) is saved, the Rust export runs, its world is kept,
//   the saved world is written back, the C++ reference body runs, and the two worlds are compared byte for byte.
// One row per function: "<name> <N> cases <D> differences". Exit code 0 only when there is no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <stddef.h>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/gr/unnamed_lights_0x51e070.h"
#include "vsdk/gr/unnamed_gr_line_0x53e520.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/console.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/math/unnamed_perlin_0x546d00.h"
#include "engine/rust/vfx_rust.h"

void rust_vfx_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                              unsigned long long *diffs);
const char *rust_vfx_function_name(int f);
unsigned long long rust_vfx_nan_sign_diffs();
extern bool Dump_mesh_frames;

// ---- The arena (below 4 GB) and the log ------------------------------------------------------------------------------------

static unsigned char *A, *A_cur, *A_end;
#define ARENA (24 << 20)
static void arena_init()
{
    for (uintptr_t a = 0x10000000; a < 0xe0000000 && !A; a += 0x01000000)
        A = (unsigned char *)VirtualAlloc((void *)a, ARENA, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!A) {
        fprintf(stderr, "no memory below 4 GB\n");
        exit(2);
    }
    A_end = A + ARENA;
}
static void *amem(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (A_cur + n > A_end) {
        fprintf(stderr, "arena full\n");
        exit(2);
    }
    void *p = A_cur;
    memset(p, 0, n);
    A_cur += n;
    return p;
}
template <class T> static T *anew(int n = 1) { return (T *)amem(sizeof(T) * (n > 0 ? n : 1)); }
static unsigned p32(const void *p) { return (unsigned)(uintptr_t)p; }

static unsigned char dlog[1 << 20];
static int dlog_n;
static void L(int tag, const void *p = NULL, size_t n = 0)
{
    if (dlog_n + 4 + (int)n > (int)sizeof dlog)
        dlog_n = 0;   // wrap (both sides wrap at the same place)
    memcpy(dlog + dlog_n, &tag, 4);
    dlog_n += 4;
    if (n) {
        memcpy(dlog + dlog_n, p, n);
        dlog_n += (int)n;
    }
}
static void Lf(int tag, float a, float b = 0, float c = 0, float d = 0)
{
    float v[4] = { a, b, c, d };
    L(tag, v, sizeof v);
}
static void Li(int tag, int a, int b = 0, int c = 0, int d = 0)
{
    int v[4] = { a, b, c, d };
    L(tag, v, sizeof v);
}
static void Lv(int tag, const vector3 *v) { if (v) L(tag, v, sizeof *v); else Li(tag, -1); }

// ---- The random source -----------------------------------------------------------------------------------------------------

static uint64_t rng_state;
static unsigned rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (unsigned)(rng_state >> 16);
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (unsigned)(hi - lo + 1)); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (rnd() & 0xffffff) / 16777216.0f; }
static bool rb(int pct = 50) { return ri(0, 99) < pct; }
static vector3 rv(float s) { return vector3(rf(-s, s), rf(-s, s), rf(-s, s)); }
static void rmat(matrix *m)
{
    quaternion q(rf(-1, 1), rf(-1, 1), rf(-1, 1), rf(-1, 1));
    float l = sqrtf(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    if (l < 0.01f)
        q = quaternion(0, 0, 0, 1);
    else
        q = quaternion(q.x / l, q.y / l, q.z / l, q.w / l);
    q.to_matrix_b(m);
}
static quaternion rquat()
{
    quaternion q(rf(-1, 1), rf(-1, 1), rf(-1, 1), rf(-1, 1));
    float l = sqrtf(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    return l < 0.01f ? quaternion(0, 0, 0, 1) : quaternion(q.x / l, q.y / l, q.z / l, q.w / l);
}

// ---- Stand-ins: the renderer, bitmaps, lights, console, bones, vif records, effect bases -------------------------------------

vector3 vfx_mesh_verts[1820];
vfx_face_uv vfx_mesh_face_uvs[2200];
fx_rec98 *vfx_last_mesh_instance;
gr_sort_entry vfx_mesh_sort_buf[8000];
int vfx_mesh_sort_count;
float light_ambient_r = 0.25f, light_ambient_g = 0.5f, light_ambient_b = 0.75f;
gr::Mode gr_mode_particle_alpha(2, 2, 3, 3, 1, 0);
gr::Mode gr_mode_particle_additive(2, 2, 3, 2, 1, 3);
gr::Mode gr_mode_level_alpha_add(1, 2, 3, 2, 1, 0);
gr::Mode gr_mode_vfx_mesh_opaque(1, 2, 0, 0, 4, 0);
gr::Mode gr_mode_mesh_alpha(1, 2, 3, 3, 4, 0);
gr::Mode gr_mode_vfx_flat_additive(0, 0, 0, 2, 1, 0);
matrix gr_view_matrix;
vector3 gr_view_pos;
vector3 gr_matrix_scale;
float gr_projection_xmul = 320, gr_projection_ymul = 240;
gr__Screen gr_screen;
float Gr_3d_zmax = 0.998f, Gr_3d_zmult = 0.2f, gr_depth_scale = 0.0001f;
int d3d_vertex_buffer_pos;
DWORD gr_d3d_lock_discard, gr_d3d_lock_nooverwrite;
IDirect3DDevice7 *d3d_device;
IDirect3DVertexBuffer7 *d3d_vertex_buffer;
float reported_frametime = 1.0f / 30.0f;
char string_buffer[2048];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
static unsigned next_arg_type;
void exp_log(const char *fmt, ...)
{
    static int n;
    if (n++ < 40) {
        va_list ap;
        va_start(ap, fmt);
        vfprintf(stderr, fmt, ap);
        va_end(ap);
        fputc('\n', stderr);
    }
}
int imax(int a, int b) { return a > b ? a : b; }
void *NoRlsAllocPool::Alloc(int n) { return NULL; }   // BitArray::alloc_from_pool (not called here)
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int t) { Li(1, t); arg_type = next_arg_type; }
void print_to_console(const char *text, int flags) { L(2, text, strlen(text)); Li(3, flags); }

void gr_start_instance(const vector3 *pos, const matrix *orient, int a) { Lv(10, pos); L(11, orient, sizeof *orient); Li(12, a); }
void gr_stop_instance() { Li(13, 0); }
void gr_set_texture(int bm, int a) { Li(14, bm, a); }
void gr_set_color(int r, int g, int b, int a) { Li(15, r, g, b, a); }
bool gr_bitmap_3d(vector3 *pos, float angle, float size, gr::Mode mode) { Lv(16, pos); Lf(17, angle, size); Li(18, mode.value); return true; }
bool gr_bitmap_3d_oriented(const vector3 *pos, float angle, float w, float h, gr::Mode mode)
{ Lv(19, pos); Lf(20, angle, w, h); Li(21, mode.value); return true; }
bool gr_line_quad_3d(const vector3 *p0, const vector3 *p1, float w, gr::Mode mode) { Lv(22, p0); Lv(23, p1); Lf(24, w); Li(25, mode.value); return true; }
void gr_get_eye(vector3 *pos, matrix *m)
{
    *pos = vector3(1, 2, 3);
    *m = gr_view_matrix;
    Li(26, 0);
}
ubyte gr_rotate_vertex(gr_vertex *v, const vector3 *p)
{
    memset((void *)v, 0x5a, sizeof *v);   // the C++'s locals are uninitialised: both sides get the same bytes here
    v->x = p->x - gr_view_pos.x;
    v->y = p->y - gr_view_pos.y;
    v->z = p->z - gr_view_pos.z + 10.0f;
    v->codes = v->z < 0 ? 1 : 0;
    Lv(27, p);
    return v->codes;
}
ubyte gr_project_vertex(gr_vertex *v) { v->sx = v->x * 2; v->sy = v->y * 2; v->sw = 1.0f / (v->z + 20); Li(28, 0); return v->flags; }
static void log_vertex(int tag, const gr_vertex *v) { L(tag, v, sizeof *v); }
bool gr_poly(int n, gr_vertex **verts, gr::Mode mode, bool fixed_depth, float depth)
{
    Li(29, n, mode.value, fixed_depth);
    Lf(30, depth);
    for (int i = 0; i < n; i++)
        log_vertex(31, verts[i]);
    return true;
}
void gr_page_in(int bm, int a) { Li(32, bm, a); }
void gr_rotate_vertices(gr_vertex *out, const vector3 *in, int n)
{
    Li(33, n);
    for (int i = 0; i < n && i < 4000; i++) {
        out[i].x = in[i].x;
        out[i].y = in[i].y;
        out[i].z = in[i].z + 30.0f;
        out[i].codes = (i % 7 == 3) ? 2 : 0;
    }
}
bool gr_check_normal_facing(const vector3 *n, const vector3 *p) { Lv(34, n); return n->x * p->x + n->y * p->y + n->z * p->z < 1.0f; }
void sort_by_float_key(gr_sort_entry *e, int n)
{
    Li(35, n);
    for (int i = 1; i < n; i++)
        for (int j = i; j > 0 && e[j - 1].key < e[j].key; j--) {
            gr_sort_entry t = e[j];
            e[j] = e[j - 1];
            e[j - 1] = t;
        }
}
void lights_collect_enabled() { Li(36, 0); }
int lights_select_nearest(int a, const vector3 *pos, float radius) { Li(37, a); Lv(38, pos); Lf(39, radius); return 1; }
void lights_transform_selection() { Li(40, 0); }
void lights_pop_selection() { Li(41, 0); }
void lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *n, bool d, bool dd, int c)
{
    Lv(42, pos);
    Lv(43, n);
    Li(44, d, dd, c);
    *r = (ubyte)(int)(fabsf(pos->x) * 3);
    *g = (ubyte)(int)(fabsf(n->y) * 200);
    *b = (ubyte)(int)(fabsf(pos->z) * 5);
}
void gr_env_map_uv(float *u, float *v, const vector3 *pos, const vector3 *n)
{
    *u = n->x * 0.5f + 0.5f + pos->x * 0.01f;
    *v = n->y * 0.5f + 0.5f;
    Lv(45, pos);
}
void gr_poly_begin(bool buffered, float z, int a2, bool fixed_depth, float depth) { Li(46, buffered, a2, fixed_depth); Lf(47, z, depth); }
void gr_poly_vertex(gr_vertex *v) { log_vertex(48, v); }
void gr_poly_set_texture(gr::Mode mode, int bm, ubyte r, ubyte g, ubyte b, ubyte a, int stage) { Li(49, mode.value, bm, r | g << 8 | b << 16 | a << 24, stage); }
void gr_poly_uv(float u, float v) { Lf(50, u, v); }
void gr_poly_rgb(ubyte r, ubyte g, ubyte b) { Li(51, r, g, b); }
void gr_poly_alpha(ubyte a) { Li(52, a); }
bool gr_poly_end() { Li(53, 0); return true; }
// render_d3d (no caller; compiled, never run here)
void gr_d3d_set_state(gr::Mode mode) { Li(54, mode.value); }
int gr_d3d_tcache_set(int a, int b, int c, float *u, float *v, bool f) { Li(55, a, b, c, f); *u = 1; *v = 1; return 1; }
void bm_get_dimensions(int bm, int *w, int *h) { *w = 64; *h = 32; }
int bm_get_num_frames(int bm, float *secs) { *secs = 1.0f + (bm & 3); return 1 + (bm & 7); }
bool bm_has_alpha(int bm) { return bm & 1; }
int bm_load(const char *name, int path, int flags)
{
    L(56, name, strlen(name));
    Li(57, path, flags);
    return flags == -1 ? 9 : (int)(strlen(name) + flags) & 3;
}
matrix43 character_instance::compute_bone_matrix(int bone)
{
    matrix43 m;
    matrix r;
    unsigned s = (unsigned)(uintptr_t)this * 2654435761u + bone * 40503u;
    quaternion q(((s >> 0) & 255) / 255.0f - 0.5f, ((s >> 8) & 255) / 255.0f - 0.5f, ((s >> 16) & 255) / 255.0f - 0.5f, 0.7f);
    float l = sqrtf(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    q = quaternion(q.x / l, q.y / l, q.z / l, q.w / l);
    q.to_matrix_b(&r);
    m.set_rotation(r);
    m.m[3][0] = (float)(bone % 5);
    m.m[3][1] = (float)(s & 15) * 0.25f;
    m.m[3][2] = -1.5f;
    Li(58, bone);
    return m;
}
// the vif unit's functions the vfx object calls, and its reloc_ptr and descriptor relocation
void reloc_ptr(void *p, char *base)
{
    unsigned *slot = (unsigned *)p;
    if (*slot == 0)
        return;
    if (*slot == 0xffffffffu)
        *slot = (unsigned)(size_t)base;
    else
        *slot += (unsigned)(size_t)base;
}
void vfx_desc21c::relocate(char *header_base)
{
    reloc_ptr(&name, header_base);
    reloc_ptr(&parent, header_base);
    Li(59, 0);
}
void vfx_desc21c::load_bitmap(int flag) { bitmap = flag + 7; Li(60, flag); }
static vfx_inst21c *vif_pool;
static int vif_pool_n, vif_pool_next;
vfx_inst21c *vif_instantiate_level(vfx_desc21c *desc, bool level)
{
    Li(61, level);
    if (!vif_pool || vif_pool_next >= vif_pool_n || (vif_pool_next & 3) == 3) {
        vif_pool_next++;
        return NULL;
    }
    vfx_inst21c *r = &vif_pool[vif_pool_next++];
    r->pos = desc->pos;
    r->flags = 1;
    r->num_live = (ushort)(vif_pool_next % 3);   // deterministic: both sides of a direct comparison call this
    return r;
}
void vif_record_release(vfx_inst21c *em, vfx_desc21c *desc) { Li(62, p32(em), p32(desc)); em->flags = 0; }
void vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int flag, const vector3 *pos, const matrix *orient, int unk0c)
{
    Li(63, p32(em), p32(rec), flag, unk0c);
    em->time = *(float *)&unk0c;
    if (pos)
        em->emit_pos = *pos;
    if (orient)
        em->emit_orient = *orient;
}
vector3 operator*(float s, const vector3 &v) { return vector3(s * v.x, s * v.y, s * v.z); }   // as combat.cpp

static vfx_base *bases[4];
static int nbases;
vfx_base *effect_get_base(int id) { return id == 511 ? NULL : bases[id % (nbases ? nbases : 1)]; }

// ---- The world ---------------------------------------------------------------------------------------------------------------

struct gref {
    void *p;
    size_t n;
};
static const gref globals[] = {
    { &vfx_active_instance, sizeof vfx_active_instance }, { &vfx_camera_pos, sizeof vfx_camera_pos },
    { &vfx_camera_orient, sizeof vfx_camera_orient }, { &vfx_render_alpha, 1 }, { &vfx_render_value_b, 1 },
    { &vfx_render_flag, 4 }, { &vfx_render_bitmap, 4 }, { &vfx_render_blend, 4 },
    { &vfx_last_mesh_instance, sizeof vfx_last_mesh_instance }, { gr_vertex_pool, sizeof gr_vertex_pool },
    { vfx_mesh_verts, sizeof vfx_mesh_verts }, { vfx_mesh_face_uvs, sizeof vfx_mesh_face_uvs },
    { vfx_mesh_sort_buf, sizeof vfx_mesh_sort_buf }, { &vfx_mesh_sort_count, 4 },
    { attached_light_slots, sizeof attached_light_slots }, { &Dump_mesh_frames, sizeof Dump_mesh_frames },
    { &dlog_n, sizeof dlog_n }, { &vif_pool_next, 4 }, { &arg_type, 4 }, { string_buffer, sizeof string_buffer },
};
struct world {
    unsigned char *arena;
    size_t arena_n;
    unsigned char *g;
    unsigned char *log;
    repro_rand_state rnd;
    int logn;
};
static size_t globals_size()
{
    size_t n = 0;
    for (const gref &g : globals)
        n += g.n;
    return n;
}
static void world_init(world *w)
{
    w->arena = (unsigned char *)malloc(ARENA);
    w->g = (unsigned char *)malloc(globals_size());
    w->log = (unsigned char *)malloc(sizeof dlog);
}
static void world_save(world *w)
{
    w->arena_n = A_cur - A;
    memcpy(w->arena, A, w->arena_n);
    size_t o = 0;
    for (const gref &g : globals) {
        memcpy(w->g + o, g.p, g.n);
        o += g.n;
    }
    memcpy(w->log, dlog, dlog_n);
    w->logn = dlog_n;
    repro_rand_get(&w->rnd);
}
static void world_restore(const world *w)
{
    memcpy(A, w->arena, w->arena_n);
    size_t o = 0;
    for (const gref &g : globals) {
        memcpy(g.p, w->g + o, g.n);
        o += g.n;
    }
    memcpy(dlog, w->log, dlog_n);
    repro_rand_set(&w->rnd);
}
static const char *world_diff(const world *a, const world *b, char *why, size_t n)
{
    if (a->arena_n != b->arena_n || memcmp(a->arena, b->arena, a->arena_n)) {
        size_t i = 0;
        while (i < a->arena_n && a->arena[i] == b->arena[i])
            i++;
        snprintf(why, n, "arena +0x%zx (0x%x): rs %02x cpp %02x", i, (unsigned)(uintptr_t)(A + i), a->arena[i], b->arena[i]);
        return why;
    }
    size_t o = 0;
    int gi = 0;
    for (const gref &g : globals) {
        if (memcmp(a->g + o, b->g + o, g.n)) {
            size_t i = 0;
            while (a->g[o + i] == b->g[o + i])
                i++;
            snprintf(why, n, "global %d +0x%zx: rs %02x cpp %02x", gi, i, a->g[o + i], b->g[o + i]);
            return why;
        }
        o += g.n;
        gi++;
    }
    if (memcmp(a->log, b->log, b->logn)) {
        int i = 0;
        while (a->log[i] == b->log[i])
            i++;
        snprintf(why, n, "log +%d", i);
        return why;
    }
    if (a->rnd.holdrand != b->rnd.holdrand || a->rnd.calls != b->rnd.calls) {
        snprintf(why, n, "rand");
        return why;
    }
    return NULL;
}

enum { N_FN = RS_VFX_F_COUNT };
static unsigned long long direct_cases[N_FN], direct_diffs[N_FN];
static world w0, w1, w2;
static bool trace;
static int shown;
#define DIRECT(F, RS, CPP)                                                                                             \
    do {                                                                                                               \
        if (trace)                                                                                                     \
            fprintf(stderr, "direct %s\n", rust_vfx_function_name(F));                                                 \
        world_save(&w0);                                                                                               \
        RS;                                                                                                            \
        world_save(&w1);                                                                                               \
        world_restore(&w0);                                                                                            \
        CPP;                                                                                                           \
        world_save(&w2);                                                                                               \
        direct_cases[F]++;                                                                                             \
        char why[200];                                                                                                 \
        const char *d = world_diff(&w1, &w2, why, sizeof why);                                                         \
        if (!d && r1 != r2) {                                                                                          \
            snprintf(why, sizeof why, "result %llx / %llx", (unsigned long long)r1, (unsigned long long)r2);         \
            d = why;                                                                                                   \
        }                                                                                                              \
        if (d) {                                                                                                       \
            direct_diffs[F]++;                                                                                         \
            if (shown++ < 20)                                                                                          \
                fprintf(stderr, "differs: %s: %s\n", rust_vfx_function_name(F), d);                                    \
        }                                                                                                              \
    } while (0)

enum {
    F_BASE_CLEAR, F_RELEASE_NODES, F_INIT_NODES, F_RELOCATE_NODE, F_LOAD_BITMAPS, F_INIT_VIS_FLAGS, F_PROCESS, F_STOP,
    F_IS_STOPPED, F_SET_STOPPED, F_DECODE_TAG, F_GET_NODE_NAME, F_GET_TAG_NAME, F_BIND_NODE, F_NODE_CAN_BIND,
    F_RESET_FLAGS, F_GET_NODE_TRANSFORM, F_GET_NODE_WORLD_TRANSFORM, F_FIND_TAG, F_GET_TAG_TRANSFORM, F_RENDER_NODE,
    F_GET_NUM_TAGS, F_PAGE_IN, F_GET_CAMERA, F_SETUP_RENDER_STATE, F_RENDER_STATE_RESET, F_GET_TIME_LEFT, F_EM_SPAWN,
    F_EM_INIT_PARTICLE, F_EM_APPLY_FORCES, F_EM_MOVE_PARTICLES, F_EMD_RELOCATE, F_EM_INIT, F_EM_GET_TRANSFORM,
    F_EM_UPDATE, F_EM_RENDER, F_CMD_DUMP_MESH_FRAMES, F_M_INIT, F_M_STUB_RET10, F_M_RENDER, F_M_RENDER_BILLBOARDS,
    F_M_UPDATE_FRAME, F_ND_RELOCATE, F_ND_LOAD_BITMAP, F_M_RENDER_MESH
};

// ---- Builders ------------------------------------------------------------------------------------------------------------------

// A key channel: runs (1, n, value) and single keys, or empty, or broken.
static void rchannel(vfx_channel *c, int frames, int lo = -3000, int hi = 3000)
{
    memset((void *)c, 0, sizeof *c);
    c->base_value = (short)ri(lo / 4, hi / 4);
    c->bytes = rb(30);
    if (rb(10))
        return;   // empty: 0
    int n = ri(1, 12), sz = 0;
    unsigned char *d = (unsigned char *)amem(64);
    for (int k = 0; k < n && sz < 56; k++) {
        if (rb(60)) {
            d[sz++] = 1;
            d[sz++] = (unsigned char)ri(1, frames > 1 ? frames : 1);
            short v = (short)ri(lo, hi);
            d[sz++] = (unsigned char)v;
            if (!c->bytes)
                d[sz++] = (unsigned char)(v >> 8);
        } else {
            short v = (short)(ri(lo, hi) & ~1);
            d[sz++] = (unsigned char)v;
            if (!c->bytes)
                d[sz++] = (unsigned char)(v >> 8);
            else
                sz = sz;   // a one-byte key
        }
    }
    if (rb(5))
        d[0] = 3;   // broken: done after the first eval
    c->data = (char *)d;
    c->size = (ushort)sz;
    c->cursor = 0;
    c->frame = 0;
}
static void rvec_channel(vfx_vec_channel *c, int frames, int lo = -3000, int hi = 3000)
{
    rchannel(&c->x, frames, lo, hi);
    rchannel(&c->y, frames, lo, hi);
    rchannel(&c->z, frames, lo, hi);
}
static void rquat_channel(vfx_quat_channel *c, int frames)
{
    rchannel(&c->x, frames, -16383, 16383);
    rchannel(&c->y, frames, -16383, 16383);
    rchannel(&c->z, frames, -16383, 16383);
    rchannel(&c->w, frames, -16383, 16383);
}
static char *rname(const char *fmt, int i)
{
    char *s = (char *)amem(24);
    snprintf(s, 24, fmt, i);
    return s;
}

struct built {
    vfx_base *b;
    char **names;   // the flat tag names (get_tag_name order)
    int ntags;
};
static const char *scene_root;   // in the arena (the PTR32 name fields)
static int tag_seq;

static void rmaterial(vfx_material *m)
{
    m->flags = (ushort)ri(0, 0xffff);
    m->num34 = (ushort)ri(1, 8);
    m->num44 = (ushort)ri(1, 8);
    m->num48 = (ushort)ri(1, 8);
    for (int k = 0; k < 3; k++)
        m->color[k] = (ubyte)ri(0, 255);
    m->_unk0b = (ubyte)ri(0, 255);
    for (int j = 0; j < 2; j++) {
        m->layers[j].bitmap = ri(-1, 6);
        m->layers[j].start = ri(0, 5);
        m->layers[j].rate = rf(0.5f, 2.0f);
        m->layers[j].mode = ri(0, 2);
        m->layers[j].name = (char *)rname("lay%d", j);
    }
    ubyte *c34 = (ubyte *)amem(8), *c44 = (ubyte *)amem(8), *c48 = (ubyte *)amem(8);
    for (int k = 0; k < 8; k++) {
        c34[k] = (ubyte)ri(0, 255);
        c44[k] = (ubyte)ri(0, 255);
        c48[k] = (ubyte)ri(0, 255);
    }
    m->curve34 = c34;
    m->curve44 = c44;
    m->curve48 = c48;
    m->bitmap = ri(-1, 5);
    m->name = (char *)rname("mat%d", 0);
}
static void rforce_desc(vfx_force_desc *f, int frames)
{
    f->header.name = (int)p32(rname("force%d", ri(0, 9)));
    f->header.frame_word = (ri(1, 30) << 8) | (rb() ? 1 : ri(0, 3));
    rvec_channel(&f->pos, frames, -800, 800);
    rquat_channel(&f->orient, frames);
    rchannel(&f->ch64, frames, -100, 100);
    rchannel(&f->ch70, frames, 0, 256);
    rchannel(&f->ch7c, frames, rb(40) ? 0 : -500, 500);
    rchannel(&f->ch88, frames, -500, 500);
    rchannel(&f->ch94, frames, -500, 500);
}
static void remitter_desc(vfx_emitter_desc *d, vfx_base *b, int i)
{
    d->name = rname("em%d", i);
    d->parent = rb(70) ? scene_root : rname("root%d", 9);
    d->base = b;
    int ef = ri(1, 40);
    for (int k = 0; k < 3; k++)
        d->links[k] = rb(50) ? (char *)anew<vfx_force_desc>() : NULL;
    for (int k = 0; k < 3; k++)
        if (d->links[k])
            rforce_desc((vfx_force_desc *)d->links[k], ef);
    d->num_links = ri(0, 3);
    d->_bit31 = rb();
    d->num_particles = ri(0, 24);
    d->start_frame = ri(-6, 10);
    d->frames = ri(50, 20000);
    d->rate = rf(0, 1);
    d->vis_flags = rnd();
    d->material = ri(0, b->num_materials - 1);
    d->size_fade_in = (ubyte)ri(0, 255);
    d->size_fade_out = (ubyte)ri(0, 255);
    d->alpha_fade_in = (short)ri(0, 300);
    d->alpha_fade_out = (short)ri(0, 300);
    d->stretch = (short)ri(-500, 500);
    d->end_frame = ef;
    d->centre = rv(5);
    d->radius = rf(0, 10);
    rvec_channel(&d->offset, ef, -2000, 2000);
    rquat_channel(&d->orient, ef);
    rchannel(&d->ch_a0, ef, -8000, 8000);
    rchannel(&d->ch_ac, ef, -8000, 8000);
    rchannel(&d->ch_b8, ef, 0, 8000);
    rchannel(&d->ch_c4, ef, -8000, 8000);
    rchannel(&d->ch_d0, ef, rb(30) ? 0 : -8000, 8000);
    rchannel(&d->rate_ch, ef, 0, 3000);
}
static void rnode_desc(vfx_node_desc *d, vfx_base *b, int i, const char *parent)
{
    d->name = rname("mesh%d", i);
    d->parent = parent;
    d->base = b;
    int nf = ri(1, 20);
    int kind = ri(0, 4);   // 0 static, 1 morph, 2 skinned, 3 xform, 4 billboard
    d->mesh_flags = (ushort)((ri(1, 30) << 6) | (rnd() & 0x3f));
    d->mesh_flags &= ~(VFX_MESH_SKINNED | VFX_MESH_STATIC_VERTS);
    d->num_frames = (ushort)nf;
    d->num_verts = (ushort)ri(3, 12);
    d->num_faces = (ushort)ri(1, 8);
    d->num_materials = (ushort)ri(1, 3);
    d->num_vnormals = (ushort)ri(1, 6);
    d->flags = (int)(rnd() & 0xffff) & ~(VFX_MESH_SPRITE | VFX_MESH_LINE | VFX_MESH_ANIMATED);
    if (kind == 1)
        d->flags |= VFX_MESH_ANIMATED;
    if (kind == 0) {
        d->flags |= VFX_MESH_ANIMATED;
        d->mesh_flags |= VFX_MESH_STATIC_VERTS;
    }
    if (kind == 2)
        d->mesh_flags |= VFX_MESH_SKINNED;
    if (kind == 4) {
        d->flags |= rb() ? VFX_MESH_SPRITE : VFX_MESH_LINE;
        if (rb())
            d->flags |= VFX_MESH_ANIMATED;
        if (rb(30))
            d->mesh_flags |= VFX_MESH_SKINNED;
    }
    d->pos = rv(3);
    d->glow_radius = rf(0, 4);
    d->cull_radius = rf(0, 4);
    d->start_time = rf(-0.5f, 1.0f);
    d->faces = anew<vfx_face>(d->num_faces);
    for (int f = 0; f < d->num_faces; f++) {
        vfx_face *fc = &d->faces[f];
        fc->material = rb(10) ? -1 : ri(0, d->num_materials);
        fc->nx = ri(-128, 127);
        fc->ny = ri(-128, 127);
        fc->nz = ri(-128, 127);
        for (int k = 0; k < 3; k++) {
            fc->v[k] = (ushort)ri(0, d->num_verts - 1);
            fc->vn[k] = (ushort)ri(0, d->num_vnormals - 1);
        }
    }
    d->materials = (ubyte *)amem(4);
    for (int k = 0; k < 4; k++)
        d->materials[k] = (ubyte)ri(0, b->num_materials - 1);
    d->vnormals = anew<vfx_vnormal>(d->num_vnormals);
    for (int k = 0; k < d->num_vnormals; k++) {
        vfx_vnormal *n = &d->vnormals[k];
        n->done = rb();
        n->vertex = ri(0, d->num_verts - 1);
        n->nx = ri(0, 255);
        n->ny = ri(0, 255);
        n->nz = (ubyte)ri(0, 255);
        n->count = ri(0, 3);
        ushort *fl = (ushort *)amem(8);
        for (int j = 0; j < 4; j++)
            fl[j] = (ushort)ri(0, d->num_faces - 1);
        n->faces = fl;
    }
    BitArray *ba = (BitArray *)&d->frames_data;
    ba->data = (char *)amem(8);
    for (int k = 0; k < 8; k++)
        ba->data[k] = (char)rnd();
    ba->num_bytes = 8;
    d->morph = anew<vfx_mesh_morph>();
    d->morph->channels = anew<vfx_vec_channel>(d->num_verts);
    for (int k = 0; k < d->num_verts; k++)
        rvec_channel(&d->morph->channels[k], nf);
    d->morph->origin = rv(2);
    d->anim = anew<vfx_mesh_anim>();
    rchannel(&d->anim->a, nf, 0, 2000);
    rchannel(&d->anim->b, nf, 0, 2000);
    rvec_channel(&d->anim->vec, nf);
    d->uv_anims = anew<vfx_face_uv_anim>(d->num_faces);
    for (int f = 0; f < d->num_faces; f++)
        for (int k = 0; k < 3; k++) {
            rchannel(&d->uv_anims[f].u[k], nf, -4096, 4096);
            rchannel(&d->uv_anims[f].v[k], nf, -4096, 4096);
        }
    d->vertices = anew<vfx_mesh_vertices>();
    d->vertices->data = (short *)amem(d->num_verts * 6);
    for (int k = 0; k < d->num_verts * 3; k++)
        d->vertices->data[k] = (short)ri(-2000, 2000);
    d->vertices->origin = rv(2);
    d->sprite = anew<vfx_mesh_sprite>();
    d->sprite->w = (short)ri(-600, 600);
    d->sprite->h = (short)ri(-600, 600);
    d->sprite->x = (short)ri(-600, 600);
    d->sprite->y = (short)ri(-600, 600);
    d->sprite->z = (short)ri(-600, 600);
    d->face_uvs = anew<vfx_face_uv>(d->num_faces);
    for (int f = 0; f < d->num_faces; f++)
        for (int k = 0; k < 3; k++) {
            d->face_uvs[f].u[k] = (short)ri(-4096, 4096);
            d->face_uvs[f].v[k] = (short)ri(-4096, 4096);
        }
    d->xform = anew<vfx_mesh_xform>();
    d->xform->origin = rv(2);
    rvec_channel(&d->xform->pos, nf);
    rvec_channel(&d->xform->scale, nf, 100, 600);
    rquat_channel(&d->xform->rot, nf);
    anim_track *tr = anew<anim_track>();
    tr->num_pos_keys = 0;   // no keys: the xform fallbacks (the key paths are anim_track's own code)
    tr->num_rot_keys = 0;
    tr->num_scale_keys = 0;
    d->track = tr;
    d->rest_pos = rv(1);
    cquat rq(ri(-9000, 9000), ri(-9000, 9000), ri(-9000, 9000), 12000);
    d->rest_rot = rq;
    d->rest_scale = vector3(rf(0.5f, 2), rf(0.5f, 2), rf(0.5f, 2));
    d->glow_name = rb(50) ? rname("glow%d", i) : NULL;
    d->glow_bm = ri(-1, 5);
    d->line_axis = rv(1);
}

static built build_base()
{
    built r;
    vfx_base *b = anew<vfx_base>();
    r.b = b;
    b->name = rname("base%d", ri(0, 99));
    b->num_materials = (short)ri(1, 4);
    b->materials = anew<vfx_material>(b->num_materials);
    for (int i = 0; i < b->num_materials; i++)
        rmaterial(&b->materials[i]);
    b->num_nodes = (short)ri(0, 4);
    b->num_lights = (short)ri(0, 3);
    b->num_emitters = (short)ri(0, 3);
    b->num_rec2c = (short)ri(0, 2);
    b->num_rec4c = 0;
    b->num_cameras = (short)ri(0, 2);
    b->num_desc21c = (short)ri(0, 2);
    b->num_frames = (short)ri(1, 60);
    b->flags = (short)ri(0, 0xffff) & ~0x4000;
    if (rb(10))
        b->flags |= 0x4000;
    b->category = ri(0, 5);
    // names: record k of the flat order is "t<k>"; parents point to earlier records or Scene Root (no cycles)
    int total = 0;
    char *flat[64];
    int nflat = 0;
    auto parent = [&]() -> const char * { return nflat && rb(60) ? flat[ri(0, nflat - 1)] : scene_root; };
    b->node_descs = anew<vfx_node_desc>(b->num_nodes);
    for (int i = 0; i < b->num_nodes; i++) {
        rnode_desc(&b->node_descs[i], b, tag_seq++, parent());
        flat[nflat++] = (char *)b->node_descs[i].name;
    }
    b->emitters = anew<vfx_emitter_desc>(b->num_emitters);
    for (int i = 0; i < b->num_emitters; i++)
        remitter_desc(&b->emitters[i], b, tag_seq++);
    b->descs21c = anew<vfx_desc21c>(b->num_desc21c);
    for (int i = 0; i < b->num_desc21c; i++) {
        vfx_desc21c *d = &b->descs21c[i];
        d->name = rname("vif%d", tag_seq++);
        d->parent = parent();
        d->pos = rv(4);
        rmat(&d->orient);
        d->vis_flags = (ushort)rnd();
        d->count = (ushort)ri(0, 5);
        flat[nflat++] = (char *)d->name;
    }
    b->light_tracks = (char *)amem(0x70 * (b->num_lights ? b->num_lights : 1));
    for (int i = 0; i < b->num_lights; i++) {
        vfx_light_track *t = &((vfx_light_track *)b->light_tracks)[i];
        char *nm = rname("light%d", tag_seq++);
        t->header.name = (int)p32(nm);
        t->header.link = (int)p32(parent());
        t->header._bit0 = rb();
        t->header.num_frames = ri(1, 30);
        rvec_channel(&t->pos, 30);
        rchannel(&t->range, 30, 0, 4000);
        rchannel(&t->r, 30, 0, 255);
        rchannel(&t->g, 30, 0, 255);
        rchannel(&t->b, 30, 0, 255);
        t->on.data = (char *)amem(8);
        for (int k = 0; k < 8; k++)
            t->on.data[k] = (char)rnd();
        t->on.num_bytes = 8;
        flat[nflat++] = nm;
    }
    b->dummies = anew<vfx_dummy_desc>(b->num_rec2c);
    for (int i = 0; i < b->num_rec2c; i++) {
        vfx_dummy_desc *d = &b->dummies[i];
        d->name = rname("dummy%d", tag_seq++);
        d->parent = parent();
        d->num_frames = ri(1, 30);
        d->can_bind = rb();
        rvec_channel(&d->pos, 30);
        rquat_channel(&d->orient, 30);
        flat[nflat++] = (char *)d->name;
    }
    b->cameras = anew<vfx_camera_desc>(b->num_cameras);
    for (int i = 0; i < b->num_cameras; i++) {
        vfx_camera_desc *c = &b->cameras[i];
        c->name = rname("cam%d", i);
        c->parent = scene_root;
        c->start_frame = (short)ri(-2, 20);
        c->end_frame = (short)ri(0, 60);
        rvec_channel(&c->pos, 60);
        rquat_channel(&c->orient, 60);
    }
    b->num_tags = (short)ri(0, 3);
    b->tags = anew<vfx_base_tag>(b->num_tags);
    for (int i = 0; i < b->num_tags; i++) {
        vfx_base_tag *t = &b->tags[i];
        t->name = rb() ? rname("$vis%d", i) : rname("grp%d", i);
        t->count = ri(0, 3);
        t->refs = anew<vfx_tag_ref>(t->count);
        for (int j = 0; j < t->count; j++) {
            int k = ri(0, 2);
            if (k == 0 && b->num_nodes) {
                t->refs[j].kind = 0;
                t->refs[j].rec = &b->node_descs[ri(0, b->num_nodes - 1)];
            } else if (k == 1 && b->num_emitters) {
                t->refs[j].kind = 1;
                t->refs[j].rec = &b->emitters[ri(0, b->num_emitters - 1)];
            } else if (b->num_desc21c) {
                t->refs[j].kind = 2;
                t->refs[j].rec = &b->descs21c[ri(0, b->num_desc21c - 1)];
            } else {
                t->refs[j].kind = 7;
            }
        }
    }
    if (rb(60)) {
        vfx_material_link *l = (vfx_material_link *)amem(16);
        l->material = (ubyte)ri(0, b->num_materials - 1);
        b->_unk40 = l;
    }
    b->pos = rv(3);
    r.ntags = b->get_num_tags();
    (void)total;
    return r;
}

template <class T> static T *ring(int n)
{
    T *arr = anew<T>(n);
    for (int i = 0; i < n; i++) {
        arr[i].next = &arr[(i + 1) % n];
        arr[i].prev = &arr[(i + n - 1) % n];
    }
    return n ? arr : NULL;
}
static character_instance *fake_ci() { return (character_instance *)amem(64); }
static void remitter(fx_recb0 *e, vfx_emitter_desc *d)
{
    for (int k = 0; k < 3; k++) {
        if (rb(70)) {
            fx_rec4c *r = anew<fx_rec4c>();
            r->owner = fake_ci();
            r->bone = ri(0, 30);
            r->fixed = rb(20);
            r->on_bone = rb(20);
            r->time = rf(0, 20);
            r->pos = rv(3);
            r->rot = rquat();
            r->prev_pos = rv(3);
            r->prev_rot = rquat();
            e->links[k] = r;
        } else {
            e->links[k] = NULL;
        }
    }
    e->flags = rnd();
    e->tag = ri(0, 40);
    e->bound = rb(20);
    e->placed = rb(20);
    e->hidden = rb(15);
    e->_bit31 = rb();
    e->ci = fake_ci();
    e->time = rb(20) ? 0.0f : rf(0, 5);
    e->v1c = rv(5);
    rmat(&e->m28);
    e->v4c = rv(5);
    e->v58 = rv(5);
    e->v64 = rv(5);
    e->v70 = rv(5);
    e->q7c = rquat();
    e->width = (short)ri(-8000, 8000);
    e->depth = (short)ri(-8000, 8000);
    e->size = (short)ri(0, 8000);
    e->speed = (short)ri(-8000, 8000);
    e->speed_var = rb(30) ? 0 : (short)ri(-8000, 8000);
    e->num_live = (ushort)ri(0, 5);
    int np = d->num_particles;
    fx_rec28 *head;
    fx_rec28 *ps = ring<fx_rec28>(np);
    head = ps;
    for (int i = 0; i < np; i++) {
        fx_rec28 *p = &ps[i];
        p->life.v = rb(40) ? (short)-256 : (short)ri(-50, 3000);
        p->lifetime = (ushort)(rb(10) ? ri(0x8000, 0xffff) : ri(0, 4000));
        p->angle = (short)ri(-25000, 25000);
        p->vel = rv(5);
        p->pos = rv(5);
    }
    e->particles = head;
    e->last_t = rb(20) ? (float)d->start_frame : rf(-3, 45);
    e->spawn_accum = rf(0, 3);
}
static void rmesh(fx_rec98 *m)
{
    m->v00 = rv(3);
    m->width = rf(0, 3);
    m->height = rf(0, 3);
    m->alpha = (float)ri(0, 255);
    m->ci = fake_ci();
    m->tag = ri(0, 40);
    m->level = rb();
    m->bound = rb(20);
    m->placed = rb(20);
    m->hidden = rb(30);
    m->v20 = rv(3);
    rmat(&m->m2c);
    m->v50 = rv(3);
    rmat(&m->m5c);
    m->v80 = rv(1);
    m->glow = ri(0, 3);
}
static vfx_instance *build_instance(int base_id)
{
    vfx_base *b = bases[base_id];
    vfx_instance *vi = anew<vfx_instance>();
    vi->id_bits = (base_id << 9) | (rnd() & 0x1ff);
    if (rb(5))
        vi->id_bits = (511 << 9) | (rnd() & 0x1ff);   // no base
    vi->render_alpha = (ubyte)ri(0, 255);
    vi->category = b->category;
    vi->elapsed = rf(0, 5);
    vi->time = rf(0, 60);
    vi->length = rf(0, 3);
    fx_rec98 *ms = ring<fx_rec98>(b->num_nodes);
    vi->nodes = ms;
    for (int i = 0; i < b->num_nodes; i++)
        rmesh(&ms[i]);
    vfx_light_desc *ls = ring<vfx_light_desc>(b->num_lights);
    vi->lights = ls;
    for (int i = 0; i < b->num_lights; i++) {
        ls[i].owner = fake_ci();
        ls[i].bone = ri(0, 30);
        ls[i].slot = ri(-1, 23);
        ls[i].on_bone = rb(20);
        ls[i].fixed = rb(20);
        ls[i].on = rb();
        ls[i].pos = rv(3);
        ls[i].offset = rv(1);
    }
    fx_recb0 *es = ring<fx_recb0>(b->num_emitters);
    vi->emitters = es;
    for (int i = 0; i < b->num_emitters; i++)
        remitter(&es[i], &b->emitters[i]);
    vfx_inst21c *vs = ring<vfx_inst21c>(b->num_desc21c);
    vi->insts21c = vs;
    for (int i = 0; i < b->num_desc21c; i++) {
        vs[i].pos = rv(3);
        rmat(&vs[i].orient);
        vs[i].flags = (ushort)rnd();
        vs[i].num_live = (ushort)ri(0, 2);
    }
    fx_rec2c *ds = ring<fx_rec2c>(b->num_rec2c);
    vi->rec2c_list = ds;
    for (int i = 0; i < b->num_rec2c; i++) {
        ds[i].ci = fake_ci();
        ds[i].tag = ri(0, 30);
        ds[i].bound = rb(20);
        ds[i].placed = rb(20);
        ds[i].hidden = rb();
        ds[i].v08 = rv(3);
        ds[i].q14 = rquat();
    }
    vi->pos = b->pos;
    return vi;
}

// ---- One round --------------------------------------------------------------------------------------------------------------

#define REF_INST(vi) RG_CPP_REF(vfx_instance_vfx_cpp, vi)
#define REF_BASE(b) RG_CPP_REF(vfx_base_vfx_cpp, b)
#define REF_EM(e) RG_CPP_REF(fx_recb0_vfx_cpp, e)
#define REF_MESH(m) RG_CPP_REF(fx_rec98_vfx_cpp, m)
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)

static void round_once()
{
    A_cur = A;
    dlog_n = 0;
    tag_seq = 0;
    scene_root = (const char *)amem(16);
    strcpy((char *)scene_root, "Scene Root");
    nbases = ri(1, 4);
    built bl[4];
    for (int i = 0; i < nbases; i++) {
        bl[i] = build_base();
        bases[i] = bl[i].b;
    }
    vif_pool_n = 8;
    vif_pool = anew<vfx_inst21c>(vif_pool_n);
    vif_pool_next = 0;
    gr_view_pos = rv(2);
    rmat(&gr_view_matrix);
    gr_matrix_scale = vector3(1, 1, 1);
    vfx_active_instance = NULL;
    vfx_last_mesh_instance = NULL;
    for (int k = 0; k < MAX_ATTACHED_LIGHTS; k++)
        attached_light_slots[k].type = (char)(rb() ? -1 : 0);
    vfx_instance *vis[6];
    int nvi = ri(2, 6);
    for (int i = 0; i < nvi; i++)
        vis[i] = build_instance(ri(0, nbases - 1));
    for (int step = 0; step < 40; step++) {
        vfx_instance *vi = vis[ri(0, nvi - 1)];
        int bid = (vi->id_bits >> 9) == 511 ? 0 : (int)(vi->id_bits >> 9) % nbases;
        vfx_base *b = bases[bid];
        int nt = b->get_num_tags();
        int tg = nt ? ri(0, nt - 1) : 0;
        vector3 pos = rv(5), q = rv(3);
        matrix orient;
        rmat(&orient);
        int which = ri(0, 30);
        if (trace)
            fprintf(stderr, "step %d case %d\n", step, which);
        switch (which) {
        case 0: {
            long long r1 = 0, r2 = 0;
            float ft = rf(0, 0.2f);
            const vector3 *pp = rb(80) ? &pos : NULL;
            const matrix *po = rb(80) ? &orient : NULL;
            DIRECT(F_PROCESS, r1 = rs_vfx_process(vi, ft, pp, po), r2 = REF_INST(vi)->cpp_process(ft, pp, po));
            break;
        }
        case 1:
            vi->stop();
            vi->set_stopped(rb());
            (void)vi->is_stopped();
            break;
        case 2:
            if (nt && (vi->id_bits >> 9) != 511) {
                int k, l, s = 77;
                b->decode_tag(ri(0, nt + 2), &k, &l, &s);
                (void)vi->get_node_name(tg);
                (void)vi->get_tag_name(tg);
                (void)vi->node_can_bind(tg);
            }
            (void)b->get_num_tags();
            break;
        case 3:
            if (nt && (vi->id_bits >> 9) != 511)
                vi->bind_node(tg, fake_ci(), ri(0, 0x3fffff));
            break;
        case 4:
            vi->reset_flags(rb(), rb());
            break;
        case 5:
            if ((vi->id_bits >> 9) != 511) {
                vector3 p;
                matrix m;
                vi->get_node_transform(&p, &m, nt ? ri(-1, nt - 1) : -1);
            }
            break;
        case 6:
            if (nt && (vi->id_bits >> 9) != 511)
                vi->get_node_world_transform(tg, pos, orient, ri(0, 3), ri(0, 3), rb());
            break;
        case 7:
            if ((vi->id_bits >> 9) != 511) {
                const char *nm = nt && rb(70) ? vi->get_tag_name(tg) : "nothing";
                char buf[32];
                strncpy(buf, nm, 31);
                buf[31] = 0;
                if (rb(30))
                    buf[0] = (char)toupper(buf[0]);
                (void)vi->find_tag(buf);
            }
            break;
        case 8:
            if (nt && (vi->id_bits >> 9) != 511)
                vi->get_tag_transform(tg, rb(), rb());
            break;
        case 9: {
            vector3 p;
            quaternion r;
            vfx_get_camera(&p, &r);
            ubyte a = 0;
            vfx_instance__setup_render_state(&a, rb(10) ? NULL : vi);
            if (rb(30))
                vfx_render_state_reset();
            (void)vi->get_time_left();
            break;
        }
        case 10: {
            long long r1 = 0, r2 = 0;
            if ((vi->id_bits >> 9) == 511 || !b->num_nodes && !b->num_emitters)
                break;
            vfx_node_ref ref;
            if (b->num_emitters && rb()) {
                int i = ri(0, b->num_emitters - 1);
                ref.index = (short)i;
                ref.kind = VFX_TAG_EMITTER;
                ref.inst = vi->list20_item(i);
            } else if (b->num_nodes) {
                int i = ri(0, b->num_nodes - 1);
                ref.index = (short)i;
                ref.kind = VFX_TAG_MESH;
                ref.inst = vi->list18_item(i);
            } else {
                break;
            }
            vfx_last_mesh_instance = rb() ? NULL : (fx_rec98 *)ref.inst;
            const vector3 *pp = rb(80) ? &pos : NULL;
            const matrix *po = rb(80) ? &orient : NULL;
            DIRECT(F_RENDER_NODE, rs_vfx_render_node(vi, &ref, pp, po), REF_INST(vi)->cpp_render_node(&ref, pp, po));
            break;
        }
        case 11: {
            long long r1 = 0, r2 = 0;
            DIRECT(F_PAGE_IN, rs_vfx_page_in_particle_bitmaps(b), REF_BASE(b)->cpp_page_in_particle_bitmaps());
            DIRECT(F_INIT_VIS_FLAGS, rs_vfx_init_vis_flags(b), REF_BASE(b)->cpp_init_vis_flags());
            int fl = ri(-1, 3);
            DIRECT(F_LOAD_BITMAPS, rs_vfx_load_bitmaps(b, fl), REF_BASE(b)->load_bitmaps(fl));
            break;
        }
        case 12: {
            long long r1 = 0, r2 = 0;
            next_arg_type = (unsigned)(rb() ? ARG_TRUE : rb() ? ARG_FALSE : rb() ? ARG_NONE : 0);
            calling_a_command_function = rb();
            doing_help_for_comand = rb(30);
            checking_status_for_command = rb(30);
            DIRECT(F_CMD_DUMP_MESH_FRAMES, rs_vfx_cmd_dump_mesh_frames(), cpp_cmd_dump_mesh_frames());
            break;
        }
        case 13:
        case 14:
        case 15:
        case 16: {   // the emitter functions
            if (!b->num_emitters || (vi->id_bits >> 9) == 511)
                break;
            int i = ri(0, b->num_emitters - 1);
            fx_recb0 *e = vi->list20_item(i);
            vfx_emitter_desc *d = &b->emitters[i];
            // the game's usual step is within one effect frame of last_t (the one-frame path of spawn / move_particles)
            float t = rb(20) ? e->last_t : rb(40) ? e->last_t + rf(0, 0.9f) : rf(-2, 50);
            int sub = ri(0, 7);
            if (trace)
                fprintf(stderr, "  emitter %d\n", sub);
            switch (sub) {
            case 0: e->update(d, t, rb(80) ? &pos : NULL, rb(80) ? &orient : NULL, rb(30)); break;
            case 1: e->spawn(d, t, rf(0.001f, 0.2f), q); break;
            case 2: if (e->particles) e->init_particle(d, e->particles, rf(0, 1), rf(0, 0.2f), q); break;
            case 3: {
                vfx_force_params f[3];
                for (int k = 0; k < 3; k++) {
                    f[k].pos = rv(3);
                    f[k].dir = rv(1);
                    f[k].strength = rf(-5, 5);
                    f[k].v1c = rb(40) ? 0 : rf(0, 1);
                    f[k].v20 = rb(40) ? 0 : rf(-2, 2);
                    f[k].v24 = rf(-2, 2);
                    f[k].v28 = rf(-2, 2);
                }
                if (e->particles)
                    e->apply_forces(d, e->particles, f, ri(0, 3), rf(0, 0.1f));
                break;
            }
            case 4: e->move_particles(d, t, rf(0.001f, 0.2f)); break;
            case 5: e->init(d); break;
            case 6: e->get_transform(d, t, rb()); break;
            case 7: {
                long long r1 = 0, r2 = 0;
                DIRECT(F_EM_RENDER, rs_vfx_em_render(e, d, t), REF_EM(e)->cpp_render(d, t));
                break;
            }
            }
            break;
        }
        case 17:
        case 18:
        case 19: {   // the mesh functions
            if (!b->num_nodes || (vi->id_bits >> 9) == 511)
                break;
            int i = ri(0, b->num_nodes - 1);
            fx_rec98 *m = vi->list18_item(i);
            vfx_node_desc *d = &b->node_descs[i];
            float t = rf(-5, 40);
            long long r1 = 0, r2 = 0;
            int sub = ri(0, 5);
            if (trace)
                fprintf(stderr, "  mesh %d\n", sub);
            switch (sub) {
            case 0: m->update_frame(d, t); break;
            case 1: m->init(d); m->stub_ret10(1, 2, 3, 4); break;
            case 2: {
                vfx_last_mesh_instance = rb() ? NULL : m;
                const vector3 *pp = rb(70) ? &pos : NULL;
                const matrix *po = rb(70) ? &orient : NULL;
                DIRECT(F_M_RENDER, rs_vfx_m_render(m, d, t, pp, po), REF_MESH(m)->cpp_render(d, t, pp, po));
                break;
            }
            case 3:
                DIRECT(F_M_RENDER_BILLBOARDS, rs_vfx_m_render_billboards(m, d, t), REF_MESH(m)->cpp_render_billboards(d, t));
                break;
            case 4:
            case 5:
                m->update_frame(d, t);
                DIRECT(F_M_RENDER_MESH, rs_vfx_m_render_mesh(m, d, t), REF_MESH(m)->cpp_render_mesh(d, t));
                break;
            }
            break;
        }
        case 20: {   // relocation of a copy of a descriptor (the pointers moved by a fake base and back)
            long long r1 = 0, r2 = 0;
            char *hb = (char *)(uintptr_t)(ri(0, 1) ? 0x100 : 0), *bb = (char *)(uintptr_t)0x40;
            if (b->num_nodes) {
                vfx_node_desc *nd = anew<vfx_node_desc>();
                *nd = b->node_descs[ri(0, b->num_nodes - 1)];
                // base 0: the copy shares its sub-records with the original, which must stay valid
                DIRECT(F_ND_RELOCATE, rs_vfx_nd_relocate(nd, hb, NULL), RG_CPP_REF(vfx_node_desc_vfx_cpp, nd)->relocate(hb, NULL));
                *nd = b->node_descs[0];
                int fl = ri(-1, 3);
                DIRECT(F_ND_LOAD_BITMAP, rs_vfx_nd_load_bitmap(nd, fl), RG_CPP_REF(vfx_node_desc_vfx_cpp, nd)->cpp_load_bitmap(fl));
            }
            if (b->num_emitters) {
                vfx_emitter_desc *ed = anew<vfx_emitter_desc>();
                *ed = b->emitters[ri(0, b->num_emitters - 1)];
                ed->relocate(hb, bb);
            }
            break;
        }
        case 21: {   // a whole base relocated, then cleared (a copy; the original stays usable)
            long long r1 = 0, r2 = 0;
            vfx_base *cb = anew<vfx_base>();
            *cb = *b;
            cb->num_rec4c = 0;
            char *hb = (char *)(uintptr_t)0, *bb = (char *)(uintptr_t)0;
            DIRECT(F_RELOCATE_NODE, rs_vfx_relocate_node(cb, hb, bb), REF_BASE(cb)->cpp_relocate_node(hb, bb));
            cb->clear();
            break;
        }
        case 22: {   // init_nodes / release_nodes on a fresh instance of the same base
            long long r1 = 0, r2 = 0;
            if ((vi->id_bits >> 9) == 511)
                break;
            vfx_instance *ni = build_instance(bid);
            ni->id_bits = (bid << 9) | (ni->id_bits & 0x1ff);   // with a base (the C++ reads it unchecked)
            bool nl = rb(), lv = rb();
            DIRECT(F_INIT_NODES, r1 = rs_vfx_init_nodes(ni, b, nl, lv), r2 = REF_INST(ni)->cpp_init_nodes(b, nl, lv));
            if (rb(30))
                vfx_active_instance = ni;
            DIRECT(F_RELEASE_NODES, rs_vfx_release_nodes(ni), REF_INST(ni)->cpp_release_nodes());
            break;
        }
        default: {   // time passes: process every instance
            long long r1 = 0, r2 = 0;
            float ft = rf(0, 0.15f);
            DIRECT(F_PROCESS, r1 = rs_vfx_process(vi, ft, &pos, &orient), r2 = REF_INST(vi)->cpp_process(ft, &pos, &orient));
            break;
        }
        }
    }
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 200;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoi(argv[2]) : 1);
    srand(1);
    perlin_noise3(vector3(0, 0, 0));   // its tables made once, before the tests (lazy init draws rand)
    freopen("NUL", "w", stdout);   // the units' printf
    trace = getenv("VFX_DT_TRACE") != NULL;
    arena_init();
    world_init(&w0);
    world_init(&w1);
    world_init(&w2);
    for (int r = 0; r < rounds; r++) {
        if (trace)
            fprintf(stderr, "round %d\n", r);
        round_once();
    }
    unsigned long long total = 0;
    for (int f = 0; f < N_FN; f++) {
        unsigned long long rs, cpp, checks, diffs;
        rust_vfx_function_counts(f, &rs, &cpp, &checks, &diffs);
        unsigned long long n = checks + direct_cases[f], d = diffs + direct_diffs[f];
        total += d;
        fprintf(stderr, "%-28s %llu cases %llu differences (Rust %llu, C++ %llu)\n", rust_vfx_function_name(f), n, d, rs, cpp);
    }
    fprintf(stderr, "events: long tag names %llu; particle NaNs that differ only as NaNs %llu\n", rs_vfx_counters[RS_VFX_F_COUNT],
            rust_vfx_nan_sign_diffs());
    fprintf(stderr, "total differences: %llu\n", total);
    return total ? 1 : 0;
}
