// The differential test of the module ca_mesh (Rust port round 5, 2026-12-15; tools/rust-ca_mesh-difftest.mjs,
// src/rust/notes/ca_mesh.md). Not original code.
//
// Links the unit vsdk/unnamed_ca_mesh_0x50af80.cpp with RUST_CA_MESH (its bodies are the cpp_* reference functions), the
// glue's shims (modern/rust_ca_mesh.cpp with CA_MESH_DIFFTEST: no public names), the vector and bezier units, the Rust
// module (ca_mesh.rs alone) and this file, which defines what the unit calls outside itself: recording stand-ins for the
// lights, the 3D instance, the three graphics back ends (Glide's draw, Direct3D's vertex buffer and device through fake
// vtables, OpenGL's client arrays and glDrawElements through __imp_ pointers) and the bitmap loader.
//
// Each case builds a random world from its seed (a mesh with sub-meshes, seams, bone weights, triangles with group
// bits and two-sided flags, morph targets in the instance's anim, the view, fog, tint and the vfx pass, a light record),
// runs the C++ side, records every work buffer, the records it writes (the arena), the vertex buffer and the log of the
// stand-ins (each draw call with the vertices it hands over), rebuilds the same world, runs the Rust side, and compares
// all of it byte by byte. One row per function: "name  N cases  D differences".
//
//   rust-ca_mesh-difftest.exe [rounds (2000)] [seed (1)]
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/math/bezier.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "engine/rust/ca_mesh_rust.h"

// The unit's buffers (defined there).
extern vector3 ca_morph_vertices[CA_MAX_MESH_VERTS];
extern vector3 ca_skin_positions[CA_MAX_MESH_VERTS];
extern vector3 ca_skin_normals[CA_MAX_MESH_VERTS];
extern vector3 ca_model_verts[4000];
extern ubyte ca_gl_mesh_colors[CA_MAX_MESH_VERTS][4];
extern ushort ca_mesh_indices[CA_MAX_MESH_VERTS];
extern float ca_gl_mesh_texcoords[CA_MAX_MESH_VERTS][4];
extern GrVertex ca_glide_mesh_verts[4000];
extern ubyte ca_vertex_done[CA_MAX_MESH_VERTS];
extern ubyte ca_vertex_rgb[CA_MAX_MESH_VERTS][3];

// ---- The globals the unit reads (defined in other units of the game) -------------------------------------------------------

gr__Screen gr_screen;
matrix gr_view_matrix;
vector3 gr_view_pos;
float gr_projection_xmul, gr_projection_ymul;
int vfx_render_bitmap = -1;
ubyte vfx_render_alpha;
float gr_depth_scale = 0.0001f, Gr_3d_zmult = 0.2f, Gr_3d_zmax = 0.998f;
int d3d_vertex_buffer_pos;
DWORD gr_d3d_lock_discard = 0x2820, gr_d3d_lock_nooverwrite = 0x1820;
IDirect3DVertexBuffer7 *d3d_vertex_buffer;
IDirect3DDevice7 *d3d_device;
bool glide_close_on_deactivate;
volatile int glide_pending_deactivations;
grDrawPlanarPolygon_t glide_grDrawPlanarPolygon;
gl_active_texture_proc gl_active_texture_arb, gl_client_active_texture_arb;
gr::Mode gr_mode_mesh_alpha(1, 2, 3, 3, 4, 0), gr_mode_particle_additive(2, 2, 3, 2, 1, 3);

// ---- The log of the stand-ins -----------------------------------------------------------------------------------------------

#define LOG_WORDS (1 << 21)
static unsigned *logw;
static int log_n;
static void lw(unsigned w)
{
    if (log_n < LOG_WORDS)
        logw[log_n] = w;
    log_n++;
}
// Floats are compared by bits with every NaN equal (the convention of rust_glue.h's rg_feq): the sign and payload of a
// NaN are not part of either side's semantics (clang's vectoriser computes the screen y `1 - z * y` as `(-z) * y + 1`,
// which flips the sign of a NaN z; LLVM commutes products freely). One canonical NaN in the log and the state.
static unsigned canon(unsigned u) { return (u & 0x7f800000u) == 0x7f800000u && (u & 0x007fffffu) ? 0x7fc00000u : u; }
static void canon_words(void *p, size_t n)
{
    unsigned char *b = (unsigned char *)p;
    for (size_t i = 0; i + 4 <= n; i += 4) { unsigned u; memcpy(&u, b + i, 4); u = canon(u); memcpy(b + i, &u, 4); }
}
static void lf(float f) { unsigned u; memcpy(&u, &f, 4); lw(canon(u)); }
static void lv(const vector3 *v) { lf(v->x); lf(v->y); lf(v->z); }
static void lbytes(const void *p, int n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (int i = 0; i + 4 <= n; i += 4) { unsigned u; memcpy(&u, b + i, 4); lw(u); }
}
// All-float records (vector3, matrix, GrVertex, texture coordinates).
static void lfloats(const void *p, int n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (int i = 0; i + 4 <= n; i += 4) { unsigned u; memcpy(&u, b + i, 4); lw(canon(u)); }
}
// A Direct3D vertex: floats but the two colours.
static void ltl(const d3d_tlvertex *v)
{
    lf(v->sx); lf(v->sy); lf(v->sz); lf(v->rhw); lw(v->color); lw(v->specular); lf(v->tu); lf(v->tv); lf(v->tu2); lf(v->tv2);
}

