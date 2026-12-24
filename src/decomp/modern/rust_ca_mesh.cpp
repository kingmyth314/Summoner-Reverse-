// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the module ca_mesh (vsdk/unnamed_ca_mesh_0x50af80.cpp,
// the character mesh renderer) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_CA_MESH. Not original code.
// Notes: src/rust/notes/ca_mesh.md.
//
// With RUST_CA_MESH the unit's twelve ported functions keep their C++ bodies as cpp_<name> (rename windows in the unit;
// the OpenGL back end is gr_opengl_render_character_mesh_gl in the 64-bit build, modern/vk_dispatch.cpp's OpenGL side,
// and its body cpp_gr_opengl_render_character_mesh_gl). This file defines the public names and the shims the Rust calls.
//
// --rust: each public name forwards to the Rust export rs_ca_mesh_<name> (src/rust/pathfinding/src/ca_mesh.rs).
//
// --rust-check: an outermost call of a compared function saves what it can write, runs the Rust, writes the saved state
// back, runs the C++ (the game goes on with the C++ state and result), and compares results and state byte by byte.
// Compared (7): ca_render_morph_vertices (ca_morph_vertices and the morph records' cached key; the first 2,000 calls, then
// one in [Debug] RustCaMeshMorphEvery, default 16), ca_ramp_curve_eval (the result), the four setters and
// ca_render_has_mesh (their globals), ca_render_stub_ret. Trace-only (5, the C++ alone): gr_load_reflection_map (loads a
// bitmap), the three back ends and ca_render_mesh, which draw, push and pop the light selection and the 3D instance, lock
// the Direct3D vertex buffer, and (ca_render_mesh) rewrite the light record's alpha; the difftest covers them
// (tools/rust-ca_mesh-difftest.mjs). No ported function draws random numbers.
#if defined(RUST_CA_MESH) && !defined(RUST_CA_MESH_RETIRED)

#include <new>
#include <string.h>
#include <stdio.h>
#include "vsdk/ca/character_instance.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/math/bezier.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/opengl/gr_opengl.h"
#include "engine/rust/ca_mesh_rust.h"
#define RG_SNAP_BYTES 49152
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#define GL_SHIM_UNIT
#include "modern/gl_shims.h"            // the OpenGL calls below go through the shims, as the C++ unit's (round 10)

// The unit's work buffers (defined there, not in its header).
extern vector3 ca_morph_vertices[CA_MAX_MESH_VERTS];
extern vector3 ca_skin_positions[CA_MAX_MESH_VERTS];
extern ushort ca_mesh_indices[CA_MAX_MESH_VERTS];
extern ubyte ca_gl_mesh_colors[CA_MAX_MESH_VERTS][4];
extern float ca_gl_mesh_texcoords[CA_MAX_MESH_VERTS][4];

#ifdef _WIN64
static_assert(sizeof(GrVertex) == 0x3c && offsetof(GrVertex, r) == 0xc && offsetof(GrVertex, a) == 0x1c
              && offsetof(GrVertex, oow) == 0x20 && offsetof(GrVertex, tmuvtx) == 0x24, "ca_mesh.rs GrVertex");
static_assert(sizeof(d3d_tlvertex) == 0x28 && offsetof(d3d_tlvertex, color) == 0x10 && offsetof(d3d_tlvertex, tu) == 0x18,
              "ca_mesh.rs TlVertex");
static_assert(sizeof(bezier) == 0xf4, "ca_mesh.rs bezier");
#endif

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

