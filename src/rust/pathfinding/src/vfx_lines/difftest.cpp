// The vfx_lines module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/vfx_lines.md). Built by
// tools/rust-vfx_lines-difftest.mjs with the 64-bit build's clang flags: the four units with RUST_VFX_LINES (their bodies
// the C++ references), the glue in check mode with every call compared (VFX_LINES_COMPARE_ALL), the module's Rust alone
// (difftest_root.rs), and the real vector, matrix, quaternion, floatmath, clip and polygon-buffer units. No game files.
//
//   rust-vfx_lines-difftest.exe [rounds (2000)] [seed (1)]
//
// The compared functions run through the check-mode glue. The trace-only ones (drawing, bitmap loading, the console
// command) are compared here: the world (the arena, the globals below, the log of the stand-ins) is saved, the Rust
// export runs, its world is kept, the saved one is written back, the C++ body runs, and both worlds are compared. A
// drawing call ends with gr_poly_buffer_flush, so what it recorded reaches the log as back-end calls.
// One row per function: "<name> <N> cases <D> differences". Exit code 0 only when there is no difference and no
// function without a case.
#include <windows.h>
#include <math.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_gr_3d_0x50d9b0.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"
#include "vsdk/gr/unnamed_gr_line_0x53e520.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"
#include "vsdk/gr/unnamed_poly_split_0x55f110.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/console.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "engine/rust/vfx_lines_rust.h"

void rust_vfx_lines_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                    unsigned long long *diffs);
const char *rust_vfx_lines_function_name(int f);

// ---- The arena (below 4 GB: the PTR32 fields) and the log ------------------------------------------------------------------

#define ARENA (1 << 20)
static unsigned char *A, *A_cur;
static void arena_init()
{
    for (uintptr_t a = 0x10000000; a < 0xe0000000 && !A; a += 0x01000000)
        A = (unsigned char *)VirtualAlloc((void *)a, ARENA, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!A) {
        fprintf(stderr, "no memory below 4 GB\n");
        exit(2);
    }
}
static void arena_reset() { A_cur = A + 4096; }   // room before the first record: a curve read at index -1
static void *amem(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (A_cur + n > A + ARENA) {
        fprintf(stderr, "arena full\n");
        exit(2);
    }
    void *p = A_cur;
    memset(p, 0, n);
    A_cur += n;
    return p;
}
static unsigned p32(const void *p) { return (unsigned)(uintptr_t)p; }

static unsigned char dlog[1 << 20];
static int dlog_n, backend_calls;
static void L(int tag, const void *p, size_t n)
{
    if (dlog_n + 4 + (int)n > (int)sizeof dlog) {
        fprintf(stderr, "log full\n");
        exit(2);
    }
    memcpy(dlog + dlog_n, &tag, 4);
    if (n)
        memcpy(dlog + dlog_n + 4, p, n);
    dlog_n += 4 + (int)n;
}
static void Lf(int tag, float a, float b = 0, float c = 0, float d = 0) { float v[4] = { a, b, c, d }; L(tag, v, sizeof v); }
static void Li(int tag, int a, int b = 0, int c = 0, int d = 0) { int v[4] = { a, b, c, d }; L(tag, v, sizeof v); }

