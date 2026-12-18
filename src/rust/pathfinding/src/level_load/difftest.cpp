// The level_load module's differential test (Rust port round 10, 2026-12-18; tools/rust-level_load-difftest.mjs,
// src/rust/notes/level_load.md). Not original code, not part of the game.
//
// Linked: the units game/s3d.cpp, game/unnamed_alt_textures_0x4aac10.cpp and game/unnamed_frame_0x4323e0.cpp (the C++
// reference bodies), the glue modern/rust_level_load.cpp in check mode, the Rust, the real allocator and string pool
// (vsdk/memory.cpp, vsdk/stringpool.cpp); everything else is a stand-in below. The stand-in File reads and writes memory;
// the level files are made up here (no game file is used).
//
// What is compared:
//  1. whole levels through the glue's own check mode (the public level_load_s3d, level_page_in_textures, level_free_s3d),
//     one after another without clearing the pool, so each starts on the last one's bytes; cut-off files too;
//  2. the same loads with the Rust's world calls made for real (as --rust runs), against the C++'s calls;
//  3. the write half of the readers, which nothing in the game reaches: the bytes written by both;
//  4. the readers one by one, the colour record included (no game level has one);
//  5. the alternate texture table, its lookups and its release;
//  6. the frame unit: every function over random states, input, screens, multiplayer records and file lists.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "vsdk/os/console.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/os.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/parse/parse.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/snd/snd.h"
#include "vsdk/ui/ui.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multiendgame.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/level_load_rust.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

extern "C" void level_load_test_totals(unsigned long long *checks, unsigned long long *diffs, unsigned long long *levels);
extern "C" unsigned long long level_load_test_diffs(int f);
extern bool input_debug_key_seen;
extern char game_status_message[128];
extern int frame_last_mouse_x, frame_last_mouse_y;
void lmap_reset_all();
void lmap_off_all();
// s3d.cpp's readers (no public declaration)
void s3d_read_geometry(s3d_level *level, s3d_geometry *g, File *f);
void s3d_read_meshes(s3d_level *level, lobj *mesh, File *f);
void s3d_read_vertex_set(s3d_level *level, s3d_vertex_set *rec, File *f);
void s3d_read_navpoint(s3d_level *level, s3d_navpoint *np, File *f);
void s3d_read_named_path(s3d_level *level, s3d_named_path *rec, File *f);
void s3d_read_light(s3d_light *rec, File *f);
void s3d_read_vis_set(s3d_level *level, s3d_vis_set *rec, File *f);
void s3d_read_texture_names(s3d_level *level, File *f);
bool s3d_read_header(s3d_level *level, File *f);
int s3d_read_door(s3d_level *level, File *f, door_info *door);
void s3d_read_color_record(File *f, s3d_color_record *rec);
int s3d_read_textured_record(File *f, s3d_textured_record *rec);
int s3d_read_textured_records(File *f, s3d_textured_record *recs, unsigned int count);
int s3d_read_face(File *f, s3d_face *face);
int s3d_read_faces(File *f, s3d_face *faces, int count);
int s3d_read_mesh_ref(File *f, lobj *mesh, lobj_face *ref);
int s3d_read_mesh_refs(File *f, lobj *mesh, lobj_face *refs, unsigned int count);
int s3d_read_box(File *f, s3d_box *box);
int s3d_read_boxes(File *f, s3d_box *boxes, unsigned int count);

// ---- Random numbers -----------------------------------------------------------------------------------------------------------
static unsigned long long rs_state = 1;
static unsigned rnd()
{
    rs_state ^= rs_state << 13;
    rs_state ^= rs_state >> 7;
    rs_state ^= rs_state << 17;
    return (unsigned)(rs_state >> 16);
}
static int rn(int n) { return (int)(rnd() % (unsigned)n); }
static bool chance(int pct) { return rn(100) < pct; }
static float rf()
{
    switch (rn(12)) {
    case 0: return 0.0f;
    case 1: return -0.0f;
    case 2: return 1.0f;
    case 3: return -1.0f;
    case 4: return rn(2000) * 0.001f;
    default: return (rn(2000001) - 1000000) * 0.001f;
    }
}

// The world's own answers: a second stream, restarted for each side of a live comparison.
static unsigned long long world = 99;
static unsigned wr()
{
    world = world * 6364136223846793005ull + 1442695040888963407ull;
    return (unsigned)(world >> 33);
}
static int wn(int n) { return (int)(wr() % (unsigned)n); }

