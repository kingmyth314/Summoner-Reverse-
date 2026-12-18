// The scene_effects module's differential test (Rust port round 10, 2026-12-18; src/rust/notes/scene_effects.md). Built by
// tools/rust-scene_effects-difftest.mjs with the 64-bit build's clang flags: the six units with RUST_SCENE_EFFECTS (their
// bodies the cpp_* reference functions), the glue in check mode, the real vector, matrix, quaternion, floatmath and
// polygon-clip units, and the module's Rust alone (difftest_root.rs). No game files.
//
//   rust-scene_effects-difftest.exe [rounds (300)] [seed (1)]
//
// Each round builds a random level (objects with rotated frames, faces around the projectors, a valid BSP over them,
// doors at rest and moving), characters, draw lists, nav records and a camera, and drives all 61 functions:
// - every function directly: the world (the units' globals, the stand-ins' state, the rand state, the allocation arena)
//   and the log of the stand-in calls (renderer, lights, file, console) are saved, the Rust export runs, its world is
//   kept, the saved one written back, the C++ body runs, and the two worlds, logs and results are compared;
// - the compared functions also through their public names, i.e. the glue's check mode (its own counts).
// One row per function: "<name> <N> cases <D> differences | check mode <N> compared <D> differences".
// Exit code 0 only when there is no difference and every function ran.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "engine/rust/scene_effects_rust.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "engine/ai/boss_ai.h"
#include "engine/camera/camera.h"
#include "summoner/player/player.h"
#include "levelscripts/savegame.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/unnamed_lights_0x51e070.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"

void rust_scene_effects_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                        unsigned long long *diffs);
const char *rust_scene_effects_function_name(int f);
bool rust_scene_effects_function_checked(int f);
void rust_scene_effects_test_depth(int d);

// ---- The random source --------------------------------------------------------------------------------------------------

static uint64_t rng_state;
static unsigned rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (unsigned)(rng_state >> 16);
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (unsigned)(hi - lo + 1)); }
static float rf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static bool rb(int pct) { return ri(0, 99) < pct; }
static vector3 rv(float s) { float x = rf(-s, s), y = rf(-s, s), z = rf(-s, s); return vector3(x, y, z); }
static quaternion rquat()
{
    float x = rf(-1, 1), y = rf(-1, 1), z = rf(-1, 1), w = rf(-1, 1);
    float l = sqrtf(x * x + y * y + z * z + w * w);
    return l < 0.01f ? quaternion(0, 0, 0, 1) : quaternion(x / l, y / l, z / l, w / l);
}
static matrix rmat()
{
    matrix m;
    rquat().to_matrix_b(&m);
    return m;
}

// ---- The log of the stand-in calls --------------------------------------------------------------------------------------

static unsigned char dlog[1 << 26];
static int dlog_n;
static void L(int tag, const void *p, size_t n)
{
    if (dlog_n + 4 + (int)n > (int)sizeof dlog) {
        fprintf(stderr, "log full\n");
        exit(2);
    }
    memcpy(dlog + dlog_n, &tag, 4);
    memcpy(dlog + dlog_n + 4, p, n);
    dlog_n += 4 + (int)n;
}
static void Li(int tag, int a, int b = 0, int c = 0, int d = 0)
{
    int v[4] = { a, b, c, d };
    L(tag, v, sizeof v);
}
static void Lf(int tag, float a, float b = 0, float c = 0, float d = 0)
{
    float v[4] = { a, b, c, d };
    L(tag, v, sizeof v);
}
static void Lv(int tag, const vector3 *v) { Lf(tag, v->x, v->y, v->z); }
static void Lvert(int tag, const gr_vertex *v)     // the fields the units write (the rest may be stale)
{
    Lf(tag, v->x, v->y, v->z);
    Lf(tag, v->u, v->v);
    Li(tag, v->a, v->codes);
}

// ---- The stand-ins' state -------------------------------------------------------------------------------------------------

#define RAW(type, name, bytes) alignas(16) unsigned char raw_##name[bytes] __asm__(#name); \
    static type *const p_##name = (type *)raw_##name
// Globals whose types have constructors: zeroed bytes under the real symbol (the units see the real type).
RAW(s3d_level, level_s3d, sizeof(s3d_level));
RAW(camera, game_camera, sizeof(camera));
RAW(savegame, savegame_state, sizeof(savegame));
RAW(pf_graph, pf_graphs, sizeof(pf_graph) * 60);
RAW(avoid_seglist, avoid_seglists, sizeof(avoid_seglist) * 14);
RAW(char_info, char_infos, sizeof(char_info) * 256);
Character *cur_character;
int pf_wall_count;
pf_wall *pf_walls;
int lobj_last_hit_index;
int shadow_bm = 77;
levelrender_entry *levelrender_attach_list[64], *levelrender_opaque_list[64], *levelrender_sort_list[64];
int levelrender_attach_count, levelrender_opaque_count, levelrender_sort_count;
gr::Mode gr_mode_particle_alpha(2, 2, 3, 3, 1, 0), gr_mode_particle_additive(2, 2, 3, 2, 1, 3), gr_mode_lamp_glow(1, 2, 3, 2, 0, 0),
    gr_mode_shadow(1, 2, 3, 3, 1, 0), gr_line_3d_mode(0, 0, 0, 3, 4, 0);
char string_buffer[4096];
float command_argument_float;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
static unsigned next_arg_type;
static float next_arg_float;

static int now_ms;                        // the ticker
static float fog_far;
static float view_fov_v;
static int raycast_every;                 // every how many objects a ray hits one
static int cull_bits;                     // which cells the view holds
static int feed;                          // the cursor of the scripted file and table
static int table_records, table_open_result;
static ai_state *walking;                 // is_traveling_sub0 holds for it
static bool has_destination;
static vector3 destination;
static bool door_open[64];
static door_info *door_of[64];
static int shadow_sizes;                  // fixed for the process: both sides cache [Fixes] ShadowSizes

static unsigned mix(unsigned a) { a *= 2654435761u; a ^= a >> 15; a *= 2246822519u; return a ^ (a >> 13); }

// new[]: an arena, so both sides of a comparison get the same addresses.
alignas(16) static unsigned char heap[1 << 16];
static int heap_n;
void *operator new[](size_t n)
{
    int at = heap_n;
    heap_n += ((int)n + 15) & ~15;
    if (heap_n > (int)sizeof heap) {
        fprintf(stderr, "heap full\n");
        exit(2);
    }
    return heap + at;
}
void operator delete[](void *) noexcept {}