// ---- The random source ---------------------------------------------------------------------------------------------------------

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
static quaternion rquat()
{
    quaternion q(rf(-1, 1), rf(-1, 1), rf(-1, 1), rf(-1, 1));
    float l = sqrtf(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    return l < 0.01f ? quaternion(0, 0, 0, 1) : quaternion(q.x / l, q.y / l, q.z / l, q.w / l);
}

// ---- Stand-ins: the projection (as unnamed_gr_3d writes it), the back end, bitmaps, bones, the console -------------------------

gr__Screen gr_screen;
matrix gr_view_matrix, gr_eye_matrix;
vector3 gr_view_pos, gr_matrix_scale;
float gr_projection_xmul = 320, gr_projection_ymul = 240, gr_far_clip_z = 60;
bool gr_far_clip_enabled;
gr_vertex *gr_clip_vlist_a[25], *gr_clip_vlist_b[25];
gr::Mode gr_line_3d_mode(0, 0, 0, 3, 4, 0);
char string_buffer[2048];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
static unsigned next_arg_type;
void exp_log(const char *f, ...)
{
    static int n;
    if (n++ < 40) {
        va_list ap;
        va_start(ap, f);
        vfprintf(stderr, f, ap);
        va_end(ap);
        fputc('\n', stderr);
    }
}
ubyte gr_code_vertex(gr_vertex *v)
{
    ubyte c = 0;
    if (v->x > v->z) c = 4;
    if (v->y > v->z) c |= 0x10;
    if (-v->z > v->x) c |= 2;
    if (-v->z > v->y) c |= 8;
    if (v->z <= 0.0f) c |= 0x20;
    if (gr_far_clip_enabled && v->z > gr_far_clip_z) c |= 1;
    v->codes = c;
    return c;
}
ubyte gr_rotate_vertex(gr_vertex *out, const vector3 *p)
{
    vector3 d = *p - gr_view_pos;
    *(vector3 *)out = d.rotated(gr_view_matrix);
    out->flags = 0;
    L(1, p, sizeof *p);
    return gr_code_vertex(out);
}
ubyte gr_project_vertex(gr_vertex *v)
{
    if (v->flags & 3)
        return v->flags;
    if (v->z <= 0.0f) {
        v->flags |= 2;
        return v->flags;
    }
    float w = 1.0f / v->z;
    v->flags |= 1;
    v->sw = w;
    v->sx = gr_projection_xmul * (w * v->x + 1.0f);
    v->sy = gr_projection_ymul * (1.0f - w * v->y);
    return v->flags;
}
float gr_scale_by_far_clip(float f) { Lf(2, f); return gr_matrix_scale.z * f; }
bool gr_check_normal_facing(const vector3 *, const vector3 *) { return true; }
float gr_project_size(const gr_vertex *, const float *) { return 8; }
void gr_noop_507d20(int) {}
void gr_set_color(int r, int g, int b, int a) { Li(3, r, g, b, a); }
static void log_line(int tag, gr_vertex *a, gr_vertex *b, gr::Mode m)
{
    backend_calls++;
    Lf(tag, a->sx, a->sy, a->z);
    Lf(tag, b->sx, b->sy, b->z);
    Li(tag, m.value);
}
void gr_opengl_line_3d(gr_vertex *a, gr_vertex *b, gr::Mode m) { log_line(10, a, b, m); }
void gr_d3d_line_3d(gr_vertex *a, gr_vertex *b, gr::Mode m) { log_line(11, a, b, m); }
void gr_glide_line_3d(gr_vertex *a, gr_vertex *b, gr::Mode m) { log_line(12, a, b, m); }
// What the game's passes: like gr_tmapper_multipass it leaves the last pass's colour and texture in gr_screen.
void gr_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    backend_calls++;
    Li(20, nv, npasses);
    for (int p = 0; p < npasses; p++) {
        gr_tmapper_pass *s = &passes[p];
        Li(21, s->mode.value, s->bitmap, s->r | s->g << 8 | s->b << 16 | s->a << 24, s->enabled | s->vertex_color << 1 | s->vertex_alpha << 2 | s->stage << 8);
        for (int i = 0; i < nv; i++) {
            const gr_pass_vertex_data *d = &verts[i]->pass[p];
            if (s->enabled) Lf(22, d->u, d->v);
            if (s->vertex_color) Li(23, d->r, d->g, d->b);
            if (s->vertex_alpha) Li(24, d->a);
        }
        gr_screen.current_color.r = s->r;
        gr_screen.current_color.g = s->g;
        gr_screen.current_color.b = s->b;
        gr_screen.current_color.a = s->a;
        gr_screen.current_bitmap = s->bitmap;
    }
    for (int i = 0; i < nv; i++) {
        const gr_vertex *v = verts[i]->v;
        float f[6] = { v->x, v->y, v->z, v->sx, v->sy, v->sw };
        L(25, f, sizeof f);
    }
}
void gr_poly_split_sections_draw(int nv, gr_multipass_vertex **, int np, gr_tmapper_pass *) { Li(26, nv, np); }
void sort_by_float_key(gr_sort_entry *e, int n)
{
    for (int i = 1; i < n; i++)
        for (int j = i; j > 0 && e[j - 1].key < e[j].key; j--) {
            gr_sort_entry t = e[j];
            e[j] = e[j - 1];
            e[j - 1] = t;
        }
}
// Bitmaps by handle: 1-7 frames over a time of their own; the sizes wide, tall, square and none.
static float bm_rate[8] = { 15, 8, 10, 12, 20, 24, 30, 5 };
int bm_get_num_frames(int bm, float *secs)
{
    int n = 1 + (bm & 7);
    if (secs)
        *secs = n == 1 ? 1.0f : n / (bm_rate[(bm >> 3) & 7] / 1000.0f) * 0.001f;
    return n;
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    static const int wh[6][2] = { { 64, 32 }, { 32, 64 }, { 64, 64 }, { 0, 0 }, { 100, 37 }, { 640, 480 } };
    *w = wh[(bm & 0xffff) % 6][0];
    *h = wh[(bm & 0xffff) % 6][1];
}
int bm_load(const char *name, int path, int flags)
{
    L(30, name, strlen(name));
    Li(31, path, flags);
    return flags == -1 ? 9 : (int)(strlen(name) + flags) & 3;
}
matrix43 character_instance::compute_bone_matrix(int bone)
{
    unsigned s = (unsigned)(uintptr_t)this * 2654435761u + bone * 40503u;
    quaternion q(((s >> 0) & 255) / 255.0f - 0.5f, ((s >> 8) & 255) / 255.0f - 0.5f, ((s >> 16) & 255) / 255.0f - 0.5f, 0.7f);
    float l = sqrtf(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    q = quaternion(q.x / l, q.y / l, q.z / l, q.w / l);
    matrix r;
    q.to_matrix_b(&r);
    return matrix43(vector3((float)(bone % 5), (float)(s & 15) * 0.25f, -1.5f), r);
}
void reloc_ptr(void *p, char *base)
{
    unsigned *slot = (unsigned *)p;
    if (*slot == 0)
        return;
    *slot = *slot == 0xffffffffu ? p32(base) : *slot + p32(base);
}
vector3 operator*(float s, const vector3 &v) { return vector3(s * v.x, s * v.y, s * v.z); }   // as combat.cpp
int imax(int a, int b) { return a > b ? a : b; }
void clamp_int(int *v, int lo, int hi) { *v = *v < lo ? lo : *v > hi ? hi : *v; }
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int t) { Li(40, t); arg_type = next_arg_type; }
void print_to_console(const char *text, int flags) { L(41, text, strlen(text)); Li(42, flags); }