// ---- The world log (the live comparison) ------------------------------------------------------------------------------------------
static unsigned long long wlog = 1469598103934665603ull, wcalls;
static void wadd(const void *p, size_t n)
{
    for (size_t i = 0; i < n; i++)
        wlog = (wlog ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
}
static void wl(const char *what, int n, ...)
{
    wcalls++;
    wadd(what, strlen(what));
    va_list ap;
    va_start(ap, n);
    while (n-- > 0) {
        int v = va_arg(ap, int);
        wadd(&v, 4);
    }
    va_end(ap);
}
static void wls(const char *s) { wadd(s ? s : "~", s ? strlen(s) + 1 : 1); }

static int failures, logged;
static void fail(const char *fmt, ...)
{
    failures++;
    if (logged++ < 25) {
        va_list ap;
        va_start(ap, fmt);
        printf("DIFF ");
        vprintf(fmt, ap);
        printf("\n");
        va_end(ap);
    }
}
void exp_log(const char *fmt, ...)
{
    char b[4096];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (strstr(b, "differs") && logged++ < 25)
        printf("%s\n", b);
}

// ---- The stand-in File ---------------------------------------------------------------------------------------------------------------
struct blob {
    unsigned char *p;
    int n, cap;
    void clear() { n = 0; }
    void put(const void *d, int k)
    {
        if (n + k > cap) {
            cap = (n + k) * 2 + 1024;
            p = (unsigned char *)realloc(p, cap);
        }
        memcpy(p + n, d, k);
        n += k;
    }
    void i(int v) { put(&v, 4); }
    void h(int v) { short s = (short)v; put(&s, 2); }
    void b(int v) { unsigned char c = (unsigned char)v; put(&c, 1); }
    void f(float v) { put(&v, 4); }
    void s(const char *t)
    {
        int k = (int)strlen(t);
        h(k);
        put(t, k);
    }
    void v3() { f(rf()); f(rf()); f(rf()); }
};
static blob disk;                  // the one file there is ("missing" does not open)
static struct { int mode, version, error, pos; bool used; blob *out; } slots[4];
static blob outs[4];
static int open_files;

File::File() { slot = -1; }
File::~File()
{
    if (slot >= 0)
        close();
}
int File::open(const char *name, int mode, int path)
{
    if (!_stricmp(name, "missing.s3d") || path != PATH_ANY)
        return -4;
    for (int i = 0; i < 4; i++)
        if (!slots[i].used) {
            slots[i].used = true;
            slots[i].mode = mode;
            slots[i].version = slots[i].error = slots[i].pos = 0;
            outs[i].clear();
            slots[i].out = &outs[i];
            slot = i;
            open_files++;
            return 0;
        }
    return -6;
}
int File::close()
{
    int e = slots[slot].error;
    slots[slot].used = false;
    slot = -1;
    open_files--;
    return e;
}
int File::check_flags(int mask) { return slots[slot].mode & mask; }
bool File::check_version(int v) { return slots[slot].version >= v; }
int File::get_version() { return slots[slot].version; }
void File::set_version(int v) { slots[slot].version = v; }
int File::error() { return slots[slot].error; }
int File::seek(int pos, int origin)
{
    slots[slot].pos = (origin == 1 ? slots[slot].pos : 0) + pos;
    return 0;
}
int File::read(void *buf, int len, int, int)
{
    int left = disk.n - slots[slot].pos;
    int k = len < left ? len : left;
    if (k < 0)
        k = 0;
    if (len > 0)
        memset(buf, 0, len);
    if (k > 0)
        memcpy(buf, disk.p + slots[slot].pos, k);
    slots[slot].pos += k;
    if (k < len)
        slots[slot].error = -1;
    return k;
}
#define RD(T) T v; read(&v, sizeof v, 0, 0); return v
int File::read_int(int, int) { RD(int); }
short File::read_int16(int, short) { RD(short); }
float File::read_float(int, float) { RD(float); }
void File::read_vector(vector3 *v, int, const vector3 *def)
{
    if (def != &file_zero_vector)
        fail("read_vector: the default");
    read(v, 12, 0, 0);
}
void File::read_quaternion(quaternion *q, int, const quaternion *def)
{
    if (def != &file_identity_quaternion)
        fail("read_quaternion: the default");
    read(q, 16, 0, 0);
}
void File::read_string_buf(char *buf, int max, int, const char *)
{
    unsigned short len;
    read(&len, 2, 0, 0);
    if (len < max) {
        if (len)
            read(buf, len, 0, 0);
        buf[len] = 0;
        return;
    }
    read(buf, max - 1, 0, 0);
    buf[max - 1] = 0;
    for (int skip = len - max + 1; skip > 0; skip--) {
        char c;
        read(&c, 1, 0, 0);
    }
}
static void put(File *f, const void *p, int n) { slots[f->slot].out->put(p, n); }
void File::write_int(int v) { put(this, &v, 4); }
void File::write_quaternion(const quaternion *q) { put(this, q, 16); }
void File::write_string(const char *s, int len)
{
    short n = (short)(len < 0 ? (int)strlen(s) : len);
    put(this, &n, 2);
    put(this, s, n);
}
#define SYNC(v, n) do { if (check_flags(1)) read(v, n, 0, 0); else put(this, v, n); } while (0)
void File::sync_bytes(void *buf, int len, int) { SYNC(buf, len); }
void File::sync_float(float *v, int, float) { SYNC(v, 4); }
void File::sync_int(int *v, int, int) { SYNC(v, 4); }
void File::sync_uint(unsigned int *v, int, unsigned int) { SYNC(v, 4); }
void File::sync_int16(short *v, int, short) { SYNC(v, 2); }
void File::sync_uint16(ushort *v, int, ushort) { SYNC(v, 2); }
void File::sync_uint8(ubyte *v, int, ubyte) { SYNC(v, 1); }
void File::sync_matrix(matrix *m, int, const matrix *) { SYNC(m, 36); }
void File::sync_quaternion(quaternion *q, int, const quaternion *) { SYNC(q, 16); }
void File::sync_vector(vector3 *v, int, const vector3 *) { SYNC(v, 12); }
void File::sync_string_buf(char *buf, int size, int, const char *)
{
    if (check_flags(1))
        read_string_buf(buf, size, 0, 0);
    else
        write_string(buf, -1);
}
void file_sync_vector_array(File *f, vector3 *v, int n, int, const vector3 *)
{
    for (int i = 0; i < n; i++)
        f->sync_vector(&v[i], 0, NULL);
}
void file_sync_float_pair_array(File *f, vector2 *v, int n, int, const vector2 *)
{
    for (int i = 0; i < n; i++)
        f->sync_bytes(&v[i], 8, 0);
}
void file_sync_int16_array(File *f, short *v, int n)
{
    for (int i = 0; i < n; i++)
        f->sync_int16(&v[i], 0, 0);
}
vector3 file_zero_vector(0, 0, 0), vector3_zero(0, 0, 0);
vector2 vector2_zero(0, 0);
quaternion file_identity_quaternion(0, 0, 0, 1);
matrix file_default_matrix;

// ---- The stand-in TextFile (one text) ---------------------------------------------------------------------------------------------------
static char table_text[1 << 16];
static char *tcur;
static int text_opens, text_closes;
static void skip()
{
    while (*tcur && *tcur <= ' ')
        tcur++;
}
TextFile::TextFile() {}
TextFile::~TextFile() {}
int TextFile::Open(const char *name, int path)
{
    text_opens++;
    if (strcmp(name, "alt_textures.tbl") || path != 9999999)
        fail("TextFile::Open %s %d", name, path);
    tcur = table_text;
    return table_text[0] ? 0 : -4;
}
void TextFile::Close() { text_closes++; }
int TextFile::AtEnd()
{
    skip();
    return *tcur == 0;
}
bool TextFile::Peek(const char *s)
{
    skip();
    return _strnicmp(tcur, s, strlen(s)) == 0;
}
bool TextFile::Accept(const char *s)
{
    if (!Peek(s))
        return false;
    tcur += strlen(s);
    return true;
}
void TextFile::Expect(const char *s)
{
    if (!Accept(s))
        fail("TextFile::Expect %s at %.20s", s, tcur);
}
int TextFile::ParseString(char *dest, int size, char, char)
{
    skip();
    int n = 0;
    while (*tcur > ' ') {
        if (n < size - 1)
            dest[n++] = *tcur;
        tcur++;
    }
    dest[n] = 0;
    return n;
}
void TextFile::GetPosition(TextFilePosition *p) { p->line = 1; p->cursor = tcur; }
void TextFile::SetPosition(TextFilePosition *p) { tcur = p->cursor; }

// ---- The other stand-ins -----------------------------------------------------------------------------------------------------------------
void DebugError(const char *file, int line, const char *msg)
{
    printf("DebugError %s %d %s\n", file, line, msg);
    exit(4);
}
console_command::console_command(const char *, const char *, void (*)()) {}
GameTimer::GameTimer() { value = 0x1234; }
void GameTimer::invalidate() { value = -1; }
RealtimeTimer::RealtimeTimer() { value = 0; }
static bool timer_valid, timer_elapsed;
bool RealtimeTimer::valid() { return timer_valid; }
bool RealtimeTimer::elapsed() { return timer_elapsed; }
lobj::lobj() { memset(layers, 0xff, 4); }
int lobj::get_layer_n(int n) { return layers[n]; }
void lobj::set_layer_n(int n, int v) { layers[n] = (signed char)v; }
s3d_geom_block::s3d_geom_block() { clear(); }
s3d_geom_block::~s3d_geom_block() {}
void s3d_geom_block::clear() { _unk04 = NULL; _unk08 = _unk0c = _unk10 = 0; _unk00 = NULL; }
void s3d_geom_block::read(File *f)
{
    f->read(&_unk08, 4, 0, 0);
    f->read(&_unk0c, 4, 0, 0);
    f->read(&_unk10, 4, 0, 0);
    if (_unk08) {
        _unk04 = new ubyte[_unk08 * 12];
        f->read(_unk04, _unk08 * 12, 0, 0);
    }
    if (_unk10) {
        _unk00 = new ushort[_unk10];
        f->read(_unk00, _unk10 * 2, 0, 0);
    }
}
void vector3_perp(vector3 *out, const vector3 *a, const vector3 *b, const vector3 *c)
{
    out->x = (b->y - a->y) * (c->z - b->z) - (b->z - a->z) * (c->y - b->y);
    out->y = (b->z - a->z) * (c->x - b->x) - (b->x - a->x) * (c->z - b->z);
    out->z = (b->x - a->x) * (c->y - b->y) - (b->y - a->y) * (c->x - b->x);
}
void vector3::normalize() { x *= 0.5f; y *= 0.25f; z *= 0.125f; }
quaternion::quaternion(const matrix *m) { x = m->rvec.x; y = m->uvec.y; z = m->fvec.z; w = m->rvec.y; }
void quaternion::to_matrix_b(matrix *m) const
{
    m->rvec = vector3(x, y, z);
    m->uvec = vector3(w, x, y);
    m->fvec = vector3(z, w, x);
}
int name_ptr_stricmp_compare(const void *a, const void *b) { return _stricmp(*(const char *const *)a, *(const char *const *)b); }

int arg_type_next;
unsigned int arg_type;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
char string_buffer[4096];
void process_command(int t)
{
    wl("process_command", 1, t);
    arg_type = arg_type_next;
}
void print_to_console(const char *s, int f) { wl("print", 1, f); wls(s); }
int font_small = 3, path_root = 7, path_maps_levels = 11, gameplay_no_render_60a630, resolution_index, game_mouse_z;
float fps = 60.0f;
int gr_info_total_time, gr_info_point_rotation_time, gr_info_backface_time, gr_info_zsort_time, gr_info_smooth_lighting_time,
    gr_info_polygon_time, gr_info_everything_else_time;
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3), gr_string_mode(3, 2, 3, 3, 0, 3), gr_mode_ui_bitmap(1, 1, 0, 3, 0, 3),
    gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr__Screen gr_screen;
