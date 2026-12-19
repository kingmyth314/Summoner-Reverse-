// The levelrender module's differential test (Rust port round 11, 2026-12-19; src/rust/notes/levelrender.md). Built and run
// by tools/rust-levelrender-difftest.mjs with the 64-bit build's clang flags. No game files.
//
// Default mode: the plain C++ unit (compiled WITHOUT RUST_LEVELRENDER, as the plain 64-bit build compiles it) against the
// Rust exports rs_levelrender_*, which reach this file's stand-ins through the glue's own shims. With
// LEVELRENDER_CHECK_WRAPPER: the unit WITH RUST_LEVELRENDER (its bodies are the cpp_* references) and the glue in check mode
// comparing every call: the public name must leave what the reference leaves and make the same world calls once, and the
// glue must report no difference.
//
//   rust-levelrender-difftest.exe [cases per row (3000)] [seed (1)]      LEVELRENDER_ONLY=<row>: that row alone
//
// A case makes a random level object (groups, seams, lightmaps, textures, lights, a view that clips much of it), fills every
// work array with garbage, runs the C++, keeps the arrays and the log of world calls (a draw logs every vertex it reads),
// restores, runs the Rust and compares all of it bit for bit, two NaNs counting as equal in float arrays. Exit code 0 only
// with no difference.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <math.h>
#ifdef LEVELRENDER_CHECK_WRAPPER
#define REPRO_RAND_STANDIN      // the glue's snapshot refers to the rand accessor
#include "modern/repro_rand.h"
#endif
#include <windows.h>
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/os/console.h"
#include "vsdk/vfile/file.h"
#include "engine/rust/levelrender_rust.h"
#include "vsdk/gr/unnamed_clip_0x5590b0.h"

typedef unsigned int u32;
typedef unsigned long long u64;
void levelrender_draw_list_opengl_gl(lobj *l, int alpha, unsigned int num_lights, attached_light **lights);
void cmd_time_mult();
void cmd_space_mult();
void cmd_small_mesh_threshold();

// The unit's data (not in its header).
extern float level_light_scale, Small_mesh_threshold, Time_mult, Space_mult;
extern float levelrender_wave_vertex_face_count[12000];
extern vector3 levelrender_wave_vertex_normals[12000];
extern vector3 levelrender_wave_vertices[4000];
extern gr_vertex levelrender_face_verts[3];
extern gr_vertex *levelrender_face_vert_list[10];
extern void *levelrender_d3d_vertex_buffer;
extern vector3 levelrender_view_verts[4000];
extern ubyte levelrender_gl_vert_lit[4000];
extern ubyte levelrender_gl_vert_point_light[4000];
extern float levelrender_gl_texcoords0[4512][4];
extern float levelrender_gl_texcoords1[4512][4];
extern ubyte levelrender_gl_color_array[4512][4];
extern vector3 levelrender_gl_vertex_array[4512];
extern ushort levelrender_gl_indices[9000];

// ---- The log of world calls ----------------------------------------------------------------------------------------------

static u32 logw[1 << 20];
static int logn;
static void lw(u32 w) { if (logn < (int)(sizeof logw / 4)) logw[logn++] = w; }
static u32 canon(u32 w) { return (w & 0x7f800000) == 0x7f800000 && (w & 0x7fffff) ? 0x7fc00000 : w; }
static void lf(float f) { u32 w; memcpy(&w, &f, 4); lw(canon(w)); }
static void lv(const vector3 *v) { lf(v->x); lf(v->y); lf(v->z); }
static void lp(const void *p) { lw((u32)(size_t)p); }

// ---- The stand-ins ----------------------------------------------------------------------------------------------------------

gr__Screen gr_screen;
alignas(16) unsigned char level_s3d_storage[sizeof(s3d_level)] __asm__("level_s3d");     // without its constructor
float Gr_level_fog_multiplier = 1.0f;
IDirect3DDevice7 *d3d_device;
gr::Mode gr_mode_lightmap_multitexture(4, 1, 3, 3, 4, 0), gr_mode_level_alpha_add(1, 2, 3, 2, 1, 0),
    gr_mode_mesh_alpha(1, 2, 3, 3, 4, 0), gr_mode_flat_alpha(0, 0, 0, 3, 4, 0);

// the console
float command_argument_float;
static float next_argument;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
char string_buffer[1024];
void process_command(int types) { lw(0x1000); lw(types); command_argument_float = next_argument; }
void print_to_console(const char *s, int c) { lw(0x1001); lw(c); for (; *s; s++) lw((ubyte)*s); }
console_command::console_command(const char *, const char *, void (*)()) {}