extern "C" {
#ifndef RUST_CA_MESH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ca_mesh_cb_bm_load(const char *name, int a, int b) { return bm_load(name, a, b); }
#endif
void ca_mesh_cb_bezier_init(bezier *curve) { new (curve) bezier(); }
#ifndef RUST_CA_MESH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ca_mesh_cb_bezier_set_points(bezier *curve, int n, vector3 **pts) { curve->set_points(n, pts); }
void ca_mesh_cb_bezier_eval(bezier *curve, vector3 *out, float t) { curve->eval(out, t); }
void ca_mesh_cb_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
void ca_mesh_cb_rotate(vector3 *v, const matrix *m) { v->rotate(*m); }
void ca_mesh_cb_normalize(vector3 *v) { v->normalize(); }
void ca_mesh_cb_start_instance(const vector3 *pos, const matrix *orient, int lighting)
{
    gr_start_instance(pos, orient, lighting);
}
void ca_mesh_cb_stop_instance() { gr_stop_instance(); }
int ca_mesh_cb_lights_select_nearest(int a, const vector3 *pos, float radius) { return lights_select_nearest(a, pos, radius); }
void ca_mesh_cb_lights_transform_selection() { lights_transform_selection(); }
void ca_mesh_cb_lights_pop_selection() { lights_pop_selection(); }
void ca_mesh_cb_shade(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *n, bool dynamic, bool dynamic_only,
                      int colour)
{
    lights_shade_vertices(r, g, b, pos, n, dynamic, dynamic_only, colour);
}
bool ca_mesh_cb_check_facing(const vector3 *n, const vector3 *p) { return gr_check_normal_facing(n, p); }
#endif
void ca_mesh_cb_glide_set_mode(int additive) { gr_glide_set_mode(additive ? gr_mode_particle_additive : gr_mode_mesh_alpha); }
int ca_mesh_cb_glide_tcache_set(int tmu, int bm, int section, float *us, float *vs, bool load)
{
    return gr_glide_tcache_set(tmu, bm, section, us, vs, load);
}
void ca_mesh_cb_glide_draw(int n, const int *ilist, const GrVertex *vlist) { glide_grDrawPlanarPolygon(n, ilist, vlist); }
void ca_mesh_cb_d3d_set_state(int additive) { gr_d3d_set_state(additive ? gr_mode_particle_additive : gr_mode_mesh_alpha); }
int ca_mesh_cb_d3d_tcache_set(int stage, int bm, int section, float *us, float *vs, bool bind)
{
    return gr_d3d_tcache_set(stage, bm, section, us, vs, bind);
}
void ca_mesh_cb_vb_lock(DWORD flags, d3d_tlvertex **data)
{
    IDirect3DVertexBuffer7_Lock(d3d_vertex_buffer, flags, (void **)data, NULL);
}
void ca_mesh_cb_vb_unlock() { IDirect3DVertexBuffer7_Unlock(d3d_vertex_buffer); }
void ca_mesh_cb_d3d_draw(int vb_pos, int nverts, ushort *indices, int nindices)
{
    IDirect3DDevice7_DrawIndexedPrimitiveVB(d3d_device, D3DPT_TRIANGLELIST, d3d_vertex_buffer, vb_pos, nverts, indices,
                                            nindices, 0);
}
// The opening of the OpenGL back end: stage 0, and the client arrays on the work buffers.
void ca_mesh_cb_gl_setup()
{
    gl_active_texture_arb(GL_TEXTURE0_ARB);
    gl_client_active_texture_arb(GL_TEXTURE0_ARB);
    glTexCoordPointer(4, GL_FLOAT, 0, ca_gl_mesh_texcoords);
    glColorPointer(4, GL_UNSIGNED_BYTE, 0, ca_gl_mesh_colors);
    glVertexPointer(3, GL_FLOAT, 0, ca_skin_positions);
}
#ifndef RUST_CA_MESH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ca_mesh_cb_gl_set_bitmap(int bm, int stage) { gr_opengl_set_bitmap(gr_mode_mesh_alpha, bm, stage); }
void ca_mesh_cb_gl_draw(int count) { glDrawElements(GL_TRIANGLES, count, GL_UNSIGNED_SHORT, ca_mesh_indices); }
#endif
// ca_render_mesh's OpenGL case: the public name (modern/vk_dispatch.cpp: OpenGL or Vulkan).
#ifndef RUST_CA_MESH_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ca_mesh_cb_render_opengl(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                              int a7, int a8)
{
    gr_opengl_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8);
}
#endif
}