// ---- Stand-ins ----------------------------------------------------------------------------------------------------------

void gr_start_instance(const vector3 *pos, const matrix *orient, int lighting) { lw(0x5100); lv(pos); lfloats(orient, 36); lw(lighting); }
void gr_stop_instance() { lw(0x5101); }
int lights_select_nearest(int a, const vector3 *pos, float radius) { lw(0x5102); lw(a); lv(pos); lf(radius); return 0; }
void lights_transform_selection() { lw(0x5103); }
void lights_pop_selection() { lw(0x5104); }
// The lit colour: a function of the bits of the point and the normal, so that any difference in them shows.
void lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *normal, bool dynamic,
                           bool dynamic_only, int colour)
{
    lw(0x5105); lv(pos); lv(normal); lw(dynamic); lw(dynamic_only); lw(colour);
    unsigned h = 2166136261u;
    vector3 pc = *pos, nc = *normal;
    canon_words(&pc, 12);
    canon_words(&nc, 12);
    const unsigned char *p = (const unsigned char *)&pc, *n = (const unsigned char *)&nc;
    for (int i = 0; i < 12; i++) h = (h ^ p[i]) * 16777619u;
    for (int i = 0; i < 12; i++) h = (h ^ n[i]) * 16777619u;
    *r = (ubyte)h;
    *g = (ubyte)(h >> 8);
    *b = (ubyte)(h >> 16);
}
bool gr_check_normal_facing(const vector3 *normal, const vector3 *point)
{
    lw(0x5106); lv(normal); lv(point);
    return normal->x * point->x + normal->y * point->y + normal->z * point->z < 0.25f;
}
int bm_load(const char *name, int a, int b)
{
    lw(0x5107); lbytes(name, (int)strlen(name) & ~3); lw(a); lw(b);
    return 4242;
}
void gr_glide_set_mode(gr::Mode mode) { lw(0x5110); lbytes(&mode, 4); }
int gr_glide_tcache_set(int tmu, int bm, int section, float *us, float *vs, bool load)
{
    lw(0x5111); lw(tmu); lw(bm); lw(section); lw(load);
    *us = 1.0f + (bm & 3) * 0.5f;
    *vs = 2.0f - (bm & 1) * 0.25f;
    return bm % 7 != 3;
}
static void FX_CALL glide_draw(int nverts, const int ilist[], const GrVertex vlist[])
{
    lw(0x5112); lw(nverts);
    for (int i = 0; i < nverts; i++) { lw(ilist[i]); lfloats(&vlist[ilist[i]], sizeof(GrVertex)); }
}
void gr_d3d_set_state(gr::Mode mode) { lw(0x5120); lbytes(&mode, 4); }
int gr_d3d_tcache_set(int stage, int bm, int section, float *us, float *vs, bool bind)
{
    lw(0x5121); lw(stage); lw(bm); lw(section); lw(bind);
    *us = 1.5f;
    *vs = 0.5f;
    return bm % 7 != 3;
}
static d3d_tlvertex vb_store[4000];
static HRESULT STDMETHODCALLTYPE vb_lock(IDirect3DVertexBuffer7 *, DWORD flags, void **data, DWORD *size)
{
    lw(0x5122); lw(flags); lw(size != NULL);
    *data = vb_store;
    return 0;
}
static HRESULT STDMETHODCALLTYPE vb_unlock(IDirect3DVertexBuffer7 *) { lw(0x5123); return 0; }
static HRESULT STDMETHODCALLTYPE dev_draw(IDirect3DDevice7 *, DWORD type, IDirect3DVertexBuffer7 *vb, DWORD start,
                                          DWORD num_verts, WORD *indices, DWORD num_indices, DWORD flags)
{
    lw(0x5124); lw(type); lw(vb == d3d_vertex_buffer); lw(start); lw(num_verts); lw(num_indices); lw(flags);
    for (DWORD i = 0; i < num_indices; i++) {
        lw(indices[i]);
        if (start + indices[i] < 4000)
            ltl(&vb_store[start + indices[i]]);
    }
    return 0;
}
static IDirect3DVertexBuffer7Vtbl vb_vtbl;
static IDirect3DVertexBuffer7 vb_obj;
static IDirect3DDevice7Vtbl dev_vtbl;
static IDirect3DDevice7 dev_obj;
void gr_opengl_set_bitmap(gr::Mode mode, int bm, int stage) { lw(0x5130); lbytes(&mode, 4); lw(bm); lw(stage); }
static void APIENTRY gl_active(GLenum t) { lw(0x5131); lw(t); }
static void APIENTRY gl_client_active(GLenum t) { lw(0x5132); lw(t); }
static const void *gl_tex_ptr, *gl_col_ptr, *gl_vtx_ptr;
static void APIENTRY gl_tex_pointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    lw(0x5133); lw(size); lw(type); lw(stride); lw(p == ca_gl_mesh_texcoords); gl_tex_ptr = p;
}
static void APIENTRY gl_col_pointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    lw(0x5134); lw(size); lw(type); lw(stride); lw(p == ca_gl_mesh_colors); gl_col_ptr = p;
}
static void APIENTRY gl_vtx_pointer(GLint size, GLenum type, GLsizei stride, const GLvoid *p)
{
    lw(0x5135); lw(size); lw(type); lw(stride); lw(p == ca_skin_positions); gl_vtx_ptr = p;
}
// glDrawElements: the indices and, for each, the three client arrays as OpenGL would read them.
static void APIENTRY gl_draw_elements(GLenum mode, GLsizei count, GLenum type, const GLvoid *indices)
{
    lw(0x5136); lw(mode); lw(count); lw(type); lw(indices == ca_mesh_indices);
    const ushort *ix = (const ushort *)indices;
    for (int i = 0; i < count; i++) {
        unsigned v = ix[i];
        lw(v);
        if (v < CA_MAX_MESH_VERTS) {
            lv(&ca_skin_positions[v]);
            lbytes(ca_gl_mesh_colors[v], 4);
            lfloats(ca_gl_mesh_texcoords[v], 16);
        }
    }
}
extern "C" {
void (APIENTRY *__imp_glTexCoordPointer)(GLint, GLenum, GLsizei, const GLvoid *) = gl_tex_pointer;
void (APIENTRY *__imp_glColorPointer)(GLint, GLenum, GLsizei, const GLvoid *) = gl_col_pointer;
void (APIENTRY *__imp_glVertexPointer)(GLint, GLenum, GLsizei, const GLvoid *) = gl_vtx_pointer;
void (APIENTRY *__imp_glDrawElements)(GLenum, GLsizei, GLenum, const GLvoid *) = gl_draw_elements;
}