// the engine
void exp_log(const char *fmt, ...)
{
    static int n;
    if (n++ < 30) {
        va_list ap;
        va_start(ap, fmt);
        vfprintf(stderr, fmt, ap);
        va_end(ap);
        fputc('\n', stderr);
    }
}
int exp_fix_opt_in(const char *) { return shadow_sizes; }
GameTimer::GameTimer() { value = -1; }
void GameTimer::invalidate() { value = -1; }
void GameTimer::SetTimeout(int ms) { value = now_ms + ms; }
int GameTimer::GetElapsedTime() { return now_ms - value; }
void timer_wait(int ms) { Li(1, ms); }
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int t) { Li(2, t); arg_type = next_arg_type; command_argument_float = next_arg_float; }
void print_to_console(const char *text, int flags) { L(3, text, strlen(text)); Li(4, flags); }
int bm_load(const char *name, int a, int b) { L(5, name, strlen(name)); Li(6, a, b); return (int)strlen(name) * 3 + feed % 5; }
vector3 operator*(float s, const vector3 &v) { return vector3(s * v.x, s * v.y, s * v.z); }   // as combat.cpp
float fog_get_far_current() { return fog_far; }
int lobj_get_count() { return num_lobjs; }
lobj *lobj_from_index(int i) { return &lobjs[i]; }
door_info *door_from_lobj(lobj *l) { return door_of[l - lobjs]; }
void savegame::two_stage_get(bool *open, bool *locked, lobj *l) { *open = door_open[l - lobjs]; *locked = false; }
void lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear)
{
    Li(7, i, clear);
    if (clear)
        hit->num_hits = 0;
    ray->local_start.x = (float)i;
    lobj_last_hit_index = i;
    if (mix(i) % (unsigned)raycast_every == 0) {
        hit->num_hits = 1 + i % 3;
        hit->face = i;
        hit->t = (float)i * 0.25f;
    }
}
void character_instance::get_bone_transform(vector3 *pos, matrix *orient, int bone)
{
    Li(8, bone);
    *pos = vector3(0.25f * (float)bone, 1.0f + 0.01f * (float)bone, -0.5f);
    memset((void *)orient, 0x11, sizeof *orient);
}
int charinfo_find_by_name(const char *name) { return name[0] == 'm' ? atoi(name + 1) : -1; }
bool ai_state::is_mode(int mode, int sub) { Li(9, mode, sub); return mix((unsigned)this->mode) & 1; }
bool ai_state::is_traveling_sub0() { return this == walking; }
bool ai_state::path_get_destination(vector3 *out)
{
    if (has_destination)
        *out = destination;
    return has_destination;
}
vector2 *avoid_record_axis_at(avoid_seglist *sl, int corner) { Li(10, corner); return &sl->corners[corner].pushed; }
TextFile::TextFile() {}
TextFile::~TextFile() {}
int TextFile::Open(const char *name, int path) { L(11, name, strlen(name)); Li(12, path); feed = 0; return table_open_result; }
void TextFile::Close() { Li(13, 0); }
void TextFile::Expect(const char *s) { L(14, s, strlen(s)); }
bool TextFile::Accept(const char *s)
{
    L(15, s, strlen(s));
    return strcmp(s, "#End") == 0 ? feed >= table_records : (mix(feed++) & 1) != 0;
}
int TextFile::ParseString(char *dest, int size, char a, char b)
{
    Li(16, size, a, b);
    return snprintf(dest, size, "m%d%s", feed % 300, feed % 3 ? "" : "_with_a_longer_name");
}
float TextFile::ParseFloat() { return 0.05f + (float)(mix(feed * 7 + 1) % 1000) * 0.002f; }
unsigned int File::read_uint(int v, unsigned int d) { Li(17, v, (int)d); return mix(feed++) % 5 ? mix(feed) % 40 : 0; }
int File::read(void *buf, int len, int v, int u)
{
    Li(18, len, v, u);
    for (int i = 0; i < len; i++)
        ((ubyte *)buf)[i] = (ubyte)mix(feed * 991 + i);
    feed++;
    return len;
}
// the renderer and the lights
void gr_line_3d_world(const vector3 *a, const vector3 *b, gr::Mode m) { Lv(20, a); Lv(21, b); Li(22, m.value); }
void gr_set_color(int r, int g, int b, int a) { Li(23, r, g, b, a); }
void gr_set_texture(int a, int b) { Li(24, a, b); }
bool gr_bitmap_3d(vector3 *p, float angle, float size, gr::Mode m) { Lv(25, p); Lf(26, angle, size); Li(27, m.value); return true; }
void gr_poly_begin(bool a, float b, int c, bool d, float e) { Li(28, a, c, d); Lf(29, b, e); }
void gr_poly_vertex(gr_vertex *v) { Lvert(30, v); }
void gr_poly_set_texture(gr::Mode m, int bm, ubyte r, ubyte g, ubyte b, ubyte a, int stage) { Li(31, m.value, bm, stage); Li(32, r, g, b, a); }
void gr_poly_uv(float u, float v) { Lf(33, u, v); }
void gr_poly_alpha(ubyte a) { Li(34, a); }
bool gr_poly_end() { Li(35, 0); return true; }
void gr_poly_buffer_flush() { Li(36, 0); }
ubyte gr_rotate_vertex(gr_vertex *v, const vector3 *p)
{
    Lv(37, p);
    v->x = p->x * 0.5f;
    v->y = p->y - 1.0f;
    v->z = p->z + 30.0f;
    v->flags = 0;
    return v->codes = (ubyte)(p->x > 3.0f);
}
void gr_offset_point_depth(gr_vertex *v, float d) { Lf(38, d); v->z += d; }
void gr_rotate_vertices(gr_vertex *out, const vector3 *in, int n)
{
    Li(39, n);
    for (int i = 0; i < n; i++)
        gr_rotate_vertex(&out[i], &in[i]);
}
bool gr_poly(int n, gr_vertex **v, gr::Mode m, bool a, float b)
{
    Li(40, n, m.value, a);
    Lf(41, b);
    for (int i = 0; i < n; i++)
        L(42, v[i], sizeof(gr_vertex));
    return true;
}
void gr_get_view_fov(float *h, float *v) { *h = 60.0f; *v = view_fov_v; }
bool gr_cull_bounding_box(vector3 *mins, vector3 *maxs)
{
    L(43, mins, sizeof *mins);
    L(44, maxs, sizeof *maxs);
    return (mix((unsigned)(int)(mins->x + maxs->z * 31.0f) + cull_bits) & 7) < 4;
}
int lights_select_nearest(int a, const vector3 *pos, float r) { Li(45, a); Lv(46, pos); Lf(47, r); return 1; }
void lights_pop_selection() { Li(48, 0); }
void lights_shade_vertices(ubyte *r, ubyte *g, ubyte *b, const vector3 *pos, const vector3 *n, bool a, bool c, int colour)
{
    Lv(49, pos);
    Lv(50, n);
    Li(51, a, c, colour);
    *r = (ubyte)(int)(fabsf(pos->x) * 9);
    *g = (ubyte)(int)(fabsf(n->y) * 200);
    *b = (ubyte)(int)(fabsf(pos->z) * 5);
}