// the lights
void light_reset_all() { lw(0x2000); }
void light_set_ambient(float r, float g, float b) { lw(0x2001); lf(r); lf(g); lf(b); }
int light_create_point(const vector3 *pos, float a, float b, float c, float d, float e, float f, bool dyn)
{
    lw(0x2002); lv(pos); lf(a); lf(b); lf(c); lf(d); lf(e); lf(f); lw(dyn);
    return 1;
}
int light_create_spot(const vector3 *pos, const vector3 *dir, float a, float b, float c, float d, float e, float f, float g,
                      float h, bool dyn, int bm, const quaternion *q)
{
    lw(0x2003); lv(pos); lv(dir); lf(a); lf(b); lf(c); lf(d); lf(e); lf(f); lf(g); lf(h); lw(dyn); lw(bm); lv((vector3 *)q);
    return 2;
}

// Direct3D: the vertex buffer's two COM calls

static ULONG STDMETHODCALLTYPE vb_release(IDirect3DVertexBuffer7 *p) { lw(0x3000); lw(p != NULL); return 0; }
static HRESULT STDMETHODCALLTYPE d3d_create_vb(IDirect3D7 *, D3DVERTEXBUFFERDESC *d, IDirect3DVertexBuffer7 **out, DWORD flags)
{
    static IDirect3DVertexBuffer7Vtbl vt;
    static IDirect3DVertexBuffer7 vb = { &vt };
    vt.Release = vb_release;
    lw(0x3001); lw(d->dwSize); lw(d->dwCaps); lw(d->dwFVF); lw(d->dwNumVertices); lw(flags);
    *out = &vb;
    return 0;
}

// OpenGL
static bool stage1;
static void log_vertex(int i)
{
    lv(&levelrender_gl_vertex_array[i]);
    u32 c;
    memcpy(&c, levelrender_gl_color_array[i], 4);
    lw(c);
    for (int k = 0; k < 4; k++) lf(levelrender_gl_texcoords0[i][k]);
    if (stage1)
        for (int k = 0; k < 4; k++) lf(levelrender_gl_texcoords1[i][k]);
}
extern "C" {
void gl_shim_glVertexPointer(GLint n, GLenum t, GLsizei s, const GLvoid *p) { stage1 = false; lw(0x4000); lw(n); lw(t); lw(s); lp(p); }
void gl_shim_glColorPointer(GLint n, GLenum t, GLsizei s, const GLvoid *p) { lw(0x4001); lw(n); lw(t); lw(s); lp(p); }
void gl_shim_glTexCoordPointer(GLint n, GLenum t, GLsizei s, const GLvoid *p)
{
    if (p == levelrender_gl_texcoords1) stage1 = true;
    lw(0x4002); lw(n); lw(t); lw(s); lp(p);
}
void gl_shim_gl_active_texture_arb(GLenum u) { lw(0x4003); lw(u); }
void gl_shim_gl_client_active_texture_arb(GLenum u) { lw(0x4004); lw(u); }
void gl_shim_glDrawArrays(GLenum m, GLint first, GLsizei count)
{
    lw(0x4005); lw(m); lw(first); lw(count);
    for (int i = first; i < first + count; i++) log_vertex(i);
}
void gl_shim_glDrawElements(GLenum m, GLsizei count, GLenum t, const GLvoid *ip)
{
    lw(0x4006); lw(m); lw(count); lw(t); lp(ip);
    for (int i = 0; i < count; i++) { int v = ((const ushort *)ip)[i]; lw(v); if (v < 4512) log_vertex(v); }
}
}
void gr_opengl_set_mode(gr::Mode m) { lw(0x5000); lw(m.value); }
int gr_opengl_tcache_set(int bm, float *us, float *vs, int stage)
{
    lw(0x5001); lw(bm); lf(*us); lf(*vs); lw(stage);
    *us = 0.5f + bm * 0.25f;
    *vs = 1.0f + bm * 0.125f;
    return 1;
}

