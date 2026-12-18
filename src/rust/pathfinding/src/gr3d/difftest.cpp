// The gr3d module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/gr3d.md). Built and run by
// tools/rust-gr3d-difftest.mjs with the 64-bit build's clang flags. No game files.
//
// Default mode: the five plain C++ units (compiled WITHOUT RUST_GR3D, as the plain 64-bit build compiles them) against
// the Rust exports rs_gr3d_*. With GR3D_CHECK_WRAPPER: the units WITH RUST_GR3D (their bodies are the cpp_* references)
// and the glue in check mode comparing every call: the public name must leave what the reference leaves, and the glue
// must report no difference.
//
//   rust-gr3d-difftest.exe [cases per function (20000)] [seed (1)]      GR3D_ONLY=<rs name>: that function alone
//
// Both sides use the C++'s globals. A case fills the globals and the arena its function can touch with random values,
// saves them, runs the C++, keeps every range, restores, runs the Rust, and compares the result, what the back end was
// asked to draw (the stand-in logs the whole content of each gr_tmapper_multipass call) and every range, bit for bit;
// in the cases given NaNs or infinities (one in 32), two NaNs count as equal. Exit code 0 only with no difference.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#ifdef GR3D_CHECK_WRAPPER
#define REPRO_RAND_STANDIN      // the glue's snapshot refers to the rand accessor
#include "modern/repro_rand.h"
#endif
#include "engine/rust/gr3d_rust.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"
#include "vsdk/os/console.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/directx/gr_direct3d.h"

typedef unsigned int u32;
typedef class gr_clip_plane clip_plane_t;
typedef gr_poly_vertex_rec mrec;
#define MV(p) ((gr_multipass_vertex *)(p))

// ---- The stand-ins -----------------------------------------------------------------------------------------------------

gr__Screen gr_screen;
float Gr_level_fog_multiplier = 1.0f;
IDirect3DDevice7 *d3d_device;
float command_argument_float;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
char string_buffer[1024];
void process_command(int) {}
void print_to_console(const char *, int) {}
console_command::console_command(const char *, const char *, void (*)()) {}
// What gr_light_record::read refers to (it has no caller and is not ported).
vector3 file_zero_vector;
quaternion file_identity_quaternion;
char File::read_int8(int, char d) { return d; }
bool File::read_bool(int, bool d) { return d; }
float File::read_float(int, float d) { return d; }
void File::read_string(char *, int, int, const char *) {}
void File::read_vector(vector3 *, int, const vector3 *) {}
void File::read_quaternion(quaternion *, int, const quaternion *) {}
int imax(int a, int b) { return a > b ? a : b; }
vector3 operator*(float s, const vector3 &v) { return vector3(v.x * s, v.y * s, v.z * s); }

static u32 logw[1 << 16];
static int logn;
static void log_word(u32 w) { if (logn < (int)(sizeof logw / 4)) logw[logn++] = w; }
static void log_mem(const void *p, int n) { for (int i = 0; i + 4 <= n; i += 4) { u32 w; memcpy(&w, (const char *)p + i, 4); log_word(w); } }

void gr_zbuffer_clear(bool on) { log_word(0x1000 + on); }
HRESULT gr_d3d_set_default_transforms(IDirect3DDevice7 *, float z) { log_word(0x2000); log_mem(&z, 4); return 0; }
static const int bm_sizes[8][2] = { { 64, 128 }, { 256, 256 }, { 512, 256 }, { 1024, 512 }, { 2048, 2048 }, { 4096, 512 }, { 256, 4096 }, { 4096, 4096 } };
void bm_get_dimensions(int bm, int *w, int *h)
{
#ifndef GR3D_CHECK_WRAPPER          // the check glue asks once for each side
    log_word(0x3000 + bm);
#endif
    *w = bm_sizes[bm & 7][0]; *h = bm_sizes[bm & 7][1];
}
void gr_tmapper_multipass(int nv, gr_multipass_vertex **verts, int npasses, gr_tmapper_pass *passes)
{
    log_word(0x4000 + nv);
    log_word(npasses);
    for (int p = 0; p < npasses; p++) {
        gr_tmapper_pass t;
        memset(&t, 0, sizeof t);
        memcpy(&t, &passes[p], 0x11);
        log_mem(&t, sizeof t);
    }
    for (int i = 0; i < nv; i++) {
        const gr_vertex *v = verts[i]->v;
        log_mem(v, 0x18);
        log_word(v->codes | v->flags << 8);
        log_word(gr_screen.tint_enabled);
        for (int p = 0; p < npasses; p++) {
            const gr_pass_vertex_data *d = &verts[i]->pass[p];
            if (passes[p].enabled)
                log_mem(d, 8);
            if (passes[p].vertex_color)
                log_word(d->r | d->g << 8 | d->b << 16);
            if (passes[p].vertex_alpha)
                log_word(d->a);
        }
    }
}

// ---- The two sides -----------------------------------------------------------------------------------------------------

struct api {
#define X(checked, ret, name, rs, params, args) ret (*rs) params;
    GR3D_FUNCTIONS(X)
#undef X
};
#ifdef GR3D_CHECK_WRAPPER
#define X(checked, ret, name, rs, params, args) cpp_##name,
static const api side_c = { GR3D_FUNCTIONS(X) };
#undef X
#define X(checked, ret, name, rs, params, args) name,
static const api side_r = { GR3D_FUNCTIONS(X) };
#undef X
void rust_gr3d_test_sampling(unsigned long long first, unsigned long long every);
unsigned long long rust_gr3d_test_compared(int f);
unsigned long long rust_gr3d_differences();
void exp_log(const char *fmt, ...)
{
    static int shown;
    if (shown++ > 20)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}