unsigned int player_input[3];
static mp_player *mp_store;
mp_player *mp_local_player;

void effects_reset_level() { wl("effects_reset_level", 0); }
bool progress_update(int f) { wl("progress_update", 1, f); return wn(2) != 0; }
int bm_load(const char *n, int p, int f) { wl("bm_load", 2, p, f); wls(n); return wn(500); }
int bm_create(int f, int w, int h, void *d, void *pal, int a)
{
    wl("bm_create", 5, f, w, h, pal ? 1 : 0, a);
    wadd(d, w * h * 2);
    return wn(8) ? wn(500) : -1;
}
void gr_page_in(int b, int f) { wl("gr_page_in", 2, b, f); }
bool bm_has_alpha(int bm) { return bm % 3 == 0; }
int bm_get_data(int bm, void **d, void **p)
{
    wl("bm_get_data", 1, bm);
    *d = wn(2) ? (void *)&wlog : NULL;
    *p = NULL;
    return 5;
}
void bm_unlock(int b) { wl("bm_unlock", 1, b); }
void bm_release(int b) { wl("bm_release", 1, b); }
const char *bm_get_filename(int bm) { static char b[16]; sprintf(b, "bm%d", bm); return b; }
bool level_add_navpoint(s3d_navpoint *np) { wl("level_add_navpoint", 0); wls(np->name); wadd(&np->orient, 48); return true; }
void bm_get_dimensions(int bm, int *w, int *h) { wl("bm_get_dimensions", 1, bm); *w = wn(300); *h = wn(300); }

