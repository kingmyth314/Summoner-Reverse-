// The differential test of the module lights (Rust port round 10, 2026-12-18; tools/rust-lights-difftest.mjs,
// src/rust/notes/lights.md). Not original code.
//
// Links the three units with RUST_LIGHTS (their bodies are the C++ reference), the Rust module (lights.rs alone), the
// vector, matrix, quaternion and floatmath units, and this file, which defines what the units call outside themselves:
// logging stand-ins for the bitmaps, the track channels, the instance and the mesh renderer.
//
// Each case builds a random world from its seed (the light table with its list, the selections, the instance frame, the
// attached slots, a light record and its track, bitmaps, an instance), runs the C++ side, keeps all of that state, the
// results and the stand-ins' log, builds the same world again, runs the Rust side, and compares word by word (two NaNs
// are equal). One row per function: "name  N cases  D differences".
//
// Two programs from this file:
//   (default, with the glue's shims only, LIGHTS_DIFFTEST): the C++ bodies against the Rust exports.
//   LIGHTS_CHECK_TEST (the whole glue, built as for --rust-check): the public names, as the game calls them; the glue
//   compares by itself, and the rows are its counters ("compared" instead of "cases").
//
//   rust-lights-difftest.exe [rounds (2000)] [seed (1)]
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "engine/rust/lights_rust.h"

// ---- The globals the units read (defined in other units of the game) --------------------------------------------------------

vector3 gr_view_pos, gr_light_base;
matrix gr_light_matrix;
int gr_instance_depth;
gr::Mode gr_line_mode(0, 0, 0, 0, 0, 0);

// ---- Random numbers ----------------------------------------------------------------------------------------------------------

static unsigned long long rs_state;
static unsigned rnd()
{
    rs_state ^= rs_state << 13;
    rs_state ^= rs_state >> 7;
    rs_state ^= rs_state << 17;
    return (unsigned)(rs_state >> 16);
}
static int ri(int n) { return (int)(rnd() % (unsigned)n); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (rnd() & 0xffffff) / 16777216.0f; }
static float odd_float()
{
    static const unsigned v[] = { 0, 0x80000000u, 0x3f800000u, 0xbf800000u, 1, 0x00400000u, 0x7f800000u, 0xff800000u,
                                  0x7fc00000u, 0x7f7fffffu, 0x5f000000u, 0x2f000000u, 0x40000000u, 0x437f0000u };
    float f;
    memcpy(&f, &v[ri(sizeof v / sizeof v[0])], 4);
    return f;
}
static bool wild;       // this world may hold odd floats
static float rv(float lo, float hi) { return wild && ri(40) == 0 ? odd_float() : rf(lo, hi); }
static vector3 rpos(float r) { return vector3(rv(-r, r), rv(-r, r), rv(-r, r)); }
static vector3 rdir()
{
    for (;;) {
        vector3 v(rf(-1, 1), rf(-1, 1), rf(-1, 1));
        float l = sqrtf(v.x * v.x + v.y * v.y + v.z * v.z);
        if (l > 0.05f)
            return vector3(v.x / l, v.y / l, v.z / l);
    }
}
static quaternion rquat()
{
    vector3 a = rdir();
    float h = rf(0, 3.1415926f), s = sinf(h);
    return quaternion(a.x * s, a.y * s, a.z * s, cosf(h));
}

// ---- The world ---------------------------------------------------------------------------------------------------------------

struct bitmap {
    int w, h, format;
    int loaded;
};
struct call_args {
    vector3 pos, dir, normal, colour, offset;
    matrix orient;
    quaternion q;
    float f[8];
    int i[4];
    bool b[3];
    bool null_a, null_b;
    ubyte rgb[4];
    float out[4];
    long long result;
};
// Below 4 GB: vfx_light_desc::owner is a 4-byte pointer.
struct arena {
    vfx_light_desc desc;
    unsigned char track_bytes[sizeof(vfx_light_track)];
    unsigned char ci[sizeof(character_instance)];
    unsigned char character[sizeof(ca_character)];
    ca_mesh mesh;
    gr_light_desc gld;
    bitmap bms[8];
    call_args a;
};
static arena *W;
#define TRACK ((vfx_light_track *)W->track_bytes)
#define CI ((character_instance *)W->ci)
static ubyte bm_pixels[8][32 * 32 * 4], bm_pal[768];