int exp_ini_int(const char *, const char *, int d) { return d; }
#else
void gr3d_light_desc_reset(gr_light_desc *d) { d->reset(); }
extern "C" void gr3d_cb_zbuffer_clear(bool on) { gr_zbuffer_clear(on); }
extern "C" void gr3d_cb_d3d_default_transforms(float z) { gr_d3d_set_default_transforms(d3d_device, z); }
extern "C" void gr3d_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
extern "C" void gr3d_cb_tmapper_multipass(int nv, gr_multipass_vertex **v, int n, gr_tmapper_pass *p) { gr_tmapper_multipass(nv, v, n, p); }
#define X(checked, ret, name, rs, params, args) name,
static const api side_c = { GR3D_FUNCTIONS(X) };
#undef X
#define X(checked, ret, name, rs, params, args) rs_gr3d_##rs,
static const api side_r = { GR3D_FUNCTIONS(X) };
#undef X
#endif
#define X(checked, ret, name, rs, params, args) #rs,
static const char *const names[GR3D_F_COUNT] = { GR3D_FUNCTIONS(X) };
#undef X

// ---- The arena and the state -------------------------------------------------------------------------------------------

static struct arena {
    vector3 p[48];
    matrix m[4];
    plane pl[8];
    gr_vertex v[40];
    mrec mv[40];
    void *la[80], *lb[80];
    gr_tmapper_pass ps[4];
    gr_sort_entry se[64];
    gr_poly_split_rec sr[3];
    int i[8];
    float f[8];
    ubyte b[64];
    gr_light_desc ld;
    ix_ray ray;
} A;

struct range { const char *name; void *p; size_t n; };
enum { BUF_USED = 6144 };
#define R(v) { #v, (void *)&v, sizeof v }
static const range ranges[] = {
    R(A), R(gr_screen), R(Gr_level_fog_multiplier), R(Gr_far_min), R(Gr_far_max), R(gr_depth_scale), R(gr_view_zfar),
    R(gr_view_matrix), R(gr_view_pos), R(gr_light_matrix), R(gr_light_base), R(gr_eye_matrix), R(gr_eye_pos), R(gr_matrix_scale),
    R(gr_instance_stack), R(gr_frustum_planes), R(gr_frustum_fog_plane), R(gr_view_clip_width), R(gr_view_clip_height),
    R(gr_projection_xadd), R(gr_projection_yadd), R(gr_projection_xmul), R(gr_projection_ymul), R(gr_projection_xmul_copy),
    R(gr_projection_ymul_neg), R(gr_one_over_matrix_scale_z), R(gr_far_clip_enabled), R(gr_far_clip_dist), R(gr_far_clip_z),
    R(gr_view_depth_scale), R(gr_instance_depth), R(gr_num_frustum_planes), R(gr_clip_temp_verts), R(gr_clip_num_temp_verts),
    R(gr_poly_split_free_list), R(gr_poly_split_active_list), R(gr_poly_split_pool), R(gr_poly_clip_vertices),
    R(gr_poly_texture_slots), R(gr_poly_active), R(gr_poly_clip_records), { "gr_poly_buffer_polys", gr_poly_buffer_polys, 64 * 8 },
    R(gr_poly_depth), R(gr_poly_vertices), { "gr_poly_buffer", gr_poly_buffer, BUF_USED }, R(gr_poly_multitexture),
    R(gr_poly_clip_vertex_ptrs), R(gr_poly_fixed_depth), R(gr_poly_clip_vertex_count), R(gr_poly_clip_verts_ready),
    R(gr_poly_in_progress), R(gr_poly_num_vertices), R(gr_poly_num_textures), R(gr_poly_cur_texture), R(gr_poly_cur_texture_index),
    R(gr_poly_uv_cursor), R(gr_poly_rgb_cursor), R(gr_poly_alpha_cursor), R(gr_poly_arg2), R(gr_poly_buffer_count),
    R(gr_poly_buffer_limit), R(gr_poly_buffer_ptr), R(gr_poly_buffer_first_overflow),
};
#undef R
enum { NR = sizeof ranges / sizeof ranges[0] };
static char s0[1 << 17], s1[1 << 17];
static size_t state_size() { size_t n = 0; for (const range &r : ranges) n += r.n; return n; }
static void copy_out(char *d) { for (const range &r : ranges) { memcpy(d, r.p, r.n); d += r.n; } }
static void copy_in(const char *s) { for (const range &r : ranges) { memcpy(r.p, s, r.n); s += r.n; } }

// ---- Random values -----------------------------------------------------------------------------------------------------

static unsigned long long rs0;
static u32 rnd()
{
    rs0 ^= rs0 << 13;
    rs0 ^= rs0 >> 7;
    rs0 ^= rs0 << 17;
    return (u32)(rs0 >> 16);
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (u32)(hi - lo + 1)); }
static float rf(float lo, float hi) { return (float)(lo + (double)(hi - lo) * rnd() / 4294967295.0); }
static bool wild;      // this case may hold NaNs and infinities
static float gf()
{
    static const float pool[] = { 0.0f, -0.0f, 1.0f, -1.0f, 0.5f, 2.0f, 0.0001f, -0.0001f, 0.004f, 3.0f };
    static float last;
    int k = ri(0, 31);
    if (wild && k == 0) {
        static const u32 w[] = { 0x7fc00000, 0x7f800000, 0xff800000, 0xffc00000 };
        u32 x = w[ri(0, 3)];
        float f;
        memcpy(&f, &x, 4);
        return f;
    }
    if (k < 4)
        return pool[ri(0, 9)];
    if (k < 6)
        return last;
    if (k < 8)
        return last = rf(-1e5f, 1e5f);
    if (k < 14)
        return last = rf(-1.0f, 1.0f);
    return last = rf(-10.0f, 10.0f);
}
static vector3 gv() { float x = gf(), y = gf(), z = gf(); return vector3(x, y, z); }
static vector3 unit()
{
    vector3 v(rf(-1, 1), rf(-1, 1), rf(-1, 1));
    float l = sqrtf(v.x * v.x + v.y * v.y + v.z * v.z) + 1e-3f;
    return vector3(v.x / l, v.y / l, v.z / l);
}
static matrix gm() { matrix m; m.rvec = unit(); m.uvec = unit(); m.fvec = unit(); return m; }
static ubyte gb() { int k = ri(0, 7); return k == 0 ? 0 : k == 1 ? 255 : (ubyte)ri(0, 255); }