// ---- The world of a direct comparison ------------------------------------------------------------------------------------------

static gr_vertex V[8];            // the vertices the drawing calls get
struct gref { void *p; size_t n; };
static const gref globals[] = {
    { &gr_screen, sizeof gr_screen }, { V, sizeof V }, { gr_clip_temp_verts, sizeof gr_clip_temp_verts },
    { &gr_clip_num_temp_verts, 4 }, { &Use_buffered_alpha_polys, 4 }, { &arg_type, 4 }, { string_buffer, 256 },
    { &gr_poly_buffer_count, 4 }, { &gr_poly_buffer_ptr, 8 }, { &gr_poly_active, 1 }, { &gr_poly_clip_vertex_count, 4 },
    { &gr_poly_in_progress, 1 }, { &dlog_n, 4 },
};
struct world {
    unsigned char arena[ARENA], g[8192];
    unsigned char log[sizeof dlog];
    int logn;
};
static world w0, w1, w2;
static void world_save(world *w)
{
    memcpy(w->arena, A, A_cur - A);
    size_t o = 0;
    for (const gref &g : globals) {
        memcpy(w->g + o, g.p, g.n);
        o += g.n;
    }
    if (o > sizeof w->g)
        exit(2);
    memcpy(w->log, dlog, dlog_n);
    w->logn = dlog_n;
}
static void world_restore(const world *w)
{
    memcpy(A, w->arena, A_cur - A);
    size_t o = 0;
    for (const gref &g : globals) {
        memcpy(g.p, w->g + o, g.n);
        o += g.n;
    }
}
static const char *world_diff(char *why, size_t n)
{
    for (size_t i = 0; i < (size_t)(A_cur - A); i++)
        if (w1.arena[i] != w2.arena[i]) {
            snprintf(why, n, "arena +0x%zx rs %02x cpp %02x", i, w1.arena[i], w2.arena[i]);
            return why;
        }
    if (w1.logn != w2.logn || memcmp(w1.log, w2.log, w1.logn)) {
        int i = 0;
        while (i < w1.logn && i < w2.logn && w1.log[i] == w2.log[i])
            i++;
        snprintf(why, n, "log +%d (lengths %d %d)", i, w1.logn, w2.logn);
        return why;
    }
    size_t o = 0;
    for (size_t k = 0; k < sizeof globals / sizeof *globals; k++) {
        for (size_t i = 0; i < globals[k].n; i++)
            if (w1.g[o + i] != w2.g[o + i]) {
                snprintf(why, n, "global %zu +0x%zx rs %02x cpp %02x", k, i, w1.g[o + i], w2.g[o + i]);
                return why;
            }
        o += globals[k].n;
    }
    return NULL;
}