// ---- The public names: the side under test ----------------------------------------------------------------------------------

static int side;   // 0: the C++ (cpp_*), 1: the Rust
void ca_render_morph_vertices(vim_submesh *sm) { side ? rs_ca_mesh_morph_vertices(sm) : cpp_ca_render_morph_vertices(sm); }
void gr_glide_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int hi, int a7, int a8)
{
    side ? rs_ca_mesh_glide_render(mesh, pos, orient, light, a5, hi, a7, a8)
         : cpp_gr_glide_render_character_mesh(mesh, pos, orient, light, a5, hi, a7, a8);
}
void gr_d3d_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int hi, int a7, int a8)
{
    side ? rs_ca_mesh_d3d_render(mesh, pos, orient, light, a5, hi, a7, a8)
         : cpp_gr_d3d_render_character_mesh(mesh, pos, orient, light, a5, hi, a7, a8);
}
// modern/vk_dispatch.cpp's name (OpenGL or Vulkan): here the OpenGL back end of the side.
void gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int hi, int a7, int a8)
{
    lw(0x5140);
    side ? rs_ca_mesh_opengl_render(mesh, pos, orient, light, a5, hi, a7, a8)
         : cpp_gr_opengl_render_character_mesh_gl(mesh, pos, orient, light, a5, hi, a7, a8);
}

// ---- The arena (the .vim and skeleton records have 4-byte pointers) ------------------------------------------------------