// ---- The level -------------------------------------------------------------------------------------------------------------

#define NUM_OBJ 24
#define MAX_VERTS 64
#define MAX_FACES 80
#define NUM_CHARS 10
static lobj *objects;                     // NUM_OBJ, raw (lobj has a constructor)
static s3d_geometry *geoms;
static vector3 verts[NUM_OBJ][MAX_VERTS];
static s3d_face faces[NUM_OBJ][MAX_FACES];
static geom_bsp_node nodes[NUM_OBJ][2 * MAX_FACES];
static ushort face_lists[NUM_OBJ][4 * MAX_FACES];
static int num_nodes, num_list;
static door_info *door_records;

// A random tree over the faces [lo, hi): the root of each subtree at `at`; the children of one node are adjacent.
static void build_bsp(int o, int at, int lo, int hi)
{
    geom_bsp_node *n = &nodes[o][at];
    memset((void *)n, 0, sizeof *n);
    n->nx = ri(0, 1023);
    n->ny = ri(0, 1023);
    n->nz = ri(0, 1023);
    n->d = rf(-2, 2);
    int here = ri(1, hi - lo < 4 ? hi - lo : 4);
    if (here == 1 && rb(60)) {
        n->face_list = 0;
        n->faces = lo;
    } else {
        n->face_list = 1;
        n->faces = num_list;
        face_lists[o][num_list++] = (ushort)here;
        for (int i = 0; i < here; i++)
            face_lists[o][num_list++] = (ushort)(lo + i);
    }
    lo += here;
    int mid = lo + (hi - lo) / 2;
    bool front = mid > lo, back = hi > mid;
    n->has_front = front;
    n->has_back = back;
    if (front || back) {
        int child = num_nodes;
        num_nodes += front + back;
        n->child = child;
        if (front)
            build_bsp(o, child, lo, mid);
        if (back)
            build_bsp(o, child + front, mid, hi);
    }
}
static void build_level()
{
    num_lobjs = NUM_OBJ;
    lobjs = objects;
    int marks = 0;
    for (int o = 0; o < NUM_OBJ; o++) {
        s3d_geometry *g = &geoms[o];
        lobj *l = &objects[o];
        memset((void *)g, 0, sizeof *g);
        memset((void *)l, 0, sizeof *l);
        g->num_vertices = ri(12, MAX_VERTS);
        g->num_faces = ri(1, MAX_FACES);
        g->vertices = verts[o];
        g->faces = faces[o];
        for (int i = 0; i < g->num_vertices; i++)
            verts[o][i] = rv(6);
        for (int i = 0; i < g->num_faces; i++)
            for (int k = 0; k < 3; k++)
                faces[o][i].v[k] = (ushort)ri(0, g->num_vertices - 1);
        g->_unk30 = rf(2, 9);
        if (rb(92)) {
            num_nodes = 1;
            num_list = 0;
            build_bsp(o, 0, 0, g->num_faces);
            g->block._unk04 = nodes[o];
            g->block._unk00 = face_lists[o];
            g->block._unk08 = num_nodes;
        }
        l->mesh = g;
        l->pos = rv(3);
        l->orient = rmat();
        l->centre = l->pos + rv(0.5f);
        l->flags = rb(85) ? (rb(50) ? 0x40 : 0x400) : 0;
        door_of[o] = NULL;
        if (rb(40)) {
            l->flags |= 0x100;
            door_info *d = &door_records[o];
            memset((void *)d, 0, sizeof *d);
            d->closed_pos = l->pos;
            d->open_pos = l->pos + rv(2);
            d->closed_orient = rquat();
            d->open_orient = rquat();
            d->_unk08 = rf(0.5f, 3.0f);
            d->timer.value = now_ms - ri(0, 2500);
            d->state = rnd();
            if (!rb(10))
                door_of[o] = d;
        }
        door_open[o] = rb(50);
        marks += (g->num_faces + 7) / 8;
    }
    if (marks > 0x1fff)
        exit(2);
}

static Character *characters[NUM_CHARS];
static levelrender_entry entries[64];
static void build_characters()
{
    for (int i = 0; i < NUM_CHARS; i++) {
        Character *c = characters[i];
        c->pos = rv(4);
        c->layer = ri(0, 19);
        c->type = rb(80) ? ri(4, 7) : ri(0, 9);
        c->info = p_char_infos + i;
        static const int species[6] = { 0xcd, 0xce, 9, 1, 2, 3 };
        c->info->species = species[ri(0, 5)];
        c->info->flags = rb(20) ? CIF_NO_SHADOW : 0;
        snprintf(c->instance->character->name, 16, rb(85) ? "m%d" : "x%d", i);
        c->instance->character->mesh->skin->root_bone = ri(0, 30);
        c->ai.mode = ri(0, 9);
        c->ai.goals[0].priority = rb(70) ? 999999 : 5;
    }
    cur_character = characters[ri(0, NUM_CHARS - 1)];
    walking = rb(80) ? &cur_character->ai : NULL;
    has_destination = rb(85);
    destination = rv(5);
    for (int i = 0; i < 64; i++) {
        levelrender_entry *e = &entries[i];
        e->type = (char)(rb(45) ? 1 : rb(80) ? 0 : ri(2, 5));
        e->lobj = (short)ri(0, NUM_OBJ - 1);
        e->dist = rf(0, 30);
        e->object = characters[ri(0, NUM_CHARS - 1)];
        levelrender_attach_list[i] = &entries[ri(0, 63)];
        levelrender_opaque_list[i] = &entries[ri(0, 63)];
        levelrender_sort_list[i] = &entries[ri(0, 63)];
    }
    levelrender_attach_count = rb(25) ? 0 : ri(1, 12);
    levelrender_opaque_count = ri(0, 30);
    levelrender_sort_count = ri(0, 30);
}