enum {
    F_MATERIAL_LOAD_BITMAPS = 26, F_TEX_LOAD_BITMAP = 28, F_LINE_3D = 32, F_LINE_3D_WORLD, F_CMD_BUFFERED, F_SET_BUFFERED, F_POLY,
    F_CLIP_AND_PROJECT, F_BITMAP_3D_PROJECTED, F_ORIENTED_QUAD, F_BITMAP_3D, F_BITMAP_3D_ORIENTED, F_LINE_QUAD_3D
};
static unsigned long long direct_cases[RS_VFX_LINES_COUNT], direct_diffs[RS_VFX_LINES_COUNT];
static unsigned long long drawn[RS_VFX_LINES_COUNT];   // cases that logged a back-end call (tags 10-12, 20)
static bool full_buffer;
// A full polygon buffer (before each side, its content is not in the world): the next buffered begin flushes, and the
// flush leaves its own colour and texture in gr_screen.
static void fill_buffer()
{
    gr_vertex q[3];
    memset((void *)q, 0, sizeof q);
    q[0].z = q[1].z = q[2].z = 5;
    q[1].x = 1;
    q[2].y = 1;
    for (int i = 0; i < GR_POLY_BUFFER_MAX_POLYS; i++) {
        gr_poly_begin(true, (float)i, 0, false, 0);
        for (gr_vertex &v : q)
            gr_poly_vertex(&v);
        if (i == 0)
            gr_poly_set_texture(gr::Mode(1, 1, 0, 3, 0, 3), 2, 1, 2, 3, 4, 0);
        gr_poly_end();
    }
}
// Before and after one side: the polygon buffer cleared (its padding is never written) and filled on demand; then what
// the call recorded goes to the log as bytes (the sort key is in no back-end call), and the flush draws it.
static void side_begin()
{
    memset(gr_poly_buffer, 0, full_buffer ? sizeof gr_poly_buffer : 4096);
    if (full_buffer)
        fill_buffer();
}
static void side_end()
{
    if (gr_poly_buffer_ptr - gr_poly_buffer <= 4096)
        L(50, gr_poly_buffer, gr_poly_buffer_ptr - gr_poly_buffer);
    gr_poly_buffer_flush();
}
template <class Rs, class Cpp> static void direct(int f, Rs rs, Cpp cpp)
{
    static int shown;
    char why[200];
    dlog_n = 0;
    backend_calls = 0;
    world_save(&w0);
    side_begin();
    int r = rs();
    side_end();
    world_save(&w1);
    world_restore(&w0);
    side_begin();
    int v = cpp();
    side_end();
    world_save(&w2);
    const char *d = world_diff(why, sizeof why);
    if (!d && r != v) {
        snprintf(why, sizeof why, "result rs %d cpp %d", r, v);
        d = why;
    }
    direct_cases[f]++;
    drawn[f] += backend_calls > 0;
    full_buffer = false;
    if (d) {
        direct_diffs[f]++;
        if (shown++ < 20)
            fprintf(stderr, "differs: %s: %s\n", rust_vfx_lines_function_name(f), d);
    }
    gr_clip_num_temp_verts = 0;
}