static int logw[4096], log_n;
static void lw(int v) { if (log_n < 4096) logw[log_n] = v; log_n++; }
static int wid(const void *p)       // a pointer, named by its place in the arena
{
    return p ? (int)((const char *)p - (const char *)W) : -1;
}

// ---- Stand-ins ----------------------------------------------------------------------------------------------------------------

int bm_get_data(int bm, void **data, void **palette)
{
    lw(0x100); lw(bm);
    bitmap *b = &W->bms[bm & 7];
    *data = b->loaded ? bm_pixels[bm & 7] : NULL;
    *palette = bm_pal;
    return b->format;
}
int bm_lock(int bm, ubyte **data, ubyte **palette)
{
    lw(0x101); lw(bm);
    W->bms[bm & 7].loaded = 1;
    *data = bm_pixels[bm & 7];
    *palette = bm_pal;
    return W->bms[bm & 7].format;
}
void bm_unlock(int bm) { lw(0x102); lw(bm); }
void bm_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels)
{
    lw(0x103); lw(bm);
    *w = W->bms[bm & 7].w;
    *h = W->bms[bm & 7].h;
    *num_pixels = 7;
    *num_levels = 1;
}
static unsigned mix(unsigned a, unsigned b) { a = (a ^ b) * 2654435761u; return a ^ (a >> 15); }
short vfx_channel::eval(int t)
{
    lw(0x110); lw(wid(this)); lw(t);
    cursor = (ushort)(cursor + t + 1);
    frame = t;
    return (short)mix((unsigned)base_value * 65537u + size, (unsigned)t);
}
void vfx_node_header::relocate(char *header_base, char *base)
{
    lw(0x111); lw(wid(this)); lw((int)(size_t)header_base); lw((int)(size_t)base);
    name += 3;
    link += 5;
}
void vfx_vec_channel::relocate(char *base) { lw(0x112); lw(wid(this)); lw((int)(size_t)base); x.cursor = 9; }
int BitArray::get(int bit) { lw(0x113); lw(wid(this)); lw(bit); return mix(num_bytes, bit) & 1; }
void character_instance::setup_matrices_b() { lw(0x120); lw(wid(this)); tint_g ^= 0x55; }
matrix43 character_instance::compute_bone_matrix(int bone)
{
    lw(0x121); lw(wid(this)); lw(bone);
    matrix43 m;
    unsigned h = mix(frame, bone);
    for (int i = 0; i < 12; i++) {
        h = mix(h, i);
        (&m.m[0][0])[i] = (int)h * (i < 9 ? 1.0f / 2147483648.0f : 20.0f / 2147483648.0f);
    }
    return m;
}
void ca_render_set_instance(ca_character *c, character_instance *ci) { lw(0x122); lw(wid(c)); lw(wid(ci)); }
void ca_render_set_mesh(void *mesh) { lw(0x123); lw((int)(size_t)mesh); }
void ca_render_mesh(vector3 *pos, matrix *orient, gr_light_desc *light) { lw(0x124); lw(wid(pos)); lw(wid(orient)); lw(wid(light)); lw(light->tint[0] | light->tint[1] << 8 | light->tint[2] << 16); light->_unk08 ^= 3; }
// game/combat.cpp's copy.
vector3 operator*(float s, const vector3 &v) { return vector3(s * v.x, s * v.y, s * v.z); }
void gr_set_color(int, int, int, int) {}
bool gr_draw_sphere(const vector3 *, float, gr::Mode) { return false; }