// The frame's world: some calls change the module's flags or call back into it, as the game's do.
static void meddle()
{
    if (wn(6) == 0)
        game_flags ^= 1 << wn(18);
    if (wn(8) == 0)
        game_is_paused();
    if (wn(12) == 0)
        game_pause_count_inc();
    if (wn(12) == 0)
        cursor_set_type(wn(20));
}
#define VOID0(name) void name() { wl(#name, 0); }
#define INT0(name, n) int name() { wl(#name, 0); return wn(n); }
VOID0(snd_unpause_all) VOID0(IncrementPauseCounter) VOID0(DecrementPauseCounter) VOID0(increase_animation_pause_counter)
VOID0(decrease_animation_pause_counter) VOID0(key_flush) VOID0(mouse_flush)
void snd_pause_all(int a, int b) { wl("snd_pause_all", 2, a, b); meddle(); }
void snd_do_frame() { wl("snd_do_frame", 0); meddle(); }
void gr_flip() { wl("gr_flip", 0); meddle(); }
void os_poll() { wl("os_poll", 0); meddle(); }
bool os_foreground() { wl("os_foreground", 0); return wn(3) != 0; }
void timer_wait(int ms) { wl("timer_wait", 1, ms); }
void gr_set_alpha_test(bool b) { wl("gr_set_alpha_test", 1, b); }
static int next_key;
int key_inkey() { wl("key_inkey", 0); int k = next_key; next_key = wn(3) ? 0 : wn(200); return k; }
int key_get_press_count(int k) { wl("key_get_press_count", 1, k); return wn(3) == 0; }
bool mouse_was_pressed(int b) { wl("mouse_was_pressed", 1, b); return wn(4) == 0; }
void gameseq_set_state(int s) { wl("gameseq_set_state", 1, s); meddle(); }
static int next_state;
int gameseq_get_state() { wl("gameseq_get_state", 0); return next_state; }
void mp_player_disconnected(int r, bool q) { wl("mp_player_disconnected", 2, r, q); meddle(); }
void multi_set_netgame_state(bool n) { wl("multi_set_netgame_state", 1, n); }
int ui_process(int k, bool f) { wl("ui_process", 2, k, f); meddle(); return wn(4) ? k : 0; }
INT0(interface_get_screen, 2)
INT0(gr_screen_width, 1600)
INT0(gr_screen_height, 1200)
int gr_get_font_height(int f) { wl("gr_get_font_height", 1, f); return wn(30); }
void gr_get_string_size(int *w, int *h, const char *s, int l, int f)
{
    wl("gr_get_string_size", 2, l, f);
    wls(s);
    *w = wn(300);
    *h = wn(40);
}
void gr_set_color(int r, int g, int b, int a) { wl("gr_set_color", 4, r, g, b, a); }
void gr_rect(int x, int y, int w, int h, gr::Mode m, float z) { wl("gr_rect", 6, x, y, w, h, (int)m.value, (int)(z * 16)); }
void gr_string(int x, int y, const char *s, int f, gr::Mode m) { wl("gr_string", 4, x, y, f, (int)m.value); wls(s); }
void gr_bitmap(int b, int x, int y, gr::Mode m) { wl("gr_bitmap", 4, b, x, y, (int)m.value); }
void gr_bitmap_stretched(int b, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode m)
{
    wl("gr_bitmap_stretched", 10, b, x, y, w, h, sx, sy, sw, sh, (int)m.value);
}
namespace gr { void reset_clip() { wl("reset_clip", 0); } }
int mouse_get_pos(int *x, int *y, int *z) { wl("mouse_get_pos", 0); *x = wn(1600); *y = wn(1200); *z = wn(5); return 0; }
void debug_noop_frame_end(int a, int b, int c) { wl("debug_noop_frame_end", 3, a, b, c); }
void gr_screenshot(const char *n, int f, int p) { wl("gr_screenshot", 2, f, p); wls(n); }
char *file_make_path(int p, const char *n, char *out) { sprintf(out, "C:\\game%d\\%s", p, n); return out; }
void file_find_files(file_find_list *list, int p, const char *pat, int f, void *cb)
{
    wl("file_find_files", 3, p, f, cb ? 1 : 0);
    wls(pat);
    list->next = list->prev = (file_find_node *)list;
    for (int n = wn(5); n > 0; n--) {
        file_find_node *e = (file_find_node *)calloc(1, sizeof *e);     // leaked, as the game's are
        switch (wn(6)) {
        case 0: strcpy(e->name, "screenshots"); break;
        case 1: strcpy(e->name, "screen"); break;
        case 2: strcpy(e->name, "screen99999999999"); break;
        case 3: strcpy(e->name, "screen12b"); break;
        // Half of them small, so that one number often follows another.
        default: sprintf(e->name, "screen%03d", wn(2) ? wn(4) : wn(1200)); break;
        }
        e->prev = list->prev;
        e->next = (file_find_node *)list;
        list->prev->next = e;
        list->prev = e;
    }
}
void get_key(int k) { wl("handler", 1, k); meddle(); }

// ---- The made-up level ----------------------------------------------------------------------------------------------------------------------
static const char *const mesh_names[] = {
    "wall01", "Carpet01-End02", "carpet01-end02-02", "Carpet01-End02-03", "Carpet01-End07", "Carpet01-End15", "Carpet01-End16",
    "Carpet01-Tile", "Carpet01-Tile17", "Carpet02-02", "Tapestry01-01-LCF", "Tapestry01-06-LCF", "Tapestry01-08-LCF",
    "Carpet03", "tapestry", "BLACKPOLY12", "shackfloor-black", "shackfloor-blac", "Sidewalk-3", "rubblepile02", "Rubblepile01a",
    "rubblepile03", "s1-sewer", "s1-sewe", "mosaic0", "mosaic1", "stalag-small-4", "Ocean3", "oceax", "",
    "a-name-of-more-than-thirty-one-characters-here" };
static const char *const nav_names[] = { "$npc01", "$NPC", "$hostile-2", "$hostil", "$player1", "$playe", "spot", "" };
static const char *const vis_names[] = { "$vis01", "$VIS-b", "set", "$vi" };
#define PICK(a) a[rn(sizeof a / sizeof a[0])]