// ---- Builders --------------------------------------------------------------------------------------------------------------------

// A key channel: runs (1, n, value) and single keys; empty (10%) or broken (a run of length 0, an odd first byte that is not 1).
static void rchannel(vfx_channel *c, int lo, int hi)
{
    memset((void *)c, 0, sizeof *c);
    c->base_value = (short)(rb(5) ? ri(-32768, 32767) : ri(lo / 4, hi / 4));
    c->bytes = rb(30);
    if (rb(10))
        return;
    unsigned char *d = (unsigned char *)amem(80);
    int n = ri(1, 12), sz = 0;
    for (int k = 0; k < n; k++) {
        short v = (short)ri(lo, hi);
        if (rb(60)) {
            d[sz++] = rb(3) ? 3 : 1;
            d[sz++] = (unsigned char)(rb(2) ? 0 : rb(5) ? 255 : ri(1, 9));
        } else {
            v &= ~1;
        }
        d[sz++] = (unsigned char)v;
        if (!c->bytes)
            d[sz++] = (unsigned char)(v >> 8);
    }
    c->data = (char *)d;
    c->size = (ushort)sz;
    if (rb(20)) {   // a cache somewhere on its way: the next eval starts from it or over
        c->cursor = 0;
        c->frame = ri(0, 3);
    }
}
static void rchannels(vfx_channel *c, int n, int lo, int hi)
{
    for (int i = 0; i < n; i++)
        rchannel(c + i, lo, hi);
}
static float rtime(int frames) { return rb(25) ? (float)ri(-1, frames + 1) : rb(10) ? rf(-3, 0) : rf(0, (float)frames + 2); }
static unsigned rptr() { return rb(20) ? 0u : rb(20) ? 0xffffffffu : rnd(); }
static void rnode(vfx_node *n, int lo = -3000, int hi = 3000)
{
    n->header.name = (int)rptr();
    n->header.link = (int)rptr();
    *(unsigned *)&n->header.data = rb(20) ? 0 : rnd();
    rchannels(&n->pos.x, 3, lo, hi);
    rchannels(&n->orient.x, 4, -16383, 16383);
}

static void test_channels()
{
    vfx_vec_channel *vc = (vfx_vec_channel *)amem(sizeof *vc);
    vfx_quat_channel *qc = (vfx_quat_channel *)amem(sizeof *qc);
    rchannels(&vc->x, 3, -32768, 32767);
    rchannels(&qc->x, 4, -16383, 16383);
    for (int i = 0; i < 12; i++) {
        int f = rb(80) ? ri(0, 40) : rb() ? ri(-5, 400) : (int)rnd();
        vc->x.eval(f);
        vc->eval(ri(0, 30));
        qc->eval(ri(0, 30));
    }
    vfx_force_desc *fd = (vfx_force_desc *)amem(sizeof *fd);
    rnode(fd);
    rchannels(&fd->ch64, 5, -32768, 32767);
    int frames = ri(1, 30);
    fd->header.frame_word = frames << 8 | ri(0, 255);
    for (int i = 0; i < 3; i++) {
        int f = ri(0, frames);
        fd->get_pos(f);
        fd->get_orient(f);
        fd->get_channel64(f);
        fd->get_channel70(f);
        fd->get_channel7c(f);
        fd->get_channel88(f);
        fd->get_channel94(f);
    }
    fx_rec4c *r = (fx_rec4c *)amem(sizeof *r);
    *(unsigned *)&r->owner = p32(r) + 64 * ri(0, 9);
    r->bone = ri(0, 60);
    r->fixed = rb(10);
    r->on_bone = rb();
    r->_bit31 = rb();
    r->time = rb(30) ? 0.0f : rf(-1, 20);
    r->pos = rv(10);
    r->rot = rquat();
    r->prev_pos = rv(10);
    r->prev_rot = rquat();
    vfx_force_params *out = (vfx_force_params *)amem(sizeof *out);
    for (int i = 0; i < 3; i++) {
        r->update(fd, rtime(frames));
        r->get_transform(fd, out, rtime(frames));
    }
    r->clear();

    vfx_dummy_desc *dd = (vfx_dummy_desc *)amem(sizeof *dd);
    rnode((vfx_node *)dd);
    dd->flags = (ushort)(ri(0, 20) | (rb() ? 0x8000 : 0));
    fx_rec2c *s = (fx_rec2c *)amem(sizeof *s);
    *(unsigned *)&s->ci = p32(s);
    s->tag = ri(0, 60);
    s->bound = rb();
    s->placed = rb(15);
    s->hidden = rb();
    s->v08 = rv(5);
    s->q14 = rquat();
    for (int i = 0; i < 3; i++)
        s->update(dd, rtime(20));
    s->reset();

    vfx_camera_desc *cam = (vfx_camera_desc *)amem(sizeof *cam);
    rnode((vfx_node *)cam, -32768, 32767);
    cam->start_frame = (short)ri(-2, 5);
    cam->end_frame = (short)ri(3, 30);
    vector3 *cp = (vector3 *)amem(sizeof *cp);
    quaternion *cq = (quaternion *)amem(sizeof *cq);
    for (int i = 0; i < 3; i++)
        cam->get_transform(rtime(30), cp, cq);

    char *hb = (char *)(uintptr_t)rnd(), *b = (char *)(uintptr_t)rnd();
    vc->relocate(b);
    qc->relocate(b);
    fd->header.relocate(hb, b);
    fd->relocate(hb, b);
    dd->relocate(hb, b);
    cam->relocate(hb, b);
}