// ---- The state a case covers -------------------------------------------------------------------------------------------------

struct region {
    const char *name;
    void *p;
    size_t n;
};
static region regions[32];
static int num_regions;
static size_t region_bytes;
static void add_region(const char *name, void *p, size_t n)
{
    regions[num_regions].name = name;
    regions[num_regions].p = p;
    regions[num_regions].n = n;
    num_regions++;
    region_bytes += n;
}
#define REGION(v) add_region(#v, (void *)&(v), sizeof(v))
static void init_regions()
{
    REGION(lights);
    REGION(light_list_head);
    REGION(lights_selection_counts);
    add_region("lights_selection", lights_selection, 4 * sizeof lights_selection[0]);
    REGION(lights_selection_depth);
    REGION(light_change_count);
    REGION(light_count);
    REGION(light_ambient_r);
    REGION(light_ambient_g);
    REGION(light_ambient_b);
    REGION(lights_max_per_object);
    REGION(lights_detail_flag);
    REGION(lights_dynamic_enabled);
    REGION(lights_shade_calls);
    REGION(lights_shade_light_total);
    REGION(attached_light_slots);
    add_region("arena", W, sizeof *W);
    REGION(logw);
    REGION(log_n);
}
static void copy_out(unsigned char *b) { for (int i = 0; i < num_regions; b += regions[i].n, i++) memcpy(b, regions[i].p, regions[i].n); }
static void copy_in(const unsigned char *b) { for (int i = 0; i < num_regions; b += regions[i].n, i++) memcpy(regions[i].p, b, regions[i].n); }
static bool is_nan(unsigned u) { return (u & 0x7f800000u) == 0x7f800000u && (u & 0x007fffffu); }

static void set_light(light *l, int type)
{
    l->type = type;
    l->enabled = ri(8) ? -1 : 0;
    l->dynamic = ri(2) ? -1 : 0;
    l->pos = rpos(20);
    l->dir = rdir();
    l->angle_a = rf(0.2f, 2.0f);
    l->angle_b = l->angle_a + rf(0.1f, 1.0f);
    l->inner = ri(4) ? rv(0, 8) : 0.0f;
    l->outer = ri(10) ? l->inner + rv(2, 40) : 20000.0f;
    l->r = rv(0, 1.2f);
    l->g = rv(0, 1.2f);
    l->b = ri(3) ? rv(0, 1.2f) : l->r;
    l->inst_pos = rpos(20);
    l->inst_dir = rdir();
    l->inner_sq = l->inner * l->inner;
    l->outer_sq = l->outer * l->outer;
    l->cos_a = -cosf(l->angle_a * 0.5f);
    l->cos_b = -cosf(l->angle_b * 0.5f);
    l->bitmap = ri(3) ? -1 : ri(8);
    rquat().to_matrix_b(&l->orient);
    l->sort_key = ri(3) ? rv(0, 2) : (float)ri(3);
}