static const char *level_name;
static int header_end, objects_end;      // offsets in the made-up file
static int now_round, now_damaged;
// to_cut: the file is cut short afterwards. The C++ itself crashes when a door read past the end (named path 0) is in a
// level without named paths, so such a level has one.
static void make_level(bool no_free_objects, bool to_cut)
{
    static const char *const names[] = { "masad.s3d", "lpalaceint02.s3d", "LPalaceInt02-b.s3d", "ionaext.s3d", "IONAEXT.S3D",
                                         "ionaext2.s3d" };
    blob &d = disk;
    d.clear();
    level_name = PICK(names);
    int version = chance(60) ? 0x10012 : chance(50) ? 0x10011 : 0x10013;
    int ng = rn(6) + 1, nm = chance(5) ? 0 : rn(12) + 1, nn = rn(8), nvs = rn(4), np = rn(to_cut ? 4 : 5) + (to_cut ? 1 : 0), nl = rn(4), nvis = rn(4), nd = rn(6),
        nlm = rn(4), nt = rn(5), ntx = rn(3), nc = rn(3);
    int gv[8], gf[8], gr_[8], refs = 0, bytes = 0, norms = 0, verts = 0, faces = 0;
    for (int g = 0; g < ng; g++) {
        gv[g] = chance(10) ? 0 : rn(20) + 3;
        gf[g] = gv[g] ? rn(15) : 0;
        gr_[g] = rn(3);
        norms += gv[g];
        faces += gf[g];
    }
    verts = norms;
    int mg[16];
    for (int m = 0; m < nm; m++) {
        mg[m] = rn(ng);
        refs += gf[mg[m]];
        bytes += gv[mg[m]] * 3;
    }
    int vsn[8], pn[8], visn[8], ints = nlm + nt;
    for (int i = 0; i < nvs; i++)
        verts += vsn[i] = rn(6);
    for (int i = 0; i < np; i++)
        verts += pn[i] = rn(5);
    for (int i = 0; i < nvis; i++)
        ints += visn[i] = nm ? rn(nm + 1) : 0;
    if (no_free_objects && nm && nvis)
        ints += nm - visn[0], visn[0] = nm;
    char tex[256];
    int tn = 0;
    for (int i = 0; i < nt; i++)
        tn += sprintf(tex + tn, "tex%d-%d.tga", i, rn(100)) + 1;
    if (chance(3))
        d.put("S3DX", 4);
    else
        d.put("S3DF", 4);
    int head[] = { version, ng, nm, nn, nvs, np, nl, nvis, nd, nlm, nt, ntx, faces + rn(3), refs + 1 + rn(3), norms + rn(3),
                   verts + rn(3), ints + rn(3), bytes ? bytes + rn(3) : rn(2), tn + rn(4), nc };
    d.put(head, sizeof head);
    d.v3();
    header_end = d.n;
    d.i(tn);
    d.put(tex, tn);
    for (int i = 0; i < nlm; i++) {
        int w = 1 << rn(4), h = 1 << rn(4);
        d.h(w);
        d.h(h);
        for (int k = 0; k < w * h; k++)
            d.h(rnd());
    }
    for (int g = 0; g < ng; g++) {
        char n[40];
        sprintf(n, "geom%d", g);
        d.s(n);
        d.i(rn(100));
        d.i(gv[g]);
        d.i(gf[g]);
        d.i(gr_[g]);
        d.v3();
        d.f(rf());
        for (int k = 0; k < gv[g] * 8; k++)
            d.f(rf());
        for (int k = 0; k < gv[g]; k++)
            d.h(rn(5) - 1);
        for (int k = 0; k < gf[g]; k++) {
            d.h(rnd());
            d.h(rn(gv[g]));
            d.h(rn(gv[g]));
            d.h(rn(gv[g]));
            d.v3();
        }
        for (int k = 0; k < gr_[g]; k++)
            d.i(rnd());
    }
    for (int g = 0; g < ng; g++) {
        int a = rn(3), b = rn(4);
        d.i(a);
        d.i(rn(9));
        d.i(b);
        for (int k = 0; k < a * 12 + b * 2; k++)
            d.b(rnd());
    }
    for (int m = 0; m < nm; m++) {
        int g = mg[m];
        d.s(PICK(mesh_names));
        d.s("material");
        d.i(g);
        bool lit = chance(50), plain = chance(20);
        for (int k = 0; k < gf[g]; k++) {
            if (version < 0x10012)
                for (int j = 0; j < 6; j++)
                    d.f(rf());
            d.h(nt && !plain ? rn(nt + 1) : 0);
            d.i(lit ? rn(1000) : chance(90) ? -1 : 0x800000 + rn(99));
            d.h(rnd());
        }
        for (int k = 0; k < gv[g] * 3; k++)
            d.b(rnd());
        // The reader looks at the first face's lightmap also when there is no face: what it finds there is the next
        // object's, or never written; both sides read the same byte, so the file only has to match what they do. Keep
        // the two in step by giving an object without faces no boxes: possible only when that byte is negative, so a
        // faceless object's boxes (count 0) are empty either way.
        if (version >= 0x10012 && gf[g] && lit)
            for (int k = 0; k < gf[g] * 6; k++)
                d.f(rf());
        d.v3();
        float o[9] = { 1, 0, 0, 0, 1, 0, 0, 0, 1 };
        if (chance(50))
            o[rn(9)] += (rn(13) - 6) * 0.0075f;
        if (chance(10))
            o[rn(9)] = rf();
        d.put(o, sizeof o);
        d.v3();
        d.v3();
        d.v3();
        d.i(rn(8) - 1);
        d.i(rnd() & ~(chance(60) ? 1 : 0));
    }
    objects_end = d.n;
    for (int i = 0; i < nvs; i++) {
        d.i(vsn[i]);
        d.i(rnd());
        d.i(rnd());
        for (int k = 0; k < vsn[i]; k++)
            d.v3();
    }
    for (int i = 0; i < nn; i++) {
        d.s(PICK(nav_names));
        d.v3();
        d.f(rf());
        d.v3();
    }
    for (int i = 0; i < np; i++) {
        char n[40];
        sprintf(n, "path%c%d", 'z' - i, rn(3));
        d.s(n);
        d.i(rnd());
        d.i(pn[i]);
        for (int k = 0; k < pn[i]; k++)
            d.v3();
    }
    for (int i = 0; i < nd; i++) {
        d.i(rn(50));
        d.h(np && chance(70) ? rn(np) : -1);
        d.h(rnd());
        d.f(rf());
        for (int k = 0; k < 14; k++)
            d.f(rf());
    }
    for (int i = 0; i < nl; i++) {
        d.i(rn(5));
        for (int k = 0; k < 4 + 3 + 8; k++)
            d.f(rf());
        d.i(rnd());
        d.f(rf());
        d.i(nt ? rn(nt + 1) - 1 : -1);
    }
    for (int i = 0; i < nvis; i++) {
        bool all = no_free_objects && i == 0;
        d.s(all ? "$vis-all" : PICK(vis_names));
        d.i(visn[i]);
        for (int k = 0; k < visn[i]; k++)
            d.i(all ? k : rn(nm));
    }
    for (int i = 0; i < nc; i++) {
        d.f(rf());
        d.f(rf());
        d.f(rf());
        d.i(rnd());
    }
    for (int i = 0; i < ntx; i++) {
        d.i(rn(20));
        for (int k = 0; k < 4; k++)
            d.f(rf());
        d.s(chance(60) ? "water.tga" : "");
        int n = rn(9);
        d.i(n);
        for (int k = 0; k < n; k++)
            d.f(rf());
    }
}