static vector2 nav_points[64];
static pf_edge nav_edges[40];
static pf_wall nav_walls[8];
static pf_cell nav_cells[12];
static void build_nav()
{
    for (vector2 &p : nav_points) {
        p.x = rf(-50, 50);
        p.y = rf(-50, 50);
    }
    for (pf_edge &e : nav_edges) {
        e.a = &nav_points[ri(0, 63)];
        e.b = &nav_points[ri(0, 63)];
    }
    for (pf_wall &w : nav_walls) {
        w.a = &nav_points[ri(0, 63)];
        w.b = &nav_points[ri(0, 63)];
    }
    pf_walls = nav_walls;
    pf_wall_count = ri(0, 8);
    for (int i = 0; i < 12; i++) {
        nav_cells[i].num_edges = ri(0, 5);
        nav_cells[i].edges = &nav_edges[ri(0, 35)];
        nav_cells[i].next = i % 3 < 2 && rb(70) ? &nav_cells[i + 1] : NULL;
    }
    for (int s = 0; s < 3; s++)
        for (int l = 0; l < 20; l++)
            p_pf_graphs[s * 20 + l].cells = rb(50) ? &nav_cells[ri(0, 11)] : NULL;
    for (int j = 0; j < 14; j++) {
        avoid_seglist *sl = p_avoid_seglists + j;
        sl->flags = ri(0, 3);
        sl->layer = rb(70) ? cur_character->layer : ri(0, 19);
        sl->size = rb(70) ? 1 : ri(0, 2);
        sl->num_segs = (short)ri(0, 6);
        for (int k = 0; k < 30; k++) {
            sl->segs[k].a = (short)ri(0, 29);
            sl->segs[k].b = (short)ri(0, 29);
            sl->segs[k].normal = vector2(rf(-1, 1), rf(-1, 1));
            sl->corners[k].pos = vector2(rf(-50, 50), rf(-50, 50));
            sl->corners[k].pushed = vector2(rf(-2, 2), rf(-2, 2));
            sl->corners[k].offset = vector2(rf(-2, 2), rf(-2, 2));
        }
    }
    obstacles_debug_size = ri(0, 2);
    obstacles_debug_follow = rb(70);
    obstacles_debug_highlight = ri(0, 19);
    obstacles_debug_all_layers = rb(40);
    obstacles_debug_axis_lines = rb(50);
    obstacle_height_offset = rf(-2, 2);
}

// ---- The world -------------------------------------------------------------------------------------------------------------

struct gref {
    const char *name;
    void *p;
    size_t n;
};
#define G(v) { #v, (void *)&v, sizeof v }
static const gref globals[] = {
    G(blob_shadows), G(num_blob_shadows), G(obstacles_debug_highlight), G(obstacle_height_offset), G(shadows_enabled),
    G(move_target_bm), G(shadow_entries), G(shadows_num_entries), G(decal_nodes), G(decal_records), G(decal_verts), G(decal_free),
    G(decal_active), G(decal_age), G(lobj_face_marks), G(lobj_face_mark_offsets), G(lamp_glow_bitmap), G(lamp_glows),
    G(lamp_glow_count), G(snow_grid_x), G(snow_grid_z), G(snow_cell_records), G(snow_offsets), G(snow_camera_y),
    G(snow_reset_cells), G(snow_cells), G(snow_cell_pool), G(snow_base_y), G(snow_cell_used), G(snow_scroll_row),
    G(snow_scroll_accum), G(snow_active), G(Snow_enabled), G(Snow_render), G(snow_flake_bm),
    G(lobj_last_hit_index), G(string_buffer), G(command_argument_float), G(arg_type), G(feed), G(heap), G(heap_n), G(dlog_n),
};
static size_t globals_size()
{
    size_t n = 0;
    for (const gref &g : globals)
        n += g.n;
    return n;
}
struct world {
    unsigned char *g, *log;
    int logn;
    repro_rand_state rnd;
};
static world w0, w1;
static size_t world_bytes;
static void world_save(world *w)
{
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
    size_t o = 0;
    for (const gref &g : globals) {
        memcpy(g.p, w->g + o, g.n);
        o += g.n;
    }
    repro_rand_set(&w->rnd);
}
// The saved (Rust) world against the live (C++) one.
static bool world_diff(const world *a, char *why, size_t n)
{
    size_t o = 0;
    for (const gref &g : globals) {
        const unsigned char *x = a->g + o, *y = (const unsigned char *)g.p;
        if (memcmp(x, y, g.n)) {
            size_t i = 0;
            while (x[i] == y[i])
                i++;
            i &= ~(size_t)3;
            unsigned rx = 0, ry = 0;
            memcpy(&rx, x + i, g.n - i < 4 ? g.n - i : 4);
            memcpy(&ry, y + i, g.n - i < 4 ? g.n - i : 4);
            snprintf(why, n, "%s +0x%zx: rs %08x cpp %08x", g.name, i, rx, ry);
            return true;
        }
        o += g.n;
    }
    if (memcmp(a->log, dlog, dlog_n)) {
        int i = 0;
        while (a->log[i] == dlog[i])
            i++;
        snprintf(why, n, "log +%d of %d", i, dlog_n);
        return true;
    }
    repro_rand_state r;
    repro_rand_get(&r);
    if (a->rnd.holdrand != r.holdrand || a->rnd.calls != r.calls) {
        snprintf(why, n, "rand");
        return true;
    }
    return false;
}

static unsigned long long cases[F_COUNT], diffs[F_COUNT];
static int shown;
// The result of one side, as bytes.
struct result {
    unsigned char b[32 * sizeof(gr_vertex) + 64];
    int n;
    result() { n = 0; }
    void add(const void *p, size_t k) { memcpy(b + n, p, k); n += (int)k; }
    void i(long long v) { add(&v, 8); }
};
static result res;
#define RES(p, n) res.add(p, n)
#define RESI(v) res.i((long long)(v))
#define DIRECT(F, RS, CPP)                                                                                             \
    do {                                                                                                               \
        dlog_n = 0;                                                                                                    \
        world_save(&w0);                                                                                               \
        res.n = 0;                                                                                                     \
        RS;                                                                                                            \
        result r1 = res;                                                                                               \
        world_save(&w1);                                                                                               \
        world_restore(&w0);                                                                                            \
        res.n = 0;                                                                                                     \
        rust_scene_effects_test_depth(1);      /* the public names it calls: the C++ alone, or the log counts twice */ \
        CPP;                                                                                                           \
        rust_scene_effects_test_depth(-1);                                                                             \
        cases[F]++;                                                                                                    \
        char why[200];                                                                                                 \
        bool bad = world_diff(&w1, why, sizeof why);                                                                   \
        if (!bad && (r1.n != res.n || memcmp(r1.b, res.b, res.n))) {                                                   \
            snprintf(why, sizeof why, "result");                                                                       \
            bad = true;                                                                                                \
        }                                                                                                              \
        if (bad) {                                                                                                     \
            diffs[F]++;                                                                                                \
            if (shown++ < 25)                                                                                          \
                fprintf(stderr, "differs: %s: %s\n", rust_scene_effects_function_name(F), why);                        \
        }                                                                                                              \
        world_restore(&w0);      /* a public call after this starts from the same state */                              \
        dlog_n = 0;                                                                                                    \
    } while (0)

// ---- The cases -------------------------------------------------------------------------------------------------------------

