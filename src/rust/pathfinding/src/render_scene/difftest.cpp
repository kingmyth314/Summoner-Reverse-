// The differential test of the Rust port's render_scene module (2026-12-18, round 10: src/rust/notes/render_scene.md;
// tools/rust-render_scene-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 77 functions of game/unnamed_render_scene_0x481680.cpp run on random fake worlds: eight level objects (meshes,
// doors, lamps, flags, fades, glow records) in five visibility sets, seven characters (infos, instances, equipment,
// attachments, timers and texts), item objects, containers, five effects over three bases (nodes, emitters, particle
// records, $vis tags), attached lights, speech lines, the label slots, filled draw lists, the per-layer tables, the detail
// levels and the options. Each case calls one function on the C++ reference body (cpp_<name>, the unit compiled with
// RUST_RENDER_SCENE) and, from the same start, on the Rust export (rs_render_scene_<name>). Compared: the return value,
// every byte of the fake world and of the unit's and the touched foreign data, and the ordered log of every call into
// other C++ with its arguments (the mocks below; they answer from a hash of the case and their arguments, so a wrong
// argument also changes what follows). With RS_CHECK_GLUE the Rust side is the check build's public name instead: the
// glue's snapshots must put everything back (no "differs" line, the same end state as the C++ alone). Exit code 0 when
// nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <new>
#include <initializer_list>
#include "engine/rust/render_scene_rust.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "engine/rendering/unnamed_decals_0x4bbe80.h"
#include "engine/rendering/unnamed_projectors_0x4c0250.h"
#include "engine/rendering/unnamed_lamp_glow_0x4c0a40.h"
#include "engine/rendering/unnamed_shadows_0x4a37d0.h"
#include "levelscripts/level_scripts.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "experimental/experimental.h"

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static bool one_in(int n) { return rnd_in(n) == 0; }
static float rnd_float(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log and the mocks' answers ----
static char call_log[1 << 18];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static uint64_t case_seed;
static unsigned pure(unsigned salt, long long a = 0, long long b = 0)
{
    uint64_t h = case_seed ^ ((uint64_t)salt << 40) ^ ((uint64_t)a * 0x9e3779b97f4a7c15ull) ^ ((uint64_t)b * 0xc2b2ae3d27d4eb4full);
    h ^= h >> 31;
    h *= 0xbf58476d1ce4e5b9ull;
    h ^= h >> 29;
    h *= 0x94d049bb133111ebull;
    h ^= h >> 32;
    return (unsigned)h;
}
static unsigned vhash(const vector3 *v) { return fbits(v->x) * 31 + fbits(v->y) * 131 + fbits(v->z); }
static float pure_f(unsigned salt, long long a, float lo, float hi) { return lo + (hi - lo) * (float)(pure(salt, a) & 0xffffff) / 16777216.0f; }

// ---- the fake world ----
enum { NL = 8, NSET = 5, NCH = 7, NIT = 3, NCT = 3, NFX = 5, NVI = 4, NB = 3, NREC = 3, NAL = 8, NTYPE = 5, NLIST = 24 };
template <class T> struct alignas(alignof(T)) raw { unsigned char b[sizeof(T)]; T *get() { return (T *)b; } };
struct alignas(16) world {
    raw<lobj> lo[NL];
    raw<s3d_geometry> geo[NL];
    vector3 verts[NL];
    raw<lobj_render_state> st[NL];
    lobj_glow_ref glow[NL];
    raw<door_info> door[NL];
    raw<s3d_vis_set> sets[NSET + 2];
    int indices[NSET + 2][NL];
    s3d_vis_set *set_ptrs[NSET];
    char set_names[NSET + 2][24];
    raw<Character> ch[NCH];
    raw<char_info> info[NCH];
    raw<character_instance> inst[NCH];
    raw<Player> pl[NCH];
    raw<item_info> equip[NCH][3];
    raw<item_obj> item[NIT];
    raw<item_info> item_rec[NIT];
    raw<container> cont[NCT];
    raw<obj> plain;
    raw<vim> mesh[NTYPE];
    raw<effect_object> fx[NFX];
    raw<vfx_instance> vi[NVI];
    raw<vfx_base> base[NB];
    raw<vfx_node_desc> nd[NB][NREC];
    raw<vfx_emitter_desc> ed[NB][NREC];
    raw<vfx_desc21c> pd[NB][NREC];
    raw<vfx_base_tag> tag[NB][2];
    unsigned refs[NB][2][4][2];
    raw<fx_rec98> n98[NVI][NREC];
    raw<vfx_inst21c> n21[NVI][NREC];
    raw<fx_recb0> nb0[NVI][NREC];
    raw<fx_char_link> link[3];
    raw<attached_light> light[NAL];
    raw<conversation_speaker> speaker;
    unsigned char cutscene[64];
    levelrender_entry *list[NLIST];
    raw<levelrender_attach_entry> ent[NLIST];
    char strings[12][40];
    unsigned char newbuf[2][4096];
    raw<TextFile> tf;
    vector3 v;
    matrix m;
    int side, row;
    unsigned rank_count;
    float rank_weights[16];
    attached_light *rank_lights[16];
};
static world W;
static int new_n, tf_calls, tf_layer_next;
static long long id(const void *p)
{
    if (!p)
        return -1;
    const char *c = (const char *)p;
    if (c >= (const char *)&W && c < (const char *)(&W + 1))
        return c - (const char *)&W;
    if (c >= (const char *)levelrender_entry_pool && c <= (const char *)levelrender_entry_pool + LEVELRENDER_POOL_SIZE)
        return 0x1000000 + (c - (const char *)levelrender_entry_pool);
    if (c >= (const char *)item_types && c < (const char *)item_types + 65536)
        return 0x2000000 + (c - (const char *)item_types);
    if (p == &level_vis_base)
        return 0x3000000;
    if (c >= (const char *)character_speech && c < (const char *)character_speech + 65536)
        return 0x4000000 + (c - (const char *)character_speech);
    if (p == levelrender_wave_vertices)
        return 0x5000000;
    if (p == levelrender_attach_list)
        return 0x6000000;
    if (p == levelrender_sort_list)
        return 0x6000001;
    if (p == levelrender_opaque_list)
        return 0x6000002;
    if (p == &levelrender_eye_pos)
        return 0x6000003;
    if (p == &levelrender_eye_orient)
        return 0x6000004;
    if (p == &level_mempool)
        return 0x6000005;
    return 0x7ffffff;                  // a local of the caller
}
static void logv(const vector3 *v) { logf("(%08x,%08x,%08x) ", fbits(v->x), fbits(v->y), fbits(v->z)); }
static void logm(const matrix *m)
{
    const float *f = (const float *)m;
    for (int i = 0; i < 9; i++)
        logf("%08x%s", fbits(f[i]), i < 8 ? "," : " ");
}

// ---- the mocks: every game function the unit and the glue's shims call ----
void process_command(int t)
{
    logf("process_command(%d) ", t);
    command_argument_float = pure_f(1, t, -20, 80);
    static const unsigned types[] = { ARG_TRUE, ARG_FALSE, ARG_NONE, ARG_FLOAT, 0 };
    arg_type = types[pure(2, t) % 5];
}
void print_to_console(const char *s, int a) { logf("print(%s,%d) ", s, a); }
char *cutscene_script_table() { return W.strings[pure(3) % 2]; }
bool game_is_paused() { return pure(4) % 4 == 0; }
bool conversation_controller::is_idle() { return pure(5) % 8 != 0; }
bool conversation::has_speaker(const char *n) { return pure(6, n[0] * 7 + n[1]) % 3 != 0; }
conversation_speaker *conversation::find_speaker(const char *n) { logf("find_speaker(%s) ", n); return W.speaker.get(); }
void camera::set_mode(int m) { logf("set_mode(%d) ", m); }
Character *living_from_handle(int h) { return h >= 1 && h <= NCH ? W.ch[h - 1].get() : NULL; }
Player *player_from_handle(int h) { return W.pl[h >= 1 && h <= NCH ? h - 1 : 0].get(); }
bool Character::is_in_view(float s) { return pure(7, id(this), fbits(s)) % 4 == 0; }
bool obj::is_dead_type() { return type == 6 || type == 8 || type == 10; }
ubyte Character::get_move_fade_alpha() { return (ubyte)pure(8, id(this)); }
float Character::shown_height() { return pure_f(9, id(this), 0.5f, 4.0f); }
float Character::size_height() { return 0.0f; }
int Character::get_team() { return pure(10, id(this)) % 3; }
int Character::get_max_stat(int s) { return (int)(pure(11, id(this), s) % 500); }
void Character::get_display_name(char *out) { strcpy(out, pure(12, id(this)) % 3 ? name : ""); }
char *Character::get_name() { return name; }
const char *Character::hero_model_prefix() { return (const char *)(size_t)(pure(13, id(this)) % 8); }
bool character_wearing_servant_disguise(Character *c) { return pure(14, id(c)) % 2; }
bool item_obj::is_in_view() { return pure(15, id(this)) % 4 == 0; }
bool container::is_in_view() { return pure(16, id(this)) % 4 == 0; }
void character_instance::get_bounding_sphere(vector3 *c, float *r) { *c = vector3(1, 2, 3); *r = pure_f(17, id(this), 0.5f, 3.0f); }
static void mock_bone(long long who, int bone, vector3 *p, matrix *o)
{
    for (int i = 0; i < 9; i++)
        ((float *)o)[i] = pure_f(18, who * 64 + bone, -1, 1) + i;
    p->x = pure_f(19, who * 64 + bone, -5, 5);
    p->y = pure_f(20, who * 64 + bone, -5, 5);
    p->z = pure_f(21, who * 64 + bone, -5, 5);
}
void character_instance::get_bone_world_transform(int bone, matrix *o, vector3 *p, matrix *oo, vector3 *op)
{
    logf("bone_world(%lld,%d,%lld,%lld) ", id(this), bone, id(o), id(p));
    mock_bone(id(this), bone, op, oo);
}
void character_instance::get_bone_transform(vector3 *p, matrix *o, int bone)
{
    logf("bone(%lld,%d) ", id(this), bone);
    mock_bone(id(this), bone, p, o);
}
int ca_character::find_mesh_tag(const char *n) { logf("mesh_tag(%lld,%s) ", id(this), n); return (int)(pure(22, id(this), n[0]) % 6) - 2; }
static void log_light(const gr_light_desc *l)
{
    logf("light[%d,%d,%d,%lld,%08x,%lld] ", l->_unk00, l->_unk04, l->_unk08, id(l->appearance), fbits(l->f14), (long long)(size_t)l->model_prefix);
}
void character_instance::render(vector3 *p, matrix *o, gr_light_desc *l)
{
    logf("render(%lld,%lld,%lld) ", id(this), id(p), id(o));
    log_light(l);
}
void *charinfo_get_multi_appearance(char_info *i) { logf("multi(%lld) ", id(i)); return W.strings[2]; }
gr_light_desc::gr_light_desc() { reset(); }
void gr_light_desc::reset()
{
    _unk04 = -1;
    _unk00 = 0;
    _unk08 = 0xff;
    appearance = NULL;
    f14 = -1.0f;
    model_prefix = NULL;
}
void ca_render_set_mesh(void *m) { logf("set_mesh(%lld) ", id(m)); }
void ca_render_mesh(vector3 *p, matrix *o, gr_light_desc *l) { logf("ca_render(%lld,%lld) ", id(p), id(o)); log_light(l); }
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { value = 50000 + ms; }
int GameTimer::GetElapsedTime() { return 50000 - value; }
bool GameTimer::elapsed() { return value & 1; }
vfx_base *effect_get_base(int i) { return i >= 0 && i < NB ? W.base[i].get() : NULL; }
void vfx_instance__setup_render_state(ubyte *a, vfx_instance *v) { logf("vfx_setup(%lld,%d) ", id(v), *a); *a = (ubyte)pure(23, id(v)); }
void vfx_render_state_reset() { logf("vfx_reset "); }
void vfx_instance::render_node(vfx_node_ref *r, const vector3 *p, const matrix *o)
{
    logf("render_node(%lld,%d,%d,%lld,%d) ", id(this), r->index, r->kind, id(r->inst), render_alpha);
    logv(p);
    logf("%lld ", id(o));
}
void vif_record_get_bounds(vfx_desc21c *rec, vector3 *c, float *r)
{
    c->x = pure_f(24, id(rec), -5, 5);
    c->y = pure_f(25, id(rec), -5, 5);
    c->z = pure_f(26, id(rec), -5, 5);
    *r = pure_f(27, id(rec), 0, 5);
}
void vif_emitter_update(vfx_inst21c *em, vfx_desc21c *rec, int f, const vector3 *p, const matrix *o, int u)
{
    logf("vif_update(%lld,%lld,%d,%lld,%lld,%d) ", id(em), id(rec), f, id(p), id(o), u);
}
void vif_draw_particles(vfx_inst21c *em, vfx_desc21c *rec) { logf("vif_draw(%lld,%lld) ", id(em), id(rec)); }
door_info *door_from_lobj(lobj *l) { return W.door[l - lobjs].get(); }
void lobj_raycast(int i, lobj_ray *r, lobj_hit *h, bool c)
{
    logf("raycast(%d,%d,%u,%u,%08x,%08x,%d) ", i, r->flags, r->require_flags, r->exclude_flags, fbits(r->_unk18), fbits(r->min_radius), c);
    logv(&r->start);
    logv(&r->dir);
    h->num_hits = pure(28, i, vhash(&r->start)) % 4 == 0;
}
s3d_vis_set *level_vis_record_find(const char *n)
{
    logf("vis_find(%s) ", n);
    for (int i = 0; i < NSET + 2; i++)
        if (!_stricmp(n, W.set_names[i]))
            return W.sets[i].get();
    return NULL;
}
int lamp_glow_add(const vector3 *p, float r) { logf("glow_add(%lld,%08x) ", id(p), fbits(r)); return (int)(pure(29, id(p)) % 100); }
void lamp_glow_set(int g, const vector3 *p, float r) { logf("glow_set(%d,%lld,%08x) ", g, id(p), fbits(r)); }
void lamp_glow_draw(int g) { logf("glow_draw(%d) ", g); }
void lamp_glow_fade_out(int g, float t) { logf("glow_out(%d,%08x) ", g, fbits(t)); }
void lamp_glow_fade_in(int g, float t) { logf("glow_in(%d,%08x) ", g, fbits(t)); }
void lamp_glow_forget() { logf("glow_forget "); }
attached_light *level_light_get(int i) { return pure(30, i) % 4 ? W.light[i % NAL].get() : NULL; }
int light_create_point(const vector3 *p, float n, float f, float i, float r, float g, float b, bool fl)
{
    logf("light_point(%lld,%08x,%08x,%08x,%08x,%08x,%08x,%d) ", id(p), fbits(n), fbits(f), fbits(i), fbits(r), fbits(g), fbits(b), fl);
    return (int)(pure(31, id(p)) % 9) - 1;
}
void light_delete(int h) { logf("light_delete(%d) ", h); }
void level_lights_setup() { logf("lights_setup "); }
void lights_set_detail_flag(bool b) { logf("lights_detail(%d) ", b); }
void lights_set_dynamic_enabled(bool b) { logf("lights_dynamic(%d) ", b); }
void lights_set_max_per_object(int n) { logf("lights_max(%d) ", n); }
void shadows_draw_characters(const vector3 *p, const matrix *o, int n, levelrender_entry **l) { logf("shadow_chars(%lld,%lld,%d,%lld) ", id(p), id(o), n, id(l)); }
void shadows_render() { logf("shadows_render "); }
int shadow_collect_for_lobj(lobj *l, shadow_record **r, int *n) { logf("shadow_collect(%lld,%d) ", id(l), *n); r[(*n)++] = (shadow_record *)W.strings[3]; return 1; }
int decals_collect_for_lobj(lobj *l, projector_record **r, int *n)
{
    logf("decals_collect(%lld,%d) ", id(l), *n);
    int k = (int)(pure(32, id(l)) % 3);
    for (int i = 0; i < k; i++)
        r[(*n)++] = (projector_record *)W.strings[4 + i];
    return k;
}
void lobj_project_records(int i, projector_record **r, unsigned int n)
{
    logf("project(%d,%u:", i, n);
    for (unsigned k = 0; k < n; k++)
        logf("%lld ", id(r[k]));
    logf(") ");
}
void decals_draw_for_lobj(int i, const vector3 *v) { logf("decals_draw(%d,%lld) ", i, id(v)); }
void decals_recycle_unused() { logf("decals_recycle "); }
void decals_reset() { logf("decals_reset "); }
void lobj_face_marks_init() { logf("marks_init "); }
void lobj_face_marks_clear() { logf("marks_clear "); }
void snow_render() { logf("snow "); }
static void log_draw(const char *be, lobj *l, int a, unsigned n, attached_light **p)
{
    logf("draw_%s(%lld,%d,%u:", be, id(l), a, n);
    for (unsigned i = 0; i < n; i++)
        logf("%lld ", id(p[i]));
    logf("; fog %08x %08x) ", fbits(gr_fog_vertex_near), fbits(gr_fog_vertex_far));
}
void levelrender_draw_list_opengl(lobj *l, int a, unsigned n, attached_light **p) { log_draw("gl", l, a, n, p); }
void levelrender_draw_list_glide(lobj *l, int a, unsigned n, attached_light **p) { log_draw("glide", l, a, n, p); }
void levelrender_draw_list_d3d(lobj *l, int a, unsigned n, attached_light **p) { log_draw("d3d", l, a, n, p); }
void levelrender_create_vertex_buffer() { logf("vb_create "); }
void levelrender_free_d3d_vertex_buffer() { logf("vb_free "); }
void set_current_mempool(Mempool *m) { logf("mempool(%lld) ", id(m)); }
void *operator new[](size_t n)
{
    logf("new(%zu) ", n);
    level_mempool.offset += (unsigned)n;
    return W.newbuf[new_n++ & 1];
}
void operator delete[](void *) noexcept {}
void file_strip_ext(char *out, const char *n)
{
    strcpy(out, n);
    if (char *d = strchr(out, '.'))
        *d = 0;
}
// The text file: its answers come from the call count (only trace-only functions read files).
TextFile::TextFile() { logf("tf_ctor "); buffer = cursor = NULL; line = size = 0; }
TextFile::~TextFile() { logf("tf_dtor "); }
int TextFile::Open(const char *n, int p) { logf("tf_open(%s,%d) ", n, p); return pure(33) % 4 == 0; }
void TextFile::Close() { logf("tf_close "); }
bool TextFile::Accept(const char *s)
{
    bool r = pure(34, ++tf_calls) % 8 != 0;
    if (s[0] == '+' || s[1] == 'l' || s[1] == 'h')
        r = pure(34, tf_calls) % 2;
    if (!strcmp(s, "$vis_set"))
        tf_layer_next = r;
    logf("accept(%s)=%d ", s, r);
    return r;
}
bool TextFile::Peek(const char *s) { bool r = pure(35, ++tf_calls) % 4 != 0; logf("peek(%s)=%d ", s, r); return r; }
void TextFile::Expect(const char *s) { logf("expect(%s) ", s); }
int TextFile::ParseString(char *d, int n, char a, char b)
{
    unsigned h = pure(36, ++tf_calls);
    if (tf_layer_next) {
        tf_layer_next = 0;
        if (h % 40 == 0)
            strcpy(d, "$lair3");
        else
            sprintf(d, h % 2 ? "$layer%u" : "$LAYER%u", (h >> 8) % 30 ? 1 + (h >> 13) % 20 : (h >> 13) % 23);
    } else {
        strcpy(d, h % (NSET + 4) < NSET + 2 ? W.set_names[h % (NSET + 4)] : "$visNone");
    }
    logf("string(%d,%c,%c)=%s ", n, a, b, d);
    return (int)strlen(d);
}
float TextFile::ParseFloat() { logf("float "); return pure_f(37, ++tf_calls, 0, 3); }
void bm_get_dimensions(int bm, int *w, int *h) { *w = (int)(pure(38, bm) % 64); *h = (int)(pure(39, bm) % 64); }
void bm_set_reduce_textures(bool b) { logf("bm_reduce(%d) ", b); }
ubyte gr_rotate_vertex(gr_vertex *v, const vector3 *p) { v->x = p->x; v->y = p->y; v->z = p->z; v->flags = 0; logf("rotate"); logv(p); return 0; }
ubyte gr_project_vertex(gr_vertex *v)
{
    unsigned h = pure(40, vhash(v));
    logf("project ");
    if (h % 6 == 0) {
        v->flags |= 2;             // behind the viewer: the screen position stays as it was
        return v->flags;
    }
    v->sx = pure_f(41, h, -50, 700);
    v->sy = pure_f(42, h, -50, 520);
    return v->flags |= 1;
}
bool gr_cull_sphere(const vector3 *p, float r, bool f) { logf("cull(%08x,%d)", fbits(r), f); logv(p); return pure(43, vhash(p), fbits(r)) % 5 == 0; }
bool gr_cull_bounding_box(vector3 *a, vector3 *b) { logf("cull_box(%lld,%lld) ", id(a), id(b)); return pure(44, id(a)) % 5 == 0; }
void gr_get_eye(vector3 *p, matrix *o)
{
    p->x = pure_f(45, 0, -5, 5);
    p->y = pure_f(45, 1, -5, 5);
    p->z = pure_f(45, 2, -5, 5);
    for (int i = 0; i < 9; i++)
        ((float *)o)[i] = pure_f(46, i, -1, 1);
}
void gr_get_view_fov(float *h, float *v) { logf("view_fov "); *h = *v = 1.0f; }
void gr_get_clip(int *x, int *y, int *w, int *h) { logf("get_clip "); *x = (int)(pure(47) % 40); *y = 3; *w = 600; *h = 400; }
void gr::reset_clip() { logf("reset_clip "); }
int gr_screen_width() { return 640 + (int)(pure(48) % 3) * 160; }
int gr_screen_height() { return 480 + (int)(pure(48) % 3) * 120; }
void gr_set_color(int r, int g, int b, int a) { logf("color(%d,%d,%d,%d) ", r, g, b, a); }
void gr_set_tint(bool on, float r, float g, float b) { logf("tint(%d,%08x,%08x,%08x) ", on, fbits(r), fbits(g), fbits(b)); }
void gr_set_fog(bool on, int r, int g, int b, float n, float f) { logf("fog(%d,%d,%d,%d,%08x,%08x) ", on, r, g, b, fbits(n), fbits(f)); }
void gr_set_far_clip(float d) { logf("far_clip(%08x) ", fbits(d)); }
float gr_scale_by_far_clip(float d) { logf("scale_far(%08x) ", fbits(d)); return d * 0.37f; }
static int mode_id(gr::Mode m)
{
    if (!memcmp(&m, &gr_bitmap_wrap_mode, 4)) return 1;
    if (!memcmp(&m, &gr_rect_mode, 4)) return 2;
    if (!memcmp(&m, &gr_string_mode, 4)) return 3;
    if (!memcmp(&m, &gr_mode_line_quad, 4)) return 4;
    return 0;
}
void gr_bitmap(int bm, int x, int y, gr::Mode m) { logf("bitmap(%d,%d,%d,m%d) ", bm, x, y, mode_id(m)); }
void gr_rect(int x, int y, int w, int h, gr::Mode m, float z) { logf("rect(%d,%d,%d,%d,m%d,%08x) ", x, y, w, h, mode_id(m), fbits(z)); }
void gr_string(int x, int y, const char *s, int f, gr::Mode m) { logf("string(%d,%d,%s,%d,m%d) ", x, y, s, f, mode_id(m)); }
void gr_get_string_size(int *w, int *h, const char *s, int l, int f)
{
    logf("string_size(%s,%d,%d) ", s, l, f);
    *w = (int)strlen(s) * 7 + (int)(pure(49, s[0]) % 9);
    *h = 10 + (int)(pure(50, s[0]) % 60);
}
void gr_set_texture(int a, int b) { logf("texture(%d,%d) ", a, b); }
bool gr_line_quad_3d(const vector3 *a, const vector3 *b, float w, gr::Mode m) { logf("line_quad(%lld,%lld,%08x,m%d) ", id(a), id(b), fbits(w), mode_id(m)); return true; }
void gr_start_instance(const vector3 *p, const matrix *o, int l) { logf("start_instance(%lld,%lld,%d) ", id(p), id(o), l); }
void gr_stop_instance() { logf("stop_instance "); }
void gr_zbuffer_clear(bool b) { logf("zclear(%d) ", b); }
void gr_poly_buffer_flush() { logf("poly_flush "); }
void gr_set_antialias(bool b) { logf("antialias(%d) ", b); }
void gr_set_gamma(float g) { logf("gamma(%08x) ", fbits(g)); }
lobj *lobj_from_index(int i) { return &lobjs[i]; }
bool lobj_index_out_of_range(int i) { return i >= num_lobjs; }
void lobj_get_bounding_sphere(int i, vector3 *c, float *r) { *c = lobjs[i].centre; *r = lobjs[i].mesh->_unk30; }
// The vector unit's functions (src/decomp/vsdk/unnamed_vector_0x523f30.cpp, the same expressions).
float distance_squared(const vector3 *a, const vector3 *b) { return (*a - *b).len_sq(); }
void vector3::rotate(const matrix &m)
{
    float vx = x, vy = y, vz = z;
    x = vx * m.rvec.x + vy * m.rvec.y + vz * m.rvec.z;
    y = vx * m.uvec.x + vy * m.uvec.y + vz * m.uvec.z;
    z = vx * m.fvec.x + vy * m.fvec.y + vz * m.fvec.z;
}
void vector3::unrotate(const matrix &m)
{
    float vx = x, vy = y, vz = z;
    x = vx * m.rvec.x + vy * m.uvec.x + vz * m.fvec.x;
    y = vx * m.rvec.y + vy * m.uvec.y + vz * m.fvec.y;
    z = vx * m.rvec.z + vy * m.uvec.z + vz * m.fvec.z;
}
vector3 vector3::unrotated(const matrix &m) const { vector3 r = *this; r.unrotate(m); return r; }
console_command::console_command(const char *, const char *, void (*)()) {}
static unsigned long long glue_differs;
void exp_log(const char *fmt, ...)
{
    if (!strstr(fmt, "differs"))
        return;
    glue_differs++;
    if (glue_differs <= 20) {
        char b[1400];
        va_list ap;
        va_start(ap, fmt);
        vsnprintf(b, sizeof b, fmt, ap);
        va_end(ap);
        printf("%s\n", b);
    }
}

// ---- the public names: the C++ bodies (in the check-glue test the glue defines them) ----
#ifndef RS_CHECK_GLUE
void cmd_lod_dist() { cpp_cmd_lod_dist(); }
void cmd_main_lod_dist() { cpp_cmd_main_lod_dist(); }
void cmd_render_level() { cpp_cmd_render_level(); }
void cmd_render_characters() { cpp_cmd_render_characters(); }
void cmd_render_effects() { cpp_cmd_render_effects(); }
void cmd_set_fog() { cpp_cmd_set_fog(); }
void character_draw_overhead_bitmap(Character *c, int bm) { cpp_character_draw_overhead_bitmap(c, bm); }
void char_fog_set(float near_dist, float far_dist) { cpp_char_fog_set(near_dist, far_dist); }
void char_fog_disable() { cpp_char_fog_disable(); }
float char_fog_get_far() { return cpp_char_fog_get_far(); }
void cmd_Cull_ground() { cpp_cmd_Cull_ground(); }
void cmd_Cull_ground_too() { cpp_cmd_Cull_ground_too(); }
void levelrender_fade_out_start() { cpp_levelrender_fade_out_start(); }
void levelrender_fade_reset() { cpp_levelrender_fade_reset(); }
bool hover_tint_active() { return cpp_hover_tint_active(); }
void hover_tint_set_object(obj *o, float r, float g, float b) { cpp_hover_tint_set_object(o, r, g, b); }
void hover_tint_set_character(lobj *l, float r, float g, float b) { cpp_hover_tint_set_character(l, r, g, b); }
void level_set_current_layer(int layer) { cpp_level_set_current_layer(layer); }
void levelrender_render_scene() { cpp_levelrender_render_scene(); }
void levelrender_fog_enable() { cpp_levelrender_fog_enable(); }
void levelrender_fade_occluders(s3d_vis_set **sets, int count) { cpp_levelrender_fade_occluders(sets, count); }
void levelrender_fog_disable() { cpp_levelrender_fog_disable(); }
void levelrender_setup_level_lights() { cpp_levelrender_setup_level_lights(); }
void levelrender_build_draw_lists() { cpp_levelrender_build_draw_lists(); }
void levelrender_add_character(Character *c) { cpp_levelrender_add_character(c); }
void levelrender_add_bone_attachment(Character *c, ItemType *item, int tag) { cpp_levelrender_add_bone_attachment(c, item, tag); }
void levelrender_push_attachment(ItemType *item, Character *c, const vector3 *pos, const matrix *orient, ubyte alpha, float light) { cpp_levelrender_push_attachment(item, c, pos, orient, alpha, light); }
void levelrender_add_items(item_obj *it) { cpp_levelrender_add_items(it); }
void levelrender_add_containers(container *ct) { cpp_levelrender_add_containers(ct); }
void levelrender_add_lobjs(s3d_vis_set **sets, int count) { cpp_levelrender_add_lobjs(sets, count); }
void levelrender_add_lobj(lobj *l, int index) { cpp_levelrender_add_lobj(l, index); }
void levelrender_add_effects(s3d_vis_set **sets, int count) { cpp_levelrender_add_effects(sets, count); }
void levelrender_effect_apply_vis(effect_object *fx, s3d_vis_set **sets, int count) { cpp_levelrender_effect_apply_vis(fx, sets, count); }
bool levelrender_add_effect_entry(vector3 pos, float cull_radius, float sort_radius, effect_object *fx, int kind, int index, void *inst, int cull) { return cpp_levelrender_add_effect_entry(pos, cull_radius, sort_radius, fx, kind, index, inst, cull); }
void lamp_glows_draw() { cpp_lamp_glows_draw(); }
void lamp_glow_update_lobjs() { cpp_lamp_glow_update_lobjs(); }
void lamp_glow_update_effects() { cpp_lamp_glow_update_effects(); }
void levelrender_sort_back_to_front(int count, levelrender_entry **list) { cpp_levelrender_sort_back_to_front(count, list); }
void levelrender_draw_health_bars(levelrender_entry *e) { cpp_levelrender_draw_health_bars(e); }
void overhead_label_slots_expire() { cpp_overhead_label_slots_expire(); }
void levelrender_draw_speech_text(character_speech_record *s) { cpp_levelrender_draw_speech_text(s); }
void overhead_label_place(int x, int y, int h, int *side, int *row) { cpp_overhead_label_place(x, y, h, side, row); }
void levelrender_draw_name_labels() { cpp_levelrender_draw_name_labels(); }
void levelrender_draw_float_text(levelrender_entry *e) { cpp_levelrender_draw_float_text(e); }
void levelrender_draw_speaker_icons() { cpp_levelrender_draw_speaker_icons(); }
void levelrender_draw_list(int count, levelrender_entry **list, bool sorted) { cpp_levelrender_draw_list(count, list, sorted); }
void levelrender_rank_light(lobj *l, attached_light *light, unsigned int *count, float *weights, attached_light **lights) { cpp_levelrender_rank_light(l, light, count, weights, lights); }
unsigned int levelrender_lobj_collect_projections(int index) { return cpp_levelrender_lobj_collect_projections(index); }
int levelrender_level_load() { return cpp_levelrender_level_load(); }
void detail_levels_parse_table() { cpp_detail_levels_parse_table(); }
void levelrender_apply_lobj_detail_flag() { cpp_levelrender_apply_lobj_detail_flag(); }
void levelrender_level_unload() { cpp_levelrender_level_unload(); }
void levelrender_clear_draw_lists() { cpp_levelrender_clear_draw_lists(); }
void fog_set_distances(float near_dist, float far_dist) { cpp_fog_set_distances(near_dist, far_dist); }
void fog_set_level_default(float a, float b) { cpp_fog_set_level_default(a, b); }
void fog_restore_level_default() { cpp_fog_restore_level_default(); }
bool levelrender_get_flag_22fb6f7() { return cpp_levelrender_get_flag_22fb6f7(); }
float fog_get_near_current() { return cpp_fog_get_near_current(); }
float fog_get_far_current() { return cpp_fog_get_far_current(); }
int level_vis_load(const char *level_name) { return cpp_level_vis_load(level_name); }
void level_vis_parse(TextFile *tf) { cpp_level_vis_parse(tf); }
void level_vis_reset() { cpp_level_vis_reset(); }
void fog_set_high_camera_default() { cpp_fog_set_high_camera_default(); }
void fog_set_low_camera_default() { cpp_fog_set_low_camera_default(); }
void fog_set_color(int r, int g, int b) { cpp_fog_set_color(r, g, b); }
void fog_set_layer(int layer, float a, float b, int r, int g, int bl) { cpp_fog_set_layer(layer, a, b, r, g, bl); }
void level_vis_force_begin() { cpp_level_vis_force_begin(); }
void level_vis_invalidate() { cpp_level_vis_invalidate(); }
void level_vis_force_reset() { cpp_level_vis_force_reset(); }
void level_vis_force_add(const char *name) { cpp_level_vis_force_add(name); }
void level_vis_force_end() { cpp_level_vis_force_end(); }
void fog_layer_set_snow(int layer, bool snow) { cpp_fog_layer_set_snow(layer, snow); }
bool fog_layer_snow_allowed(int layer) { return cpp_fog_layer_snow_allowed(layer); }
void fx_draw_flagged_particles() { cpp_fx_draw_flagged_particles(); }
void overhead_label_slots_clear() { cpp_overhead_label_slots_clear(); }
void options_apply_detail() { cpp_options_apply_detail(); }
void detail_apply_level_settings() { cpp_detail_apply_level_settings(); }
#define RS(name) rs_render_scene_##name
#define RS_POS(p) &(p)
#else
#define RS(name) name
#define RS_POS(p) (p)
#endif

// ---- the random world ----
static void rand_v(vector3 *v, float r) { v->x = rnd_float(-r, r); v->y = rnd_float(-r, r) * (one_in(2) ? 0.1f : 1.0f); v->z = rnd_float(-r, r); }
static void rand_m(matrix *m) { for (int i = 0; i < 9; i++) ((float *)m)[i] = rnd_in(10) ? rnd_float(-1, 1) : 0.0f; }
static unsigned bits_of(unsigned mask, int keep) { return one_in(keep) ? rnd() & mask : rnd() & rnd() & mask; }
static void rand_obj(obj *o, int type)
{
    o->type = type;
    rand_v(&o->pos, one_in(3) ? 60.0f : 14.0f);
    rand_m(&o->orient);
    o->obj_flags = (rnd() & 0x2f) | (rnd_in(5) ? 1 : 0);
    o->bound_radius = rnd_float(0, 3);
}
static void rand_entry(levelrender_entry *e, int type)
{
    e->type = (char)type;
    e->lobj = (short)rnd_in(NL);
    e->depth = rnd_float(-5, 40);
    e->dist = one_in(4) ? (float)rnd_in(30) : rnd_float(-5, 40);
    levelrender_attach_entry *a = (levelrender_attach_entry *)e;
    levelrender_effect_entry *x = (levelrender_effect_entry *)e;
    switch (type) {
    case LRE_CHARACTER: e->object = W.ch[rnd_in(NCH)].get(); break;
    case LRE_ITEM: e->object = W.item[rnd_in(NIT)].get(); break;
    case LRE_CONTAINER: e->object = W.cont[rnd_in(NCT)].get(); break;
    case LRE_ATTACHMENT:
        a->character = one_in(6) ? NULL : W.ch[rnd_in(NCH)].get();
        a->item = &item_types[rnd_in(NTYPE)];
        a->light = rnd_float(0, 1);
        break;
    case LRE_EFFECT: {
        int f = rnd_in(NFX);
        x->fx = W.fx[f].get();
        x->ref.kind = (ubyte)(one_in(4) ? 4 : 0);
        x->ref.index = (short)rnd_in(NREC);
        x->ref.inst = W.n98[rnd_in(NVI)][rnd_in(NREC)].get();
        break;
    }
    }
}
static void random_world()
{
    memset(&W, 0, sizeof W);
    static const char *const strs[12] = { "Ghost-Escape_cscript.tbl", "Ghost-Dismount_cscript.tbl", "app", "shadow", "decal1", "decal2",
                                          "smoke.vfx", "FIRE.vfx", "Gold", "gold", "Sword", "masad.s3d" };
    for (int i = 0; i < 12; i++)
        strcpy(W.strings[i], strs[i]);
    static const char *const sn[NSET + 2] = { "$visA", "$visHIGHA", "$visBig", "$vishighb", "$visB", "$seethruA", "$seethruB" };
    for (int i = 0; i < NSET + 2; i++)
        strcpy(W.set_names[i], sn[i]);
    static float pool_pos[2] = { 400.0f, 900.0f };
    (void)pool_pos;
    // the options and the foreign state
    for (unsigned char *p = (unsigned char *)&Summoner_options; p < (unsigned char *)&Summoner_options + sizeof Summoner_options; p++)
        *p = 0;
    Summoner_options.detail_14 = rnd_in(3);
    Summoner_options.detail_18 = rnd_in(3);
    Summoner_options.texture_quality = rnd_in(2);
    Summoner_options.lightmaps_off = rnd_in(2);
    Summoner_options.cfg_21 = rnd_in(4) != 0;
    Summoner_options.detail_24 = rnd_in(3);
    Summoner_options.fog_quality = rnd_in(3);
    Summoner_options.antialias = rnd_in(2);
    Summoner_options.gamma_correction = rnd_float(0.5f, 2);
    Summoner_options.cfg_34 = rnd_in(2);
    memset((void *)&gr_screen, 0, sizeof gr_screen);
    gr_screen.mode = one_in(8) ? 0x66 + rnd_in(3) : 0x68;
    gr_screen.max_w = 640;
    gr_screen.max_h = 480;
    gr_screen.offset_y = rnd_in(60);
    gr_screen.clip_height = rnd_in(400);
    gr_fog_far = rnd_float(20, 250);
    gr_fog_vertex_far = rnd_float(1, 9);
    gr_fog_vertex_near = rnd_float(0, 1);
    gr_fog_alpha_inv_range = one_in(20) ? 0.0f : rnd_float(0.01f, 4);
    gr_tint_enabled = one_in(6);
    for (int i = 0; i < 4; i++) {
        gr::Mode *const m[4] = { &gr_bitmap_wrap_mode, &gr_rect_mode, &gr_string_mode, &gr_mode_line_quad };
        int v = 0x100 + i;
        memcpy(m[i], &v, 4);
    }
    game_flags = (int)bits_of(0x20109 | 0x20 | 0x100, 3);
    reported_frametime = one_in(10) ? rnd_float(0, 2) : rnd_float(0, 0.1f);
    fps = rnd_float(5, 40);
    cur_level_index = one_in(4) ? 0x18 : 3;
    camera_num_occluders = rnd_in(4);
    for (int i = 0; i < 4; i++)
        camera_occluders[i] = rnd_in(NL);
    cursoricon_chain_bm = 11;
    cursoricon_incidental_bm = 12;
    cursoricon_quest_bm = 13;
    d3d_s3_depth = one_in(6);
    gr_byte_25d921d = rnd_in(2);
    levelrender_lights_dirty = one_in(4);
    levelrender_lights_initialized = rnd_in(2);
    for (int i = 0; i < 16; i++)
        levelrender_lights[i]._unk55[0] = (ubyte)rnd();
    game_camera.flags = rnd() & 9;
    game_camera.elevation = rnd_float(0, 8);
    game_camera.high_view_requested = rnd_in(2);
    game_camera.high_view_suppressed = rnd_in(2);
    rand_v(&game_camera.view_pos, 14);
    the_cutscene.data = (decltype(the_cutscene.data))W.cutscene;
    cutscene_data->flags = rnd_in(2) ? 2 : 0;
    mp_netgame.state = rnd_in(10);
    strcpy(level_filename, rnd_in(2) ? "IonaExt02" : "masad");
    path_internal = 7;
    calling_a_command_function = rnd_in(3) != 0;
    doing_help_for_comand = rnd_in(3) == 0;
    checking_status_for_command = rnd_in(3) == 0;
    Small_mesh_threshold = rnd_float(0, 4);
    Gr_3d_zmult = 0.5f;
    Gr_level_fog_multiplier = rnd_float(0.5f, 2);
    level_mempool.offset = rnd_in(5000);
    W.speaker.get()->flags = (short)(rnd_in(2) ? 8 : 0);
    // level objects
    num_lobjs = NL;
    lobjs = W.lo[0].get();
    level_s3d.filename = W.strings[11];
    level_num_vis_records = NSET + 2;
    level_vis_records = W.sets[0].get();
    for (int i = 0; i < NL; i++) {
        lobj *l = W.lo[i].get();
        l->name = W.strings[11];
        l->mesh = W.geo[i].get();
        l->mesh->vertices = &W.verts[i];
        l->mesh->_unk30 = one_in(5) ? (float)rnd_in(9) : rnd_float(0, 12);
        l->flags = bits_of(0x1000000 | 0x100040 | 0x20001 | 0x6000 | 0x2080 | 0x400 | 0x20 | 0x10 | 8 | 0x100 | 0x80000, 3);
        if (rnd_in(4))
            l->flags &= ~0x80;
        rand_v(&l->pos, 20);
        rand_m(&l->orient);
        rand_v(&l->centre, 20);
        rand_v(&l->bbox_min, 20);
        rand_v(&l->bbox_max, 20);
        lobj_render_state *s = W.st[i].get();
        s->flags = (rnd() & 0xf) | (one_in(8) ? 0 : one_in(3) ? rnd() & 0xff0 : 0xff0) | (rnd() & 0xf0000);
        s->seethru = rnd_in(2) ? W.sets[NSET + rnd_in(2)].get() : NULL;
        s->timer.value = 50000 - (one_in(3) ? rnd_in(300) : rnd_in(1500));
        W.glow[i].glow = (short)rnd_in(60);
        W.glow[i].occluder = (short)(rnd_in(2) ? -1 : rnd_in(NL));
        door_info *d = W.door[i].get();
        d->state = rnd();
        rand_v(&d->closed_pos, 5);
        rand_v(&d->open_pos, 5);
    }
    levelrender_lobj_states = W.st[0].get();
    levelrender_lobj_glow_map = W.glow;
    for (int i = 0; i < NSET + 2; i++) {
        s3d_vis_set *s = W.sets[i].get();
        s->name = W.set_names[i];
        s->count = (ushort)rnd_in(NL + 1);
        s->indices = W.indices[i];
        for (int j = 0; j < NL; j++)
            W.indices[i][j] = rnd_in(NL);
    }
    for (int i = 0; i < NSET; i++)
        W.set_ptrs[i] = W.sets[i].get();
    level_vis_base.name = W.set_names[0];
    level_vis_base.count = 2;
    level_vis_base.indices = W.indices[0];
    // item types and their meshes
    memset((void *)item_types, 0, NTYPE * sizeof(ItemType));
    for (int i = 0; i < NTYPE; i++) {
        item_types[i].name = W.strings[8 + i % 3];
        item_types[i].mesh = (decltype(item_types[i].mesh))(one_in(6) ? NULL : W.mesh[i].b);
        rand_v(&W.mesh[i].get()->center, 3);
        W.mesh[i].get()->radius = rnd_float(0, 3);
    }
    // characters
    static const char *const names[NCH] = { "Joseph", "Ulsadana", "Guard#1", "orc", "", "ulsadana", "Flece" };
    living_list.live_next = &living_list;
    Character *last = &living_list;
    obj *tail = &obj_active_list;
    auto link_active = [&](obj *o) { tail->next = o; tail = o; };
    static const int types[] = { 7, 5, 4, 9, 6, 8, 10 };
    for (int i = 0; i < NCH; i++) {
        Character *c = W.ch[i].get();
        rand_obj(c, types[rnd_in(7)]);
        c->handle = i + 1;
        strcpy(c->name, names[i]);
        c->flags = bits_of(0x8000 | 0x200000 | 0x800 | CF_DEAD | CF_SUMMON, 3);
        c->ai.flags = rnd() & 0xff;
        c->info = W.info[i].get();
        c->instance = W.inst[i].get();
        c->instance->character = (decltype(c->instance->character))W.strings[3];
        c->instance->_unkb4 = (ubyte)(rnd_in(3) ? 0xff : one_in(4) ? 0 : rnd());
        c->info->species = one_in(4) ? 0x5a : one_in(4) ? 0x55 : 1;
        c->info->icon_height = rnd_float(0, 3);
        c->info->vfx = rnd_in(3) ? W.strings[6 + rnd_in(2)] : NULL;
        c->info->flags = bits_of(CIF_EDGED | CIF_NO_DRAW | CIF_MULTI_SLOT, 4);
        c->info->alt_parent = one_in(3) ? c->info : NULL;
        c->info->alt_textures = (decltype(c->info->alt_textures))W.strings[2];
        for (int k = 0; k < 16; k++)
            c->info->prop_tag_bones[k] = (short)(rnd_in(8) - 1);
        c->hp = one_in(5) ? 0.0f : rnd_float(-10, 300);
        c->cutscene_object = rnd_in(3) - 1;
        c->ground_lobj = (short)(one_in(10) ? NL + rnd_in(3) : rnd_in(NL));
        c->ground_face = (short)(rnd_in(4) - 1);
        c->prop_tag = one_in(4) ? 0x11 : rnd_in(16);
        for (int k = 0; k < 3; k++) {
            item_info *e = W.equip[i][k].get();
            e->type = &item_types[rnd_in(NTYPE)];
            static const int slots[3] = { 5, 6, 9 };
            c->equipment[slots[k]] = rnd_in(2) ? e : NULL;
        }
        c->num_attachments = rnd_in(6);
        for (int k = 0; k < 5; k++) {
            c->attachments[k].slot = one_in(4) ? 0x11 : rnd_in(16);
            c->attachments[k].item_type = rnd_in(NTYPE);
        }
        c->light_level = rnd_float(0, 1);
        c->hp_text_timer = one_in(2) ? 0.0f : rnd_float(-0.5f, 2);
        c->hp_overflow = one_in(8) ? 0.0f : rnd_float(-400, 400);
        c->pos_mod_text_timer = one_in(2) ? 0.0f : rnd_float(-0.5f, 2);
        c->pos_mod_text = rnd_float(-2, 2);
        strcpy(c->float_text, one_in(2) ? "" : "Dodge");
        for (int k = 0; k < 3; k++)
            c->float_text_rgb[k] = (ubyte)rnd();
        c->float_text_scale = one_in(2) ? 0.0f : rnd_float(0, 2);
        last->live_next = c;
        last = c;
        if (rnd_in(5))
            link_active(c);
    }
    last->live_next = &living_list;
    cur_character = W.ch[rnd_in(NCH)].get();
    for (int i = 0; i < NIT; i++) {
        item_obj *o = W.item[i].get();
        rand_obj(o, 3);
        o->item = W.item_rec[i].get();
        o->item->type = &item_types[rnd_in(NTYPE)];
        o->in_container = (decltype(o->in_container))(one_in(6) ? W.cont[0].b : NULL);
        o->ground_face = one_in(8) ? NL + 1 : rnd_in(NL + 1) - 1;
        link_active(o);
    }
    for (int i = 0; i < NCT; i++) {
        container *o = W.cont[i].get();
        rand_obj(o, 11);
        o->num_items = rnd_in(3);
        o->items[0] = W.item[rnd_in(NIT)].get();
        o->mesh_item_type = rnd_in(NTYPE);
        link_active(o);
    }
    rand_obj(W.plain.get(), one_in(2) ? 2 : 12);
    link_active(W.plain.get());
    tail->next = &obj_active_list;
    // the effects
    for (int b = 0; b < NB; b++) {
        vfx_base *p = W.base[b].get();
        p->name = W.strings[6 + rnd_in(2)];
        p->num_nodes = (short)rnd_in(NREC + 1);
        p->num_emitters = (short)rnd_in(NREC + 1);
        p->num_desc21c = (short)rnd_in(NREC + 1);
        p->num_tags = (short)rnd_in(3);
        p->node_descs = W.nd[b][0].get();
        p->emitters = W.ed[b][0].get();
        p->descs21c = W.pd[b][0].get();
        p->tags = W.tag[b][0].get();
        rand_v(&p->pos, 4);
        for (int i = 0; i < NREC; i++) {
            vfx_node_desc *n = W.nd[b][i].get();
            n->flags = (int)(rnd() & 0x10740);
            rand_v(&n->pos, 4);
            n->cull_radius = rnd_float(0, 4);
            n->glow_radius = rnd_float(0, 4);
            vfx_emitter_desc *e = W.ed[b][i].get();
            e->vis_flags = rnd() & 0xc00003;
            rand_v(&e->centre, 4);
            e->radius = rnd_float(0, 4);
            W.pd[b][i].get()->vis_flags = (ushort)(rnd() & 0x383);
        }
        for (int i = 0; i < 2; i++) {
            vfx_base_tag *t = W.tag[b][i].get();
            t->name = one_in(5) ? W.strings[8] : W.set_names[rnd_in(NSET)];
            t->count = rnd_in(5);
            t->refs = (decltype(t->refs))W.refs[b][i];
            for (int j = 0; j < 4; j++) {
                int kind = rnd_in(4), r = rnd_in(NREC);
                W.refs[b][i][j][0] = kind;
                W.refs[b][i][j][1] = (unsigned)(size_t)(kind == 1 ? (void *)W.ed[b][r].b : kind == 2 ? (void *)W.pd[b][r].b : (void *)W.nd[b][r].b);
            }
        }
    }
    for (int k = 0; k < NVI; k++) {
        vfx_instance *v = W.vi[k].get();
        v->id_bits = ((unsigned)rnd_in(NB) << 9) | (rnd() & 0x1ff);
        rand_v(&v->pos, 4);
        v->_unk3c = rnd_float(0, 5);
        v->_unk0c = rnd_in(1000);
        int n = rnd_in(NREC + 1), e = rnd_in(NREC + 1), m = rnd_in(NREC + 1);
        bool ring = rnd_in(2);
        v->nodes = n ? W.n98[k][0].get() : NULL;
        v->insts21c = e ? W.n21[k][0].get() : NULL;
        v->emitters = m ? W.nb0[k][0].get() : NULL;
        for (int i = 0; i < NREC; i++) {
            W.n98[k][i].get()->next = i + 1 < n ? W.n98[k][i + 1].get() : ring ? W.n98[k][0].get() : NULL;
            W.n98[k][i].get()->glow = rnd_in(100);
            W.n21[k][i].get()->next = i + 1 < e ? W.n21[k][i + 1].get() : ring ? W.n21[k][0].get() : NULL;
            W.n21[k][i].get()->flags = (ushort)(rnd() & 0x31);
            W.nb0[k][i].get()->next = i + 1 < m ? W.nb0[k][i + 1].get() : ring ? W.nb0[k][0].get() : NULL;
        }
    }
    effect_object *ftail = &fx_active_list;
    for (int i = 0; i < NFX; i++) {
        effect_object *f = W.fx[i].get();
        rand_obj(f, 2);
        f->bits = (rnd() & 0xff000000) | bits_of(0xf, 2);
        if (rnd_in(3))
            f->bits &= ~1;
        f->kind = rnd_in(6);
        f->owner = rnd_in(NCH + 3) - 1;
        f->instance = W.vi[rnd_in(NVI)].get();
        f->timer.value = rnd();
        f->trail_bitmap = rnd_in(50);
        f->radius = rnd_float(0, 3);
        rand_v(&f->start, 10);
        ftail->fx_next = f;
        ftail = f;
    }
    ftail->fx_next = &fx_active_list;
    fx_num_sky = rnd_in(4);
    for (int i = 0; i < 4; i++)
        fx_sky_list[i] = rnd_in(4) ? W.fx[rnd_in(NFX)].get() : NULL;
    fx_char_link *ltail = &fx_char_link_used;
    for (int i = 0; i < 3; i++) {
        fx_char_link *l = W.link[i].get();
        l->character = W.ch[rnd_in(NCH)].get();
        l->fx = W.fx[rnd_in(NFX)].get();
        if (rnd_in(2)) {
            ltail->next = l;
            ltail = l;
        }
    }
    ltail->next = &fx_char_link_used;
    for (int i = 0; i < NAL; i++) {
        attached_light *a = W.light[i].get();
        a->type = (char)(one_in(4) ? rnd_in(3) : 0);
        rand_v(&a->pos, 20);
        a->r = rnd_float(0, 1);
        a->g = rnd_float(0, 1);
        a->b = rnd_float(0, 1);
        a->intensity = one_in(5) ? 1.0f : rnd_float(0, 2);
        a->has_range = rnd_in(4) != 0;
        a->range_near = rnd_float(0, 10);
        a->range_far = one_in(8) ? a->range_near : a->range_near + rnd_float(0, 30);
    }
    for (int i = 0; i < MAX_CHARACTER_SPEECH; i++) {
        character_speech[i].speaker = one_in(3) ? -1 : 1 + rnd_in(NCH);
        strcpy(character_speech[i].text, one_in(2) ? "Hello there" : "Help! The orcs are coming, run for the gates");
    }
    // the unit's own state
    detail_level_entry_index = rnd_in(5) - 1;
    num_detail_levels = rnd_in(5);
    for (int i = 0; i < 5; i++) {
        strcpy(detail_levels[i].name, one_in(4) ? "Masad" : "other");
        detail_levels[i].fog_multiplier = rnd_float(0, 3);
        detail_levels[i].unlock_medium = rnd_in(2);
        detail_levels[i].unlock_high = rnd_in(2);
        detail_levels[i].small_mesh_culling = rnd_in(2);
    }
    levelrender_show_float_text = rnd_in(10) != 0;
    Render_level = rnd_in(2);
    Render_characters = rnd_in(2);
    Render_effects = rnd_in(2);
    fog_near_distance = one_in(6) ? 0.0f : rnd_float(-5, 40);
    fog_far_distance = one_in(6) ? 0.0f : rnd_float(5, 90);
    fog_level_near_distance = rnd_float(1, 40);
    fog_level_far_distance = rnd_float(10, 90);
    level_current_layer = rnd_in(22) - 1;
    level_rendered_layer = one_in(2) ? level_current_layer : rnd_in(22) - 1;
    levelrender_mark_far_living = rnd_in(6) != 0;
    Main_character_lod_dist = rnd_float(1, 20);
    Character_lod_dist = rnd_float(1, 40);
    levelrender_fade_alpha = one_in(2) ? 0xff : rnd_in(256);
    levelrender_fade_in = rnd_in(2);
    Cull_ground_too = rnd_in(2);
    Cull_ground = one_in(4);
    rand_v(&levelrender_eye_pos, 5);
    rand_m(&levelrender_eye_orient);
    hover_tint_obj = one_in(3) ? NULL : one_in(2) ? (obj *)W.ch[rnd_in(NCH)].get() : one_in(2) ? (obj *)W.item[0].get() : W.cont[0].get();
    hover_tint_char = one_in(2) ? W.lo[rnd_in(NL)].get() : NULL;
    levelrender_fx_char = one_in(3) ? W.ch[rnd_in(NCH)].get() : NULL;
    world_hover_object = one_in(3) ? W.ch[rnd_in(NCH)].get() : NULL;
    float *const tints[] = { &hover_tint_obj_r, &hover_tint_obj_g, &hover_tint_obj_b, &hover_tint_char_r, &hover_tint_char_g,
                             &hover_tint_char_b, &levelrender_fx_char_tint_r, &levelrender_fx_char_tint_g, &levelrender_fx_char_tint_b };
    for (float *t : tints)
        *t = rnd_float(0, 1);
    for (int i = 0; i < LEVEL_NUM_LAYERS; i++) {
        level_layer_vis_flags[i] = rnd_in(3);
        level_layer_fog_near[i] = one_in(2) ? 0.0f : rnd_float(1, 30);
        level_layer_fog_far[i] = rnd_float(10, 60);
        level_layer_fog_r[i] = (ubyte)rnd();
        level_layer_fog_g[i] = (ubyte)rnd();
        level_layer_fog_b[i] = (ubyte)rnd();
        level_layer_snow[i] = rnd_in(2);
        level_layer_vis[i].count = rnd_in(NSET + 1);
        level_layer_vis[i].sets = one_in(8) ? NULL : W.set_ptrs;
        level_layer_vis[i].sets_high = one_in(8) ? NULL : W.set_ptrs;
    }
    level_vis_force_count = one_in(8) ? 16 : 1 + rnd_in(3);
    for (int i = 0; i < 16; i++)
        level_vis_force_list[i] = W.set_ptrs[rnd_in(NSET)];
    level_vis_forced = one_in(4);
    level_num_vis_sets = rnd_in(4);
    level_vis_dirty = rnd_in(2);
    level_vis_cache_key[0] = rnd_in(2) ? (int)(size_t)W.set_ptrs : 0;
    level_vis_cache_key[1] = rnd_in(NSET);
    levelrender_num_level_lights = rnd_in(6);
    for (int i = 0; i < LEVELRENDER_MAX_LEVEL_LIGHTS; i++) {
        levelrender_level_lights[i] = one_in(8) ? NULL : W.light[rnd_in(NAL)].get();
        levelrender_level_light_handles[i] = rnd_in(100);
    }
    for (int s = 0; s < 2; s++)
        for (int r = 0; r < 3; r++) {
            overhead_label_slot_used[s][r] = rnd_in(2);
            int k = rnd_in(MAX_CHARACTER_SPEECH);
            if (character_speech[k].speaker < 1)
                character_speech[k].speaker = 1 + rnd_in(NCH);
            overhead_label_slot_owner[s][r] = one_in(3) && !overhead_label_slot_used[s][r] ? NULL : &character_speech[k];
            overhead_label_positions[s][r].x = rnd_float(0, 600);
            overhead_label_positions[s][r].y = rnd_float(0, 400);
            overhead_label_positions[s][r].z = 0;
        }
    char_fog_enabled = rnd_in(2);
    char_fog_near = rnd_float(0, 20);
    char_fog_far = one_in(10) ? char_fog_near : char_fog_near + rnd_float(0, 20);
    char_fog_near_sq = char_fog_near * char_fog_near;
    char_fog_far_sq = char_fog_far * char_fog_far;
    fog_level_default_set = rnd_in(2);
    levelrender_flag_22fb6f7 = rnd_in(2);
    levelrender_22fb6f6 = rnd_in(2);
    fog_fading = one_in(3);
    fog_fade_amount = one_in(4) ? 0.8f : rnd_float(0, 0.9f);
    fog_color_r = rnd_in(256);
    fog_color_g = rnd_in(256);
    fog_color_b = rnd_in(256);
    levelrender_no_lighting = one_in(8);
    levelrender_layer_fog_applied = rnd_in(2);
    lamp_glows_pending = rnd_in(2);
    levelrender_draw_chain_marker = one_in(3);
    levelrender_num_float_texts = one_in(8) ? 16 : rnd_in(4);
    levelrender_hover_target = NULL;
    // the draw lists: entries in the pool; the cursor sometimes near the pool's end
    memset(levelrender_entry_pool, 0, 4096);
    levelrender_entry_pool_cursor = levelrender_entry_pool;
    levelrender_entry **const lists[3] = { levelrender_attach_list, levelrender_opaque_list, levelrender_sort_list };
    int *const counts[3] = { &levelrender_attach_count, &levelrender_opaque_count, &levelrender_sort_count };
    for (int k = 0; k < 3; k++) {
        *counts[k] = rnd_in(8);
        for (int i = 0; i < *counts[k]; i++) {
            levelrender_attach_entry *e = (levelrender_attach_entry *)levelrender_entry_pool_cursor;
            levelrender_entry_pool_cursor += sizeof(levelrender_attach_entry);
            static const int attach_types[] = { LRE_LOBJ, LRE_LOBJ, LRE_LOBJ, LRE_ATTACHMENT, LRE_ITEM, LRE_CONTAINER };
            static const int sort_types[] = { LRE_LOBJ, LRE_EFFECT, LRE_EFFECT, LRE_CHARACTER, LRE_CHARACTER };
            rand_entry(e, k == 0 ? attach_types[rnd_in(6)] : sort_types[rnd_in(5)]);
            lists[k][i] = e;
        }
    }
    for (int i = 0; i < LEVELRENDER_MAX_FLOAT_TEXTS; i++)
        levelrender_float_texts[i] = NULL;
    for (int i = 0; i < NLIST; i++) {
        rand_entry(W.ent[i].get(), rnd_in(6));
        W.list[i] = W.ent[i].get();
    }
    if (one_in(12))
        levelrender_entry_pool_cursor = levelrender_entry_pool + LEVELRENDER_POOL_SIZE - rnd_in(300) * 8;
    for (int i = 0; i < 16; i++) {
        W.rank_weights[i] = rnd_float(0, 3);
        W.rank_lights[i] = W.light[rnd_in(NAL)].get();
    }
    W.rank_count = rnd_in(17);
    rand_v(&W.v, 10);
    rand_m(&W.m);
}

// ---- the state either side may write: save, restore, compare ----
struct range { const char *name; void *p; size_t n; };
#define R(v) { #v, (void *)&(v), sizeof(v) }
static const range ranges[] = {
    R(W), R(detail_level_entry_index), R(levelrender_show_float_text), R(Render_level), R(Render_characters), R(Render_effects),
    R(fog_far_distance), R(fog_near_distance), R(fog_level_far_distance), R(fog_level_near_distance), R(level_current_layer),
    R(level_rendered_layer), R(levelrender_mark_far_living), R(Main_character_lod_dist), R(Character_lod_dist),
    R(levelrender_fade_alpha), R(Cull_ground_too), R(overhead_label_positions), R(levelrender_eye_pos), R(levelrender_eye_orient),
    R(levelrender_22ea498), R(hover_tint_obj_r), R(hover_tint_obj_g), R(hover_tint_obj_b), R(hover_tint_obj), R(hover_tint_char),
    R(hover_tint_char_r), R(hover_tint_char_g), R(hover_tint_char_b), R(levelrender_fx_char), R(level_layer_vis_flags),
    R(level_layer_fog_far), R(level_layer_fog_near), R(level_layer_fog_r), R(level_layer_fog_g), R(level_layer_fog_b),
    R(level_layer_snow), R(level_layer_vis), R(level_vis_force_list), R(level_vis_force_count), R(level_vis_forced),
    R(level_vis_set_lists), R(level_vis_set_records), R(level_num_vis_sets), R(level_vis_dirty), R(level_vis_cache_key),
    { "attach_list", levelrender_attach_list, 600 * 8 }, { "sort_list", levelrender_sort_list, 600 * 8 },
    { "opaque_list", levelrender_opaque_list, 600 * 8 }, R(levelrender_attach_count), R(levelrender_sort_count),
    R(levelrender_opaque_count), { "entry_pool", levelrender_entry_pool, 8192 },
    { "entry_pool_end", levelrender_entry_pool + LEVELRENDER_POOL_SIZE - 4096, 4096 }, R(levelrender_entry_pool_cursor),
    R(levelrender_num_float_texts), R(levelrender_float_texts), R(levelrender_hover_target), R(levelrender_level_lights),
    R(levelrender_level_light_handles), R(levelrender_num_level_lights), R(overhead_label_slot_used), R(overhead_label_slot_owner),
    R(lamp_glows_pending), R(levelrender_lobj_states), R(levelrender_lobj_glow_map), R(levelrender_lobj_state_bytes), R(detail_levels),
    R(num_detail_levels), R(levelrender_draw_chain_marker), R(fog_color_r), R(fog_color_g), R(fog_color_b), R(char_fog_near),
    R(char_fog_far), R(char_fog_near_sq), R(char_fog_far_sq), R(char_fog_enabled), R(fog_level_default_set), R(levelrender_22fb6f6),
    R(levelrender_flag_22fb6f7), R(fog_fading), R(fog_fade_amount), R(levelrender_no_lighting), R(Cull_ground), R(levelrender_fade_in),
    R(levelrender_layer_fog_applied), R(game_flags), R(cur_character), R(Gr_3d_zmult), R(Gr_level_fog_multiplier),
    R(Small_mesh_threshold), R(Summoner_options), R(gr_screen), { "game_camera", &game_camera, sizeof(camera) },
    { "level_s3d", &level_s3d, sizeof level_s3d }, { "level_mempool", &level_mempool, sizeof level_mempool },
    { "obj_active_list", &obj_active_list, sizeof(obj) }, { "living_list", &living_list, sizeof(Character) },
    { "fx_active_list", &fx_active_list, sizeof(effect_object) }, { "item_types", item_types, NTYPE * sizeof(ItemType) },
    { "character_speech", character_speech, sizeof character_speech }, R(world_hover_object), R(levelrender_lights_dirty),
    R(levelrender_lights_initialized), { "levelrender_lights", levelrender_lights, sizeof levelrender_lights },
    { "string_buffer", string_buffer, 0x200 }, R(command_argument_float), R(arg_type), R(level_vis_base),
};
enum { NRANGE = sizeof ranges / sizeof ranges[0] };
struct image { unsigned char *b; } start, after_cpp, after_rs;
static size_t image_size;
static void take(image *s) { unsigned char *q = s->b; for (const range &r : ranges) { memcpy(q, r.p, r.n); q += r.n; } }
static void put(const image *s) { const unsigned char *q = s->b; for (const range &r : ranges) { memcpy(r.p, q, r.n); q += r.n; } }
static bool same(const char **what)
{
    static char buf[160];
    size_t off = 0;
    for (const range &r : ranges) {
        const unsigned char *a = after_cpp.b + off, *b = after_rs.b + off;
        if (memcmp(a, b, r.n)) {
            size_t i = 0;
            while (a[i] == b[i])
                i++;
            i &= ~(size_t)3;
            unsigned x = 0, y = 0;
            memcpy(&x, a + i, r.n - i < 4 ? r.n - i : 4);
            memcpy(&y, b + i, r.n - i < 4 ? r.n - i : 4);
            snprintf(buf, sizeof buf, "%s at +0x%zx (cpp %08x, rs %08x)", r.name, i, x, y);
            *what = buf;
            return false;
        }
        off += r.n;
    }
    return true;
}

// ---- one case: the arguments are drawn before either side runs ----
struct args { int i, j, k, n, x, y, h; float a, b, c, d; bool flag; Character *ch; };
#define SIDE(name, ...) (rust ? RS(name)(__VA_ARGS__) : cpp_##name(__VA_ARGS__))
static long long call(int f, bool rust, const args &x)
{
    switch (f) {
    case 0: SIDE(cmd_lod_dist); return 0;
    case 1: SIDE(cmd_main_lod_dist); return 0;
    case 2: SIDE(cmd_render_level); return 0;
    case 3: SIDE(cmd_render_characters); return 0;
    case 4: SIDE(cmd_render_effects); return 0;
    case 5: SIDE(cmd_set_fog); return 0;
    case 6: SIDE(character_draw_overhead_bitmap, x.ch, x.x); return 0;
    case 7: SIDE(char_fog_set, x.a, x.b); return 0;
    case 8: SIDE(char_fog_disable); return 0;
    case 9: return fbits(SIDE(char_fog_get_far));
    case 10: SIDE(cmd_Cull_ground); return 0;
    case 11: SIDE(cmd_Cull_ground_too); return 0;
    case 12: SIDE(levelrender_fade_out_start); return 0;
    case 13: SIDE(levelrender_fade_reset); return 0;
    case 14: return SIDE(hover_tint_active);
    case 15: SIDE(hover_tint_set_object, x.ch, x.a, x.c, x.d); return 0;
    case 16: SIDE(hover_tint_set_character, &lobjs[x.i], x.a, x.c, x.d); return 0;
    case 17: SIDE(level_set_current_layer, x.flag ? level_rendered_layer : x.h % 22 - 1); return 0;
    case 18: SIDE(levelrender_render_scene); return 0;
    case 19: SIDE(levelrender_fog_enable); return 0;
    case 20: SIDE(levelrender_fade_occluders, W.set_ptrs, x.n); return 0;
    case 21: SIDE(levelrender_fog_disable); return 0;
    case 22: SIDE(levelrender_setup_level_lights); return 0;
    case 23: SIDE(levelrender_build_draw_lists); return 0;
    case 24: SIDE(levelrender_add_character, x.ch); return 0;
    case 25: SIDE(levelrender_add_bone_attachment, x.ch, &item_types[x.j], x.h % 16); return 0;
    case 26: SIDE(levelrender_push_attachment, x.h % 9 ? &item_types[x.j] : NULL, x.h % 7 ? x.ch : NULL, &W.v, &W.m, (ubyte)x.h, x.c); return 0;
    case 27: SIDE(levelrender_add_items, W.item[x.j].get()); return 0;
    case 28: SIDE(levelrender_add_containers, W.cont[x.j].get()); return 0;
    case 29: SIDE(levelrender_add_lobjs, W.set_ptrs, x.n); return 0;
    case 30: SIDE(levelrender_add_lobj, &lobjs[x.i], x.i); return 0;
    case 31: SIDE(levelrender_add_effects, W.set_ptrs, x.n); return 0;
    case 32: SIDE(levelrender_effect_apply_vis, W.fx[x.j].get(), W.set_ptrs, x.n); return 0;
    case 33: return (rust ? RS(levelrender_add_effect_entry)(RS_POS(W.v), x.a, x.b, W.fx[x.n % NFX].get(), x.k, x.j, W.n98[0][x.j].get(), x.flag) : cpp_levelrender_add_effect_entry(W.v, x.a, x.b, W.fx[x.n % NFX].get(), x.k, x.j, W.n98[0][x.j].get(), x.flag));
    case 34: SIDE(lamp_glows_draw); return 0;
    case 35: SIDE(lamp_glow_update_lobjs); return 0;
    case 36: SIDE(lamp_glow_update_effects); return 0;
    case 37: SIDE(levelrender_sort_back_to_front, x.h % (NLIST + 1), W.list); return 0;
    case 38: W.ent[0].get()->type = LRE_CHARACTER; W.ent[0].get()->object = x.ch; SIDE(levelrender_draw_health_bars, W.ent[0].get()); return 0;
    case 39: SIDE(overhead_label_slots_expire); return 0;
    case 40: SIDE(levelrender_draw_speech_text, &character_speech[x.h % 16]); return 0;
    case 41: SIDE(overhead_label_place, x.x, x.y, x.h, &W.side, &W.row); return 0;
    case 42: SIDE(levelrender_draw_name_labels); return 0;
    case 43: W.ent[0].get()->type = LRE_CHARACTER; W.ent[0].get()->object = x.ch; SIDE(levelrender_draw_float_text, W.ent[0].get()); return 0;
    case 44: SIDE(levelrender_draw_speaker_icons); return 0;
    case 45: SIDE(levelrender_draw_list, x.h % (NLIST + 1), W.list, x.flag); return 0;
    case 46: SIDE(levelrender_rank_light, &lobjs[x.i], W.light[x.h % NAL].get(), &W.rank_count, W.rank_weights, W.rank_lights); return 0;
    case 47: return SIDE(levelrender_lobj_collect_projections, x.i);
    case 48: return SIDE(levelrender_level_load);
    case 49: SIDE(detail_levels_parse_table); return 0;
    case 50: SIDE(levelrender_apply_lobj_detail_flag); return 0;
    case 51: SIDE(levelrender_level_unload); return 0;
    case 52: SIDE(levelrender_clear_draw_lists); return 0;
    case 53: SIDE(fog_set_distances, x.a, x.b); return 0;
    case 54: SIDE(fog_set_level_default, x.a, x.b); return 0;
    case 55: SIDE(fog_restore_level_default); return 0;
    case 56: return SIDE(levelrender_get_flag_22fb6f7);
    case 57: return fbits(SIDE(fog_get_near_current));
    case 58: return fbits(SIDE(fog_get_far_current));
    case 59: return SIDE(level_vis_load, W.strings[2]);
    case 60: SIDE(level_vis_parse, W.tf.get()); return 0;
    case 61: SIDE(level_vis_reset); return 0;
    case 62: SIDE(fog_set_high_camera_default); return 0;
    case 63: SIDE(fog_set_low_camera_default); return 0;
    case 64: SIDE(fog_set_color, x.x, x.y, x.h); return 0;
    case 65: SIDE(fog_set_layer, x.h % 24 - 2, x.a, x.b, x.x, x.y, x.h); return 0;
    case 66: SIDE(level_vis_force_begin); return 0;
    case 67: SIDE(level_vis_invalidate); return 0;
    case 68: SIDE(level_vis_force_reset); return 0;
    case 69: SIDE(level_vis_force_add, x.h % 5 ? W.set_names[x.i % (NSET + 2)] : "$visNone"); return 0;
    case 70: SIDE(level_vis_force_end); return 0;
    case 71: SIDE(fog_layer_set_snow, x.h % 24 - 2, x.flag); return 0;
    case 72: return SIDE(fog_layer_snow_allowed, x.h % 24 - 2);
    case 73: SIDE(fx_draw_flagged_particles); return 0;
    case 74: SIDE(overhead_label_slots_clear); return 0;
    case 75: SIDE(options_apply_detail); return 0;
    case 76: SIDE(detail_apply_level_settings); return 0;
    }
    return 0;
}

static const char *const fn_names[RS_RENDER_SCENE_COUNT] = {
    "cmd_lod_dist",
    "cmd_main_lod_dist",
    "cmd_render_level",
    "cmd_render_characters",
    "cmd_render_effects",
    "cmd_set_fog",
    "character_draw_overhead_bitmap",
    "char_fog_set",
    "char_fog_disable",
    "char_fog_get_far",
    "cmd_Cull_ground",
    "cmd_Cull_ground_too",
    "levelrender_fade_out_start",
    "levelrender_fade_reset",
    "hover_tint_active",
    "hover_tint_set_object",
    "hover_tint_set_character",
    "level_set_current_layer",
    "levelrender_render_scene",
    "levelrender_fog_enable",
    "levelrender_fade_occluders",
    "levelrender_fog_disable",
    "levelrender_setup_level_lights",
    "levelrender_build_draw_lists",
    "levelrender_add_character",
    "levelrender_add_bone_attachment",
    "levelrender_push_attachment",
    "levelrender_add_items",
    "levelrender_add_containers",
    "levelrender_add_lobjs",
    "levelrender_add_lobj",
    "levelrender_add_effects",
    "levelrender_effect_apply_vis",
    "levelrender_add_effect_entry",
    "lamp_glows_draw",
    "lamp_glow_update_lobjs",
    "lamp_glow_update_effects",
    "levelrender_sort_back_to_front",
    "levelrender_draw_health_bars",
    "overhead_label_slots_expire",
    "levelrender_draw_speech_text",
    "overhead_label_place",
    "levelrender_draw_name_labels",
    "levelrender_draw_float_text",
    "levelrender_draw_speaker_icons",
    "levelrender_draw_list",
    "levelrender_rank_light",
    "levelrender_lobj_collect_projections",
    "levelrender_level_load",
    "detail_levels_parse_table",
    "levelrender_apply_lobj_detail_flag",
    "levelrender_level_unload",
    "levelrender_clear_draw_lists",
    "fog_set_distances",
    "fog_set_level_default",
    "fog_restore_level_default",
    "levelrender_get_flag_22fb6f7",
    "fog_get_near_current",
    "fog_get_far_current",
    "level_vis_load",
    "level_vis_parse",
    "level_vis_reset",
    "fog_set_high_camera_default",
    "fog_set_low_camera_default",
    "fog_set_color",
    "fog_set_layer",
    "level_vis_force_begin",
    "level_vis_invalidate",
    "level_vis_force_reset",
    "level_vis_force_add",
    "level_vis_force_end",
    "fog_layer_set_snow",
    "fog_layer_snow_allowed",
    "fx_draw_flagged_particles",
    "overhead_label_slots_clear",
    "options_apply_detail",
    "detail_apply_level_settings",
};

// The entry pool's limit (D27750): each builder called until the pool is full, on both sides. The entry at Sum.exe's
// capacity (0xc800 bytes of its 16 / 76 / 28 byte entries) must be kept, and both sides must stop at the same entry with
// the same pool and lists.
static int pool_test()
{
    static const struct { const char *kind; int original; size_t size; } kinds[3] = {
        { "plain (level object)", 0xc800 / 0x10, sizeof(levelrender_entry) },
        { "attachment", 0xc800 / 0x4c, sizeof(levelrender_attach_entry) },
        { "effect", 0xc800 / 0x1c, sizeof(levelrender_effect_entry) },
    };
    static unsigned char pool[2][LEVELRENDER_POOL_SIZE];
    int bad = 0;
    for (int kind = 0; kind < 3; kind++) {
        rng_state = 77;
        case_seed = 0;
        random_world();
        levelrender_no_lighting = false;
        lobj *l = &lobjs[0];
        l->flags = 0;
        levelrender_lobj_states[0].flags = LRS_ALPHA_MASK;
        effect_object *fx = W.fx[0].get();
        fx->bits = 0;
        item_types[0].mesh = (decltype(item_types[0].mesh))W.mesh[0].b;
        while (gr_cull_sphere(&l->centre, l->mesh->_unk30, 0) || gr_cull_bounding_box(&l->bbox_min, &l->bbox_max))
            case_seed++;
        int count[2], kept[2];
        for (int rust = 0; rust < 2; rust++) {
            memset(levelrender_entry_pool, 0, LEVELRENDER_POOL_SIZE);
            levelrender_entry_pool_cursor = levelrender_entry_pool;
            levelrender_attach_count = levelrender_opaque_count = levelrender_sort_count = 0;
            for (int i = 0; i < LEVELRENDER_POOL_SIZE / (int)kinds[kind].size + 50; i++) {
                log_len = 0;
                if (kind == 0)
                    SIDE(levelrender_add_lobj, l, 0);
                else if (kind == 1)
                    SIDE(levelrender_push_attachment, &item_types[0], W.ch[0].get(), &W.v, &W.m, 0, 0.5f);
                else if (rust)
                    RS(levelrender_add_effect_entry)(RS_POS(W.v), 1, 1, fx, 0, 0, NULL, 0);
                else
                    cpp_levelrender_add_effect_entry(W.v, 1, 1, fx, 0, 0, NULL, 0);
            }
            levelrender_entry **list = kind == 2 ? levelrender_sort_list : levelrender_attach_list;
            count[rust] = levelrender_attach_count + levelrender_opaque_count + levelrender_sort_count;
            int n = kinds[kind].original;
            kept[rust] = count[rust] >= n && (unsigned char *)list[n - 1] == levelrender_entry_pool + (n - 1) * kinds[kind].size
                         && list[n - 1]->type == (kind == 0 ? LRE_LOBJ : kind == 1 ? LRE_ATTACHMENT : LRE_EFFECT);
            memcpy(pool[rust], levelrender_entry_pool, LEVELRENDER_POOL_SIZE);
        }
        bool ok = kept[0] && kept[1] && count[0] == count[1] && count[0] == LEVELRENDER_POOL_SIZE / (int)kinds[kind].size
                  && !memcmp(pool[0], pool[1], LEVELRENDER_POOL_SIZE);
        bad += !ok;
        printf("entry pool, %s: Sum.exe holds %d; kept cpp %d, rust %d; entry %d %s; %s\n", kinds[kind].kind, kinds[kind].original,
               count[0], count[1], kinds[kind].original, kept[0] && kept[1] ? "kept" : "LOST", ok ? "ok" : "FAILED");
    }
    return bad;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 77000;
    unsigned long seed = argc > 2 ? strtoul(argv[2], NULL, 0) : 1;
    int only = argc > 3 ? atoi(argv[3]) : -1;
    for (const range &r : ranges)
        image_size += r.n;
    for (image *s : { &start, &after_cpp, &after_rs })
        s->b = (unsigned char *)malloc(image_size);
    static char log_cpp[sizeof call_log];
    static long calls[RS_RENDER_SCENE_COUNT], diffs[RS_RENDER_SCENE_COUNT];
    long total = pool_test();
    int shown = 0;
    for (long c = 0; c < cases; c++) {
        int f = only >= 0 ? only : (int)(c % RS_RENDER_SCENE_COUNT);
        rng_state = (seed * 0x9e3779b97f4a7c15ull) ^ ((uint64_t)(c + 1) * 0xd1342543de82ef95ull);
        for (int i = 0; i < 4; i++)
            rnd();
        case_seed = ((uint64_t)rnd() << 32) | rnd();
        random_world();
        args x;
        x.i = rnd_in(NL);
        x.j = rnd_in(NREC);
        x.k = one_in(3) ? 4 : one_in(3) ? 6 : 0;
        x.n = rnd_in(NSET + 1);
        x.x = rnd_in(800) - 60;
        x.y = rnd_in(600) - 60;
        x.h = rnd_in(200);
        x.a = one_in(4) ? 0.0f : rnd_float(-5, 60);
        x.b = one_in(4) ? 0.0f : rnd_float(-5, 60);
        x.c = rnd_float(0, 1);
        x.d = rnd_float(0, 1);
        x.flag = rnd_in(2);
        x.ch = W.ch[rnd_in(NCH)].get();
        take(&start);
        log_len = 0;
        call_log[0] = 0;
        new_n = tf_calls = tf_layer_next = 0;
        long long r1 = call(f, false, x);
        take(&after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        put(&start);
        log_len = 0;
        call_log[0] = 0;
        new_n = tf_calls = tf_layer_next = 0;
        unsigned long long differs0 = glue_differs;
        long long r2 = call(f, true, x);
        take(&after_rs);
        calls[f]++;
        const char *what = NULL;
        bool bad = false;
        if (r1 != r2) {
            what = "the result";
            bad = true;
        } else if (!same(&what))
            bad = true;
#ifndef RS_CHECK_GLUE
        else if (strcmp(log_cpp, call_log)) {
            what = "the call log";
            bad = true;
        }
#endif
        if (glue_differs != differs0) {
            what = "the check mode's own comparison";
            bad = true;
        }
        if (bad) {
            diffs[f]++;
            total++;
            if (shown < 25 && diffs[f] <= 3) {
                shown++;
                printf("DIFF %s case %ld: %s (results %llx %llx)\n", fn_names[f], c, what, (unsigned long long)r1, (unsigned long long)r2);
                if (!strcmp(what, "the call log")) {
                    size_t i = 0;
                    while (log_cpp[i] == call_log[i])
                        i++;
                    i = i > 60 ? i - 60 : 0;
                    printf("  cpp ...%.200s\n  rs  ...%.200s\n", log_cpp + i, call_log + i);
                }
            }
        }
    }
    for (int f = 0; f < RS_RENDER_SCENE_COUNT; f++)
        if (calls[f])
            printf("  %-40s %ld calls  %ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("render_scene difftest total (seed %lu): %ld cases, %ld differences\n", seed, cases, total);
    return total ? 1 : 0;
}