// The clip codes, for consistent input polygons (not under test here).
static ubyte code_of(const vector3 &v)
{
    return (v.x > v.z ? 4 : 0) | (v.y > v.z ? 0x10 : 0) | (-v.z > v.x ? 2 : 0) | (-v.z > v.y ? 8 : 0) | (v.z <= 0.0f ? 0x20 : 0) |
           (gr_far_clip_enabled && v.z > gr_far_clip_z ? 1 : 0);
}
static void fill_vertex(gr_vertex *v)
{
    *(vector3 *)v = gv();
    v->sx = gf(); v->sy = gf(); v->sw = gf();
    v->codes = code_of(*v);
    v->flags = ri(0, 3) ? 0 : (ubyte)ri(0, 7);
    v->_unk1a = ri(0, 1) ? 0xf : (ubyte)ri(0, 15);
    v->index = (ubyte)rnd();
    v->u = gf(); v->v = gf(); v->u2 = gf(); v->v2 = gf();
    v->r = gb(); v->g = gb(); v->b = gb(); v->a = gb();
}
// A planar convex polygon around a point in front of the viewer (a clipping pass adds at most one vertex to it).
static void convex(vector3 *out, int n, float size)
{
    vector3 c(rf(-2, 2), rf(-2, 2), rf(-1, 6)), a = unit() * size, b = unit() * size;
    float t0 = rf(0, 6.28f);
    for (int i = 0; i < n; i++) {
        float t = t0 + 6.2831853f * i / n;
        out[i] = c + a * cosf(t) + b * sinf(t);
    }
}
static void polygon_vertices(int n)
{
    vector3 p[32];
    convex(p, n, rf(0.2f, 8.0f));
    for (int i = 0; i < n; i++) {
        *(vector3 *)&A.v[i] = p[i];
        A.v[i].codes = code_of(p[i]);
        A.v[i].flags = 0;
    }
}
static void fill_pass(gr_tmapper_pass *t, bool sections)
{
    t->mode.value = rnd();
    t->bitmap = ri(-1, 7);
    t->enabled = ri(0, 3) != 0;
    t->vertex_color = ri(0, 1);
    t->vertex_alpha = ri(0, 1);
    t->stage = (ubyte)rnd();
    t->sectioned = sections && ri(0, 1);
    if (t->sectioned) {
        t->bitmap = ri(2, 7);
        t->enabled = true;     // else a clipped vertex keeps stale uvs, with any number of sections
    }
    t->r = gb(); t->g = gb(); t->b = gb(); t->a = gb();
}
static void fill_rec(mrec *m, float uvmax)
{
    for (int k = 0; k < GR_POLY_MAX_PASSES; k++) {
        gr_pass_vertex_data *d = &m->pass[k];
        d->u = ri(0, 9) ? rf(0, uvmax) : 0.25f * uvmax;
        d->v = ri(0, 9) ? rf(0, uvmax) : 0.5f * uvmax;
        d->r = gb(); d->g = gb(); d->b = gb(); d->a = gb();
    }
}