static levelrender_entry **list_of(int i) { return i == 0 ? levelrender_opaque_list : i == 1 ? levelrender_sort_list : levelrender_attach_list; }

static void shadow_cases()
{
    if (rb(30))
        DIRECT(F_SHADOW_LIST_CLEAR, rs_scene_effects_shadow_list_clear(), cpp_shadow_list_clear());
    if (rb(50))
        shadow_list_clear();
    for (int k = 0; k < 4; k++) {
        vector3 pos = rv(3);
        pos.y += 2.0f;
        matrix m = rmat();
        shadow_frame fr;
        memset((void *)&fr, ri(0, 255), sizeof fr);
        shadow_frame *pf = rb(20) ? &fr : NULL;
        float fov = rf(0.05f, 1.1f), n = rf(0.2f, 1.5f), f = n + rf(1, 8);
        int bm = ri(0, 99);
        bool full = rb(30);
        DIRECT(F_SHADOW_RECORD_ADD, rs_scene_effects_shadow_record_add(&pos, &m, fov, n, f, bm, pf, full),
               cpp_shadow_record_add(&pos, &m, fov, n, f, bm, pf, full));
        shadow_record_add(&pos, &m, fov, n, f, bm, pf, rb(30));
    }
    Character *c = characters[ri(0, NUM_CHARS - 1)];
    vector3 p1;
    matrix m1;
    DIRECT(F_SHADOW_ANCHOR, rs_scene_effects_shadow_get_character_anchor(c, &p1, &m1); RES(&p1, sizeof p1); RES(&m1, sizeof m1),
           cpp_shadow_get_character_anchor(c, &p1, &m1); RES(&p1, sizeof p1); RES(&m1, sizeof m1));
    shadow_get_character_anchor(c, &p1, &m1);
    num_blob_shadows = num_blob_shadows > 12 ? 8 : num_blob_shadows;
    for (int i = 0; i < num_blob_shadows; i++)
        blob_shadows[i].proj.lobj_count = 0;
    c = characters[ri(0, NUM_CHARS - 1)];
    DIRECT(F_SHADOW_DRAW_CHARACTER, rs_scene_effects_shadow_draw_character(c), cpp_shadow_draw_character(c, 20.0f, &vector3_zero));
    shadow_draw_character(c, 20.0f, &vector3_zero);
    shadows_enabled = !rb(8);
    levelrender_entry **l = list_of(ri(0, 1));
    int n = ri(0, 12);
    DIRECT(F_SHADOWS_DRAW_CHARACTERS, rs_scene_effects_shadows_draw_characters(n, l), cpp_shadows_draw_characters(NULL, NULL, n, l));
    shadows_draw_characters(NULL, NULL, n, l);
    if (rb(15)) {
        table_open_result = rb(15);
        table_records = ri(0, 200);
        DIRECT(F_SHADOWS_PARSE, { TextFile tf; rs_scene_effects_shadows_parse_table(&tf); }, cpp_shadows_parse_table());
        shadows_parse_table();
    }
}

static gr_vertex *cpp_buf;
static void project_result(gr_vertex *v, int n)
{
    RESI(v != NULL);
    RESI(n);
    for (int i = 0; v && i < n; i++) {
        RES(&v[i].x, 12);
        RES(&v[i].u, 8);
        RES(&v[i].a, 1);
    }
}

static void projector_cases()
{
    plane pl;
    pl.normal = rv(1);
    pl.d = rf(-3, 3);
    vector3 at = rv(3);
    float r = rf(0.5f, 5);
    blob_shadow *s = &blob_shadows[ri(0, 15)];
    projector_record *p = rb(50) ? (projector_record *)&s->proj : &decal_records[ri(0, 31)].proj;
    int o = ri(0, NUM_OBJ - 1);
    lobj *l = &objects[o];
    DIRECT(F_PROJ_CLEAR, rs_scene_effects_projector_clear_planes(p), static_cast<projector_record_se_cpp *>(p)->cpp_clear_planes());
    DIRECT(F_PROJ_SET, rs_scene_effects_projector_set(p, &at, r, &pl), static_cast<projector_record_se_cpp *>(p)->cpp_set(&at, r, pl));
    p->clear_planes();
    p->set(&at, r, pl);
    for (int k = ri(0, 7); k > 0; k--) {
        pl.normal = rv(1);
        DIRECT(F_PROJ_ADD_PLANE, rs_scene_effects_projector_add_plane(p, &pl), static_cast<projector_record_se_cpp *>(p)->cpp_add_plane(pl));
        p->add_plane(pl);
    }
    DIRECT(F_PROJ_TO_LOBJ, rs_scene_effects_projector_to_lobj_space(p, l), static_cast<projector_record_se_cpp *>(p)->cpp_to_lobj_space(l));
    p->to_lobj_space(l);
    for (int k = 0; k < 6; k++) {
        blob_shadow *q = &blob_shadows[ri(0, 15)];
        projector_record *pp = rb(50) ? (projector_record *)&q->proj : &decal_records[ri(0, 31)].proj;
        lobj *t = &objects[ri(0, NUM_OBJ - 1)];
        DIRECT(F_PROJ_TEST_BOUNDS, rs_scene_effects_projector_test_bounds(pp, t), static_cast<projector_record_se_cpp *>(pp)->cpp_test_bounds(t));
        pp->test_bounds(t);
    }
}