// ---- The tests ------------------------------------------------------------------------------------------------------------------------------
static unsigned char *pool_copy;
static int loads, cut, live, writes;

static void restart_world(unsigned long long s)
{
    world = s;
    wlog = 1469598103934665603ull;
    wcalls = 0;
}

static void write_half()
{
    s3d_level *l = &level_s3d;
    // Not below 0x10012: there s3d_read_mesh_ref writes two corners it never set (stack bytes; notes).
    for (int version = 0x10012; version <= 0x10013; version++) {
        blob a = { 0 }, b = { 0 };
        for (int side = 0; side < 2; side++) {
            File f;
            f.open("out.s3d", 2, PATH_ANY);
            f.set_version(version);
#define BOTH(name, args) if (side) rs_level_load_##name args; else name args
            for (int i = 0; i < l->num_geometry; i++)
                BOTH(s3d_read_geometry, (l, &l->geometry[i], &f));
            for (int i = 0; i < l->num_meshes; i++) {
                unsigned int keep = l->meshes[i].flags;
                BOTH(s3d_read_meshes, (l, &l->meshes[i], &f));
                f.sync_int((int *)&l->meshes[i].flags, 0, 0);
                l->meshes[i].flags = keep;
            }
            for (int i = 0; i < l->num_vertex_sets; i++)
                BOTH(s3d_read_vertex_set, (l, &l->vertex_sets[i], &f));
            for (int i = 0; i < l->num_navpoints; i++)
                BOTH(s3d_read_navpoint, (l, &l->navpoints[i], &f));
            for (int i = 0; i < l->num_named_paths; i++)
                BOTH(s3d_read_named_path, (l, &l->named_paths[i], &f));
            for (int i = 0; i < l->num_lights; i++)
                BOTH(s3d_read_light, (&l->lights[i], &f));
            for (int i = 0; i < l->num_vis_sets; i++)
                BOTH(s3d_read_vis_set, (l, &l->vis_sets[i], &f));
            for (int i = 0; i < l->num_textured; i++)
                BOTH(s3d_read_textured_record, (&f, &l->textured[i]));
            BOTH(s3d_read_texture_names, (l, &f));
            s3d_level copy;
            memcpy((void *)&copy, (void *)l, sizeof copy);
            BOTH(s3d_read_header, (&copy, &f));
            memset((void *)&copy, 0, sizeof copy);
            (side ? b : a).put(slots[f.slot].out->p, slots[f.slot].out->n);
        }
        if (a.n != b.n || memcmp(a.p, b.p, a.n)) {
            int o = 0;
            while (o < a.n && o < b.n && a.p[o] == b.p[o])
                o++;
            fail("write half, version %x: rs %d bytes cpp %d bytes, first at %d", version, b.n, a.n, o);
        }
        free(a.p);
        free(b.p);
        writes++;
    }
}

// One reader on random bytes, a record of fixed size, both sides from the same memory.
template <class T, class F> static void one(const char *name, int bytes, F run)
{
    disk.clear();
    for (int i = 0; i < bytes; i += 4)
        disk.f(rf());
    disk.n -= chance(25) ? rn(bytes < 24 ? bytes : 24) : 0;
    unsigned char start[sizeof(T)], a[sizeof(T)], b[sizeof(T)];
    for (size_t i = 0; i < sizeof start; i++)
        start[i] = (unsigned char)rnd();
    int r[2] = { 0, 0 };
    for (int side = 0; side < 2; side++) {
        unsigned char *m = side ? b : a;
        memcpy(m, start, sizeof start);
        File f;
        f.open("x", 1, PATH_ANY);
        f.set_version(0x10012);
        r[side] = run(side, &f, (T *)m);
    }
    if (memcmp(a, b, sizeof a) || r[0] != r[1])
        fail("%s alone: result rs %d cpp %d", name, r[1], r[0]);
}

static void readers()
{
    one<s3d_color_record>("s3d_read_color_record", 16, [](int s, File *f, s3d_color_record *t) {
        if (s) rs_level_load_s3d_read_color_record(f, t); else s3d_read_color_record(f, t);
        return 0;
    });
    one<door_info>("s3d_read_door", 68, [](int s, File *f, door_info *t) {
        return s ? rs_level_load_s3d_read_door(NULL, f, t) : s3d_read_door(NULL, f, t);
    });
    one<s3d_light>("s3d_read_light", 76, [](int s, File *f, s3d_light *t) {
        if (s) rs_level_load_s3d_read_light(t, f); else s3d_read_light(t, f);
        return 0;
    });
    one<s3d_face>("s3d_read_face", 20, [](int s, File *f, s3d_face *t) {
        return s ? rs_level_load_s3d_read_face(f, t) : s3d_read_face(f, t);
    });
    struct faces { s3d_face f[4]; };
    one<faces>("s3d_read_faces", 80, [](int s, File *f, faces *t) {
        return s ? rs_level_load_s3d_read_faces(f, t->f, 4) : s3d_read_faces(f, t->f, 4);
    });
    one<s3d_box>("s3d_read_box", 24, [](int s, File *f, s3d_box *t) {
        return s ? rs_level_load_s3d_read_box(f, t) : s3d_read_box(f, t);
    });
    struct boxes { s3d_box f[3]; };
    one<boxes>("s3d_read_boxes", 72, [](int s, File *f, boxes *t) {
        return s ? rs_level_load_s3d_read_boxes(f, t->f, 3) : s3d_read_boxes(f, t->f, 3);
    });
    struct refs { lobj_face f[4]; };
    one<refs>("s3d_read_mesh_refs", 32, [](int s, File *f, refs *t) {
        return s ? rs_level_load_s3d_read_mesh_refs(f, NULL, t->f, 4) : s3d_read_mesh_refs(f, NULL, t->f, 4);
    });
    // A whole header of small numbers.
    disk.clear();
    for (int i = 0; i < 20; i++)
        disk.i(rn(50));
    disk.v3();
    if (chance(30))
        disk.n -= rn(40);
    s3d_level h[2];
    bool ok[2];
    for (int side = 0; side < 2; side++) {
        memset((void *)&h[side], 0x5a, sizeof h[side]);
        File f;
        f.open("x", 1, PATH_ANY);
        ok[side] = side ? rs_level_load_s3d_read_header(&h[side], &f) : s3d_read_header(&h[side], &f);
    }
    if (ok[0] != ok[1] || memcmp((void *)&h[0], (void *)&h[1], sizeof h[0]))
        fail("s3d_read_header alone");
    memset((void *)h, 0, sizeof h);
}