// The clipper's caller, unit vsdk/unnamed_gr_line_0x53e520.cpp (a copy: that unit pulls in the polygon drawing). At most 8
// corners on the path without a lightmap: the original reads past levelrender_fan_tables with more.
static bool cap8;
static int clipped_polys, over8, eight;
int gr_clip_and_project_poly(int n, gr_vertex **verts)
{
    gr_vertex **list = gr_clip_vlist_a;
    ubyte codes[2], codes_or = 0, codes_and = 0xff;
    bool clipped = false;
    int i;
    for (i = 0; i < n; i++) {
        list[i] = verts[i];
        codes_and &= list[i]->codes;
        codes_or |= list[i]->codes;
    }
    if (codes_and)
        return 0;
    codes[0] = codes_or;
    codes[1] = 0;
    if (codes_or) {
        clipped = true;
        list = gr_clip_polygon(gr_clip_vlist_a, gr_clip_vlist_b, &n, codes);
        if (n == 0 || codes[1]) {
            n = 0;
            goto done;
        }
    }
    clipped_polys++;
    eight += n == 8;
    if (n > 8) {
        over8++;
        if (cap8) { n = 0; goto done; }
    }
    for (i = 0; i < n; i++) {
        gr_vertex *v = list[i];
        if (!(v->flags & 1))
            gr_project_vertex(v);
        if (v->flags & 2)
            return 0;
        verts[i] = list[i];
    }
done:
    if (clipped)
        gr_clip_free_temp_verts();
    return n;
}
void gr_zbuffer_clear(bool) {}
int imax(int a, int b) { return a > b ? a : b; }
int imin(int a, int b) { return a < b ? a : b; }

// ---- The world ----------------------------------------------------------------------------------------------------------------

enum { MAXV = 3900, MAXF = 2200, MAXG = 6 };
static struct world {
    vector3 verts[MAXV], normals[MAXV];
    vector2 uvs[MAXV];
    short dup[MAXV];
    s3d_face faces[MAXF];
    s3d_render_group groups[MAXG];
    lobj_face lfaces[MAXF];
    s3d_box boxes[MAXF];
    ubyte rgb[MAXV * 3];
    float weights[MAXV];
    int texture_bms[8], face_bms[8];
    attached_light lights[6];
    attached_light *light_list[6];
    s3d_light level_lights[12];
} W;
alignas(16) static unsigned char geom_storage[sizeof(s3d_geometry)];
#define G (*(s3d_geometry *)geom_storage)
static lobj objects[4];
static s3d_textured_record textured;
s3d_textured_record *lobj_find_textured_record(int index)
{
#ifndef LEVELRENDER_CHECK_WRAPPER   // the check glue asks once for each side
    lw(0x6000); lw(index);
#endif
    if (index != textured.lobj) lw(0x6001);
    return &textured;
}

static u64 rs0;
static u32 rnd() { rs0 ^= rs0 << 13; rs0 ^= rs0 >> 7; rs0 ^= rs0 << 17; return (u32)(rs0 >> 16); }
static int ri(int lo, int hi) { return lo + (int)(rnd() % (u32)(hi - lo + 1)); }
static float rf(float lo, float hi) { return (float)(lo + (double)(hi - lo) * rnd() / 4294967295.0); }
static bool one_in(int n) { return ri(1, n) == 1; }
static vector3 rv(float s) { float x = rf(-s, s), y = rf(-s, s), z = rf(-s, s); return vector3(x, y, z); }
static vector3 unit()
{
    vector3 v = rv(1.0f);
    float l = sqrtf(v.x * v.x + v.y * v.y + v.z * v.z) + 1e-4f;
    return vector3(v.x / l, v.y / l, v.z / l);
}
static matrix rotation()
{
    matrix m;
    m.fvec = unit();
    m.rvec = m.fvec.cross(unit());
    m.rvec.normalize();
    m.uvec = m.fvec.cross(m.rvec);
    return m;
}