static int front_set;       // how often a shadow record met an eighth object (the wrap of the 3-bit count)
static void level_cases()
{
    DIRECT(F_MARKS_INIT, rs_scene_effects_lobj_face_marks_init(), cpp_lobj_face_marks_init());
    lobj_face_marks_init();
    DIRECT(F_MARKS_CLEAR, rs_scene_effects_lobj_face_marks_clear(), cpp_lobj_face_marks_clear());
    lobj_face_marks_clear();
    for (int o = 0; o < NUM_OBJ; o++) {
        lobj *l = &objects[o];
        projector_record *recs[64];
        int n = ri(0, 2);
        if (lobj_face_mark_offsets[o] < 0)
            continue;          // the game projects onto the flagged objects only
        for (projector_record *&r : recs)
            r = NULL;
        int k = n;
        DIRECT(F_SHADOW_COLLECT, k = n; RESI(rs_scene_effects_shadow_collect_for_lobj(l, (shadow_record **)recs, &k)); RESI(k); RES(recs, sizeof recs),
               k = n; RESI(cpp_shadow_collect_for_lobj(l, (shadow_record **)recs, &k)); RESI(k); RES(recs, sizeof recs));
        DIRECT(F_DECALS_COLLECT, k = n; RESI(rs_scene_effects_decals_collect_for_lobj(l, recs, &k)); RESI(k); RES(recs, sizeof recs),
               k = n; RESI(cpp_decals_collect_for_lobj(l, recs, &k)); RESI(k); RES(recs, sizeof recs));
        k = 0;
        if (rb(80))
            shadow_collect_for_lobj(l, (shadow_record **)recs, &k);
        decals_collect_for_lobj(l, recs, &k);
        if (k && l->mesh->block._unk04) {
            projector_record *r = recs[ri(0, k - 1)];
            r->to_lobj_space(l);
            geom_bsp_node *root = rb(97) ? (geom_bsp_node *)l->mesh->block._unk04 : NULL;
            // some faces already marked, as by an earlier record (a mark is set, never toggled); put back below
            ubyte *marks = &lobj_face_marks[lobj_face_mark_offsets[o]], kept[(MAX_FACES + 7) / 8];
            memcpy(kept, marks, sizeof kept);
            for (int i = 0; i < (l->mesh->num_faces + 7) / 8; i++)
                marks[i] = (ubyte)(rb(50) ? rnd() : 0);
            DIRECT(F_PROJ_COLLECT, rs_scene_effects_projector_collect_lobj_faces(&l->mesh->block, root, o, r),
                   cpp_projector_collect_lobj_faces(&l->mesh->block, root, o, r));
            projector_collect_lobj_faces(&l->mesh->block, root, o, r);
            memcpy(marks, kept, sizeof kept);
        }
        DIRECT(F_LOBJ_PROJECT, rs_scene_effects_lobj_project_records(o, recs, k), cpp_lobj_project_records(o, recs, k));
        for (int i = 0; i < k; i++)
            if (recs[i]->shadow && recs[i]->lobj_count == 7)
                front_set++;
        lobj_project_records(o, recs, k);
        DIRECT(F_DECALS_DRAW, rs_scene_effects_decals_draw_for_lobj(o, l->mesh->vertices), cpp_decals_draw_for_lobj(o, l->mesh->vertices));
        if (rb(20))
            decals_draw_for_lobj(o, l->mesh->vertices);
    }
    // the shadow records over the objects they met
    for (int i = 0; i < num_blob_shadows; i++) {
        blob_shadow *s = &blob_shadows[i];
        for (int tries = 0; tries < 3; tries++) {
            int o = ri(0, NUM_OBJ - 1);
            lobj *l = tries == 0 && s->proj.lobj_count ? s->proj.lobj_list[0] : &objects[o];
            if (rb(8))
                l->flags ^= 0;
            DIRECT(F_SHADOW_TRANSFORM, rs_scene_effects_shadow_transform_to_lobj(s, l), cpp_shadow_transform_to_lobj(s, l));
            shadow_transform_to_lobj(s, l);
            for (int k = 0; k < 4; k++) {
                s3d_face *f = &l->mesh->faces[ri(0, l->mesh->num_faces - 1)];
                vector3 pts[3] = { l->mesh->vertices[f->v[0]], l->mesh->vertices[f->v[1]], l->mesh->vertices[f->v[2]] };
                int n;
                if (cpp_buf)
                    memcpy((void *)rs_scene_effects_shadow_verts, (void *)cpp_buf, sizeof(gr_vertex) * 32);
                DIRECT(F_SHADOW_PROJECT_FACE, { gr_vertex *v = rs_scene_effects_shadow_project_face(l, f, s, pts, &n); project_result(v, n); },
                       { gr_vertex *v = cpp_shadow_project_face(l, f, s, pts, &n); project_result(v, n); if (v) cpp_buf = v; });
                shadow_project_face(l, f, s, pts, &n);
                DIRECT(F_SHADOW_RENDER_ON_FACE, rs_scene_effects_shadow_render_on_face(s, l, f), cpp_shadow_render_on_face(s, l, f));
            }
        }
        if (rb(5))
            s->active = 0;
    }
    DIRECT(F_SHADOWS_RENDER, rs_scene_effects_shadows_render(), cpp_shadows_render());
    if (rb(20))
        shadows_render();
}

static void decal_cases()
{
    if (rb(10)) {
        DIRECT(F_DECALS_RESET, rs_scene_effects_decals_reset(), cpp_decals_reset());
        decals_reset();
    }
    for (int k = ri(1, 8); k > 0; k--) {
        vector3 at = rv(3), u = rv(2), v = rv(2);
        int ms = rb(30) ? 0 : ri(1, 4000), bm = ri(0, 99), colour = ri(0, 0xffffff);
        bool lit = rb(50);
        float depth = rf(0.1f, 1.5f);
        DIRECT(F_DECAL_PLACE, RESI(rs_scene_effects_decal_place(bm, &at, &u, &v, ms, lit, colour, depth)),
               RESI(cpp_decal_place(bm, &at, &u, &v, ms, lit, colour, depth)));
        int i = decal_place(bm, &at, &u, &v, ms, lit, colour, depth);
        now_ms += ri(0, 120);
        decal_record *d = &decal_records[i];
        u = rv(2);
        v = rv(2);
        DIRECT(F_DECAL_BUILD, rs_scene_effects_decal_build_clip_planes(d, &at, &u, &v), cpp_decal_build_clip_planes(d, &at, &u, &v));
        decal_build_clip_planes(d, &at, &u, &v);
        plane pl;
        pl.normal = rv(1);
        pl.d = depth;
        decal_record_se_cpp *dc = static_cast<decal_record_se_cpp *>(d);
        DIRECT(F_DECAL_SET_FRAME, rs_scene_effects_decal_set_frame(d, &pl), dc->cpp_set_frame(pl));
        DIRECT(F_DECAL_SET_U, rs_scene_effects_decal_set_u_axis(d, depth), dc->cpp_set_u_axis(depth));
        DIRECT(F_DECAL_SET_V, rs_scene_effects_decal_set_v_axis(d, depth), dc->cpp_set_v_axis(depth));
        unsigned char keep[sizeof(decal_record)];
        memcpy(keep, (void *)d, sizeof keep);
        d->set_frame(pl);
        d->set_u_axis(depth);
        d->set_v_axis(depth);
        memcpy((void *)d, keep, sizeof keep);
    }
    int bm = ri(0, 99);
    DIRECT(F_MOVE_TARGET_SET, rs_scene_effects_move_target_set_bitmap(bm), cpp_move_target_set_bitmap(bm));
    move_target_set_bitmap(bm);
    DIRECT(F_MOVE_TARGET_DRAW, rs_scene_effects_move_target_draw_decal(), cpp_move_target_draw_decal());
    move_target_draw_decal();
    vector3 at = rv(3);
    float yaw = rf(-400, 400), w = rf(0.5f, 3), h = rf(0.5f, 3);
    DIRECT(F_PLACE_GROUND_DECAL, rs_scene_effects_place_ground_decal(bm, &at, yaw, w, h), cpp_place_ground_decal(bm, &at, yaw, w, h));
    place_ground_decal(bm, &at, yaw, w, h);
}
static void decal_end_cases()
{
    if (decal_active && rb(50)) {
        decal_record *d = decal_active;
        for (int k = ri(0, 5); k > 0; k--)
            d = d->next;
        decal_node *n = &decal_nodes[d - decal_records];
        DIRECT(F_DECAL_RECYCLE, rs_scene_effects_decal_recycle(d, n), cpp_decal_recycle(d, n));
        decal_recycle(d, n);
    }
    DIRECT(F_DECALS_RECYCLE_UNUSED, rs_scene_effects_decals_recycle_unused(), cpp_decals_recycle_unused());
    decals_recycle_unused();
}