static void level_round()
{
    gr_screen.mode = chance(50) ? 0x67 : 0x68;
    S3d_load_lightmaps = chance(75);
    mem_bytes_allocated = rn(1000);
    bool damaged = chance(8);
    now_damaged = damaged;
    make_level(chance(6), damaged);
    if (damaged) {
        // Cut inside the header the load stops; cut after the objects only the reads fail. Not between: an object whose
        // face references were not all read keeps stale texture numbers, and the C++ itself crashes on them.
        disk.n = chance(35) ? 4 + rn(header_end - 4) : objects_end + rn(disk.n - objects_end + 1);
        cut++;
    }
    const char *name = chance(3) ? "missing.s3d" : level_name;
    level_load_s3d(name, &level_s3d, 0x2d000);
    loads++;
    if (open_files)
        fail("a file left open after a load");
    // Every object in a $vis set: the deleted list's pointer stays (the original's); a real second delete would end the test.
    if (level_vis_base_built && !level_vis_base.count)
        level_vis_base.indices = NULL;
    if (level_s3d.flags & 1) {
        if (disk.n > 4 && chance(50))
            write_half();
        level_page_in_textures();
        lmap_off_all();
        lmap_reset_all();
        ccmd_lmap_off_handler();
        if (chance(50))
            ccmd_lmap_reset_handler();
        for (int i = 0; i < level_s3d.num_textured; i++) {
            ::operator delete(level_s3d.textured[i].weights);
            level_s3d.textured[i].weights = NULL;
        }
    }
    // (A load after a load without the release between would leak the names, as the original does; the $vis_base list is
    // the part that must be right then.)
    if (!(level_s3d.flags & 1))
        level_s3d.num_lightmaps = 0;       // a header cut short: the C++ would release lightmaps through a NULL list
    if (chance(85) || !(level_s3d.flags & 1))
        level_free_s3d(&level_s3d);
}

// The same load by each side with its world calls made: the calls, the result and the plain data must be the same.
static void live_round()
{
    now_damaged = 0;
    make_level(false, false);
    if (level_vis_base_built)
        level_free_s3d(&level_s3d);
    unsigned long long seed = rnd(), log[2], calls[2];
    int res[2], used[2];
    for (int side = 0; side < 2; side++) {
        memset(level_mempool.destination, 0, level_mempool.offset + 64);
        restart_world(seed);
        if (side) {
            File f;
            res[1] = rs_level_load_level_load_s3d(&f, level_name, &level_s3d, 0x2d000);
        } else
            res[0] = cpp_level_load_s3d(level_name, &level_s3d, 0x2d000);
        used[side] = level_mempool.offset;
        if (level_s3d.flags & 1)
            side ? rs_level_load_level_page_in_textures() : cpp_level_page_in_textures();
        side ? rs_level_load_level_free_s3d(&level_s3d) : cpp_level_free_s3d(&level_s3d);
        log[side] = wlog;
        calls[side] = wcalls;
    }
    if (log[0] != log[1] || calls[0] != calls[1] || res[0] != res[1] || used[0] != used[1])
        fail("live load: %llu / %llu calls, results %d / %d, pool %d / %d", calls[1], calls[0], res[1], res[0], used[1], used[0]);
    if (open_files)
        fail("live load: a file left open");
    live++;
}

static void alt_round()
{
    char *p = table_text;
    int nb = chance(4) ? 260 : rn(8);
    if (chance(5))
        *p = 0;
    else {
        for (int b = 0; b < nb; b++) {
            p += sprintf(p, "$Base: %s%d\n", chance(50) ? "Joseph" : "GUARD", rn(6));
            for (int s = rn(5); s > 0; s--) {
                p += sprintf(p, "+Textures: set%d", rn(5));
                for (int t = rn(8); t > 0; t--)
                    p += sprintf(p, " skin%d.tga", rn(1000));
                p += sprintf(p, "\n");
            }
        }
        if (chance(80))
            p += sprintf(p, "#End\n");
        if (p == table_text)
            strcpy(p, "\n");
    }
    int o = text_opens, c = text_closes;
    alt_textures_parse_table();
    if (text_opens - o != 2 || (text_closes - c) % 2)
        fail("alt table: %d opens, %d closes", text_opens - o, text_closes - c);
    for (int i = 0; i < 20; i++) {
        char base[32], name[32];
        int n;
        sprintf(base, "%s%d", chance(50) ? "JOSEPH" : "guard", rn(7));
        sprintf(name, "SET%d", rn(6));
        alt_textures_find(base, &n);
        alt_textures_find_entry(base, name);
    }
    alt_textures_free();
    if (chance(30))
        alt_textures_free();
}