enum { G_VIEW = 1, G_ARENA = 2, G_VERTS = 4, G_CLIP = 8, G_POLY = 16, G_SPLIT = 32 };
static int groups_of(int f)
{
    if (f == GR3D_F_setup_3d) return G_VIEW | G_ARENA | G_POLY;
    if (f >= GR3D_F_split_sections_draw && f <= GR3D_F_split_edge_vertex) return G_VIEW | G_ARENA | G_VERTS | G_POLY | G_SPLIT;
    if (f >= GR3D_F_poly_reset_clip_verts) return G_VIEW | G_ARENA | G_VERTS | G_POLY;
    if (f >= GR3D_F_clip_edge && f <= GR3D_F_clip_polygon) return G_VIEW | G_VERTS | G_CLIP;
    return G_VIEW | G_ARENA | G_VERTS;
}
static void fill_view()
{
    gr_screen.mode = ri(0x66, 0x68);
    gr_screen.aspect = rf(0.5f, 2.0f);
    gr_screen.offset_x = ri(-5, 700); gr_screen.offset_y = ri(-5, 500);
    gr_screen.clip_width = ri(1, 2048); gr_screen.clip_height = ri(1, 1600);
    gr_screen.max_bitmap_w = 2048; gr_screen.max_bitmap_h = ri(0, 3) ? 2048 : 256;
    gr_screen.tint_enabled = ri(0, 1);
    gr_screen.tint_r = ri(0, 3) ? rf(0, 1) : gf(); gr_screen.tint_g = ri(0, 3) ? rf(0, 1) : gf(); gr_screen.tint_b = rf(-1, 2);
    Gr_level_fog_multiplier = rf(0.5f, 2.0f);
    Gr_far_min = rf(10, 60); Gr_far_max = rf(60, 400);
    gr_view_zfar = ri(0, 3) ? rf(10, 400) : Gr_far_max;
    gr_view_matrix = gm(); gr_view_pos = gv(); gr_light_matrix = gm(); gr_light_base = gv(); gr_eye_matrix = gm(); gr_eye_pos = gv();
    gr_matrix_scale = vector3(rf(0.001f, 3), rf(0.001f, 3), rf(0.001f, 3));
    gr_projection_xmul = rf(1, 1024); gr_projection_ymul = rf(1, 800);
    gr_one_over_matrix_scale_z = rf(0.1f, 300);
    gr_far_clip_enabled = ri(0, 3) != 0;
    gr_far_clip_dist = ri(0, 3) ? rf(1, 500) : Gr_far_min;
    gr_far_clip_z = rf(0.5f, 8.0f);
    gr_instance_depth = ri(1, 3);
    for (gr_instance_entry &e : gr_instance_stack) {
        e.lighting = ri(0, 1);
        e.view_pos = gv(); e.view_matrix = gm(); e.light_base = gv(); e.light_matrix = gm();
    }
    gr_num_frustum_planes = ri(1, 8);
    for (int i = 0; i <= 8; i++) {
        clip_plane_t &c = i < 8 ? gr_frustum_planes[i] : gr_frustum_fog_plane;
        c.flag = (ubyte)rnd();
        c.pl.normal = unit();
        c.pl.d = ri(0, 2) ? rf(-30, 2) : gf();
        c.near_corner = ri(0, 7); c.far_corner = ri(0, 7);
    }
}
static void fill_poly()
{
    for (int i = 0; i < GR_POLY_MAX_CLIP_VERTS; i++) {
        gr_poly_clip_vertex_ptrs[i] = &gr_poly_clip_records[i];
        gr_poly_clip_records[i].v = &gr_poly_clip_vertices[i];
    }
    gr_poly_clip_vertex_count = ri(0, 2);
    gr_poly_clip_verts_ready = ri(0, 1);
    gr_poly_active = ri(0, 1);
    for (gr_tmapper_pass &t : gr_poly_texture_slots)
        fill_pass(&t, false);
    gr_poly_num_textures = ri(0, 3);
    gr_poly_num_vertices = ri(0, 10);
    for (mrec &m : gr_poly_vertices) {
        fill_rec(&m, 3.0f);
        m.v = &A.v[ri(0, 39)];
    }
    gr_poly_cur_texture_index = ri(0, 3);
    gr_poly_cur_texture = &gr_poly_texture_slots[gr_poly_cur_texture_index];
    gr_poly_uv_cursor = &gr_poly_vertices[ri(0, 31)];
    gr_poly_rgb_cursor = &gr_poly_vertices[ri(0, 31)];
    gr_poly_alpha_cursor = &gr_poly_vertices[ri(0, 31)];
    gr_poly_depth = rf(0.01f, 9); gr_poly_fixed_depth = ri(0, 1); gr_poly_multitexture = ri(0, 7) == 0;
    gr_poly_in_progress = ri(0, 1); gr_poly_arg2 = ri(0, 9);
    gr_poly_buffer_first_overflow = ri(0, 1);
    gr_poly_buffer_limit = &gr_poly_buffer[GR_POLY_BUFFER_SIZE - 0x200];
    for (int i = 0; i < 256; i++)
        gr_poly_buffer[ri(0, 1023)] = (ubyte)rnd();
    gr_poly_buffer_ptr = gr_poly_buffer + ri(0, 1000);
    gr_poly_buffer_count = ri(0, 60);
}
// A command buffer as the game records it: whole polygons.
static void put_raw(const void *p, int n) { memcpy(gr_poly_buffer_ptr, p, n); gr_poly_buffer_ptr += n; }
static void put_op(int op, int b1, int b2, int b3) { ubyte x[4] = { (ubyte)op, (ubyte)b1, (ubyte)b2, (ubyte)b3 }; put_raw(x, 4); }
static void record(int polys)
{
    static const float depths[] = { 1.0f, 2.0f, 2.0f, 3.5f };
    gr_poly_buffer_ptr = gr_poly_buffer;
    gr_poly_buffer_count = polys;
    gr_poly_active = false;
    for (int k = 0; k < polys; k++) {
        gr_poly_buffer_polys[k] = gr_poly_buffer_ptr;
        bool fixed = ri(0, 1);
        float z = ri(0, 1) ? depths[ri(0, 3)] : rf(0, 50);
        put_op(fixed ? GR_POLY_OP_BEGIN_DEPTH : GR_POLY_OP_BEGIN, rnd(), 0, 0);
        put_raw(&z, 4);
        if (fixed) {
            float d = rf(0.1f, 5);
            put_raw(&d, 4);
        }
        int n = ri(3, 5);
        vector3 p[8];
        convex(p, n, rf(0.2f, 6));
        for (int i = 0; i < n; i++) {
            put_op(GR_POLY_OP_VERTEX, code_of(p[i]), 0, 0);
            put_raw(&p[i], 12);
        }
        for (int t = ri(0, 2); t >= 0; t--) {
            put_op(GR_POLY_OP_TEXTURE, rnd(), 0, 0);
            int w[2] = { (int)rnd(), t == 0 && ri(0, 3) == 0 ? ri(2, 7) : ri(-1, 1) };     // one sectioned texture at most
            put_raw(w, 8);
            put_op(gb(), gb(), gb(), gb());
            if (w[1] >= 2 || ri(0, 4))
                for (int i = 0; i < n; i++) { float uv[2] = { rf(0, 0.12f), rf(0, 0.12f) }; put_op(GR_POLY_OP_UV, 0, 0, 0); put_raw(uv, 8); }
            if (ri(0, 1))
                for (int i = 0; i < n; i++) put_op(GR_POLY_OP_RGB, gb(), gb(), gb());
            if (ri(0, 1))
                for (int i = 0; i < n; i++) put_op(GR_POLY_OP_ALPHA, gb(), 0, 0);
        }
        put_op(GR_POLY_OP_END, 0, 0, 0);
    }
}