static void test_materials()
{
    vfx_material *m = (vfx_material *)amem(sizeof *m);
    m->flags = (ushort)rnd();
    if (rb(60))
        m->curve34_mode = 1;
    m->rate = rb() ? 15 : ri(0, 511);
    m->num34 = (ushort)ri(1, 16);
    m->num44 = (ushort)ri(1, 16);
    m->num48 = (ushort)ri(1, 16);
    ubyte *c[3];
    for (int k = 0; k < 3; k++) {
        c[k] = (ubyte *)amem(48) + 16;
        for (int i = -16; i < 32; i++)
            c[k][i] = (ubyte)(rb(20) ? 255 : ri(0, 255));
    }
    m->curve34 = c[0];
    m->curve44 = c[1];
    m->curve48 = c[2];
    static const char *const names[] = { "", "$off", "fire.tga", "a", "smoke01.vbm" };
    for (int j = 0; j < 3; j++) {
        char *s = (char *)amem(16);
        strcpy(s, names[ri(0, 4)]);
        if (rb(10))
            s = NULL;
        if (j < 2) {
            m->layers[j].name = s;
            m->layers[j].bitmap = rb(15) ? ri(-1, 0) : ri(1, 64);
            m->layers[j].start = rb() ? 0 : ri(-3, 9);
            m->layers[j].rate = rb() ? 1.0f : rf(0, 3);
            m->layers[j].mode = ri(0, 3);
        } else {
            m->name = s;
        }
    }
    for (int i = 0; i < 8; i++) {
        float t = rb(60) ? ri(0, 600) * 0.5f : rf(-3, 60);   // updates fall on half frames: the exact multiples
        m->layers[0].get_frame_bitmap(t);
        m->layers[1].get_frame_bitmap(t);
        m->layers[0].get_frame_bitmap_frac(rb(20) ? (float)ri(0, 1) : rf(0, 1));
        // The first 16 bytes before and behind a curve are its own: t * rate / 15 stays within -1..num + 1.
        float lim = 15.0f / (m->rate ? m->rate : 1);
        float u = rb(30) ? ri(0, 16) * lim : rf(-0.9f, 17) * lim;
        m->eval_curve34(u);
        m->eval_curve44(u);
        m->eval_curve48(u);
    }
    int flags = ri(-1, 5);
    direct(F_TEX_LOAD_BITMAP, [&] { rs_vfx_lines_tex_load_bitmap(&m->layers[0], flags); return 0; },
           [&] { static_cast<vfx_tex_layer_vl_cpp *>(&m->layers[0])->load_bitmap(flags); return 0; });
    direct(F_MATERIAL_LOAD_BITMAPS, [&] { rs_vfx_lines_material_load_bitmaps(m, flags); return 0; },
           [&] { static_cast<vfx_material_vl_cpp *>(m)->load_bitmaps(flags); return 0; });
    char *hb = (char *)(uintptr_t)rnd(), *b = (char *)(uintptr_t)rnd();
    m->layers[1].relocate(hb);
    m->relocate(hb, b);

    vfx_base_tag *t = (vfx_base_tag *)amem(sizeof *t);
    t->count = ri(0, 6);
    vfx_tag_ref *refs = (vfx_tag_ref *)amem(sizeof *refs * 8);
    for (int i = 0; i < 8; i++)
        *(unsigned *)&refs[i].rec = rb(30) ? 0 : rnd();
    *(unsigned *)&t->name = rptr();
    *(unsigned *)&t->_unk04[0] = rptr();
    *(unsigned *)&t->_unk04[4] = rb() ? 0 : rnd();
    *(unsigned *)&t->refs = p32(refs) - p32(b);   // the file's offset
    t->relocate(hb, b);
}