static void frame_round()
{
    void (*const cmds[])() = { cmd_test_meshes_on_load, cmd_load_lightmaps, cmd_p3d_files, cmd_show_framerate, cmd_show_hud_info,
                               cmd_targa, cmd_net_stats, cmd_gr_info };
    calling_a_command_function = rn(2);
    doing_help_for_comand = rn(2);
    checking_status_for_command = rn(2);
    static const int args[] = { ARG_TRUE, ARG_FALSE, ARG_NONE, ARG_TRUE | ARG_FALSE, ARG_FALSE | ARG_NONE, ARG_STRING, 0 };
    arg_type_next = PICK(args);
    cmds[rn(8)]();
    // The frame's state
    game_flags = rnd() & 0x3ffff & ~(chance(70) ? 2 : 0) & ~(chance(70) ? 0x40 : 0) & ~(chance(50) ? 4 : 0);
    resolution_index = rn(5) - 1;
    cursor_visible = chance(80);
    frame_show_loading_icon = chance(30);
    frame_debug_flag_5fc01e = chance(50);
    Gamewide_show_framerate = chance(50);
    Gamewide_show_gr_info = chance(50);
    Print_screen_as_targa = chance(50);
    input_debug_key_seen = chance(50);
    gameplay_no_render_60a630 = chance(20);
    next_state = chance(60) ? 4 : rn(10);
    timer_valid = chance(40);
    timer_elapsed = chance(40);
    strcpy(game_status_message, chance(50) ? "Screenshot written to C:\\x" : chance(50) ? "SCREENSHOT written tX" : "Hello");
    fps = chance(50) ? 60.0f : rn(100000) * 0.013f;
    gr_info_total_time = chance(50) ? rn(5000) - 1000 : 0;
    gr_info_point_rotation_time = rnd();
    gr_info_backface_time = rn(5000);
    gr_info_zsort_time = rn(5000) - 2500;
    gr_info_smooth_lighting_time = rn(50000000);
    gr_info_polygon_time = rn(5000);
    gr_info_everything_else_time = rn(5000);
    mp_local_player = chance(70) ? mp_store : NULL;
    mp_store->flags = rnd();
    mp_store->type = chance(60) ? 10 : rn(12);
    static const int keys[] = { 0, 0xb7, 0x1001, 0x800e, 0x29, 0x8029, 0x1e, 0x1001 };
    switch (rn(14)) {
    case 0: case 1: case 2: case 3: FrameEnd(); break;
    case 4: case 5: next_key = PICK(keys); PollInputEvents(); break;
    case 6: next_key = PICK(keys); ui_poll_and_process(chance(80) ? get_key : NULL, chance(50)); break;
    case 7: game_pause(rn(2), rn(2)); break;
    case 8: game_unpause(); break;
    case 9: cursor_draw(rn(1600), rn(1200)); break;
    case 10: screenshot_save(); screenshot_debug_hook("x"); break;
    case 11: gameplay_load_cursors(); draw_loading_icon(); break;
    case 12: cursor_set_type(chance(50) ? cursor_target_bm : rn(500)); input_flush(); game_is_paused(); break;
    case 13:
        player_input[0] = rnd();
        script_disable_player_input();
        script_enable_player_input();
        game_pause_count_inc();
        game_pause_count_dec();
        break;
    }
}

// The frame functions with the Rust's world calls made, against the C++'s (as --rust runs them).
static void frame_live()
{
    struct st { int flags, count, cursor, lx, ly; unsigned input; int info[7]; } s0, s[2];
    int *const infos[7] = { &gr_info_total_time, &gr_info_point_rotation_time, &gr_info_backface_time, &gr_info_zsort_time,
                            &gr_info_smooth_lighting_time, &gr_info_polygon_time, &gr_info_everything_else_time };
    auto get = [&](st *x) {
        x->flags = game_flags; x->count = game_pause_count; x->cursor = cursor_type; x->lx = frame_last_mouse_x;
        x->ly = frame_last_mouse_y; x->input = player_input[0];
        for (int i = 0; i < 7; i++)
            x->info[i] = *infos[i];
    };
    get(&s0);
    unsigned long long seed = rnd(), log[2];
    int what = rn(6), key = chance(50) ? 0x1001 : 0xb7, r[2] = { 0, 0 };
    int a = rn(900), b = rn(900);
    unsigned char seen = chance(50);
    for (int side = 0; side < 2; side++) {
        restart_world(seed);
        game_flags = s0.flags;
        game_pause_count = s0.count;
        cursor_type = s0.cursor;
        for (int i = 0; i < 7; i++)
            *infos[i] = s0.info[i];
        player_input[0] = s0.input;
        input_debug_key_seen = seen;
        next_key = key;
        switch (what) {
        case 0: case 1: side ? rs_level_load_FrameEnd() : cpp_FrameEnd(); break;
        case 2: r[side] = side ? rs_level_load_ui_poll_and_process(get_key, true) : cpp_ui_poll_and_process(get_key, true); break;
        case 3: side ? rs_level_load_game_pause(a, b) : cpp_game_pause(a, b); break;
        case 4: side ? rs_level_load_game_unpause() : cpp_game_unpause(); break;
        case 5: side ? rs_level_load_cursor_draw(a, b) : cpp_cursor_draw(a, b); break;
        }
        get(&s[side]);
        log[side] = wlog;
    }
    if (log[0] != log[1] || r[0] != r[1] || memcmp(&s[0], &s[1], sizeof s[0]))
        fail("live frame function %d", what);
}

static LONG WINAPI crashed(EXCEPTION_POINTERS *e)
{
    printf("CRASH %08lx in round %d, level damaged: %d\n", e->ExceptionRecord->ExceptionCode, now_round, now_damaged);
    fflush(stdout);
    _exit(4);
}

int main(int argc, char **argv)
{
    SetUnhandledExceptionFilter(crashed);
    int rounds = argc > 1 ? atoi(argv[1]) : 2000;
    rs_state = (argc > 2 ? strtoull(argv[2], 0, 10) : 1) * 0x9e3779b97f4a7c15ull | 1;
    world = rs_state * 3;
    mp_store = (mp_player *)calloc(1, sizeof *mp_store);
    level_mempool.size = 1 << 20;      // the check copies the whole pool; the made-up levels are small
    for (int r = 0; r < rounds; r++) {
        now_round = r;
        level_round();
        if (r % 4 == 0)
            live_round();
        readers();
        if (r % 4 == 0)
            alt_round();
        for (int i = 0; i < 20; i++)
            frame_round();
        for (int i = 0; i < 5; i++)
            frame_live();
    }
    unsigned long long checks, diffs, levels;
    level_load_test_totals(&checks, &diffs, &levels);
    int idle = 0;
    for (int f = 0; f < LL_F_COUNT; f++)
        if (!rs_level_load_counters[f]) {
            printf("NOT RUN in Rust: function %d\n", f);
            idle++;
        }
    printf("%d loads (%d cut off, %llu compared whole), %d live loads, %d write passes; %llu compared calls, %llu differences; "
           "%d direct differences; %d functions never run in Rust\n",
           loads, cut, levels, live, writes, checks, diffs, failures, idle);
    fflush(stdout);
    _exit(diffs || failures ? 1 : idle ? 3 : 0);
}