static int live[MAX_LIGHTS], num_live;
// The world of one case. `full`: more lights.
static void build(int f, unsigned long long seed)
{
    rs_state = seed * 0x9e3779b97f4a7c15ull + 0x1234567 + f * 7919;
    for (int i = 0; i < 8; i++)
        rnd();
    wild = ri(5) == 0;
    log_n = 0;
    memset(logw, 0, sizeof logw);
    memset(lights, 0, sizeof lights);
    memset(W, 0, sizeof *W);
    // The table: records at random places, linked in a random order.
    int want = ri(12) == 0 ? (ri(3) ? ri(MAX_LIGHTS) : MAX_LIGHTS) : ri(24);
    bool other_types = f == LIGHTS_F_DELETE || f == LIGHTS_F_COLLECT_ENABLED || f == LIGHTS_F_SELECT_NEAREST ||
                       f == LIGHTS_F_TRANSFORM_TO_INSTANCE;
    list_init(&light_list_head);
    light_list_head.type = 0;
    num_live = 0;
    for (int i = 0; i < want; i++) {
        int k = want == MAX_LIGHTS || ri(3) ? i : ri(MAX_LIGHTS);
        if (lights[k].type != LIGHT_TYPE_NONE)
            continue;
        set_light(&lights[k], other_types && ri(6) == 0 ? (ri(2) ? 1 : 4) : ri(4) ? LIGHT_TYPE_POINT : LIGHT_TYPE_SPOT);
        list_append(&light_list_head, &lights[k]);
        live[num_live++] = k;
    }
    light_count = num_live;
    light_change_count = ri(1000);
    lights_max_per_object = ri(4) ? 2 + 2 * ri(3) : ri(20);
    light_ambient_r = rv(0, 1);
    light_ambient_g = rv(0, 1);
    light_ambient_b = rv(0, 1);
    lights_detail_flag = ri(2) != 0;
    lights_dynamic_enabled = ri(4) != 0;
    lights_shade_calls = ri(1000);
    lights_shade_light_total = ri(1000);
    lights_selection_depth = 1 + ri(3);
    memset(lights_selection, 0, sizeof lights_selection);
    for (int d = 0; d < MAX_LIGHT_SELECTIONS; d++) {
        lights_selection_counts[d] = num_live && d < 4 ? ri(7) : 0;
        for (int i = 0; i < lights_selection_counts[d]; i++)
            lights_selection[d][i] = &lights[live[ri(num_live)]];
    }
    gr_instance_depth = ri(2);
    gr_view_pos = rpos(20);
    gr_light_base = rpos(20);
    rquat().to_matrix_b(&gr_light_matrix);
    unsigned char *s = (unsigned char *)attached_light_slots;
    for (size_t i = 0; i < sizeof attached_light_slots; i++)
        s[i] = (unsigned char)(rnd() & 0x3f);
    bool all_used = ri(8) == 0;
    for (int i = 0; i < MAX_ATTACHED_LIGHTS; i++)
        attached_light_slots[i].type = all_used || ri(3) ? ri(5) : -1;
    // The light record and its track.
    for (size_t i = 0; i < sizeof W->track_bytes; i++)
        W->track_bytes[i] = (unsigned char)rnd();
    if (ri(4) == 0)
        memset(&TRACK->range, 0, sizeof(vfx_channel));
    TRACK->header.num_frames = ri(5) ? 1 + ri(40) : 0;
    unsigned *dw = (unsigned *)&W->desc;
    for (size_t i = 0; i < sizeof W->desc / 4; i++)
        dw[i] = rnd() & 0x3f3f3f3f;
    W->desc.pos = rpos(5);
    W->desc.offset = rpos(5);
    W->desc.bone = ri(60);
    W->desc.slot = ri(4) ? ri(MAX_ATTACHED_LIGHTS) : -1;
    W->desc.on_bone = ri(2);
    W->desc.fixed = ri(4) == 0;
    W->desc.owner = CI;
    for (size_t i = 0; i < sizeof W->ci; i++)
        W->ci[i] = (unsigned char)rnd();
    CI->character = (ca_character *)W->character;
    CI->character->mesh = &W->mesh;
    W->mesh.vim = (ca_vim *)(size_t)0x1110;
    W->mesh.shadow = ri(2) ? (ca_vim *)(size_t)0x2220 : NULL;
    W->gld._unk00 = ri(4);
    W->gld._unk04 = ri(4) - 1;
    W->gld._unk08 = ri(4) ? ri(256) : 0;
    for (int i = 0; i < 8; i++) {
        W->bms[i].w = 1 + ri(32);
        W->bms[i].h = 1 + ri(32);
        W->bms[i].format = ri(9);
        W->bms[i].loaded = ri(3) != 0;
    }
    // The arguments.
    call_args *a = &W->a;
    a->pos = rpos(20);
    int near_light = num_live ? live[ri(num_live)] : 0;
    if (num_live && ri(3)) {                    // near a light, so that the radii and cones are met
        const light *l = &lights[near_light];
        // Half of them down the light's axis (inside a spot's cone or near its edge), the rest anywhere round it.
        vector3 at = gr_instance_depth && ri(4) ? l->inst_pos : l->pos;
        vector3 off = rdir();
        if (ri(2)) {
            const vector3 &axis = gr_instance_depth ? l->inst_dir : l->dir;
            float s = ri(8) ? rf(0, 1.0f) : 0.0f;
            off = vector3(axis.x + off.x * s, axis.y + off.y * s, axis.z + off.z * s);
        }
        float d = ri(20) ? rf(0, ri(3) ? 12.0f : 45.0f) : 0.0f;
        a->pos = vector3(at.x + off.x * d, at.y + off.y * d, at.z + off.z * d);
    }
    a->dir = rdir();
    if (num_live && ri(2))
        for (int d = 0; d < 4; d++)
            if (lights_selection_counts[d])
                lights_selection[d][0] = &lights[near_light];
    a->normal = ri(30) ? rdir() : rpos(1);
    if (num_live && ri(3)) {                    // i[3]: the light lights_shade_point gets; the normal turned to it
        const light *l = &lights[near_light];
        const vector3 &at = gr_instance_depth ? l->inst_pos : l->pos;
        vector3 to = at - a->pos;
        if (a->normal.x * to.x + a->normal.y * to.y + a->normal.z * to.z < 0.0f)
            a->normal = vector3(-a->normal.x, -a->normal.y, -a->normal.z);
    }
    a->colour = vector3(rv(0, 1), rv(0, 1), rv(0, 1));
    a->offset = rpos(10);
    a->q = rquat();
    a->q.to_matrix_b(&a->orient);
    for (int i = 0; i < 8; i++)
        a->f[i] = rv(-1, 4);
    a->i[0] = num_live && ri(8) ? live[ri(num_live)] : ri(MAX_LIGHTS);
    a->i[1] = ri(3) ? -1 : ri(8);
    a->i[2] = ri(MAX_ATTACHED_LIGHTS);
    if (ri(4) == 0)
        a->i[3] = num_live ? live[ri(num_live)] : 0;
    else
        a->i[3] = near_light;
    for (int i = 0; i < 3; i++)
        a->b[i] = ri(2) != 0;
    a->null_a = ri(4) == 0;
    a->null_b = ri(4) == 0;
}