static int alpha_arg;
static unsigned num_lights_arg;
static void make_view(float size)
{
    matrix m = rotation();
    gr_matrix_scale = vector3(rf(0.3f, 1.5f), rf(0.3f, 1.5f), one_in(8) ? 1.0f : rf(0.001f, 1.0f));
    gr_view_matrix.rvec = m.rvec * gr_matrix_scale.x;
    gr_view_matrix.uvec = m.uvec * gr_matrix_scale.y;
    gr_view_matrix.fvec = m.fvec * gr_matrix_scale.z;
    gr_view_pos = m.fvec * (one_in(3) ? 0.0f : -rf(0.0f, size * 3.0f)) + rv(size * 0.3f);
    gr_projection_xmul = ri(1, 1280) * 0.5f;
    gr_projection_ymul = ri(1, 960) * 0.5f;
    gr_screen.offset_x = one_in(2) ? 0 : ri(0, 200);
    gr_screen.offset_y = one_in(2) ? 0 : ri(0, 200);
    gr_far_clip_enabled = !one_in(3);
    gr_far_clip_z = rf(0.2f, 2.0f) * gr_matrix_scale.z * size;
    gr_depth_scale = rf(1e-5f, 1e-2f);
    Gr_3d_zmult = one_in(2) ? 1.0f : 0.2f;
    Gr_3d_zmax = one_in(4) ? rf(0.0f, 0.1f) : 0.998f;
    float near_z = rf(0.0f, 1.0f) * gr_far_clip_z, range = rf(0.01f, 1.5f) * gr_far_clip_z;
    gr_fog_alpha_near = one_in(4) ? 1e6f : near_z;
    gr_fog_alpha_far = near_z + range;
    gr_fog_alpha_inv_range = 1.0f / range;
    gr_fog_vertex_near = near_z * rf(0.2f, 1.2f);
    gr_fog_vertex_far = gr_fog_vertex_near + range;
    gr_tint_enabled = one_in(5);
    gr_tint_r = rf(0.0f, 1.3f);
    gr_tint_g = rf(0.0f, 1.3f);
    gr_tint_b = rf(0.0f, 1.3f);
}
static void make_lights(float size)
{
    num_lights_arg = one_in(2) ? 0 : ri(1, 4);
    for (int i = 0; i < 6; i++) {
        gr_light *lt = (gr_light *)&W.lights[i];
        lt->pos = rv(size);
        lt->r = rf(0, 1.5f); lt->g = rf(0, 1.5f); lt->b = rf(0, 1.5f);
        lt->intensity = one_in(8) ? rf(-1.0f, 0.0f) : rf(0, 2.0f);
        lt->has_range = !one_in(3);
        lt->range_near = rf(0.1f, size);
        lt->range_far = lt->range_near + rf(0.0f, size);
        W.light_list[i] = &W.lights[i];
    }
}
// kind 0: for the lightmapped path, 1: for the plain one, 2: either
static lobj *make_object(int which)
{
    static const float sizes[] = { 0.5f, 3.0f, 12.0f, 200.0f };
    float size = sizes[ri(0, 3)];
    make_view(size);
    make_lights(size);
    s3d_level &L = level_s3d;
    memset(level_s3d_storage, 0, sizeof level_s3d_storage);
    L.meshes = objects;
    L.num_textures = 8;
    L.texture_bms = W.texture_bms;
    L.lightmap_bms = W.face_bms;
    int nbms = ri(1, 8);
    for (int i = 0; i < 8; i++) { W.texture_bms[i] = ri(0, 20); W.face_bms[i] = 30 + i % nbms; }
    lobj *l = &objects[ri(0, 3)];
    memset((void *)l, 0x5a, sizeof *l);
    memset(geom_storage, 0x5a, sizeof geom_storage);
    bool big = which == 0 && one_in(12);
    int ng = ri(1, big ? 2 : MAXG), v = 0, f = 0;
    bool tint = gr_tint_enabled;
    if (which == 0)
        tint = gr_tint_enabled = false;
    // A view along z with a triangle across it in every group: it is cut by all four sides and the far plane (8 corners).
    bool across = one_in(3);
    if (across) {
        gr_view_pos = vector3(0, 0, 0);
        memset((void *)&gr_view_matrix, 0, sizeof gr_view_matrix);
        gr_view_matrix.rvec.x = gr_view_matrix.uvec.y = gr_view_matrix.fvec.z = 1.0f;
        gr_far_clip_enabled = true;
    }
    int plain_by = which == 1 && !tint ? ri(0, 1) : -1;       // why the plain path: no lightmap, or flag 0x80000
    for (int g = 0; g < ng; g++) {
        int nv = big ? ri(300, 1900) : one_in(10) ? 1 : ri(3, 60), nf = big ? ri(700, 1000) : one_in(10) ? 0 : ri(1, 40);
        W.groups[g].num_vertices = (short)nv;
        W.groups[g].num_faces = (short)nf;
        for (int i = 0; i < nv; i++) {
            int k = v + i;
            bool corner = across && i < 3 && nv >= 3, seam = i > 0 && !corner && one_in(4);
            W.dup[k] = seam ? (short)ri(1, i) : (short)-ri(1, 5);
            W.verts[k] = seam ? W.verts[k - W.dup[k]] : rv(size);
            if (corner) {
                float a = 2.0944f * i + rf(-0.6f, 0.6f), r = rf(1.2f, 2.4f), z = gr_far_clip_z * rf(0.5f, 1.2f);
                W.verts[k] = vector3(z * r * cosf(a), z * r * sinf(a), z);
            }
            W.normals[k] = seam ? W.normals[k - W.dup[k]] : unit();
            W.uvs[k] = vector2(rf(-4, 4), rf(-4, 4));
            for (int c = 0; c < 3; c++) W.rgb[k * 3 + c] = (ubyte)ri(0, one_in(2) ? 255 : 80);
            W.weights[k] = rf(0, 1);
        }
        ushort tex = (which == 0 && L.num_textures) || !one_in(3) ? (ushort)ri(1, 8) : 0;
        int lm = ri(0, 7);
        for (int i = 0; i < nf; i++) {
            s3d_face &F = W.faces[f + i];
            F.flags = one_in(4) ? 0x200 : (ushort)(rnd() & 0xfdff);
            for (int c = 0; c < 3; c++) F.v[c] = (ushort)(v + (across && i == 0 && nv >= 3 ? c : ri(0, nv - 1)));
            if (across && i == 0) F.flags |= 0x200;
            F.normal = (W.verts[F.v[1]] - W.verts[F.v[0]]).cross(W.verts[F.v[2]] - W.verts[F.v[0]]);
            F.normal.normalize();
            if (one_in(4)) lm = ri(0, 7);
            lobj_face &P = W.lfaces[f + i];
            P.texture = tex;
            P._pad2 = (ushort)rnd();
            P.lightmap = plain_by == 0 ? -1 : lm;
            P._unk7 = ri(-128, 127);
            for (int c = 0; c < 6; c++) ((float *)&W.boxes[f + i])[c] = rf(0, 1);
        }
        v += nv;
        f += nf;
    }
    // a group's first face gives its texture: an empty last group still reads one
    W.lfaces[f].texture = (ushort)ri(which == 0 ? 1 : 0, 8);
    if (f == 0)
        W.lfaces[0].lightmap = plain_by == 0 ? -1 : 3;
    G.num_vertices = v;
    G.vertices = W.verts;
    G.normals = W.normals;
    G.uvs = W.uvs;
    G.vertex_dup = W.dup;
    G.num_faces = f;
    G.faces = W.faces;
    G._unk30 = one_in(2) ? size : 1.0f;
    G.groups = W.groups;
    G.num_groups = ng;
    l->mesh = &G;
    l->flags = rnd() & ~0x2804a0u;
    if (which == 1 && plain_by != 0 && !tint) l->flags |= 0x80000;
    else l->flags &= ~0x80000u;
    if (one_in(3)) l->flags |= one_in(2) ? 0x200000 : 0x400;
    else l->flags &= ~0x200400u;
    if (one_in(6)) l->flags |= 0x20;
    else l->flags &= ~0x20u;
    l->faces = W.lfaces;
    l->lightmap_boxes = W.boxes;
    l->pos = rv(size);
    l->orient = rotation();
    l->vertex_rgb = W.rgb;
    textured.lobj = (int)(l - objects);
    textured.scale_x = rf(0.5f, 30);
    textured.scale_z = rf(0.5f, 30);
    textured.amplitude = rf(0, size);
    textured.period = rf(0.5f, 10);
    textured.weights = W.weights;
    alpha_arg = one_in(3) ? 255 : ri(0, 255);
    cap8 = which != 0;
    Small_mesh_threshold = 3.0f;
    Time_mult = one_in(2) ? 5.0f : rf(0, 20);
    Space_mult = one_in(2) ? 20.0f : rf(0, 50);
    Timestamp_ticker += ri(0, 300);
    return l;
}