// ---- A case ------------------------------------------------------------------------------------------------------------

static int Q[8];
static float F[4];
static void codes_for(int n, bool multi)
{
    A.b[0] = 0;
    A.b[1] = 0xff;
    for (int i = 0; i < n; i++) {
        ubyte c = multi ? A.mv[i].v->codes : A.v[i].codes;
        A.b[0] |= c;
        A.b[1] &= c;
    }
}

static void prep(int f)
{
    wild = ri(0, 31) == 0;
    bool w = wild;
    int g = groups_of(f);
    for (int &q : Q) q = ri(0, 1 << 20);
    for (float &x : F) x = gf();
    if (g & G_VIEW) fill_view();
    if (g & G_ARENA) {
        for (vector3 &p : A.p) p = gv();
        for (matrix &m : A.m) m = gm();
        for (plane &p : A.pl) { p.normal = unit(); p.d = gf(); }
        for (float &x : A.f) x = gf();
        for (int &x : A.i) x = rnd();
        for (ubyte &x : A.b) x = (ubyte)rnd();
        memset(&A.ld, 0x55, sizeof A.ld);
        A.ray.origin = gv(); A.ray.dir = gv();
    }
    if (g & G_VERTS)
        for (gr_vertex &v : A.v) fill_vertex(&v);
    if (g & G_CLIP) {
        gr_clip_num_temp_verts = ri(0, 8);
        for (gr_vertex &v : gr_clip_temp_verts) if (ri(0, 7) == 0) fill_vertex(&v);
    }
    if (g & G_POLY) fill_poly();
    for (int i = 0; i < 40; i++) {
        if (g & (G_POLY | G_SPLIT)) fill_rec(&A.mv[i], 1.0f);
        A.mv[i].v = &A.v[i];
    }
    wild = false;
    int n = ri(3, 6);
    switch (f) {
    case GR3D_F_setup_3d:
        F[0] = ri(0, 3) ? rf(5, 150) : ri(0, 1) ? 2.0f : rf(0.1f, 1.99f);
        break;
    case GR3D_F_fov_to_vertical:
        F[0] = ri(0, 1) ? rf(2, 170) : rf(0.01f, 2);
        break;
    case GR3D_F_start_instance:
        gr_instance_depth = ri(0, 4);
        break;
    case GR3D_F_stop_instance:
        gr_instance_depth = ri(1, 5);
        break;
    case GR3D_F_set_far_clip:
        F[0] = ri(0, 2) ? rf(0.5f, 300) : 1.0f;
        break;
    case GR3D_F_check_normal_facing:
        if (ri(0, 3) == 0)
            A.p[1] = gr_view_pos;
        break;
    case GR3D_F_screen_to_world_ray:
        F[0] = rf(-10, 2000); F[1] = rf(-10, 1600);
        break;
    case GR3D_F_cull_sphere:
        F[0] = ri(0, 3) ? rf(0, 20) : gf();
        break;
    case GR3D_F_sort_by_float_key:
        Q[0] = ri(-1, 64);
        for (gr_sort_entry &e : A.se) { e.key = ri(0, 3) ? rf(-5, 5) : (float)ri(0, 3); e.value = rnd(); }
        break;
    case GR3D_F_float_key_less:
        A.se[0].key = gf(); A.se[1].key = ri(0, 2) ? gf() : A.se[0].key;
        break;
    case GR3D_F_clip_edge:
    case GR3D_F_poly_clip_edge:
        Q[0] = 1 << ri(0, 5);
        if (ri(0, 1)) polygon_vertices(3);
        if (ri(0, 7) == 0) A.v[1].z = A.v[0].z;
        gr_poly_num_textures = ri(0, 4);
        break;
    case GR3D_F_clip_line:
        if (ri(0, 2)) polygon_vertices(3);
        A.la[0] = &A.v[0]; A.la[1] = &A.v[1];
        Q[0] = ri(0, 7) ? A.v[0].codes | A.v[1].codes : ri(0, 31);
        break;
    case GR3D_F_clip_plane:
    case GR3D_F_clip_polygon:
    case GR3D_F_poly_clip_plane:
    case GR3D_F_poly_clip_planes:
    case GR3D_F_poly_clip_and_draw:
    case GR3D_F_poly_end: {
        bool multi = f >= GR3D_F_poly_reset_clip_verts;
        polygon_vertices(n);
        bool odd = w || ri(0, 7) == 0;     // a NaN, or codes that do not fit the positions: uvs of any size, so no sections
        if (w) A.v[ri(0, n - 1)].x = NAN;
        else if (odd) {
            n = ri(3, 4);
            for (int i = 0; i < n; i++) A.v[i].codes = (ubyte)ri(0, 7);
        }
        if (f == GR3D_F_poly_end && ri(0, 15) == 0) n = 0;
        for (int i = 0; i < 80; i++) { A.la[i] = NULL; A.lb[i] = NULL; }
        for (int i = 0; i < n; i++) A.la[i] = multi ? (void *)&A.mv[i] : (void *)&A.v[i];
        codes_for(n, false);
        A.i[0] = n;
        Q[0] = 1 << ri(0, multi ? 5 : 4);
        if (multi) {
            gr_poly_num_vertices = n;
            gr_poly_num_textures = ri(0, 7) ? ri(1, 4) : 0;
            gr_poly_clip_vertex_count = 0;
            for (int i = 0; i < n; i++) gr_poly_vertices[i].v = &A.v[i];
            if (f == GR3D_F_poly_end) gr_poly_active = ri(0, 7) == 0;
            if (odd) gr_poly_multitexture = false;
            if (gr_poly_multitexture)
                {
                // Few sections: the clip pool holds 64 vertices, and the C++ overflows it past that (notes, "undefined behaviour").
                fill_pass(&gr_poly_texture_slots[0], true);
                for (mrec &m : gr_poly_vertices) fill_rec(&m, 0.12f);
                for (mrec &m : A.mv) fill_rec(&m, 0.12f);
            }
        }
        break;
    }
    case GR3D_F_bbox_get_corner:
        Q[0] = ri(0, 15) ? ri(0, 7) : ri(-1, 9);
        break;
    case GR3D_F_polygon_clip_to_plane:
    case GR3D_F_polygon_clip_to_planes:
    case GR3D_F_polygon_touches_planes:
    case GR3D_F_plane_classify_point:
        Q[0] = ri(0, 7) ? ri(3, 8) : f == GR3D_F_polygon_clip_to_planes ? ri(31, 33) >= 32 ? 32 : 3 : ri(0, 3);
        Q[1] = ri(0, 6);
        F[0] = ri(0, 1) ? 0.0f : rf(-1, 1);
        convex(A.p, 8, rf(0.5f, 8));
        if (Q[0] <= 8 && Q[0] > 0) convex(A.p, Q[0], rf(0.5f, 8));
        for (plane &p : A.pl)                       // through a point of the polygon, or just beside it
            if (ri(0, 3)) {
                const vector3 &q = A.p[ri(0, 7)];
                p.d = -(p.normal.x * q.x + p.normal.y * q.y + p.normal.z * q.z) + (ri(0, 1) ? 0.0f : rf(-0.0003f, 0.0003f) + (ri(0, 1) ? rf(-2, 2) : 0.0f));
            }
        break;
    case GR3D_F_split_sections_draw:
    case GR3D_F_split_at_tex_line:
    case GR3D_F_split_edge_vertex:
        polygon_vertices(n);
        for (int i = 0; i < n; i++) A.v[i].z = fabsf(A.v[i].z) + 0.1f;
        Q[0] = n;
        Q[1] = ri(1, 4);
        for (gr_tmapper_pass &t : A.ps) fill_pass(&t, true);
        for (int i = 0; i < 80; i++) A.la[i] = i < n ? &A.mv[i] : NULL;
        gr_poly_clip_vertex_count = 0;
        memset(A.sr, 0, sizeof A.sr);
        A.sr[0].nv = n;
        for (int i = 0; i < n; i++) A.sr[0].verts[i] = MV(&A.mv[i]);
        Q[2] = ri(0, Q[1] - 1);
        Q[3] = ri(0, 1);
        F[0] = ri(0, 3) ? rf(0, 1) : ri(0, 1) ? 0.25f : 0.5f;
        F[1] = rf(0, 1);
        break;
    case GR3D_F_float_strictly_between:
        F[2] = ri(0, 2) ? gf() : F[ri(0, 1)];
        break;
    case GR3D_F_poly_begin:
        if (ri(0, 1)) {
            record(ri(0, 5));
            gr_poly_clip_vertex_count = 0;
            if (ri(0, 1)) gr_poly_buffer_limit = gr_poly_buffer + ri(0, 400);
        }
        break;
    case GR3D_F_buf_flush:
        record(ri(0, 8));
        gr_poly_clip_vertex_count = 0;
        break;
    case GR3D_F_buf_skip: case GR3D_F_buf_put_data: case GR3D_F_buf_get_data:
        Q[0] = ri(0, 32);
        break;
    case GR3D_F_poly_set_texture:
        Q[0] = ri(-1, 7);
        break;
    }
    if (f >= GR3D_F_buf_skip && f <= GR3D_F_buf_put_byte)
        gr_poly_active = ri(0, 1);
}