static unsigned char *low_base, *low_cur;
#define LOW_SIZE (8 << 20)
static void low_init()
{
    for (uintptr_t a = 0x10000000; a < 0xe0000000 && !low_base; a += 0x01000000)
        low_base = (unsigned char *)VirtualAlloc((void *)a, LOW_SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low_base) {
        fprintf(stderr, "no memory below 4 GB\n");
        exit(2);
    }
}
static void *low_alloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (low_cur + n > low_base + LOW_SIZE) {
        fprintf(stderr, "arena full\n");
        exit(2);
    }
    void *p = low_cur;
    low_cur += n;
    memset(p, 0, n);
    return p;
}

// ---- The random world ---------------------------------------------------------------------------------------------------

static unsigned long long rng;
static unsigned rnd() { rng = rng * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(rng >> 33); }
static int ri(int lo, int hi) { return lo + (int)(rnd() % (unsigned)(hi - lo + 1)); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (rnd() & 0xffffff) / 16777216.0f; }
static bool chance(int pct) { return ri(0, 99) < pct; }

static vim *w_mesh;
static ca_character *w_char;      // static storage (0x3a0 bytes, 8-byte pointers)
static character_instance *w_inst;
alignas(16) static unsigned char w_light_store[sizeof(gr_light_desc)];   // no constructor call (its unit is not linked)
#define w_light (*(gr_light_desc *)w_light_store)
static int w_appearance[8];
static vector3 w_pos;
static matrix w_orient;
static int w_has_instance;