static void misc_cases()
{
    int active = rb(50);
    DIRECT(F_FRAME_SLEEP, rs_scene_effects_frame_sleep_when_inactive(active), cpp_frame_sleep_when_inactive(active, 1));
    DIRECT(F_PF_DEBUG_STEP, rs_scene_effects_pf_debug_search_step(), cpp_pf_debug_search_step(1, 2, 3, 4, NULL, NULL, 0, 5));
    pf_debug_search_step(1, 2, 3, 4, NULL, NULL, 0, 5);
    DIRECT(F_OBSTACLES_DEBUG, rs_scene_effects_obstacles_debug_render(), cpp_obstacles_debug_render());
    calling_a_command_function = rb(60);
    doing_help_for_comand = rb(40);
    checking_status_for_command = rb(40);
    static const unsigned kinds[4] = { ARG_TRUE, ARG_FALSE, ARG_NONE, 0 };
    next_arg_type = kinds[ri(0, 3)];
    next_arg_float = rf(-3, 3);
    DIRECT(F_CMD_OBSTACLE, rs_scene_effects_cmd_obstacle_height_offset(), cpp_cmd_obstacle_height_offset());
    DIRECT(F_CMD_SNOW, rs_scene_effects_cmd_snow(), cpp_cmd_snow());
    DIRECT(F_CMD_SNOW_RENDER, rs_scene_effects_cmd_snow_render(), cpp_cmd_snow_render());
    Snow_enabled = !rb(8);
    Snow_render = !rb(8);
    for (int k = 0; k < 20; k++) {
        vector2 a(rf(-2, 2), rf(-2, 2)), b = a;
        static const float eps[4] = { 0.0f, 0.0009f, 0.001f, 0.0011f };
        b.x += eps[ri(0, 3)] * (rb(50) ? 1 : -1);
        b.y += eps[ri(0, 3)] * (rb(50) ? 1 : -1);
        DIRECT(F_V2_NEARLY_EQUAL, RESI(rs_scene_effects_v2_nearly_equal(&a, &b)),
               RESI(vector2_se_cpp::cpp_nearly_equal(static_cast<vector2_se_cpp *>(&a), static_cast<vector2_se_cpp *>(&b))));
        vector2::nearly_equal(&a, &b);
        vector3 r;
        DIRECT(F_V2_TO_VECTOR3, rs_scene_effects_v2_to_vector3(&a, &r); RES(&r, 12),
               r = static_cast<vector2_se_cpp *>(&a)->cpp_to_vector3(); RES(&r, 12));
        a.to_vector3();
    }
    for (int k = 0; k < 4; k++) {
        lobj_ray ray;
        memset((void *)&ray, 0, sizeof ray);
        ray.min_radius = rf(0, 5);
        lobj_hit hit;
        fog_far = rf(5, 40);
        raycast_every = ri(1, 40);
        int index = ri(0, 10), stage = ri(0, 2);
        bool attach_only = rb(40), with_index = rb(70), with_stage = rb(70);
        int i;
        char st[4];
#define RAY(FN)                                                                                                        \
    memset((void *)&hit, 0x33, sizeof hit);                                                                            \
    i = index;                                                                                                         \
    st[0] = (char)stage;                                                                                               \
    RESI(FN(&ray, &hit, with_index ? &i : NULL, with_stage ? (bool *)st : NULL, attach_only));                         \
    RESI(i);                                                                                                           \
    RESI(st[0]);                                                                                                       \
    RES(&hit, sizeof hit)
        DIRECT(F_RAYCAST_LISTS, RAY(rs_scene_effects_lobj_raycast_draw_lists), RAY(cpp_lobj_raycast_draw_lists));
        i = index;
        st[0] = (char)stage;
        lobj_raycast_draw_lists(&ray, &hit, with_index ? &i : NULL, with_stage ? (bool *)st : NULL, attach_only);
    }
    // the geometry blocks
    heap_n = 0;
    File *file = (File *)raw_savegame_state;   // only passed on to the stand-ins
    s3d_geom_block *b = (s3d_geom_block *)heap;
    heap_n = 64;
    memset(heap, 0x77, 64);
    s3d_geom_block_se_cpp *bc = static_cast<s3d_geom_block_se_cpp *>(b);
    DIRECT(F_GEOM_CLEAR, rs_scene_effects_geom_block_clear(b), bc->cpp_clear());
    b->clear();
    if (rb(10))
        b->_unk04 = heap;
    feed = ri(0, 100000);
    DIRECT(F_GEOM_READ, rs_scene_effects_geom_block_read(b, file), bc->read(file));
}

static void glow_cases()
{
    if (rb(10) || lamp_glow_count > 290)
        DIRECT(F_GLOW_LOAD, rs_scene_effects_lamp_glow_load(), cpp_lamp_glow_load());
    if (rb(10) || lamp_glow_count > 290) {
        lamp_glow_count = ri(0, 300);
        DIRECT(F_GLOW_FORGET, rs_scene_effects_lamp_glow_forget(), cpp_lamp_glow_forget());
        lamp_glow_count = ri(1, 300);
        lamp_glow_forget();
    }
    vector3 at = rv(20);
    float r = rf(0, 3);
    DIRECT(F_GLOW_ADD, RESI(rs_scene_effects_lamp_glow_add(&at, r)), RESI(cpp_lamp_glow_add(&at, r)));
    lamp_glow_add(&at, r);
    for (int k = 0; k < 6; k++) {
        int i = ri(0, 299);
        float ft = rf(0, 0.2f);
        lamp_glows[i].alpha = rb(15) ? 0.0f : rb(15) ? 1.0f : rf(0, 1);
        DIRECT(F_GLOW_SET, rs_scene_effects_lamp_glow_set(i, &at, r), cpp_lamp_glow_set(i, &at, r));
        lamp_glow_set(i, &at, r);
        DIRECT(F_GLOW_DRAW, rs_scene_effects_lamp_glow_draw(i), cpp_lamp_glow_draw(i));
        DIRECT(F_GLOW_FADE_OUT, rs_scene_effects_lamp_glow_fade_out(i, ft), cpp_lamp_glow_fade_out(i, ft));
        DIRECT(F_GLOW_FADE_IN, rs_scene_effects_lamp_glow_fade_in(i, ft), cpp_lamp_glow_fade_in(i, ft));
        if (rb(50))
            lamp_glow_fade_out(i, ft);
        else
            lamp_glow_fade_in(i, ft);
    }
}