static void run(int f, const api &a)
{
    float r;
    logn = 0;
    gr::Mode mode;
#define FL(x) do { r = (x); log_mem(&r, 4); } while (0)
#define PTR(x) do { long long q = (long long)(size_t)(x); log_mem(&q, 8); } while (0)
    switch (f) {
    case GR3D_F_setup_3d: a.setup_3d(&A.m[0], &A.p[0], F[0], Q[0] & 1, 0); break;
    case GR3D_F_setup_frustum: a.setup_frustum(); break;
    case GR3D_F_get_view_fov: a.get_view_fov(&A.f[0], &A.f[1]); break;
    case GR3D_F_fov_to_vertical: FL(a.fov_to_vertical(F[0])); break;
    case GR3D_F_start_instance: a.start_instance(&A.p[0], &A.m[0], Q[0] & 1); break;
    case GR3D_F_stop_instance: a.stop_instance(); break;
    case GR3D_F_set_far_clip: a.set_far_clip(F[0]); break;
    case GR3D_F_code_vertex: log_word(a.code_vertex(&A.v[0])); break;
    case GR3D_F_rotate_vertex: log_word(a.rotate_vertex(&A.v[0], Q[0] & 1 ? &A.p[0] : (vector3 *)&A.v[0])); break;
    case GR3D_F_rotate_vertices: a.rotate_vertices(A.v, A.p, Q[0] % 41); break;
    case GR3D_F_offset_point_depth: a.offset_point_depth(&A.v[0], F[0]); break;
    case GR3D_F_project_vertex: log_word(a.project_vertex(&A.v[0])); break;
    case GR3D_F_check_normal_facing: log_word(a.check_normal_facing(&A.p[0], &A.p[1])); break;
    case GR3D_F_screen_to_world_ray: a.screen_to_world_ray(&A.ray, F[0], F[1]); break;
    case GR3D_F_project_size: FL(a.project_size(&A.v[0], &A.f[0])); break;
    case GR3D_F_scale_by_far_clip: FL(a.scale_by_far_clip(F[0])); break;
    case GR3D_F_vector_scaled_z: FL(a.vector_scaled_z(&A.v[0])); break;
    case GR3D_F_cull_sphere: log_word(a.cull_sphere(&A.p[0], F[0], Q[0] & 1)); break;
    case GR3D_F_cull_bounding_box: log_word(a.cull_bounding_box(&A.p[0], &A.p[1])); break;
    case GR3D_F_get_eye: a.get_eye(&A.p[0], &A.m[0]); break;
    case GR3D_F_sort_by_float_key: a.sort_by_float_key(A.se, Q[0]); break;
    case GR3D_F_float_key_less: log_word(a.float_key_less(&A.se[0], &A.se[1])); break;
    case GR3D_F_matrix43_compose: a.matrix43_compose(&A.m[0], &A.p[0], &A.m[1], &A.p[1]); break;
    case GR3D_F_light_desc_reset: a.light_desc_reset(&A.ld); break;
    case GR3D_F_clip_edge: PTR(a.clip_edge(Q[0], &A.v[0], &A.v[1])); break;
    case GR3D_F_clip_alloc_temp_vertex: PTR(a.clip_alloc_temp_vertex()); break;
    case GR3D_F_clip_line: a.clip_line((gr_vertex **)&A.la[0], (gr_vertex **)&A.la[1], (ubyte)Q[0]); break;
    case GR3D_F_clip_plane: log_word(a.clip_plane(Q[0], (gr_vertex **)A.la, (gr_vertex **)A.lb, &A.i[0], A.b)); break;
    case GR3D_F_clip_polygon: PTR(a.clip_polygon((gr_vertex **)A.la, (gr_vertex **)A.lb, &A.i[0], A.b)); break;
    case GR3D_F_bbox_from_points: a.bbox_from_points(&A.p[0], &A.p[1], &A.p[2], &A.p[3]); break;
    case GR3D_F_bbox_expand_by_vector: a.bbox_expand_by_vector(&A.p[0], &A.p[1], &A.p[2]); break;
    case GR3D_F_bbox_get_corner: a.bbox_get_corner(&A.p[0], Q[0], &A.p[1], &A.p[2]); break;
    case GR3D_F_bbox_corner_indices: a.bbox_corner_indices(&A.p[0], &A.i[0], &A.i[1]); break;
    case GR3D_F_polygon_clip_to_plane: log_word(a.polygon_clip_to_plane(Q[0], A.p, A.p + 16, A.pl)); break;
    case GR3D_F_plane_classify_point: log_word(a.plane_classify_point(A.pl, A.p, F[0])); break;
    case GR3D_F_polygon_clip_to_planes: log_word(a.polygon_clip_to_planes(Q[0], A.p, A.p + 16, A.pl, Q[1])); break;
    case GR3D_F_polygon_touches_planes: log_word(a.polygon_touches_planes(Q[0], A.p, A.pl, Q[1], F[0])); break;
    case GR3D_F_split_sections_draw: a.split_sections_draw(Q[0], (gr_multipass_vertex **)A.la, Q[1], A.ps); break;
    case GR3D_F_split_at_tex_line: log_word(a.split_at_tex_line(&A.sr[0], &A.sr[1], &A.sr[2], Q[1], A.ps, Q[2], Q[3], F[0])); break;
    case GR3D_F_float_strictly_between: log_word(a.float_strictly_between(F[0], F[1], F[2])); break;
    case GR3D_F_split_edge_vertex: PTR(a.split_edge_vertex(MV(&A.mv[0]), MV(&A.mv[1]), F[1], Q[1], A.ps)); break;
    case GR3D_F_poly_reset_clip_verts: a.poly_reset_clip_verts(); break;
    case GR3D_F_poly_begin: a.poly_begin(Q[0] & 1, F[0], Q[1], Q[0] >> 1 & 1, F[1]); break;
    case GR3D_F_buf_skip: a.buf_skip(Q[0]); break;
    case GR3D_F_buf_put_byte: a.buf_put_byte((ubyte)Q[0]); break;
    case GR3D_F_buf_put_float: a.buf_put_float(F[0]); break;
    case GR3D_F_poly_vertex: a.poly_vertex(&A.v[Q[0] % 40]); break;
    case GR3D_F_buf_put_vector: a.buf_put_vector(&A.p[0]); break;
    case GR3D_F_poly_set_texture:
        mode.value = Q[7];
        a.poly_set_texture(mode, Q[0], A.b[0], A.b[1], A.b[2], A.b[3], Q[1]);
        break;
    case GR3D_F_buf_put_int: a.buf_put_int(Q[0]); break;
    case GR3D_F_buf_put_data: a.buf_put_data(A.b, Q[0]); break;
    case GR3D_F_poly_uv: a.poly_uv(F[0], F[1]); break;
    case GR3D_F_poly_rgb: a.poly_rgb(A.b[0], A.b[1], A.b[2]); break;
    case GR3D_F_poly_alpha: a.poly_alpha(A.b[0]); break;
    case GR3D_F_poly_end: log_word(a.poly_end()); break;
    case GR3D_F_poly_clip_and_draw: log_word(a.poly_clip_and_draw(A.b, (gr_multipass_vertex **)A.la, (gr_multipass_vertex **)A.lb)); break;
    case GR3D_F_poly_clip_planes: PTR(a.poly_clip_planes((gr_multipass_vertex **)A.la, (gr_multipass_vertex **)A.lb, &A.i[0], A.b)); break;
    case GR3D_F_poly_clip_plane: log_word(a.poly_clip_plane(Q[0], (gr_multipass_vertex **)A.la, (gr_multipass_vertex **)A.lb, &A.i[0], A.b)); break;
    case GR3D_F_poly_clip_edge: PTR(a.poly_clip_edge(Q[0], MV(&A.mv[0]), MV(&A.mv[1]))); break;
    case GR3D_F_buf_flush: a.buf_flush(); break;
    case GR3D_F_buf_get_byte: log_word(a.buf_get_byte()); break;
    case GR3D_F_buf_get_float: FL(a.buf_get_float()); break;
    case GR3D_F_buf_get_int: log_word(a.buf_get_int()); break;
    case GR3D_F_buf_get_vector: a.buf_get_vector(&A.p[0]); break;
    case GR3D_F_buf_get_data: a.buf_get_data(A.b, Q[0]); break;
    default: printf("no case for %s\n", names[f]); exit(3);
    }
    // A replayed polygon's vertices were the function's own stack: their addresses mean nothing after it.
    for (mrec &m : gr_poly_vertices)
        if (!((char *)m.v >= (char *)&A && (char *)m.v < (char *)(&A + 1)))
            m.v = NULL;
}