static void fill_garbage(void *p, size_t n)
{
    unsigned char *b = (unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        b[i] = (unsigned char)rnd();
}
// Finite garbage floats for the float buffers (stale values the code may read).
static void fill_floats(void *p, size_t n)
{
    float *f = (float *)p;
    for (size_t i = 0; i < n / 4; i++)
        f[i] = rf(-100.0f, 100.0f);
}

static void build_world(unsigned seed, int kind)
{
    rng = seed * 0x9e3779b97f4a7c15ull + 12345;
    low_cur = low_base;
    memset(low_base, 0, 1 << 20);
    log_n = 0;
    // The buffers start with stale values.
    fill_floats(ca_morph_vertices, sizeof ca_morph_vertices);
    fill_floats(ca_skin_positions, sizeof ca_skin_positions);
    fill_floats(ca_skin_normals, sizeof ca_skin_normals);
    fill_floats(ca_model_verts, sizeof ca_model_verts);
    fill_floats(ca_gl_mesh_texcoords, sizeof ca_gl_mesh_texcoords);
    fill_floats(ca_glide_mesh_verts, sizeof ca_glide_mesh_verts);
    fill_garbage(ca_gl_mesh_colors, sizeof ca_gl_mesh_colors);
    fill_garbage(ca_mesh_indices, sizeof ca_mesh_indices);
    fill_garbage(ca_vertex_rgb, sizeof ca_vertex_rgb);
    for (int i = 0; i < CA_MAX_MESH_VERTS; i++)
        ca_vertex_done[i] = (ubyte)ri(0, 1);
    fill_floats(vb_store, sizeof vb_store);
    ca_render_flags = ri(0, 9);
    gr_reflection_map_bm = -1;

    // The view.
    if (chance(70)) {
        float a = rf(-3.2f, 3.2f), c = cosf(a), s = sinf(a);
        gr_view_matrix.rvec = vector3(c, rf(-0.1f, 0.1f), s);
        gr_view_matrix.uvec = vector3(rf(-0.1f, 0.1f), 1.0f, rf(-0.1f, 0.1f));
        gr_view_matrix.fvec = vector3(-s, rf(-0.1f, 0.1f), c);
        gr_view_pos = vector3(-gr_view_matrix.fvec.x * 20.0f + rf(-2, 2), rf(-2, 2), -gr_view_matrix.fvec.z * 20.0f + rf(-2, 2));
    } else {
        fill_floats(&gr_view_matrix, sizeof gr_view_matrix);
        gr_view_pos = vector3(rf(-30, 30), rf(-30, 30), rf(-30, 30));
    }
    gr_projection_xmul = rf(200, 700);
    gr_projection_ymul = rf(150, 500);
    gr_screen.mode = kind == 9 ? 0x66 + ri(0, 3) : 0x68;
    gr_screen.offset_x = ri(0, 40);
    gr_screen.offset_y = ri(0, 40);
    gr_screen.fog_enabled = chance(50);
    gr_screen.fog_z_near = rf(0, 0.2f);
    gr_screen.fog_z_far = rf(0.2f, 2.0f);
    gr_screen.fog_z_inv_range = 1.0f / (gr_screen.fog_z_far - gr_screen.fog_z_near);
    gr_screen.fog_alpha_near = rf(0, 20);
    gr_screen.fog_alpha_far = rf(20, 60);
    gr_screen.fog_alpha_inv_range = 1.0f / (gr_screen.fog_alpha_far - gr_screen.fog_alpha_near);
    gr_screen.tint_enabled = chance(35);
    gr_screen.tint_r = rf(0, 1.5f);
    gr_screen.tint_g = rf(0, 1.5f);
    gr_screen.tint_b = rf(0, 1.5f);
    gr_depth_scale = chance(80) ? 0.0001f : rf(0.0001f, 0.01f);
    Gr_3d_zmult = rf(0.1f, 0.3f);
    Gr_3d_zmax = chance(80) ? 0.998f : rf(0.0f, 0.001f);
    vfx_render_bitmap = chance(40) ? ri(0, 20) : -1;
    vfx_render_alpha = (ubyte)ri(0, 255);
    d3d_vertex_buffer_pos = chance(30) ? 0 : ri(0, 1100);
    glide_close_on_deactivate = chance(5);
    glide_pending_deactivations = chance(50) ? -1 : 0;

    // The character, its instance and anims (the skeleton records in the arena).
    memset(w_char, 0, sizeof(ca_character));
    memset(w_inst, 0, sizeof(character_instance));
    int num_bones = ri(1, 30);
    int nanims = ri(1, 4);
    w_char->num_anims = nanims;
    w_inst->times = (int *)low_alloc(nanims * 4);
    w_inst->skin_matrices = (matrix43 *)low_alloc(num_bones * sizeof(matrix43));
    for (int b = 0; b < num_bones; b++) {
        float *m = (float *)&w_inst->skin_matrices[b];
        for (int k = 0; k < 9; k++)
            m[k] = rf(-1.2f, 1.2f);
        for (int k = 9; k < 12; k++)
            m[k] = rf(-3, 3);
    }
    w_inst->action_anim = chance(50) ? -1 : ri(0, nanims - 1);
    w_inst->state_anim = ri(chance(10) ? -1 : 0, nanims - 1);
    int max_verts = chance(10) ? 1990 : 300;
    int mesh_verts = ri(1, max_verts);
    short *vertex_extra = (short *)low_alloc(64 * 2);
    for (int i = 0; i < 64; i++)
        vertex_extra[i] = (short)(chance(25) ? -1 : ri(0, mesh_verts - 1));
    for (int a = 0; a < nanims; a++) {
        skeleton *s = (skeleton *)low_alloc(sizeof(skeleton));
        w_char->skeletons[a] = s;
        s->start = ri(0, 500);
        s->end = chance(3) ? s->start : s->start + ri(1, 3000);
        s->num_morph_frames = ri(1, 40);
        int nm = chance(40) ? 0 : ri(1, 5);
        s->num_morphs = nm;
        int *ids = (int *)low_alloc(nm * 4 + 4);
        skeleton_morph *ms = (skeleton_morph *)low_alloc(nm * sizeof(skeleton_morph) + 4);
        s->morph_ids = ids;
        s->morphs = ms;
        for (int m = 0; m < nm; m++) {
            ids[m] = ri(0, 63);
            int nk = ri(2, 8);
            ms[m].num_keys = (short)nk;
            anim_vec_key *keys = (anim_vec_key *)low_alloc(nk * sizeof(anim_vec_key));
            ms[m].keys = keys;
            int t = -ri(0, 3);
            for (int k = 0; k < nk; k++) {
                keys[k].time = (short)t;
                t += ri(1, 12);
                keys[k].v = vector3(rf(-5, 5), rf(-5, 5), rf(-5, 5));
            }
            ms[m]._unk08 = (short)ri(1, nk - 1);
        }
        w_inst->times[a] = s->start + ri(-20, s->end - s->start + 20);
    }

    // The mesh (arena).
    w_mesh = (vim *)low_alloc(sizeof(vim));
    int nsub = ri(1, 3);
    w_mesh->num_submeshes = (ushort)nsub;
    vim_submesh *subs = (vim_submesh *)low_alloc(nsub * sizeof(vim_submesh));
    w_mesh->submeshes = subs;
    for (int t = 0; t < 6; t++)
        w_mesh->textures[t] = ri(0, 20);
    w_mesh->center = vector3(rf(-1, 1), rf(-1, 1), rf(-1, 1));
    w_mesh->radius = rf(0.5f, 5);
    for (int i = 0; i < nsub; i++) {
        vim_submesh *sm = &subs[i];
        int n = i == 0 ? mesh_verts : ri(1, max_verts);
        int ntri = chance(5) ? 0 : ri(1, 600);
        sm->size0 = (ushort)n;
        sm->size1 = (ushort)ntri;
        sm->_unk18 = chance(8) ? -1 : ri(0, 5);
        vector3 *v = (vector3 *)low_alloc(n * 12);
        vector3 *nr = (vector3 *)low_alloc(n * 12);
        float *uv = (float *)low_alloc(n * 8);
        ca_mesh_tri *tri = (ca_mesh_tri *)low_alloc(ntri * sizeof(ca_mesh_tri) + 16);
        short *dup = (short *)low_alloc(n * 2);
        ubyte *wts = (ubyte *)low_alloc(n * 8);
        for (int j = 0; j < n; j++) {
            v[j] = vector3(rf(-5, 5), rf(-5, 5), rf(-5, 5));
            nr[j] = vector3(rf(-1, 1), rf(-1, 1), rf(-1, 1));
            uv[j * 2] = rf(0, 1);
            uv[j * 2 + 1] = rf(0, 1);
            dup[j] = (short)(j > 0 && chance(20) ? ri(0, j) : -1);
            int left = 16;
            for (int k = 0; k < 4; k++) {
                int wk = k == 3 ? left : (chance(30) ? 0 : ri(0, left));
                left -= wk;
                wts[j * 8 + k] = (ubyte)wk;
                wts[j * 8 + 4 + k] = (ubyte)ri(0, num_bones - 1);
            }
        }
        for (int t = 0; t < ntri; t++) {
            for (int k = 0; k < 3; k++)
                tri[t].v[k] = ri(0, n - 1);
            tri[t].flags = (short)((chance(30) ? CA_TRI_TWO_SIDED : 0) | (chance(20) ? (1 << ri(6, 10)) : 0));
        }
        sm->block0 = v;
        sm->block1 = nr;
        sm->block2 = uv;
        sm->block3 = tri;
        sm->block4 = dup;
        sm->block5 = wts;
        sm->vertex_extra = vertex_extra;
    }

    // The light record and the transform.
    memset(&w_light, 0, sizeof w_light);
    w_light._unk08 = chance(90) ? ri(0, 255) : ri(256, 4000);
    for (int i = 0; i < 8; i++)
        w_appearance[i] = ri(0, 20);
    w_light.appearance = chance(30) ? w_appearance : NULL;
    w_light.tint[0] = (ubyte)ri(0, 255);
    w_light.tint[1] = (ubyte)ri(0, 255);
    w_light.tint[2] = (ubyte)ri(0, 255);
    w_light.model_prefix = (const char *)(intptr_t)(chance(50) ? 0 : (1 << ri(0, 4)));
    w_pos = vector3(rf(-3, 3), rf(-3, 3), rf(-3, 3));
    w_orient.rvec = vector3(1, 0, 0);
    w_orient.uvec = vector3(0, 1, 0);
    w_orient.fvec = vector3(0, 0, 1);
    w_has_instance = chance(75);
    ca_render_character = w_char;
    ca_render_instance = w_has_instance ? w_inst : NULL;
    ca_render_current_mesh = chance(90) ? w_mesh : NULL;
}

// ---- The state after a side ---------------------------------------------------------------------------------------------

struct region { void *p; size_t n; };
static region regions[] = {
    { ca_morph_vertices, sizeof ca_morph_vertices }, { ca_skin_positions, sizeof ca_skin_positions },
    { ca_skin_normals, sizeof ca_skin_normals }, { ca_model_verts, sizeof ca_model_verts },
    { ca_gl_mesh_colors, sizeof ca_gl_mesh_colors }, { ca_mesh_indices, sizeof ca_mesh_indices },
    { ca_gl_mesh_texcoords, sizeof ca_gl_mesh_texcoords }, { ca_glide_mesh_verts, sizeof ca_glide_mesh_verts },
    { ca_vertex_done, sizeof ca_vertex_done }, { ca_vertex_rgb, sizeof ca_vertex_rgb },
    { vb_store, sizeof vb_store }, { &w_light, sizeof w_light }, { &d3d_vertex_buffer_pos, 4 },
    { &ca_render_current_mesh, 8 }, { &ca_render_character, 8 }, { &ca_render_instance, 8 }, { &ca_render_flags, 4 },
    { &gr_reflection_map_bm, 4 },
};
static const char *region_names[] = {
    "ca_morph_vertices", "ca_skin_positions", "ca_skin_normals", "ca_model_verts", "ca_gl_mesh_colors", "ca_mesh_indices",
    "ca_gl_mesh_texcoords", "ca_glide_mesh_verts", "ca_vertex_done", "ca_vertex_rgb", "vertex buffer", "light",
    "d3d_vertex_buffer_pos", "ca_render_current_mesh", "ca_render_character", "ca_render_instance", "ca_render_flags",
    "gr_reflection_map_bm",
};
#define NREG (int)(sizeof regions / sizeof regions[0])
static unsigned char *state[2];
static size_t state_n;
static unsigned *logs[2];
static int log_len[2];
static int result[2];
static size_t arena_used[2];

static void capture(int s)
{
    size_t o = 0;
    for (int i = 0; i < NREG; i++) {
        memcpy(state[s] + o, regions[i].p, regions[i].n);
        // The float buffers with one canonical NaN (see canon); the vertex buffer but its two colours.
        if (i <= 3 || i == 6 || i == 7)
            canon_words(state[s] + o, regions[i].n);
        if (regions[i].p == (void *)vb_store)
            for (size_t v = 0; v < regions[i].n; v += sizeof(d3d_tlvertex)) {
                canon_words(state[s] + o + v, 16);
                canon_words(state[s] + o + v + 24, 16);
            }
        o += regions[i].n;
    }
    arena_used[s] = (size_t)(low_cur - low_base);
    memcpy(state[s] + o, low_base, 1 << 20);
    o += 1 << 20;
    state_n = o;
    log_len[s] = log_n;
    memcpy(logs[s], logw, (size_t)(log_n < LOG_WORDS ? log_n : LOG_WORDS) * 4);
}

// The function under test, on the current side.
static void run_case(int f, unsigned seed)
{
    vim_submesh *sm = &w_mesh->submeshes[0];
    float t;
    switch (f) {
    case CA_MESH_F_LOAD_REFLECTION_MAP:
        side ? rs_ca_mesh_load_reflection_map() : cpp_gr_load_reflection_map();
        break;
    case CA_MESH_F_MORPH:
        // As the back ends call it: an instance whose current anim is in range.
        if (!w_has_instance)
            ca_render_instance = w_inst;
        if (w_inst->action_anim == -1 && w_inst->state_anim == -1)
            w_inst->state_anim = 0;
        side ? rs_ca_mesh_morph_vertices(sm) : cpp_ca_render_morph_vertices(sm);
        break;
    case CA_MESH_F_RAMP:
        t = rf(-0.5f, 1.5f);
        result[side] = side ? rs_ca_mesh_ramp_curve_eval(t) : cpp_ca_ramp_curve_eval(t);
        break;
    case CA_MESH_F_GLIDE:
        side ? rs_ca_mesh_glide_render(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1)
             : cpp_gr_glide_render_character_mesh(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1);
        break;
    case CA_MESH_F_D3D:
        side ? rs_ca_mesh_d3d_render(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1)
             : cpp_gr_d3d_render_character_mesh(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1);
        break;
    case CA_MESH_F_OPENGL:
        side ? rs_ca_mesh_opengl_render(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1)
             : cpp_gr_opengl_render_character_mesh_gl(w_mesh, &w_pos, &w_orient, &w_light, 1, w_has_instance, -1, -1);
        break;
    case CA_MESH_F_SET_INSTANCE: {
        ca_character *c = chance(50) ? w_char : NULL;
        character_instance *ci = chance(50) ? w_inst : NULL;
        side ? rs_ca_mesh_set_instance(c, ci) : cpp_ca_render_set_instance(c, ci);
        break;
    }
    case CA_MESH_F_SET_MESH: {
        void *m = chance(50) ? (void *)w_mesh : NULL;
        side ? rs_ca_mesh_set_mesh(m) : cpp_ca_render_set_mesh(m);
        break;
    }
    case CA_MESH_F_RENDER_MESH:
        side ? rs_ca_mesh_render_mesh(&w_pos, &w_orient, &w_light) : cpp_ca_render_mesh(&w_pos, &w_orient, &w_light);
        break;
    case CA_MESH_F_HAS_MESH:
        result[side] = side ? rs_ca_mesh_has_mesh() : cpp_ca_render_has_mesh();
        break;
    case CA_MESH_F_SET_FLAGS: {
        int fl = (int)rnd();
        side ? rs_ca_mesh_set_flags(fl) : cpp_ca_render_set_flags(fl);
        break;
    }
    case CA_MESH_F_STUB_RET:
        side ? rs_ca_mesh_stub_ret() : cpp_ca_render_stub_ret();
        break;
    }
    (void)seed;
}

static const char *names[CA_MESH_F_COUNT] = {
    "gr_load_reflection_map", "ca_render_morph_vertices", "ca_ramp_curve_eval", "gr_glide_render_character_mesh",
    "gr_d3d_render_character_mesh", "gr_opengl_render_character_mesh", "ca_render_set_instance", "ca_render_set_mesh",
    "ca_render_mesh", "ca_render_has_mesh", "ca_render_set_flags", "ca_render_stub_ret",
};

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 2000;
    unsigned seed0 = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    low_init();
    logw = (unsigned *)malloc(LOG_WORDS * 4);
    for (int s = 0; s < 2; s++) {
        logs[s] = (unsigned *)malloc(LOG_WORDS * 4);
        state[s] = (unsigned char *)malloc(4 << 20);
    }
    w_char = (ca_character *)calloc(1, sizeof(ca_character));
    w_inst = (character_instance *)calloc(1, sizeof(character_instance));
    vb_vtbl.Lock = vb_lock;
    vb_vtbl.Unlock = vb_unlock;
    vb_obj.lpVtbl = &vb_vtbl;
    d3d_vertex_buffer = &vb_obj;
    dev_vtbl.DrawIndexedPrimitiveVB = dev_draw;
    dev_obj.lpVtbl = &dev_vtbl;
    d3d_device = &dev_obj;
    glide_grDrawPlanarPolygon = glide_draw;
    gl_active_texture_arb = gl_active;
    gl_client_active_texture_arb = gl_client_active;

    unsigned long long cases[CA_MESH_F_COUNT] = {}, diffs[CA_MESH_F_COUNT] = {};
    int shown = 0;
    for (int r = 0; r < rounds; r++) {
        for (int f = 0; f < CA_MESH_F_COUNT; f++) {
            unsigned seed = seed0 * 1000003u + (unsigned)r * 31u + (unsigned)f;
            // Morph cases need morph targets in the current anim; the others any world.
            for (int s = 0; s < 2; s++) {
                build_world(seed, f == CA_MESH_F_RENDER_MESH ? 9 : 0);
                side = s;
                run_case(f, seed);
                capture(s);
            }
            cases[f]++;
            const char *why = NULL;
            char buf[200];
            if (result[0] != result[1] && (f == CA_MESH_F_RAMP || f == CA_MESH_F_HAS_MESH)) {
                snprintf(buf, sizeof buf, "result cpp %d rs %d", result[0], result[1]);
                why = buf;
            }
            if (!why && memcmp(state[0], state[1], state_n)) {
                size_t o = 0, i = 0;
                while (state[0][o] == state[1][o]) o++;
                size_t base = 0;
                const char *nm = "arena";
                for (int k = 0; k < NREG; k++) {
                    if (o < base + regions[k].n) { nm = region_names[k]; break; }
                    base += regions[k].n;
                    i++;
                }
                if (i == (size_t)NREG) base = state_n - (1 << 20);
                o &= ~(size_t)3;
                unsigned a, b;
                memcpy(&a, state[0] + o, 4);
                memcpy(&b, state[1] + o, 4);
                snprintf(buf, sizeof buf, "%s +0x%zx cpp %08x rs %08x", nm, o - base, a, b);
                why = buf;
            }
            if (!why && (log_len[0] != log_len[1] || memcmp(logs[0], logs[1], (size_t)(log_len[0] < LOG_WORDS ? log_len[0] : LOG_WORDS) * 4))) {
                int k = 0;
                while (k < log_len[0] && k < log_len[1] && k < LOG_WORDS && logs[0][k] == logs[1][k]) k++;
                snprintf(buf, sizeof buf, "log word %d of %d / %d: cpp %08x rs %08x", k, log_len[0], log_len[1],
                         k < log_len[0] ? logs[0][k] : 0, k < log_len[1] ? logs[1][k] : 0);
                why = buf;
            }
            if (why) {
                diffs[f]++;
                if (shown < 12) {
                    printf("  difference: %s round %d seed %u: %s\n", names[f], r, seed, why);
                    shown++;
                }
            }
        }
    }
    unsigned long long total = 0;
    for (int f = 0; f < CA_MESH_F_COUNT; f++) {
        printf("%-34s %llu cases  %llu differences\n", names[f], cases[f], diffs[f]);
        total += diffs[f];
    }
    printf("events (Rust): seam before %llu, verts past 2000 %llu, indices past %llu, morph keys %llu, morph vertex %llu, "
           "morph length 0 %llu\n",
           rs_ca_mesh_counters[CA_MESH_E_SEAM_BEFORE], rs_ca_mesh_counters[CA_MESH_E_VERTS_RANGE],
           rs_ca_mesh_counters[CA_MESH_E_INDICES_RANGE], rs_ca_mesh_counters[CA_MESH_E_MORPH_KEYS],
           rs_ca_mesh_counters[CA_MESH_E_MORPH_VERTEX], rs_ca_mesh_counters[CA_MESH_E_MORPH_ZERO_LENGTH]);
    printf("total differences: %llu\n", total);
    return total ? 1 : 0;
}