// ---- The state -------------------------------------------------------------------------------------------------------------------

enum { BYTES, FLOATS, VERTICES };
struct range { const char *name; void *p; size_t n; int kind; };
#define R(v, k) { #v, (void *)&v, sizeof v, k }
static int result[4];
static vector3 out_vec[4];
static const range ranges[] = {
    R(levelrender_wave_vertex_face_count, FLOATS), R(levelrender_wave_vertex_normals, FLOATS), R(levelrender_wave_vertices, FLOATS),
    R(levelrender_face_verts, VERTICES), R(levelrender_face_vert_list, BYTES), R(levelrender_d3d_vertex_buffer, BYTES),
    R(levelrender_view_verts, FLOATS), R(levelrender_gl_vert_lit, BYTES), R(levelrender_gl_vert_point_light, BYTES),
    R(levelrender_gl_texcoords0, FLOATS), R(levelrender_gl_texcoords1, FLOATS), R(levelrender_gl_color_array, BYTES),
    R(levelrender_gl_vertex_array, FLOATS), R(levelrender_gl_indices, BYTES), R(gr_clip_temp_verts, VERTICES),
    R(gr_clip_num_temp_verts, BYTES), R(Small_mesh_threshold, FLOATS), R(Time_mult, FLOATS), R(Space_mult, FLOATS),
    R(string_buffer, BYTES), R(out_vec, FLOATS), R(result, BYTES), R(gr_screen, BYTES), R(W, BYTES), { "geometry", geom_storage, sizeof geom_storage, BYTES },
};
#undef R
enum { NR = sizeof ranges / sizeof ranges[0] };
static unsigned char s0[1 << 21], s1[1 << 21];
static size_t state_size() { size_t n = 0; for (const range &r : ranges) n += r.n; return n; }
static void copy_out(unsigned char *d) { for (const range &r : ranges) { memcpy(d, r.p, r.n); d += r.n; } }
static void copy_in(const unsigned char *s) { for (const range &r : ranges) { memcpy(r.p, s, r.n); s += r.n; } }