static bool is_nan(u32 w) { return (w & 0x7f800000) == 0x7f800000 && (w & 0x7fffff); }
static bool same(const u32 *a, const u32 *b, size_t words, bool nan_ok, size_t *at)
{
    for (size_t i = 0; i < words; i++)
        if (a[i] != b[i] && !(nan_ok && is_nan(a[i]) && is_nan(b[i]))) {
            *at = i;
            return false;
        }
    return true;
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 20000;
    int seed = argc > 2 ? atoi(argv[2]) : 1;
    const char *only = getenv("GR3D_ONLY");
    if (state_size() > sizeof s0) {
        printf("state too large: %u\n", (unsigned)state_size());
        return 3;
    }
#ifdef GR3D_CHECK_WRAPPER
    rust_gr3d_test_sampling(~0ull >> 1, 1);
#endif
    static u32 log1[1 << 16];
    long long total = 0, bad = 0;
    for (int f = 0; f < GR3D_F_COUNT; f++) {
        if (only && strcmp(only, names[f]))
            continue;
        rs0 = 0x9e3779b97f4a7c15ull * (unsigned)(seed * 1000 + f + 1);
        for (int i = 0; i < 8; i++) rnd();
        for (const range &r : ranges) if (r.p != (void *)&gr_poly_buffer) memset(r.p, 0, r.n);
        long long d = 0, nan_cases = 0, draws = 0;
        for (int k = 0; k < cases; k++) {
            prep(f);
            bool nan_ok = false;
            copy_out(s0);
            for (size_t i = 0; i < state_size() / 4 && !nan_ok; i++) nan_ok = (((u32 *)s0)[i] & 0x7f800000) == 0x7f800000 && k % 8 == 0;
            run(f, side_c);
            copy_out(s1);
            int n1 = logn;
            memcpy(log1, logw, n1 * 4);
            copy_in(s0);
            run(f, side_r);
            for (int i = 0; i < n1; i++) draws += (log1[i] >> 12) == 4;
            size_t at = 0;
            char why[160] = "";
            if (n1 != logn || !same(log1, logw, n1, false, &at)) {
                size_t at2;
                if (n1 != logn || !same(log1, logw, n1, true, &at2))
                    snprintf(why, sizeof why, "result / draw log word %u: cpp %08x rs %08x (lengths %d %d)", (unsigned)at, log1[at], logw[at], n1, logn);
                else
                    nan_cases++;
            }
            const char *s = s1;
            for (int i = 0; i < NR && !why[0]; i++) {
                const range &r = ranges[i];
                if (memcmp(s, r.p, r.n)) {
                    static u32 wa[1 << 15], wb[1 << 15];
                    size_t words = (r.n + 3) / 4;
                    wa[words - 1] = wb[words - 1] = 0;
                    memcpy(wa, s, r.n);
                    memcpy(wb, r.p, r.n);
                    if (!same(wa, wb, words, true, &at))
                        snprintf(why, sizeof why, "%s +0x%x: cpp %08x rs %08x", r.name, (unsigned)at * 4, wa[at], wb[at]);
                    else
                        nan_cases++;
                }
                s += r.n;
            }
            if (why[0] && ++d <= 3)
                printf("  %s case %d: %s\n", names[f], k, why);
        }
        total += cases;
        bad += d;
        printf("%-24s %d cases %lld differences", names[f], cases, d);
        if (nan_cases) printf(" (%lld with NaNs of other bits)", nan_cases);
        if (draws) printf(" (%lld draw log words 0x4xxx)", draws);
#ifdef GR3D_CHECK_WRAPPER
        printf(" (glue compared %llu)", rust_gr3d_test_compared(f));
#endif
        printf("\n");
    }
#ifdef GR3D_CHECK_WRAPPER
    printf("the glue's own differences: %llu\n", rust_gr3d_differences());
    bad += (long long)rust_gr3d_differences();
#endif
    printf("total: %lld cases, %lld differences\n", total, bad);
    return bad != 0;
}