// A call that would write the record before the table (full: the original's bug) or fault is not made.
static bool skip(int f)
{
    if ((f == LIGHTS_F_CREATE_POINT || f == LIGHTS_F_CREATE_SPOT) && light_count >= MAX_LIGHTS)
        return true;
    return false;
}

// ---- The three ways to call a function ---------------------------------------------------------------------------------------

enum { CPP, RS, PUBLIC };
#ifdef LIGHTS_CHECK_TEST
#define CALL(cpp, rs, pub) do { pub; } while (0)
#else
#define CALL(cpp, rs, pub) do { if (side == CPP) { cpp; } else { rs; } } while (0)
#endif
#define SAME(name, rsname, args) CALL(cpp_##name args, rs_lights_##rsname args, name args)
#define SAME_R(name, rsname, args) CALL(a->result = (long long)cpp_##name args, a->result = (long long)rs_lights_##rsname args, a->result = (long long)name args)
#define D ((vfx_light_desc *)&W->desc)
#define DREF (static_cast<vfx_light_desc_lights_cpp *>(D))

static void run(int f, int side)
{
    (void)side;
    call_args *a = &W->a;
    const vector3 *normal = a->null_a ? NULL : &a->normal;
    light *l = &lights[a->i[3]];
    float *x = a->f;
    switch (f) {
    case LIGHTS_F_RESET_ALL: SAME(light_reset_all, reset_all, ()); break;
    case LIGHTS_F_SET_ALL_ENABLED: SAME(light_set_all_enabled, set_all_enabled, (a->b[0])); break;
    case LIGHTS_F_TRANSFORM_TO_INSTANCE: SAME(light_transform_to_instance, transform_to_instance, (l)); break;
    case LIGHTS_F_SET_AMBIENT: SAME(light_set_ambient, set_ambient, (x[0], x[1], x[2])); break;
    case LIGHTS_F_CREATE_POINT:
        SAME_R(light_create_point, create_point, (&a->pos, x[0], x[1], x[2], x[3], x[4], x[5], a->b[0]));
        break;
    case LIGHTS_F_GET: SAME_R(light_get, get, (a->i[0])); break;
    case LIGHTS_F_ALLOC: SAME_R(light_alloc, alloc, ()); break;
    case LIGHTS_F_CREATE_SPOT:
        SAME_R(light_create_spot, create_spot, (&a->pos, &a->dir, x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], a->b[0],
                                                a->i[1], a->null_b ? NULL : &a->q));
        break;
    case LIGHTS_F_DELETE: SAME(light_delete, delete, (a->i[0])); break;
    case LIGHTS_F_SET_SPOT_ANGLES: SAME(light_set_spot_angles, set_spot_angles, (a->i[0], x[0], x[1])); break;
    case LIGHTS_F_COLLECT_ENABLED: SAME(lights_collect_enabled, collect_enabled, ()); break;
    case LIGHTS_F_SELECT_NEAREST: SAME_R(lights_select_nearest, select_nearest, (-1, &a->pos, x[0])); break;
    case LIGHTS_F_COMPARE_BRIGHTNESS: {
        light *m = &lights[a->i[0]];
        SAME_R(light_compare_brightness, compare_brightness, (&l, &m));
        break;
    }
    case LIGHTS_F_POP_SELECTION: SAME(lights_pop_selection, pop_selection, ()); break;
    case LIGHTS_F_TRANSFORM_SELECTION: SAME(lights_transform_selection, transform_selection, ()); break;
    case LIGHTS_F_SHADE_POINT: SAME(lights_shade_point, shade_point, (l, &a->colour, &a->pos, normal, a->b[0])); break;
    case LIGHTS_F_SAMPLE_BITMAP: {
        vector3 c;
        int bm = a->i[2] & 7;
        CALL(c = cpp_light_sample_projected_bitmap(x[0], x[1], bm), rs_lights_sample_projected_bitmap(x[0], x[1], bm, &c),
             c = light_sample_projected_bitmap(x[0], x[1], bm));
        a->colour = c;
        break;
    }
    case LIGHTS_F_SHADE_VERTICES:
        SAME(lights_shade_vertices, shade_vertices, (&a->rgb[0], &a->rgb[1], &a->rgb[2], &a->pos, normal, a->b[0], a->b[1], 255));
        break;
    case LIGHTS_F_SET_MAX_PER_OBJECT: SAME(lights_set_max_per_object, set_max_per_object, (a->i[0])); break;
    case LIGHTS_F_SET_DETAIL_FLAG: SAME(lights_set_detail_flag, set_detail_flag, (a->b[0])); break;
    case LIGHTS_F_SET_DYNAMIC_ENABLED: SAME(lights_set_dynamic_enabled, set_dynamic_enabled, (a->b[0])); break;
    case LIGHTS_F_ENV_MAP_UV: SAME(gr_env_map_uv, env_map_uv, (&a->out[0], &a->out[1], &a->pos, &a->normal)); break;
    case LIGHTS_F_TRACK_RELOCATE:
        CALL(static_cast<vfx_light_track_lights_cpp *>(TRACK)->relocate((char *)0x1000, (char *)0x23450),
             rs_lights_track_relocate(TRACK, (char *)0x1000, (char *)0x23450), TRACK->relocate((char *)0x1000, (char *)0x23450));
        break;
    case LIGHTS_F_CREATE_LIGHT:
        CALL(DREF->cpp_create_light(TRACK, a->null_a), rs_lights_create_light(D, TRACK, a->null_a), D->create_light(TRACK, a->null_a));
        break;
    case LIGHTS_F_FREE_LIGHT: CALL(DREF->cpp_free_light(), rs_lights_free_light(D), D->free_light()); break;
    case LIGHTS_F_UPDATE_LIGHT: {
        const vector3 *off = a->null_a ? NULL : &a->offset;
        const matrix *o = a->null_b ? NULL : &a->orient;
        float t = x[0] * 8.0f;
        CALL(DREF->cpp_update_light(TRACK, t, off, o), rs_lights_update_light(D, TRACK, t, off, o), D->update_light(TRACK, t, off, o));
        break;
    }
    case LIGHTS_F_SAMPLE: {
        float t = x[0] * 12.0f;
        CALL(DREF->cpp_sample(TRACK, t), rs_lights_sample(D, TRACK, t), D->sample(TRACK, t));
        break;
    }
    case LIGHTS_F_INIT_SLOTS: SAME(attached_lights_init_slots, init_slots, ()); break;
    case LIGHTS_F_CLEAR_SLOTS: SAME(attached_lights_clear_slots, clear_slots, ()); break;
    case LIGHTS_F_ATTACHED_CREATE:
        SAME_R(attached_light_create, attached_create, (&a->pos, x[0], x[1], x[2], x[3], x[4], x[5]));
        break;
    case LIGHTS_F_ATTACHED_FREE: SAME(attached_light_free, attached_free, (a->i[2])); break;
    case LIGHTS_F_ATTACHED_RESET: {
        attached_light *s = &attached_light_slots[a->i[2]];
        CALL(static_cast<attached_light_lights_cpp *>(s)->cpp_reset(), rs_lights_attached_reset(s), s->reset());
        break;
    }
    case LIGHTS_F_RENDER:
        CALL(static_cast<character_instance_lights_cpp *>(CI)->cpp_render(&a->pos, &a->orient, &W->gld),
             rs_lights_ci_render(CI, &a->pos, &a->orient, &W->gld), CI->render(&a->pos, &a->orient, &W->gld));
        break;
    }
}