// tools/rust-ca_mesh-difftest.mjs compiles the shims above with CA_MESH_DIFFTEST and defines the public names itself.
#ifndef CA_MESH_DIFFTEST

// ---- The module ---------------------------------------------------------------------------------------------------------

static const char *const fn_names[CA_MESH_F_COUNT] = {
    "gr_load_reflection_map", "ca_render_morph_vertices", "ca_ramp_curve_eval", "gr_glide_render_character_mesh",
    "gr_d3d_render_character_mesh", "gr_opengl_render_character_mesh", "ca_render_set_instance", "ca_render_set_mesh",
    "ca_render_mesh", "ca_render_has_mesh", "ca_render_set_flags", "ca_render_stub_ret",
};
// 1 = compared in check mode, 0 = trace-only.
static const unsigned char fn_checked[CA_MESH_F_COUNT] = { 0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 1 };

RG_COUNTERS(CA_MESH_F_COUNT);
RG_MODULE(M, "ca_mesh", CA_MESH_F_COUNT, fn_names, rs_ca_mesh_counters, fn_checked);
#ifdef RUST_CA_MESH_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static int morph_every = 16;   // [Debug] RustCaMeshMorphEvery (check mode), after the first 2,000

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[400];
    snprintf(extra, sizeof extra,
             "; events (Rust): seam copy from before the arrays %llu, sub-mesh past the 2000-vertex buffers %llu, index list "
             "past ca_mesh_indices %llu, morph key outside its array %llu, morph vertex past the buffer %llu, morph anim of "
             "length 0 %llu%s",
             rs_ca_mesh_counters[CA_MESH_E_SEAM_BEFORE], rs_ca_mesh_counters[CA_MESH_E_VERTS_RANGE],
             rs_ca_mesh_counters[CA_MESH_E_INDICES_RANGE], rs_ca_mesh_counters[CA_MESH_E_MORPH_KEYS],
             rs_ca_mesh_counters[CA_MESH_E_MORPH_VERTEX], rs_ca_mesh_counters[CA_MESH_E_MORPH_ZERO_LENGTH],
             check_build ? " (ca_render_morph_vertices sampled)" : "");
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_ca_mesh_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build) {
            morph_every = exp_ini_int("Debug", "RustCaMeshMorphEvery", 16);
            if (morph_every < 1)
                morph_every = 1;
            exp_log("rust ca_mesh: check mode (--rust-check): the 7 compared functions of the mesh renderer run the Rust "
                    "and the C++ (the C++ result is used; ca_render_morph_vertices: the first 2000, then every %d.); the 5 "
                    "trace-only functions (the three back ends, ca_render_mesh, gr_load_reflection_map) run the C++ alone",
                    morph_every);
        } else {
            exp_log("rust ca_mesh: --rust: the %d ported functions of the mesh renderer run in Rust", CA_MESH_F_COUNT);
        }
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_ca_mesh_frame() {}
#endif // FIXED_BUILD

void rust_ca_mesh_level_loaded() {}

#ifndef RUST_CA_MESH_CHECK

// ---- --rust: the Rust alone ---------------------------------------------------------------------------------------------