// ---- The two sides ---------------------------------------------------------------------------------------------------------------

struct api {
    void (*cmd[3])();
    void (*wave)(lobj *, vector3 *);
    void (*create_vb)();
    void (*free_vb)();
    void (*lights)();
    gr_vertex **(*face)(lobj *, s3d_face *, int, float *, ubyte *, vector3 *, int *, vector3 *, int);
    int (*sum)(vector3 *, const vector3 *, const vector3 *, int, gr_light **);
    void (*draw)(lobj *, int, unsigned, attached_light **);
};
#ifdef LEVELRENDER_CHECK_WRAPPER
static const api side_c = { { cpp_cmd_time_mult, cpp_cmd_space_mult, cpp_cmd_small_mesh_threshold }, cpp_levelrender_wave_lobj,
    cpp_levelrender_create_vertex_buffer, cpp_levelrender_free_d3d_vertex_buffer, cpp_level_lights_setup,
    cpp_levelrender_face_vertex_colors, cpp_levelrender_sum_point_lights, cpp_levelrender_draw_list_opengl_gl };
static const api side_r = { { cmd_time_mult, cmd_space_mult, cmd_small_mesh_threshold }, levelrender_wave_lobj,
    levelrender_create_vertex_buffer, levelrender_free_d3d_vertex_buffer, level_lights_setup, levelrender_face_vertex_colors,
    levelrender_sum_point_lights, levelrender_draw_list_opengl_gl };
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
static const api side_c = { { cmd_time_mult, cmd_space_mult, cmd_small_mesh_threshold }, levelrender_wave_lobj,
    levelrender_create_vertex_buffer, levelrender_free_d3d_vertex_buffer, level_lights_setup, levelrender_face_vertex_colors,
    levelrender_sum_point_lights, levelrender_draw_list_opengl_gl };
static gr_vertex **rs_face(lobj *l, s3d_face *f, int, float *uv, ubyte *c, vector3 *v, int *n, vector3 *col, int lit)
{
    return rs_levelrender_face_vertex_colors(l, f, uv, c, v, n, col, lit);
}
static const api side_r = { { rs_levelrender_cmd_time_mult, rs_levelrender_cmd_space_mult, rs_levelrender_cmd_small_mesh_threshold },
    rs_levelrender_wave_lobj, rs_levelrender_create_vertex_buffer, rs_levelrender_free_d3d_vertex_buffer,
    rs_levelrender_level_lights_setup, rs_face, rs_levelrender_sum_point_lights, rs_levelrender_draw_list_opengl };
#endif

// levelrender_depth: inline in the unit; the same text here for the C++ side (the draw rows test it in place).
static float depth_c(float w)
{
    float z = gr_depth_scale * w * Gr_3d_zmult;
    if (Gr_3d_zmax < z)
        z = Gr_3d_zmax;
    return z;
}

enum { T_CMD_TIME, T_CMD_SPACE, T_CMD_SMALL, T_WAVE, T_CREATE, T_FREE, T_LIGHTS, T_DEPTH, T_FACE, T_SUM, T_DRAW_LM, T_DRAW_PLAIN, T_COUNT };
static const char *const names[T_COUNT] = { "cmd_time_mult", "cmd_space_mult", "cmd_small_mesh_threshold", "wave_lobj",
    "create_vertex_buffer", "free_vertex_buffer", "level_lights_setup", "depth", "face_vertex_colors", "sum_point_lights",
    "draw_lightmapped", "draw_plain" };
static const int row_fn[T_COUNT] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10 };