// The pure functions get more cases per round.
static int repeats(int f)
{
    switch (f) {
    case LIGHTS_F_SHADE_POINT: case LIGHTS_F_SHADE_VERTICES: return 40;
    case LIGHTS_F_SAMPLE_BITMAP: case LIGHTS_F_ENV_MAP_UV: case LIGHTS_F_SAMPLE: case LIGHTS_F_UPDATE_LIGHT:
    case LIGHTS_F_SELECT_NEAREST: return 8;
    default: return 1;
    }
}

#define LIGHTS_NAME(id, name, checked, every) name,
static const char *const names[LIGHTS_F_COUNT] = { LIGHTS_FUNCTIONS(LIGHTS_NAME) };

#ifndef LIGHTS_CHECK_TEST
// The public names, which the C++ bodies call among themselves: the C++ bodies.
void light_reset_all() { cpp_light_reset_all(); }
void light_transform_to_instance(light *l) { cpp_light_transform_to_instance(l); }
light *light_get(int i) { return cpp_light_get(i); }
int light_alloc() { return cpp_light_alloc(); }
void light_set_spot_angles(int i, float a, float b) { cpp_light_set_spot_angles(i, a, b); }
void lights_collect_enabled() { cpp_lights_collect_enabled(); }
int light_compare_brightness(const void *a, const void *b) { return cpp_light_compare_brightness(a, b); }
void lights_shade_point(light *l, vector3 *c, const vector3 *p, const vector3 *n, bool w) { cpp_lights_shade_point(l, c, p, n, w); }
vector3 light_sample_projected_bitmap(float u, float v, int bm) { return cpp_light_sample_projected_bitmap(u, v, bm); }
void vfx_light_desc::sample(void *t, float f) { static_cast<vfx_light_desc_lights_cpp *>(this)->cpp_sample(t, f); }
int attached_light_create(const vector3 *pos, float i, float n, float f, float r, float g, float b) { return cpp_attached_light_create(pos, i, n, f, r, g, b); }
void attached_light_free(int i) { cpp_attached_light_free(i); }
void attached_light::reset() { static_cast<attached_light_lights_cpp *>(this)->cpp_reset(); }
#else
// The glue's log: the "differs" lines are counted by the glue; the first ones are shown.
static int log_lines;
void exp_log(const char *fmt, ...)
{
    char b[2400];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (log_lines++ < 60)
        printf("  %s\n", b);
}
int exp_ini_int(const char *, const char *key, int def) { return strcmp(key, "RustLightsCheckEvery") ? def : 1; }
void rust_lights_frame();
#endif

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 2000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    // The arena below 2 GB.
    for (size_t at = 0x10000000; at < 0x70000000 && !W; at += 0x1000000)
        W = (arena *)VirtualAlloc((void *)at, sizeof(arena), MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!W) {
        printf("no memory below 2 GB\n");
        return 2;
    }
    rs_state = 99;
    for (size_t i = 0; i < sizeof bm_pixels; i++)
        bm_pixels[0][i] = (ubyte)rnd();
    for (size_t i = 0; i < sizeof bm_pal; i++)
        bm_pal[i] = (ubyte)rnd();