void gr_load_reflection_map() { rs_ca_mesh_load_reflection_map(); }
void ca_render_morph_vertices(vim_submesh *sm) { rs_ca_mesh_morph_vertices(sm); }
int ca_ramp_curve_eval(float t) { return rs_ca_mesh_ramp_curve_eval(t); }
void gr_glide_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                                    int a7, int a8)
{
    rs_ca_mesh_glide_render(mesh, pos, orient, light, a5, has_instance, a7, a8);
}
void gr_d3d_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                                  int a7, int a8)
{
    rs_ca_mesh_d3d_render(mesh, pos, orient, light, a5, has_instance, a7, a8);
}
#ifdef VK_REDIRECT
void gr_opengl_render_character_mesh_gl(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                        int has_instance, int a7, int a8)
#else
void gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                     int has_instance, int a7, int a8)
#endif
{
    rs_ca_mesh_opengl_render(mesh, pos, orient, light, a5, has_instance, a7, a8);
}
void ca_render_set_instance(ca_character *character, character_instance *instance)
{
    rs_ca_mesh_set_instance(character, instance);
}
void ca_render_set_mesh(void *mesh) { rs_ca_mesh_set_mesh(mesh); }
void ca_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light) { rs_ca_mesh_render_mesh(pos, orient, light); }
int ca_render_has_mesh() { return rs_ca_mesh_has_mesh(); }
void ca_render_set_flags(int flags) { rs_ca_mesh_set_flags(flags); }
void ca_render_stub_ret() { rs_ca_mesh_stub_ret(); }

#else // RUST_CA_MESH_CHECK

// ---- --rust-check -----------------------------------------------------------------------------------------------------------

static rg_snapshot snap;

static void snap_render_state()
{
    RG_SNAP_VAR(&snap, ca_render_current_mesh);
    RG_SNAP_VAR(&snap, ca_render_character);
    RG_SNAP_VAR(&snap, ca_render_instance);
    RG_SNAP_VAR(&snap, ca_render_flags);
}

void gr_load_reflection_map() { RG_TRACE_ONLY(&M, CA_MESH_F_LOAD_REFLECTION_MAP, cpp_gr_load_reflection_map()); }

// The skeleton the call reads (the instance's action anim, else its state anim), or NULL when the index is outside
// the character's anims (then the C++ runs alone: the callers never pass one, and the Rust would read the same bytes).
static skeleton *morph_skeleton()
{
    character_instance *ci = ca_render_instance;
    if (!ci || !ca_render_character)
        return NULL;
    int anim = ci->action_anim;
    if (anim == -1)
        anim = ci->state_anim;
    if (anim < 0 || anim >= ca_render_character->num_anims)
        return NULL;
    return ca_render_character->skeletons[anim];
}

void ca_render_morph_vertices(vim_submesh *sm)
{
    RG_NESTED(&M, CA_MESH_F_MORPH, cpp_ca_render_morph_vertices(sm));
    static unsigned long long calls;
    calls++;
    skeleton *s = morph_skeleton();
    if (!s || (calls > 2000 && calls % morph_every)) {
        M.cpp[CA_MESH_F_MORPH]++;
        cpp_ca_render_morph_vertices(sm);
        return;
    }
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_MORPH);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "ca_morph_vertices", ca_morph_vertices, sizeof ca_morph_vertices);
    if (s->num_morphs > 0)
        rg_snap_add(&snap, "morphs", (skeleton_morph *)s->morphs, (size_t)s->num_morphs * sizeof(skeleton_morph));
    rg_snap_save(&snap);
    rs_ca_mesh_morph_vertices(sm);
    rg_snap_mid(&snap);
    M.cpp[CA_MESH_F_MORPH]++;
    cpp_ca_render_morph_vertices(sm);
    // The vertices as floats with every NaN equal (rg_feq: a NaN's sign is not part of either side's semantics, see
    // the notes), the morph records byte by byte.
    if (snap.overflow != snap.overflow0)
        rg_note(&k, " snapshot full;");
    rg_ck_floats(&k, "ca_morph_vertices", (const float *)(snap.first + snap.r[0].off), (const float *)ca_morph_vertices,
                 (int)(sizeof ca_morph_vertices / sizeof(float)));
    for (int i = 1; i < snap.nr; i++)
        if (memcmp(snap.first + snap.r[i].off, snap.r[i].p, snap.r[i].n))
            rg_note(&k, " %s differ;", snap.r[i].name);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