static lobj *obj_arg;
static int face_arg, with_uv;
static float depth_arg;
static vector3 face_colors[MAXV];
static void garbage(void *p, size_t n) { u32 *w = (u32 *)p; for (size_t i = 0; i < n / 4; i++) w[i] = one_in(64) ? 0 : 0x3f000000 + (rnd() & 0xffffff); }
static void prep(int t)
{
    if (t == T_LIGHTS) {
        static const int kinds[] = { 0, 1, 4, 0, 4, 2 };
        memset(level_s3d_storage, 0, sizeof level_s3d_storage);
        level_light_scale = one_in(2) ? 1.0f : rf(0, 2);
        level_s3d.ambient = rv(1);
        level_s3d.num_lights = ri(0, 12);
        level_s3d.lights = W.level_lights;
        level_s3d.num_textures = 8;
        level_s3d.texture_bms = W.texture_bms;
        for (int i = 0; i < 8; i++) W.texture_bms[i] = ri(0, 900);
        for (int i = 0; i < 12; i++) {
            s3d_light &s = W.level_lights[i];
            for (size_t k = 1; k < sizeof s / 4; k++) ((float *)&s)[k] = rf(-1, 1);
            s.type = kinds[ri(0, 5)];
            s.range_a = rf(0, 50);
            s.range_b = rf(0, 100);
            s.flags = ri(0, 3);
            s.texture = one_in(3) ? -1 : ri(-2, 9);
        }
        return;
    }
    obj_arg = make_object(t == T_DRAW_LM ? 0 : t == T_DRAW_PLAIN ? 1 : 2);
    for (int i = 0; i < NR; i++)
        if (i != 5 && ranges[i].kind != BYTES && i < 16) garbage(ranges[i].p, ranges[i].n);
    // the accumulators: mostly not touched yet
    memset(levelrender_wave_vertex_face_count, 0, sizeof levelrender_wave_vertex_face_count);
    for (int i = 0; i < 60; i++) levelrender_wave_vertex_face_count[ri(0, 11999)] = (float)ri(0, 5);
    for (int i = 0; i < 4512 * 4; i++) ((ubyte *)levelrender_gl_color_array)[i] = (ubyte)rnd();
    gr_clip_num_temp_verts = 0;
    switch (t) {
    case T_CMD_TIME: case T_CMD_SPACE: case T_CMD_SMALL:
        calling_a_command_function = ri(0, 1);
        doing_help_for_comand = ri(0, 1);
        checking_status_for_command = ri(0, 1);
        next_argument = rf(-100, 100);
        memset(string_buffer, 0, sizeof string_buffer);
        break;
    case T_CREATE: case T_FREE: {
        static IDirect3D7Vtbl vt;
        static IDirect3D7 d3d = { &vt };
        static IDirect3DVertexBuffer7Vtbl vbt;
        static IDirect3DVertexBuffer7 vb = { &vbt };
        vt.CreateVertexBuffer = d3d_create_vb;
        vbt.Release = vb_release;
        d3d_direct3d = &d3d;
        d3d_use_vertex_buffer = one_in(2);
        gr_screen.mode = one_in(3) ? 0x68 : 0x66;
        levelrender_d3d_vertex_buffer = one_in(2) ? &vb : NULL;
        break;
    }
    case T_DEPTH:
        depth_arg = rf(0, one_in(2) ? 1.0f : 1000.0f);
        break;
    case T_FACE: {
        with_uv = ri(0, 1);
        cap8 = false;
        for (int i = 0; i < G.num_vertices; i++) {
            levelrender_view_verts[i] = rv(2);
            levelrender_view_verts[i].z += 1.5f;
            vector3 &p = levelrender_view_verts[i];
            levelrender_gl_vert_lit[i] = (p.x > p.z ? 4 : 0) | (p.y > p.z ? 0x10 : 0) | (-p.z > p.x ? 2 : 0) | (-p.z > p.y ? 8 : 0) |
                                         (p.z <= 0 ? 0x20 : 0) | (gr_far_clip_enabled && p.z > gr_far_clip_z ? 1 : 0);
            face_colors[i] = vector3(rf(0, 1), rf(0, 1), rf(0, 1));
        }
        if (G.num_faces == 0) for (int c = 0; c < 3; c++) W.faces[0].v[c] = 0;
        face_arg = ri(0, G.num_faces > 0 ? G.num_faces - 1 : 0);
        break;
    }
    }
}
static void run(int t, const api &a)
{
    logn = 0;
    switch (t) {
    case T_CMD_TIME: case T_CMD_SPACE: case T_CMD_SMALL: a.cmd[t - T_CMD_TIME](); break;
    case T_WAVE: a.wave(obj_arg, levelrender_wave_vertices); break;
    case T_CREATE: a.create_vb(); break;
    case T_FREE: a.free_vb(); break;
    case T_LIGHTS: a.lights(); break;
    case T_DEPTH: lf(&a == &side_c ? depth_c(depth_arg) : rs_levelrender_depth(depth_arg)); break;
    case T_FACE:
        lp(a.face(obj_arg, &W.faces[face_arg], 0, with_uv ? (float *)&W.boxes[face_arg] : NULL, levelrender_gl_vert_lit,
                  levelrender_view_verts, &result[0], face_colors, num_lights_arg));
        break;
    case T_SUM:
        result[0] = a.sum(&out_vec[0], &W.verts[0], &W.normals[0], (int)num_lights_arg + ri(0, 0), (gr_light **)W.light_list);
        break;
    default: a.draw(obj_arg, alpha_arg, num_lights_arg, W.light_list); break;
    }
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 3000, seed = argc > 2 ? atoi(argv[2]) : 1;
    const char *only = getenv("LEVELRENDER_ONLY");
    if (state_size() > sizeof s0) {
        printf("state too large: %u\n", (unsigned)state_size());
        return 3;
    }
#ifdef LEVELRENDER_CHECK_WRAPPER
    rust_levelrender_test_sampling(~0ull >> 1, 1);
#endif
    static u32 log1[1 << 20];
    long long total = 0, bad = 0;
    for (int t = 0; t < T_COUNT; t++) {
        if (only && strcmp(only, names[t]))
            continue;
        rs0 = 0x9e3779b97f4a7c15ull * (unsigned)(seed * 1000 + t + 1);
        for (int i = 0; i < 8; i++) rnd();
        int n = t == T_DEPTH || t == T_SUM ? cases * 10 : cases;
        long long d = 0, draws = 0, calls = 0, vertices = 0;
        clipped_polys = over8 = eight = 0;
#ifdef LEVELRENDER_CHECK_WRAPPER
        unsigned long long compared = rust_levelrender_test_compared(row_fn[t]);
#endif
        for (int k = 0; k < n; k++) {
            prep(t);
            copy_out(s0);
            run(t, side_c);
            copy_out(s1);
            int n1 = logn;
            memcpy(log1, logw, n1 * 4);
            copy_in(s0);
            run(t, side_r);
            calls += n1;
            for (int i = 0; i < n1; i++) if (log1[i] == 0x4005 || log1[i] == 0x4006) { draws++; vertices += log1[i + (log1[i] == 0x4005 ? 3 : 2)]; }
            char why[200] = "";
            if (logn >= (int)(sizeof logw / 4)) snprintf(why, sizeof why, "the log is full");
            for (int i = 0; i < n1 && !why[0]; i++)
                if (i >= logn || log1[i] != logw[i])
                    snprintf(why, sizeof why, "world calls, word %d: cpp %08x rs %08x (lengths %d %d)", i, log1[i], logw[i], n1, logn);
            if (!why[0] && n1 != logn) snprintf(why, sizeof why, "world calls: lengths cpp %d rs %d", n1, logn);
            const unsigned char *s = s1;
            for (int i = 0; i < NR && !why[0]; s += ranges[i].n, i++) {
                const range &r = ranges[i];
                if (!memcmp(s, r.p, r.n))
                    continue;
                for (size_t o = 0; o + 4 <= r.n; o += 4) {
                    u32 x, y;
                    memcpy(&x, s + o, 4);
                    memcpy(&y, (char *)r.p + o, 4);
                    int w = o / 4 % 12;
                    if (r.kind == FLOATS || (r.kind == VERTICES && w != 6 && w != 11)) { x = canon(x); y = canon(y); }
                    if (x != y) {
                        snprintf(why, sizeof why, "%s +0x%x: cpp %08x rs %08x", r.name, (unsigned)o, x, y);
                        break;
                    }
                }
            }
            if (why[0] && ++d <= 3)
                printf("  %s case %d: %s\n", names[t], k, why);
        }
        total += n;
        bad += d;
        printf("%-26s %7d cases %lld differences", names[t], n, d);
        if (draws) printf("; %lld draws of %lld vertices, %d clipped polygons, %d with 8 corners, %d with more", draws, vertices, clipped_polys / 2, eight / 2, over8 / 2);
#ifdef LEVELRENDER_CHECK_WRAPPER
        printf(" (glue compared %llu)", rust_levelrender_test_compared(row_fn[t]) - compared);
#endif
        printf("\n");
    }
#ifdef LEVELRENDER_CHECK_WRAPPER
    printf("the glue's own differences: %llu\n", rust_levelrender_differences());
    bad += (long long)rust_levelrender_differences();
#endif
    printf("total: %lld cases, %lld differences\n", total, bad);
    return bad != 0;
}