#ifdef LIGHTS_CHECK_TEST
    rust_lights_frame();                    // reads the sampling key: every call compared
    for (int f = 0; f < LIGHTS_F_COUNT; f++)
        for (long long n = 0; n < (long long)rounds * repeats(f); n++) {
            build(f, seed + n);
            if (!skip(f))
                run(f, PUBLIC);
        }
    printf("(the rows are in the report at exit)\n");
    return 0;
#else
    init_regions();
    unsigned char *s0 = (unsigned char *)malloc(region_bytes), *cpp = (unsigned char *)malloc(region_bytes),
                  *rs = (unsigned char *)malloc(region_bytes);
    long long total = 0;
    for (int f = 0; f < LIGHTS_F_COUNT; f++) {
        long long cases = 0, diffs = 0;
        for (long long n = 0; n < (long long)rounds * repeats(f); n++) {
            build(f, seed + n);
            if (skip(f))
                continue;
            copy_out(s0);
            run(f, CPP);
            copy_out(cpp);
            copy_in(s0);
            run(f, RS);
            copy_out(rs);
            cases++;
            if (!memcmp(cpp, rs, region_bytes))
                continue;
            size_t off = 0;
            bool bad = false;
            for (int i = 0; i < num_regions && !bad; off += regions[i].n, i++)
                for (size_t k = 0; k < regions[i].n; k++)
                    if (cpp[off + k] != rs[off + k]) {
                        size_t at = k & ~(size_t)3;
                        unsigned u = 0, v = 0;
                        size_t m = regions[i].n - at < 4 ? regions[i].n - at : 4;
                        memcpy(&u, cpp + off + at, m);
                        memcpy(&v, rs + off + at, m);
                        if (is_nan(u) && is_nan(v)) {
                            k = at + 3;
                            continue;
                        }
                        bad = true;
                        if (diffs < 5)
                            printf("  %s case %lld: %s +0x%x cpp %08x rust %08x\n", names[f], n, regions[i].name, (unsigned)at, u, v);
                        break;
                    }
            diffs += bad;
        }
        total += diffs;
        printf("%-34s %9lld cases  %7lld differences\n", names[f], cases, diffs);
    }
    printf("total: %lld differences\n", total);
    return total ? 1 : 0;
#endif
}