int ca_ramp_curve_eval(float t)
{
    RG_NESTED(&M, CA_MESH_F_RAMP, cpp_ca_ramp_curve_eval(t));
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_RAMP);
    int r = rs_ca_mesh_ramp_curve_eval(t);
    M.cpp[CA_MESH_F_RAMP]++;
    int v = cpp_ca_ramp_curve_eval(t);
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void gr_glide_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                                    int a7, int a8)
{
    RG_TRACE_ONLY(&M, CA_MESH_F_GLIDE, cpp_gr_glide_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8));
}
void gr_d3d_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5, int has_instance,
                                  int a7, int a8)
{
    RG_TRACE_ONLY(&M, CA_MESH_F_D3D, cpp_gr_d3d_render_character_mesh(mesh, pos, orient, light, a5, has_instance, a7, a8));
}
#ifdef VK_REDIRECT
void gr_opengl_render_character_mesh_gl(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                        int has_instance, int a7, int a8)
#else
void gr_opengl_render_character_mesh(vim *mesh, vector3 *pos, matrix *orient, gr_light_desc *light, int a5,
                                     int has_instance, int a7, int a8)
#endif
{
    RG_TRACE_ONLY(&M, CA_MESH_F_OPENGL,
                  cpp_gr_opengl_render_character_mesh_gl(mesh, pos, orient, light, a5, has_instance, a7, a8));
}

void ca_render_set_instance(ca_character *character, character_instance *instance)
{
    RG_NESTED(&M, CA_MESH_F_SET_INSTANCE, cpp_ca_render_set_instance(character, instance));
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_SET_INSTANCE);
    rg_snap_clear(&snap);
    snap_render_state();
    rg_snap_save(&snap);
    rs_ca_mesh_set_instance(character, instance);
    rg_snap_mid(&snap);
    M.cpp[CA_MESH_F_SET_INSTANCE]++;
    cpp_ca_render_set_instance(character, instance);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void ca_render_set_mesh(void *mesh)
{
    RG_NESTED(&M, CA_MESH_F_SET_MESH, cpp_ca_render_set_mesh(mesh));
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_SET_MESH);
    rg_snap_clear(&snap);
    snap_render_state();
    rg_snap_save(&snap);
    rs_ca_mesh_set_mesh(mesh);
    rg_snap_mid(&snap);
    M.cpp[CA_MESH_F_SET_MESH]++;
    cpp_ca_render_set_mesh(mesh);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void ca_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light)
{
    RG_TRACE_ONLY(&M, CA_MESH_F_RENDER_MESH, cpp_ca_render_mesh(pos, orient, light));
}

int ca_render_has_mesh()
{
    RG_NESTED(&M, CA_MESH_F_HAS_MESH, cpp_ca_render_has_mesh());
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_HAS_MESH);
    int r = rs_ca_mesh_has_mesh();
    M.cpp[CA_MESH_F_HAS_MESH]++;
    int v = cpp_ca_render_has_mesh();
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return v;
}

void ca_render_set_flags(int flags)
{
    RG_NESTED(&M, CA_MESH_F_SET_FLAGS, cpp_ca_render_set_flags(flags));
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_SET_FLAGS);
    rg_snap_clear(&snap);
    snap_render_state();
    rg_snap_save(&snap);
    rs_ca_mesh_set_flags(flags);
    rg_snap_mid(&snap);
    M.cpp[CA_MESH_F_SET_FLAGS]++;
    cpp_ca_render_set_flags(flags);
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

void ca_render_stub_ret()
{
    RG_NESTED(&M, CA_MESH_F_STUB_RET, cpp_ca_render_stub_ret());
    rg_check k;
    rg_begin(&k, &M, CA_MESH_F_STUB_RET);
    rs_ca_mesh_stub_ret();
    M.cpp[CA_MESH_F_STUB_RET]++;
    cpp_ca_render_stub_ret();
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}

#endif // RUST_CA_MESH_CHECK
#endif // CA_MESH_DIFFTEST

#endif // RUST_CA_MESH