static vector3 snow_eye;
static void snow_cases(int round)
{
    cull_bits = ri(0, 1 << 20);
    if (round % 12 == 0) {
        DIRECT(F_SNOW_START, rs_scene_effects_snow_start(), cpp_snow_start());
        snow_start();
        snow_eye = rv(200);
    }
    for (int step = 0; step < 3; step++) {
        // mostly one cell a step along x, z or both, now and then a jump
        if (rb(10))
            snow_eye = rv(200);
        snow_eye.x += (float)ri(-1, 1) * rf(0, 5.5f);
        snow_eye.z += (float)ri(-1, 1) * rf(0, 5.5f);
        game_camera.view_pos = snow_eye;
        vector3 dir = rv(1);
        dir.normalize();
        if (rb(6))
            dir = vector3(0.0f, rb(50) ? 1.0f : -1.0f, 0.0f);
        game_camera.view_orient.fvec = dir;
        fog_far = rf(20, 120);
        view_fov_v = rf(20, 70);
        float ft = rf(0.001f, 0.5f);
        if (rb(30))
            cull_bits = ri(0, 1 << 20);
        DIRECT(F_SNOW_UPDATE, rs_scene_effects_snow_update(ft), cpp_snow_update(ft));
        snow_update(ft);
    }
    DIRECT(F_SNOW_RENDER, rs_scene_effects_snow_render(), cpp_snow_render());
    snow_cell *c = snow_cells[ri(0, 14)][ri(0, 14)];
    snow_cell_se_cpp *cc = static_cast<snow_cell_se_cpp *>(c);
    cull_bits = ri(0, 1 << 20);
    DIRECT(F_SNOW_CELL_UPDATE, RESI(rs_scene_effects_snow_cell_update(c)), RESI(cc->cpp_update()));
    c->update();
    DIRECT(F_SNOW_FILL, rs_scene_effects_snow_cell_fill(c), cc->cpp_fill());
    c->fill();
    int n = ri(1, 40);
    DIRECT(F_SNOW_FILL_COUNT, rs_scene_effects_snow_cell_fill_count(c, n), cc->cpp_fill_count(n));
    c->fill_count(n);
    bool full = rb(10);
    ubyte used[13];
    memcpy(used, snow_cell_used, 13);
    if (full)
        memset(snow_cell_used, 0xff, 13);
    DIRECT(F_SNOW_ALLOC, RESI(rs_scene_effects_snow_cell_alloc()), RESI(cpp_snow_cell_alloc()));
    snow_cell_alloc();
    snow_flake *block = rb(5) ? NULL : snow_cell_pool[ri(0, 99)];
    DIRECT(F_SNOW_FREE, rs_scene_effects_snow_cell_free(block), cpp_snow_cell_free(block));
    snow_cell_free(block);
    memcpy(snow_cell_used, used, 13);
    // a spare cell, so the grid stays consistent with the pool
    alignas(16) static unsigned char spare[sizeof(snow_cell)];
    memcpy(spare, (void *)c, sizeof spare);
    memcpy(heap, spare, sizeof spare);
    snow_cell *sc = (snow_cell *)heap;
    sc->flakes = snow_cell_pool[0];
    DIRECT(F_SNOW_RESET, rs_scene_effects_snow_cell_reset(sc), static_cast<snow_cell_se_cpp *>(sc)->cpp_reset());
    sc->reset();
    bool was = snow_active;
    DIRECT(F_SNOW_STOP, rs_scene_effects_snow_stop(), cpp_snow_stop());
    if (rb(10)) {
        snow_stop();
        snow_active = was;
    }
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 300;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 88172645463325252ull ^ ((uint64_t)seed * 0x9E3779B97F4A7C15ull);
    shadow_sizes = seed % 2 == 0 ? 0 : 1;      // odd seeds: with [Fixes] ShadowSizes
    srand(seed);
    world_bytes = globals_size();
    w0.g = (unsigned char *)malloc(world_bytes);
    w1.g = (unsigned char *)malloc(world_bytes);
    w0.log = (unsigned char *)malloc(sizeof dlog);
    w1.log = (unsigned char *)malloc(sizeof dlog);
    objects = (lobj *)calloc(NUM_OBJ, sizeof(lobj));
    geoms = (s3d_geometry *)calloc(NUM_OBJ, sizeof(s3d_geometry));
    door_records = (door_info *)calloc(NUM_OBJ, sizeof(door_info));
    for (int i = 0; i < NUM_CHARS; i++) {
        characters[i] = (Character *)calloc(1, sizeof(Character));
        character_instance *ci = (character_instance *)calloc(1, sizeof(character_instance));
        ca_character *cc = (ca_character *)calloc(1, sizeof(ca_character));
        ca_mesh *mesh = (ca_mesh *)calloc(1, sizeof(ca_mesh));
        mesh->skin = (ca_skin *)calloc(1, sizeof(ca_skin));
        cc->mesh = mesh;
        ci->character = cc;
        characters[i]->instance = ci;
    }
    now_ms = 100000;
    decals_reset();
    for (int round = 0; round < rounds; round++) {
        now_ms += ri(0, 400);
        build_level();
        build_characters();
        build_nav();
        decal_cases();
        shadow_cases();
        level_cases();
        decal_end_cases();
        projector_cases();
        misc_cases();
        glow_cases();
        snow_cases(round);
    }
    unsigned long long td = 0, tc = 0;
    int never = 0;
    for (int f = 0; f < F_COUNT; f++) {
        unsigned long long rs, cpp, ck, df;
        rust_scene_effects_function_counts(f, &rs, &cpp, &ck, &df);
        printf("%-34s %8llu cases %6llu differences", rust_scene_effects_function_name(f), cases[f], diffs[f]);
        if (rust_scene_effects_function_checked(f))
            printf(" | check mode %8llu compared %6llu differences", ck, df);
        printf("\n");
        tc += cases[f] + ck;
        td += diffs[f] + df;
        if (!cases[f] || (rust_scene_effects_function_checked(f) && !ck)) {
            never++;
            printf("  NEVER RAN: %s\n", rust_scene_effects_function_name(f));
        }
    }
    printf("total: %llu differences in %llu comparisons (seed %u, ShadowSizes %d; records with a full object list: %d)\n", td, tc,
           seed, shadow_sizes, front_set);
    return td || never ? 1 : 0;
}