static gr::Mode rmode() { return gr::Mode(ri(0, 2), ri(0, 2), ri(0, 3), ri(0, 5), ri(0, 4), ri(0, 3)); }
static void rvertex(gr_vertex *v, float spread)
{
    unsigned char *p = (unsigned char *)v;
    for (size_t i = 0; i < sizeof *v; i++)
        p[i] = (unsigned char)ri(0, 60);
    v->z = rb(10) ? rf(-3, 0.5f) : rf(0.5f, 70);
    v->x = v->z * rf(-spread, spread);
    v->y = v->z * rf(-spread, spread);
    v->u = rf(0, 2);
    v->v = rf(0, 2);
    v->a = rb(60) ? 255 : (ubyte)ri(0, 254);
    v->_unk1a = (ubyte)ri(0, 15);
    v->flags = 0;
    gr_code_vertex(v);
    if (rb(20))
        gr_project_vertex(v);
}
// Vertices outside one side plane or its neighbour, not both: after the clip against the first, what is left can lie
// wholly outside the second.
static void rcorner(gr_vertex *v, int n)
{
    float sx = rb() ? 1.0f : -1.0f, sy = rb() ? 1.0f : -1.0f;
    for (int i = 0; i < n; i++) {
        bool x_out = rb();
        v[i].z = rf(1, 50);
        v[i].x = sx * v[i].z * (x_out ? rf(1.05f, 3) : rf(0.5f, 0.95f));
        v[i].y = sy * v[i].z * (x_out ? rf(0.5f, 0.95f) : rf(1.05f, 3));
        v[i].flags = 0;
        gr_code_vertex(&v[i]);
    }
}
static void test_draw()
{
    static const int modes[3] = { GR_DIRECT3D, GR_GLIDE, GR_OPENGL };
    memset(&gr_screen, 0, sizeof gr_screen);
    gr_screen.mode = modes[rb(70) ? 2 : ri(0, 1)];
    gr_screen.max_bitmap_w = gr_screen.max_bitmap_h = 256;
    gr_screen.current_bitmap = rb(20) ? -1 : ri(0, 40);
    gr_screen.current_color.r = (ubyte)ri(0, 255);
    gr_screen.current_color.g = (ubyte)ri(0, 255);
    gr_screen.current_color.b = (ubyte)ri(0, 255);
    gr_screen.current_color.a = rb() ? 255 : (ubyte)ri(0, 254);
    gr_screen.poly_arg_a4 = ri(0, 3);
    gr_view_pos = rv(5);
    rquat().to_matrix_b(&gr_view_matrix);
    gr_matrix_scale = vector3(rf(0.5f, 2), rf(0.5f, 2), rb() ? rf(0.01f, 0.1f) : rf(0.1f, 2));
    gr_far_clip_enabled = rb(30);
    Use_buffered_alpha_polys = rb(70);
    for (gr_vertex &v : V)
        rvertex(&v, rb() ? 0.9f : 2.0f);
    if (rb(30))
        rcorner(V, 2);
#define DRAW(F, RS, CPP) do { full_buffer = rb(10); direct(F, [&] { return (int)(RS); }, [&] { return (int)(CPP); }); } while (0)
    gr::Mode m = rmode();
    float ang = rb(20) ? 0.0f : rf(-7, 7), sz = rf(0, 4), wd = rf(0, 4), ht = rf(0, 4);
    vector3 a = gr_view_pos + rv(20), b = rb(5) ? a : gr_view_pos + rv(20);
    DRAW(F_LINE_3D, rs_vfx_lines_line_3d(&V[0], &V[1], m.value), cpp_gr_line_3d(&V[0], &V[1], m));
    DRAW(F_LINE_3D_WORLD, (rs_vfx_lines_line_3d_world(&a, &b, m.value), 0), (cpp_gr_line_3d_world(&a, &b, m), 0));
    gr_vertex *list[32];
    int n = ri(3, 6);
    for (int i = 0; i < n; i++)
        list[i] = &V[i];
    bool fd = rb();
    float depth = rf(0.5f, 50);
    DRAW(F_POLY, rs_vfx_lines_poly(n, list, m.value, fd, depth), cpp_gr_poly(n, list, m, fd, depth));
    DRAW(F_BITMAP_3D_PROJECTED, rs_vfx_lines_bitmap_3d_projected(&V[6], ang, sz, m.value), cpp_gr_bitmap_3d_projected(&V[6], ang, sz, m));
    DRAW(F_ORIENTED_QUAD, rs_vfx_lines_oriented_quad(&V[7], ang, wd, ht, m.value), cpp_gr_bitmap_3d_oriented_quad(&V[7], ang, wd, ht, m));
    DRAW(F_BITMAP_3D, rs_vfx_lines_bitmap_3d(&a, ang, sz, m.value), cpp_gr_bitmap_3d(&a, ang, sz, m));
    DRAW(F_BITMAP_3D_ORIENTED, rs_vfx_lines_bitmap_3d_oriented(&a, ang, wd, ht, m.value), cpp_gr_bitmap_3d_oriented(&a, ang, wd, ht, m));
    DRAW(F_LINE_QUAD_3D, rs_vfx_lines_line_quad_3d(&a, &b, wd, m.value), cpp_gr_line_quad_3d(&a, &b, wd, m));
    for (gr_vertex &v : V)
        rvertex(&v, rb() ? 0.9f : 1.6f);
    if (rb(40))
        rcorner(V, n);
    for (int i = 0; i < n; i++)
        list[i] = &V[i];
    gr_clip_and_project_poly(n, list);   // through the check-mode glue
    gr_clip_num_temp_verts = 0;

    calling_a_command_function = rb();
    doing_help_for_comand = rb(30);
    checking_status_for_command = rb(30);
    static const unsigned args[4] = { ARG_TRUE, ARG_FALSE, ARG_NONE, ARG_INT };
    next_arg_type = args[ri(0, 3)];
    DRAW(F_CMD_BUFFERED, (rs_vfx_lines_cmd_buffered(), 0), (cpp_cmd_use_buffered_alpha_polys(), 0));
    gr_set_use_buffered_alpha_polys(rb());
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 2000;
    rng_state = 0x9e3779b97f4a7c15ull * (argc > 2 ? atoi(argv[2]) : 1) + 1;
    arena_init();
    gr_poly_reset_clip_verts();
    for (int r = 0; r < rounds; r++) {
        arena_reset();
        test_channels();
        arena_reset();
        test_materials();
        arena_reset();
        test_draw();
    }
    unsigned long long bad = 0, none = 0;
    for (int f = 0; f < RS_VFX_LINES_COUNT; f++) {
        unsigned long long rs, cpp, checks, diffs;
        rust_vfx_lines_function_counts(f, &rs, &cpp, &checks, &diffs);
        checks += direct_cases[f];
        diffs += direct_diffs[f];
        printf("%-24s %8llu cases %6llu differences", rust_vfx_lines_function_name(f), checks, diffs);
        if (drawn[f])
            printf(", %llu reached the back end", drawn[f]);
        printf("\n");
        bad += diffs;
        none += checks == 0;
    }
    printf("total: %llu differences, %llu functions without a case\n", bad, none);
    return bad || none ? 1 : 0;
}
