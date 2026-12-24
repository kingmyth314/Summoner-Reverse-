// The Rust port, round 10 (docs/future/rust-port.md, 2026-12-18): the glue of the module level_load (level loading and
// the frame unit: game/s3d.cpp, game/unnamed_alt_textures_0x4aac10.cpp, game/unnamed_frame_0x4323e0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_LEVEL_LOAD. Not original code.
// Notes: src/rust/notes/level_load.md.
//
// - The public names over the Rust (--rust) or over both (--rust-check); the File of level_load_s3d and the TextFile of
//   alt_textures_parse_table (destructors) are locals here, the bodies are the Rust's.
// - level_load_f_* (File), level_load_t_* (TextFile), level_load_r_* (reads and pure helpers): made in every mode.
// - level_load_w_* (the world) and level_load_h_* (the heap): made, or replayed in a comparison.
// - --rust-check, every function compared, the C++ first and for real:
//   * the C++'s world calls are recorded (the units' macros in level_load_rust.h), each with its arguments' hash, its
//     results and the module's flags after it; the state is written back; the Rust runs in replay mode: a world call is
//     compared with the C++'s next one, returns its results, and is not made; then the states are compared and the C++'s
//     stays.
//   * level_load_s3d: the whole level. The level pool (51 MB) is saved before, so the Rust starts from the same stale
//     bytes as the C++; the Rust opens and reads the same file again; every byte of the used pool, the level object, the
//     cursors, the string pool, the textured records' weights and the $vis_base list are compared.
//   * alt_textures_parse_table: the Rust parses the table a second time into arrays of its own, which are compared field
//     by field and deleted.
#ifdef RUST_LEVEL_LOAD
#ifndef RUST_LEVEL_LOAD_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/level_load.rs, the public names tools/retire-aliases/level_load.txt

#include <windows.h>
#include <new>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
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
#include "vsdk/snd/snd.h"
#include "vsdk/ui/ui.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/multiendgame.h"
#include "summoner/interface/interface.h"
#include "levelscripts/level_scripts.h"
#include "experimental/experimental.h"
#include "engine/rust/level_load_rust.h"
#define RG_SNAP_BYTES 4096
#include "engine/rust/rust_glue.h"

static_assert(GF_PAUSED == 4 && GF_MULTIPLAYER == 2 && GF_SCREENSHOT == 0x40 && GF_NO_FLIP == 0x8000 && GF_NO_INPUT == 0x10000,
              "level_load.rs: the game flags");
static_assert(KEY_LAPOSTRO == 0x29 && KEY_SYSRQ == 0xb7 && (KEY_SHIFTED | KEY_ESC) == 0x1001 && KEY_DEBUGGED == 0x8000 &&
              (KEY_DEBUGGED | KEY_BACKSPACE) == 0x800e, "level_load.rs: the keys");
static_assert(ARG_NONE == 1 && ARG_TRUE == 0x40 && ARG_FALSE == 0x80, "level_load.rs: the argument types");

// s3d.cpp's data without a public declaration
extern int s3d_vertex_cursor, s3d_cursor_22c4384, s3d_normal_cursor, s3d_cursor_22e43b4, s3d_short_cursor, s3d_byte_cursor,
    s3d_uv_cursor, s3d_mesh_face_cursor, s3d_cursor_22e4414, s3d_face_cursor, s3d_int_cursor;
extern RealtimeTimer game_status_message_timer;
extern char game_status_message[128];
extern bool input_debug_key_used, input_debug_key_seen;
extern int frame_last_mouse_x, frame_last_mouse_y;

static const char *const fn_names[LL_F_COUNT] = {
#define LL_NAME(id, name) name,
    LEVEL_LOAD_FUNCTIONS(LL_NAME)
#undef LL_NAME
};
// The functions with a public name of their own in the check build (the other ones are compared inside level_load_s3d).
RG_COUNTERS(LL_F_COUNT);
RG_MODULE(M, "level_load", LL_F_COUNT, fn_names, rs_level_load_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_LEVEL_LOAD_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static unsigned long long levels_compared, pool_bytes_compared, tables_compared;
static void report(const char *when)
{
    char extra[160];
    extra[0] = 0;
    if (check)
        _snprintf(extra, sizeof extra, "; %llu whole levels compared (%llu MB of the level pool), %llu table parses",
                  levels_compared, pool_bytes_compared >> 20, tables_compared);
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_level_load_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust level_load: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_level_load_level_loaded() {}
// The difftest's view of the comparisons.
extern "C" void level_load_test_totals(unsigned long long *checks, unsigned long long *diffs, unsigned long long *levels)
{
    *checks = *diffs = 0;
    for (int f = 0; f < LL_F_COUNT; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
    *levels = levels_compared;
}
extern "C" unsigned long long level_load_test_diffs(int f) { return fn_diffs[f]; }

// ---- The recorder -----------------------------------------------------------------------------------------------------------
#define LL_WORLD(X)                                                                                                      \
    X(effects_reset_level) X(progress_update) X(bm_load) X(bm_create) X(gr_page_in) X(bm_get_data) X(bm_unlock)          \
    X(bm_release) X(level_add_navpoint) X(printf) X(process_command) X(print_to_console) X(file_find_files)              \
    X(gr_screenshot) X(snd_pause_all) X(snd_unpause_all) X(IncrementPauseCounter) X(DecrementPauseCounter)               \
    X(increase_animation_pause_counter) X(decrease_animation_pause_counter) X(multi_set_netgame_state) X(os_foreground)  \
    X(os_poll) X(timer_wait) X(gr_set_alpha_test) X(key_inkey) X(key_get_press_count) X(mouse_was_pressed)               \
    X(gameseq_set_state) X(gameseq_get_state) X(mp_player_disconnected) X(key_flush) X(mouse_flush) X(ui_process)        \
    X(key_handler) X(gr_get_string_size) X(gr_get_font_height) X(gr_set_color) X(gr_rect) X(gr_string) X(gr_reset_clip)  \
    X(interface_get_screen) X(gr_screen_width) X(gr_screen_height) X(mouse_get_pos) X(debug_noop_frame_end) X(gr_flip)   \
    X(snd_do_frame) X(gr_bitmap) X(gr_bitmap_stretched) X(bm_get_dimensions)
enum {
#define LL_K(n) K_##n,
    LL_WORLD(LL_K)
#undef LL_K
    K_COUNT
};
static const char *const k_names[K_COUNT] = {
#define LL_K(n) #n,
    LL_WORLD(LL_K)
#undef LL_K
};
// The module's flags a world call can change (a callback, a state change): the replay applies them as the C++ saw them.
struct ll_watch {
    int flags, pause_count, cursor;
    unsigned int arg, input0;
    bool used, seen, visible, loading;
};
static void watch_get(ll_watch *x)
{
    memset(x, 0, sizeof *x);
    x->flags = game_flags;
    x->pause_count = game_pause_count;
    x->cursor = cursor_type;
    x->arg = arg_type;
    x->input0 = player_input[0];
    x->used = input_debug_key_used;
    x->seen = input_debug_key_seen;
    x->visible = cursor_visible;
    x->loading = frame_show_loading_icon;
}
static void watch_set(const ll_watch *x)
{
    game_flags = x->flags;
    game_pause_count = x->pause_count;
    cursor_type = x->cursor;
    arg_type = x->arg;
    player_input[0] = x->input0;
    input_debug_key_used = x->used;
    input_debug_key_seen = x->seen;
    cursor_visible = x->visible;
    frame_show_loading_icon = x->loading;
}
struct ll_entry {
    int kind;
    bool changed;                  // the call changed a watched flag: `after` is applied in the replay
    unsigned long long h;          // the arguments
    long long res;
    long long aux[3];
    ll_watch after;
};
enum { RM_OFF, RM_RECORD, RM_REPLAY };
static ll_entry *rec;
static int rec_n, rec_cap, rec_pos;
static int rec_mode = RM_OFF;
static bool rec_bad;               // the replay left the C++'s sequence: the first difference is noted, no more
static DWORD rec_thread;
static rg_check *rec_check;

static unsigned long long fnv(unsigned long long h, const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    for (size_t i = 0; i < n; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}
#define FNV0 1469598103934665603ull
static unsigned long long hi(unsigned long long h, long long v) { return fnv(h, &v, sizeof v); }
static unsigned long long hs(unsigned long long h, const char *s) { return s ? fnv(h, s, strlen(s) + 1) : hi(h, -1); }

// One world call: `live` says whether to make it. During a recorded call the recorder is off, so what the game does
// inside it (a callback into this module, another module's comparison) is not recorded.
struct ll_call {
    ll_entry *e;                   // record: this call's entry; replay: the C++'s entry (NULL: none)
    int index;                     // record: e's index (the array can move)
    bool live, recording;
    ll_watch before;
    ll_call(int kind, unsigned long long h) : e(NULL), index(-1), live(true), recording(false)
    {
        if (!check || rec_mode == RM_OFF || GetCurrentThreadId() != rec_thread)
            return;
        if (rec_mode == RM_RECORD) {
            if (rec_n == rec_cap) {
                rec_cap = rec_cap ? rec_cap * 2 : 4096;
                rec = (ll_entry *)realloc(rec, rec_cap * sizeof *rec);
            }
            index = rec_n++;
            memset(&rec[index], 0, sizeof *rec);
            rec[index].kind = kind;
            rec[index].h = h;
            e = &rec[index];
            recording = true;
            watch_get(&before);
            rec_mode = RM_OFF;
            return;
        }
        live = false;
        if (rec_bad)
            return;
        if (rec_pos >= rec_n || rec[rec_pos].kind != kind || rec[rec_pos].h != h) {
            rec_bad = true;
            if (rec_pos >= rec_n)
                rg_note(rec_check, " world call %d: rs %s, cpp none;", rec_pos, k_names[kind]);
            else
                rg_note(rec_check, " world call %d: rs %s(%016llx) cpp %s(%016llx);", rec_pos, k_names[kind], h,
                        k_names[rec[rec_pos].kind], rec[rec_pos].h);
            return;
        }
        e = &rec[rec_pos++];
    }
    ~ll_call()
    {
        if (recording) {
            ll_entry &r = rec[index];
            watch_get(&r.after);
            r.changed = memcmp(&r.after, &before, sizeof before) != 0;
            rec_mode = RM_RECORD;
        } else if (e && e->changed)
            watch_set(&e->after);
    }
    // The call's result: kept when recording, the C++'s when replaying.
    int result(int r)
    {
        if (recording)
            rec[index].res = r;
        else if (!live)
            return e ? (int)e->res : 0;
        return r;
    }
    void aux(int i, int *v)
    {
        if (recording)
            rec[index].aux[i] = *v;
        else if (!live && e)
            *v = (int)e->aux[i];
    }
    void aux_p(int i, void **v)
    {
        if (recording)
            rec[index].aux[i] = (long long)(size_t)*v;
        else if (!live)
            *v = e ? (void *)(size_t)e->aux[i] : NULL;
    }
};
// The deletes the Rust asked for in a replay (not made), and the blocks it gets for its heap allocations: the C++'s own,
// in order, so the pointers are the same on both sides.
static void *deleted[300];
static int num_deleted;
struct ll_block {
    void *p;
    size_t size;
    unsigned char *copy;           // what the C++ wrote
};
static ll_block *blocks;
static int num_blocks, cap_blocks, next_block;
static StringPool replay_names;    // the level's string pool after the C++

static bool replaying() { return check && rec_mode == RM_REPLAY && GetCurrentThreadId() == rec_thread; }

static gr::Mode mode_of(unsigned bits)
{
    gr::Mode m;
    memcpy(&m, &bits, sizeof bits);
    return m;
}

extern "C" {
// ---- File (made in every mode: the Rust's comparison reads the file a second time) ------------------------------------------
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_f_open(File *f, const char *name) { return f->open(name, 1, PATH_ANY); }
int level_load_f_close(File *f) { return f->close(); }
int level_load_f_error(File *f) { return f->error(); }
int level_load_f_check_flags(File *f, int mask) { return f->check_flags(mask); }
#endif
int level_load_f_check_version(File *f, int v) { return f->check_version(v); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_f_get_version(File *f) { return f->get_version(); }
void level_load_f_set_version(File *f, int v) { f->set_version(v); }
int level_load_f_seek(File *f, int pos, int origin) { return f->seek(pos, origin); }
#endif
int level_load_f_read(File *f, void *buf, int len) { return f->read(buf, len, 0, 0); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_f_read_int(File *f) { return f->read_int(0, 0); }
short level_load_f_read_int16(File *f) { return f->read_int16(0, 0); }
#endif
float level_load_f_read_float(File *f) { return f->read_float(0, 0); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_f_read_vector(File *f, vector3 *v) { f->read_vector(v, 0, &file_zero_vector); }
void level_load_f_read_quaternion(File *f, quaternion *q) { f->read_quaternion(q, 0, &file_identity_quaternion); }
#endif
void level_load_f_read_string_buf(File *f, char *buf, int max) { f->read_string_buf(buf, max, 0, 0); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_f_write_int(File *f, int v) { f->write_int(v); }
void level_load_f_write_quaternion(File *f, const quaternion *q) { f->write_quaternion(q); }
void level_load_f_write_string(File *f, const char *s, int len) { f->write_string(s, len); }
void level_load_f_sync_uint8(File *f, ubyte *v)
{
    f->sync_uint8(v, 0, 0);
#ifdef LEVEL_LOAD_PLANT_VERTEX_SET
    *v ^= 1;      // a planted fault for the acceptance runs (notes): only the check mode can see it
#endif
}
void level_load_f_sync_int16(File *f, short *v) { f->sync_int16(v, 0, 0); }
void level_load_f_sync_uint16(File *f, ushort *v) { f->sync_uint16(v, 0, 0); }
void level_load_f_sync_int(File *f, int *v) { f->sync_int(v, 0, 0); }
void level_load_f_sync_uint(File *f, unsigned int *v) { f->sync_uint(v, 0, 0); }
#endif
void level_load_f_sync_float(File *f, float *v) { f->sync_float(v, 0, 0); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_f_sync_vector(File *f, vector3 *v) { f->sync_vector(v, 0, &file_zero_vector); }
void level_load_f_sync_quaternion(File *f, quaternion *q) { f->sync_quaternion(q, 0, &file_identity_quaternion); }
void level_load_f_sync_matrix(File *f, matrix *m) { f->sync_matrix(m, 0, &file_default_matrix); }
#endif
void level_load_f_sync_string_buf(File *f, char *buf, int size) { f->sync_string_buf(buf, size, 0, 0); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_f_sync_bytes(File *f, void *buf, int len) { f->sync_bytes(buf, len, 0); }
#endif
void level_load_f_sync_vector_array(File *f, vector3 *v, int n) { file_sync_vector_array(f, v, n, 0, &file_zero_vector); }
void level_load_f_sync_pair_array(File *f, vector2 *v, int n) { file_sync_float_pair_array(f, v, n, 0, &vector2_zero); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_f_sync_int16_array(File *f, short *v, int n) { file_sync_int16_array(f, v, n); }
#endif

// ---- TextFile ---------------------------------------------------------------------------------------------------------------
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_t_open(TextFile *tf, const char *name) { return tf->Open(name, 9999999); }
void level_load_t_close(TextFile *tf) { tf->Close(); }
#endif
int level_load_t_accept(TextFile *tf, const char *s) { return tf->Accept(s); }
int level_load_t_peek(TextFile *tf, const char *s) { return tf->Peek(s); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_t_at_end(TextFile *tf) { return tf->AtEnd(); }
void level_load_t_expect(TextFile *tf, const char *s) { tf->Expect(s); }
#endif
void level_load_t_parse_string(TextFile *tf, char *buf, int size) { tf->ParseString(buf, size, '"', '"'); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_t_get_position(TextFile *tf, TextFilePosition *p) { tf->GetPosition(p); }
void level_load_t_set_position(TextFile *tf, TextFilePosition *p) { tf->SetPosition(p); }
#endif

// ---- Reads and pure helpers ---------------------------------------------------------------------------------------------------
void level_load_r_set_pool(int on) { set_current_mempool(on ? &level_mempool : NULL); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *level_load_r_pool_alloc(unsigned int size) { return level_mempool.allocate_in_mempool(size); }
char *level_load_r_names_add(StringPool *p, const char *s) { return p->Add(s); }
#endif
void level_load_r_geom_block_ctor(s3d_geom_block *p) { ::new ((void *)p) s3d_geom_block; }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_r_geom_block_read(s3d_geom_block *p, File *f) { p->read(f); }
#endif
void level_load_r_lobj_ctor(lobj *p) { ::new ((void *)p) lobj; }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int level_load_r_lobj_get_layer(lobj *p) { return p->get_layer_n(0); }
void level_load_r_lobj_set_layer(lobj *p, int layer) { p->set_layer_n(0, layer); }
#endif
void level_load_r_timer_ctor(GameTimer *p) { ::new ((void *)p) GameTimer; }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void level_load_r_timer_invalidate(GameTimer *p) { p->invalidate(); }
void level_load_r_perp(vector3 *out, const vector3 *a, const vector3 *b, const vector3 *c) { vector3_perp(out, a, b, c); }
void level_load_r_normalize(vector3 *v)
{
    v->normalize();
#ifdef LEVEL_LOAD_PLANT_NORMAL
    v->x += 0.001f;   // a planted fault for the acceptance runs (notes): GrTrace's level records hold the face normals
#endif
}
void level_load_r_quat_to_matrix(const quaternion *q, matrix *m) { q->to_matrix_b(m); }
#endif
void level_load_r_quat_from_matrix(quaternion *q, const matrix *m)
{
    quaternion t(m);
    *q = t;
}
int level_load_r_bm_has_alpha(int bm) { return bm_has_alpha(bm); }
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *level_load_r_bm_get_filename(int bm) { return bm_get_filename(bm); }
#endif
int level_load_r_gr_mode() { return gr_screen.mode; }
// The CRT's qsort with the original comparator: doors without a path all have the name "", and the order of equal
// names is the algorithm's.
void level_load_r_sort_names(s3d_door_name *p, int n) { qsort(p, n, sizeof(s3d_door_name), name_ptr_stricmp_compare); }
void level_load_r_error(int line, const char *msg)
{
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\s3d\\s3d.cpp", line, msg);
}
void level_load_r_make_path(int path, const char *name, char *out) { file_make_path(path, name, out); }
int level_load_r_status_showing() { return game_status_message_timer.valid() && !game_status_message_timer.elapsed(); }
void level_load_r_format_fps(char *buf) { sprintf(buf, "FPS=%3.1f", fps); }
int level_load_r_mp_local(unsigned int *flags, int *type)
{
    if (!mp_local_player)
        return 0;
    *flags = mp_local_player->flags;
    *type = mp_local_player->type;
    return 1;
}

// ---- The heap -----------------------------------------------------------------------------------------------------------------
// While the level pool is the current one the allocation is the pool's, in both modes.
void *level_load_h_new_array(size_t size)
{
    if (!replaying() || get_current_mempool() != NULL)
        return ::operator new[](size);
    if (next_block < num_blocks && blocks[next_block].size == size)
        return blocks[next_block++].p;
    rg_note(rec_check, " allocation %d: rs %llu bytes, cpp %llu;", next_block, (unsigned long long)size,
            next_block < num_blocks ? (unsigned long long)blocks[next_block].size : 0ull);
    next_block = num_blocks;
    return calloc(1, size ? size : 1);      // a difference already: lost
}
#ifndef RUST_LEVEL_LOAD_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *level_load_h_new(size_t size) { return ::operator new(size); }
void level_load_h_delete(void *p)
{
    if (!replaying()) {
        ::operator delete(p);
        return;
    }
    if (num_deleted < (int)(sizeof deleted / sizeof deleted[0]))
        deleted[num_deleted] = p;
    num_deleted++;
}
void level_load_h_names_allocate(StringPool *p, int n)
{
    if (!replaying()) {
        p->Allocate(n);
        return;
    }
    if (n != replay_names.max_length)
        rg_note(rec_check, " names.Allocate rs %d cpp %d;", n, replay_names.max_length);
    p->pool = replay_names.pool;
    p->allocated = true;
    p->max_length = n;
    p->length = 0;
    p->count = 0;
}
void level_load_h_names_release(StringPool *p)
{
    if (!replaying()) {
        p->Release();
        return;
    }
    memcpy((void *)p, (const void *)&replay_names, sizeof *p);
}
#endif

// ---- The world ------------------------------------------------------------------------------------------------------------------
#define W_VOID(kind, h, call)                                                                                            \
    ll_call c_(K_##kind, h);                                                                                             \
    if (c_.live)                                                                                                         \
        call;
#define W_INT(kind, h, call)                                                                                             \
    ll_call c_(K_##kind, h);                                                                                             \
    return c_.result(c_.live ? (int)(call) : 0);

void level_load_w_effects_reset_level() { W_VOID(effects_reset_level, FNV0, effects_reset_level()) }
int level_load_w_progress_update(int flags) { W_INT(progress_update, hi(FNV0, flags), progress_update(flags)) }
int level_load_w_bm_load(const char *name, int path, int flags)
{
    W_INT(bm_load, hi(hi(hs(FNV0, name), path), flags), bm_load(name, path, flags))
}
int level_load_w_bm_create(int format, int w, int h, void *data, void *palette, int a)
{
    unsigned long long k = FNV0;
    if (check && rec_mode != RM_OFF) {
        k = hi(hi(hi(hi(k, format), w), h), a);
        k = hi(k, palette ? 1 : 0);
        int size = w * h * 2;                   // 16-bit texels
        if (data && size > 0)
            k = fnv(k, data, (size_t)size);
    }
    W_INT(bm_create, k, bm_create(format, w, h, data, palette, a))
}
void level_load_w_gr_page_in(int bm, int flags) { W_VOID(gr_page_in, hi(hi(FNV0, bm), flags), gr_page_in(bm, flags)) }
int level_load_w_bm_get_data(int bm, void **data, void **palette)
{
    ll_call c(K_bm_get_data, hi(FNV0, bm));
    int r = 0;
    if (c.live)
        r = bm_get_data(bm, data, palette);
    c.aux_p(0, data);
    c.aux_p(1, palette);
    return c.result(r);
}
void level_load_w_bm_unlock(int bm) { W_VOID(bm_unlock, hi(FNV0, bm), bm_unlock(bm)) }
void level_load_w_bm_release(int bm) { W_VOID(bm_release, hi(FNV0, bm), bm_release(bm)) }
int level_load_w_level_add_navpoint(s3d_navpoint *np)
{
    W_INT(level_add_navpoint, fnv(hi(FNV0, (long long)(size_t)np), np, sizeof *np), level_add_navpoint(np))
}
void level_load_w_printf(const char *fmt, const char *a) { W_VOID(printf, hs(hs(FNV0, fmt), a), printf(fmt, a)) }
void level_load_w_process_command(int types) { W_VOID(process_command, hi(FNV0, types), process_command(types)) }
void level_load_w_print_to_console(const char *s, int flags)
{
    W_VOID(print_to_console, hi(hs(FNV0, s), flags), print_to_console(s, flags))
}
// The list: the nodes are heap blocks nobody frees (the original's leak), so the replay links the C++'s nodes to the
// Rust's head.
void level_load_w_file_find_files(file_find_list *list, int path, const char *pattern, int flags, void *cb)
{
    ll_call c(K_file_find_files, hi(hi(hi(hs(FNV0, pattern), path), flags), (long long)(size_t)cb));
    if (c.live)
        file_find_files(list, path, pattern, flags, cb);
    void *first = list->next == list ? NULL : list->next, *last = list->prev;
    c.aux_p(0, &first);
    c.aux_p(1, &last);
    if (!c.live) {
        if (first) {
            list->next = (file_find_node *)first;
            list->prev = (file_find_node *)last;
            list->next->prev = (file_find_node *)list;
            list->prev->next = (file_find_node *)list;
        } else
            list->next = list->prev = (file_find_node *)list;
    }
}
void level_load_w_gr_screenshot(const char *name, int format, int path)
{
    W_VOID(gr_screenshot, hi(hi(hs(FNV0, name), format), path), gr_screenshot(name, format, path))
}
void level_load_w_snd_pause_all(int a, int b) { W_VOID(snd_pause_all, hi(hi(FNV0, a), b), snd_pause_all(a, b)) }
void level_load_w_snd_unpause_all() { W_VOID(snd_unpause_all, FNV0, snd_unpause_all()) }
void level_load_w_IncrementPauseCounter() { W_VOID(IncrementPauseCounter, FNV0, IncrementPauseCounter()) }
void level_load_w_DecrementPauseCounter() { W_VOID(DecrementPauseCounter, FNV0, DecrementPauseCounter()) }
void level_load_w_increase_animation_pause_counter()
{
    W_VOID(increase_animation_pause_counter, FNV0, increase_animation_pause_counter())
}
void level_load_w_decrease_animation_pause_counter()
{
    W_VOID(decrease_animation_pause_counter, FNV0, decrease_animation_pause_counter())
}
void level_load_w_multi_set_netgame_state(int now)
{
    W_VOID(multi_set_netgame_state, hi(FNV0, now), multi_set_netgame_state(now != 0))
}
int level_load_w_os_foreground() { W_INT(os_foreground, FNV0, os_foreground()) }
void level_load_w_os_poll() { W_VOID(os_poll, FNV0, os_poll()) }
void level_load_w_timer_wait(int ms) { W_VOID(timer_wait, hi(FNV0, ms), timer_wait(ms)) }
void level_load_w_gr_set_alpha_test(int on) { W_VOID(gr_set_alpha_test, hi(FNV0, on), gr_set_alpha_test(on != 0)) }
int level_load_w_key_inkey() { W_INT(key_inkey, FNV0, key_inkey()) }
int level_load_w_key_get_press_count(int key) { W_INT(key_get_press_count, hi(FNV0, key), key_get_press_count(key)) }
int level_load_w_mouse_was_pressed(int button) { W_INT(mouse_was_pressed, hi(FNV0, button), mouse_was_pressed(button)) }
void level_load_w_gameseq_set_state(int state) { W_VOID(gameseq_set_state, hi(FNV0, state), gameseq_set_state(state)) }
int level_load_w_gameseq_get_state() { W_INT(gameseq_get_state, FNV0, gameseq_get_state()) }
void level_load_w_mp_player_disconnected(int reason, int quit)
{
    W_VOID(mp_player_disconnected, hi(hi(FNV0, reason), quit), mp_player_disconnected(reason, quit != 0))
}
void level_load_w_key_flush() { W_VOID(key_flush, FNV0, key_flush()) }
void level_load_w_mouse_flush() { W_VOID(mouse_flush, FNV0, mouse_flush()) }
int level_load_w_ui_process(int key, int flag) { W_INT(ui_process, hi(hi(FNV0, key), flag), ui_process(key, flag != 0)) }
void level_load_w_key_handler(void (*f)(int key), int key)
{
    W_VOID(key_handler, hi(hi(FNV0, (long long)(size_t)f), key), f(key))
}
void level_load_w_gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    ll_call c(K_gr_get_string_size, hi(hi(hs(FNV0, s), len), font));
    if (c.live)
        gr_get_string_size(w, h, s, len, font);
    c.aux(0, w);
    c.aux(1, h);
}
int level_load_w_gr_get_font_height(int font) { W_INT(gr_get_font_height, hi(FNV0, font), gr_get_font_height(font)) }
void level_load_w_gr_set_color(int r, int g, int b, int a)
{
    W_VOID(gr_set_color, hi(hi(hi(hi(FNV0, r), g), b), a), gr_set_color(r, g, b, a))
}
void level_load_w_gr_rect(int x, int y, int w, int h, unsigned mode, float z)
{
    W_VOID(gr_rect, hi(hi(hi(hi(hi(hi(FNV0, x), y), w), h), mode), rg_fbits(z)), gr_rect(x, y, w, h, mode_of(mode), z))
}
void level_load_w_gr_string(int x, int y, const char *s, int font, unsigned mode)
{
    W_VOID(gr_string, hi(hi(hi(hi(hs(FNV0, s), x), y), font), mode), gr_string(x, y, s, font, mode_of(mode)))
}
void level_load_w_gr_reset_clip() { W_VOID(gr_reset_clip, FNV0, gr::reset_clip()) }
int level_load_w_interface_get_screen() { W_INT(interface_get_screen, FNV0, interface_get_screen()) }
int level_load_w_gr_screen_width() { W_INT(gr_screen_width, FNV0, gr_screen_width()) }
int level_load_w_gr_screen_height() { W_INT(gr_screen_height, FNV0, gr_screen_height()) }
void level_load_w_mouse_get_pos(int *x, int *y, int *z)
{
    ll_call c(K_mouse_get_pos, FNV0);
    if (c.live)
        mouse_get_pos(x, y, z);
    c.aux(0, x);
    c.aux(1, y);
    c.aux(2, z);
}
void level_load_w_debug_noop_frame_end(int a, int b, int c)
{
    W_VOID(debug_noop_frame_end, hi(hi(hi(FNV0, a), b), c), debug_noop_frame_end(a, b, c))
}
void level_load_w_gr_flip() { W_VOID(gr_flip, FNV0, gr_flip()) }
void level_load_w_snd_do_frame() { W_VOID(snd_do_frame, FNV0, snd_do_frame()) }
void level_load_w_gr_bitmap(int bm, int x, int y, unsigned mode)
{
    W_VOID(gr_bitmap, hi(hi(hi(hi(FNV0, bm), x), y), mode), gr_bitmap(bm, x, y, mode_of(mode)))
}
void level_load_w_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode)
{
    int v[9] = { bm, x, y, w, h, sx, sy, sw, sh };
    W_VOID(gr_bitmap_stretched, hi(fnv(FNV0, v, sizeof v), mode), gr_bitmap_stretched(bm, x, y, w, h, sx, sy, sw, sh, mode_of(mode)))
}
void level_load_w_bm_get_dimensions(int bm, int *w, int *h)
{
    ll_call c(K_bm_get_dimensions, hi(FNV0, bm));
    if (c.live)
        bm_get_dimensions(bm, w, h);
    c.aux(0, w);
    c.aux(1, h);
}
} // extern "C"

#ifndef RUST_LEVEL_LOAD_CHECK
// ---- --rust: the public names -----------------------------------------------------------------------------------------------
#define LL_PUBLIC(id, name) void name() { rs_level_load_##name(); }
LEVEL_LOAD_VOID0(LL_PUBLIC)
#undef LL_PUBLIC
void ccmd_lmap_reset_handler() { rs_level_load_lmap_reset_handler(); }
void ccmd_lmap_off_handler() { rs_level_load_lmap_off_handler(); }
void lmap_reset_all() { rs_level_load_lmap_reset_all(); }
void lmap_off_all() { rs_level_load_lmap_off_all(); }
int level_load_s3d(const char *filename, s3d_level *level, int names_size)
{
    File f;
    return rs_level_load_level_load_s3d(&f, filename, level, names_size);
}
void level_free_s3d(s3d_level *level) { rs_level_load_level_free_s3d(level); }
void level_page_in_textures() { rs_level_load_level_page_in_textures(); }
void alt_textures_parse_table()
{
    TextFile tf;
    rs_level_load_alt_textures_parse_table(&tf);
}
void alt_textures_free() { rs_level_load_alt_textures_free(); }
void *alt_textures_find(const char *base, int *count) { return rs_level_load_alt_textures_find(base, count); }
void *alt_textures_find_entry(const char *base, const char *name) { return rs_level_load_alt_textures_find_entry(base, name); }
void screenshot_debug_hook(const char *message) { rs_level_load_screenshot_debug_hook(message); }
void game_pause(int a, int b) { rs_level_load_game_pause(a, b); }
int PollInputEvents() { return rs_level_load_PollInputEvents(); }
int ui_poll_and_process(void (*key_handler)(int key), bool process_ui) { return rs_level_load_ui_poll_and_process(key_handler, process_ui); }
bool game_is_paused() { return rs_level_load_game_is_paused(); }
void cursor_set_type(int bm) { rs_level_load_cursor_set_type(bm); }
void cursor_draw(int x, int y) { rs_level_load_cursor_draw(x, y); }

#else
// ---- --rust-check -----------------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// The small state every function of the units can write (the level data and the alternate textures have their own).
static void add_state()
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, game_flags);
    RG_SNAP_VAR(&snap, game_pause_count);
    RG_SNAP_VAR(&snap, cursor_type);
    RG_SNAP_VAR(&snap, frame_last_mouse_x);
    RG_SNAP_VAR(&snap, frame_last_mouse_y);
    RG_SNAP_VAR(&snap, cursor_url_bm);
    RG_SNAP_VAR(&snap, cursor_spot_walkto_bm);
    RG_SNAP_VAR(&snap, cursor_spot_target_bm);
    RG_SNAP_VAR(&snap, hud_loading_bm);
    RG_SNAP_VAR(&snap, cursor_spot_invalid_bm);
    RG_SNAP_VAR(&snap, cursor_target_bm);
    RG_SNAP_VAR(&snap, cursor_walk_bm);
    RG_SNAP_VAR(&snap, cursor_hover_bm);
    RG_SNAP_VAR(&snap, cursor_visible);
    RG_SNAP_VAR(&snap, frame_show_loading_icon);
    RG_SNAP_VAR(&snap, input_debug_key_used);
    RG_SNAP_VAR(&snap, input_debug_key_seen);
    RG_SNAP_VAR(&snap, Gamewide_show_framerate);
    RG_SNAP_VAR(&snap, Gamewide_show_gr_info);
    RG_SNAP_VAR(&snap, Gamewide_show_hud_info);
    RG_SNAP_VAR(&snap, Gamewide_show_net_stats);
    RG_SNAP_VAR(&snap, Print_screen_as_targa);
    RG_SNAP_VAR(&snap, Test_meshes_on_load);
    RG_SNAP_VAR(&snap, S3d_load_lightmaps);
    RG_SNAP_VAR(&snap, P3D_files);
    RG_SNAP_VAR(&snap, player_input[0]);
    RG_SNAP_VAR(&snap, arg_type);
    RG_SNAP_VAR(&snap, game_mouse_z);
    RG_SNAP_VAR(&snap, gr_info_total_time);
    RG_SNAP_VAR(&snap, gr_info_point_rotation_time);
    RG_SNAP_VAR(&snap, gr_info_backface_time);
    RG_SNAP_VAR(&snap, gr_info_zsort_time);
    RG_SNAP_VAR(&snap, gr_info_smooth_lighting_time);
    RG_SNAP_VAR(&snap, gr_info_polygon_time);
    RG_SNAP_VAR(&snap, gr_info_everything_else_time);
    RG_SNAP_VAR(&snap, level_texture_mem);
    RG_SNAP_VAR(&snap, level_vis_base);
    RG_SNAP_VAR(&snap, level_vis_base_built);
    rg_snap_add(&snap, "level_s3d", (void *)&level_s3d, sizeof level_s3d);
}
static void rec_start(rg_check *c)
{
    rec_check = c;
    rec_n = rec_pos = 0;
    rec_bad = false;
    num_deleted = num_blocks = next_block = 0;
    rec_thread = GetCurrentThreadId();
    rec_mode = RM_RECORD;
}
static void rec_stop()
{
    rec_mode = RM_OFF;
    if (!rec_bad && rec_pos != rec_n)
        rg_note(rec_check, " world calls: rs %d cpp %d (next %s);", rec_pos, rec_n, k_names[rec[rec_pos].kind]);
}
// The deletes of the replay against the blocks the C++ must have deleted.
static void check_deletes(rg_check *c, void **want, int n)
{
    if (n != num_deleted) {
        rg_note(c, " deletes: rs %d cpp %d;", num_deleted, n);
        return;
    }
    for (int i = 0; i < n && i < (int)(sizeof deleted / sizeof deleted[0]); i++)
        if (deleted[i] != want[i]) {
            rg_note(c, " delete %d: rs %p cpp %p;", i, deleted[i], want[i]);
            return;
        }
}
// The C++ first, the Rust replaying it.
#define LL_COMPARE(f, cpp_expr, rs_expr)                                                                                 \
    rg_check c;                                                                                                          \
    rg_begin(&c, &M, f);                                                                                                 \
    add_state();                                                                                                         \
    rg_snap_save(&snap);                                                                                                 \
    rec_start(&c);                                                                                                       \
    M.cpp[f]++;                                                                                                          \
    cpp_expr;                                                                                                            \
    rg_snap_mid(&snap);                                                                                                  \
    rec_mode = RM_REPLAY;                                                                                                \
    rs_expr;                                                                                                             \
    rec_stop();                                                                                                          \
    rg_snap_compare(&snap, &c, false);                                                                                   \
    rg_snap_copy_in(&snap, snap.first)
#define LL_END()                                                                                                         \
    if (rg_end(&c))                                                                                                      \
        rg_log_diff(&c, "compared calls):%s", c.why)

#define LL_PUBLIC(id, name)                                                                                              \
    void name()                                                                                                          \
    {                                                                                                                    \
        RG_NESTED(&M, LL_F_##id, cpp_##name());                                                                          \
        LL_COMPARE(LL_F_##id, cpp_##name(), rs_level_load_##name());                                                     \
        LL_END();                                                                                                        \
    }
LEVEL_LOAD_VOID0(LL_PUBLIC)
#undef LL_PUBLIC

void screenshot_debug_hook(const char *message)
{
    RG_NESTED(&M, LL_F_SCREENSHOT_HOOK, cpp_screenshot_debug_hook(message));
    LL_COMPARE(LL_F_SCREENSHOT_HOOK, cpp_screenshot_debug_hook(message), rs_level_load_screenshot_debug_hook(message));
    LL_END();
}
void game_pause(int a, int b)
{
    RG_NESTED(&M, LL_F_PAUSE, cpp_game_pause(a, b));
    LL_COMPARE(LL_F_PAUSE, cpp_game_pause(a, b), rs_level_load_game_pause(a, b));
    LL_END();
}
int PollInputEvents()
{
    RG_NESTED(&M, LL_F_POLL, cpp_PollInputEvents());
    int k, r;
    LL_COMPARE(LL_F_POLL, k = cpp_PollInputEvents(), r = rs_level_load_PollInputEvents());
    rg_ck_i(&c, "result", r, k);
    LL_END();
    return k;
}
int ui_poll_and_process(void (*handler)(int key), bool process_ui)
{
    RG_NESTED(&M, LL_F_UI_POLL, cpp_ui_poll_and_process(handler, process_ui));
    int k, r;
    LL_COMPARE(LL_F_UI_POLL, k = cpp_ui_poll_and_process(handler, process_ui),
               r = rs_level_load_ui_poll_and_process(handler, process_ui));
    rg_ck_i(&c, "result", r, k);
    LL_END();
    return k;
}
// Reads one flag: compared without the snapshot (3.9 million calls in the survey).
bool game_is_paused()
{
    RG_NESTED(&M, LL_F_IS_PAUSED, cpp_game_is_paused());
    rg_check c;
    rg_begin(&c, &M, LL_F_IS_PAUSED);
    bool r = rs_level_load_game_is_paused();
    M.cpp[LL_F_IS_PAUSED]++;
    bool k = cpp_game_is_paused();
    rg_ck_i(&c, "result", r, k);
    LL_END();
    return k;
}
void cursor_set_type(int bm)
{
    RG_NESTED(&M, LL_F_CURSOR_TYPE, cpp_cursor_set_type(bm));
    LL_COMPARE(LL_F_CURSOR_TYPE, cpp_cursor_set_type(bm), rs_level_load_cursor_set_type(bm));
    LL_END();
}
void cursor_draw(int x, int y)
{
    RG_NESTED(&M, LL_F_CURSOR_DRAW, cpp_cursor_draw(x, y));
    LL_COMPARE(LL_F_CURSOR_DRAW, cpp_cursor_draw(x, y), rs_level_load_cursor_draw(x, y));
    LL_END();
}
void level_page_in_textures()
{
    RG_NESTED(&M, LL_F_PAGE_IN, cpp_level_page_in_textures());
    LL_COMPARE(LL_F_PAGE_IN, cpp_level_page_in_textures(), rs_level_load_level_page_in_textures());
    LL_END();
}

// The lightmap commands: the flags of every level object.
static void lmap_compare(int f, void (*cpp)(), void (*rs)())
{
    int n = num_lobjs > 0 ? num_lobjs : 0;
    unsigned int *s = (unsigned int *)malloc((2 * (size_t)n + 1) * sizeof *s), *k = s + n;
    rg_check c;
    rg_begin(&c, &M, f);
    for (int i = 0; i < n; i++)
        s[i] = lobjs[i].flags;
    M.cpp[f]++;
    cpp();
    for (int i = 0; i < n; i++) {
        k[i] = lobjs[i].flags;
        lobjs[i].flags = s[i];
    }
    rs();
    for (int i = 0; i < n; i++) {
        if (lobjs[i].flags != k[i] && !c.n)
            rg_note(&c, " object %d flags rs %08x cpp %08x;", i, lobjs[i].flags, k[i]);
        lobjs[i].flags = k[i];
    }
    LL_END();
    free(s);
}
void ccmd_lmap_reset_handler()
{
    RG_NESTED(&M, LL_F_LMAP_RESET_HANDLER, cpp_ccmd_lmap_reset_handler());
    lmap_compare(LL_F_LMAP_RESET_HANDLER, cpp_ccmd_lmap_reset_handler, rs_level_load_lmap_reset_handler);
}
void ccmd_lmap_off_handler()
{
    RG_NESTED(&M, LL_F_LMAP_OFF_HANDLER, cpp_ccmd_lmap_off_handler());
    lmap_compare(LL_F_LMAP_OFF_HANDLER, cpp_ccmd_lmap_off_handler, rs_level_load_lmap_off_handler);
}
void lmap_reset_all()
{
    RG_NESTED(&M, LL_F_LMAP_RESET_ALL, cpp_lmap_reset_all());
    lmap_compare(LL_F_LMAP_RESET_ALL, cpp_lmap_reset_all, rs_level_load_lmap_reset_all);
}
void lmap_off_all()
{
    RG_NESTED(&M, LL_F_LMAP_OFF_ALL, cpp_lmap_off_all());
    lmap_compare(LL_F_LMAP_OFF_ALL, cpp_lmap_off_all, rs_level_load_lmap_off_all);
}

// ---- The whole level --------------------------------------------------------------------------------------------------------
// The loader's own state besides the level pool.
struct ll_level_state {
    unsigned char level[sizeof(s3d_level)], pool[sizeof(Mempool)], vis_base[sizeof(s3d_vis_set)];
    int cursors[11];
    int s3d_mem;
    bool built, version_flag, lightmaps_loaded;
};
static int *const cursors[11] = { &s3d_vertex_cursor, &s3d_cursor_22c4384, &s3d_normal_cursor, &s3d_cursor_22e43b4,
                                  &s3d_short_cursor, &s3d_byte_cursor, &s3d_uv_cursor, &s3d_mesh_face_cursor,
                                  &s3d_cursor_22e4414, &s3d_face_cursor, &s3d_int_cursor };
static const char *const cursor_names[11] = { "s3d_vertex_cursor", "s3d_cursor_22c4384", "s3d_normal_cursor",
                                              "s3d_cursor_22e43b4", "s3d_short_cursor", "s3d_byte_cursor", "s3d_uv_cursor",
                                              "s3d_mesh_face_cursor", "s3d_cursor_22e4414", "s3d_face_cursor",
                                              "s3d_int_cursor" };
static void level_state_get(ll_level_state *s, const s3d_level *level)
{
    memset(s, 0, sizeof *s);
    memcpy(s->level, level, sizeof *level);
    memcpy(s->pool, &level_mempool, sizeof level_mempool);
    memcpy(s->vis_base, &level_vis_base, sizeof level_vis_base);
    for (int i = 0; i < 11; i++)
        s->cursors[i] = *cursors[i];
    s->s3d_mem = level_s3d_mem;
    s->built = level_vis_base_built;
    s->version_flag = s3d_version_flag;
    s->lightmaps_loaded = s3d_lightmaps_loaded;
}
static void level_state_set(const ll_level_state *s, s3d_level *level)
{
    memcpy((void *)level, s->level, sizeof *level);
    memcpy((void *)&level_mempool, s->pool, sizeof level_mempool);
    memcpy((void *)&level_vis_base, s->vis_base, sizeof level_vis_base);
    for (int i = 0; i < 11; i++)
        *cursors[i] = s->cursors[i];
    level_s3d_mem = s->s3d_mem;
    level_vis_base_built = s->built;
    s3d_version_flag = s->version_flag;
    s3d_lightmaps_loaded = s->lightmaps_loaded;
}
static void note_bytes(rg_check *c, const char *what, const void *rs, const void *cpp, size_t n)
{
    const unsigned char *a = (const unsigned char *)rs, *b = (const unsigned char *)cpp;
    if (!memcmp(a, b, n))
        return;
    size_t o = 0;
    while (a[o] == b[o])
        o++;
    rg_note(c, " %s +0x%llx rs %02x cpp %02x;", what, (unsigned long long)o, a[o], b[o]);
}
static void level_state_compare(rg_check *c, const ll_level_state *r, const ll_level_state *k)
{
    note_bytes(c, "level", r->level, k->level, sizeof r->level);
    note_bytes(c, "level_mempool", r->pool, k->pool, sizeof r->pool);
    // The name is a literal of each side: the text is compared.
    s3d_vis_set a, b;
    memcpy((void *)&a, r->vis_base, sizeof a);
    memcpy((void *)&b, k->vis_base, sizeof b);
    if ((a.name == NULL) != (b.name == NULL) || (a.name && strcmp(a.name, b.name)))
        rg_note(c, " level_vis_base.name;");
    rg_ck_i(c, "level_vis_base.count", a.count, b.count);
    rg_ck_p(c, "level_vis_base.indices", a.indices, b.indices);
    for (int i = 0; i < 11; i++)
        rg_ck_i(c, cursor_names[i], r->cursors[i], k->cursors[i]);
    rg_ck_i(c, "level_s3d_mem", r->s3d_mem, k->s3d_mem);
    rg_ck_i(c, "level_vis_base_built", r->built, k->built);
    rg_ck_i(c, "s3d_version_flag", r->version_flag, k->version_flag);
    rg_ck_i(c, "s3d_lightmaps_loaded", r->lightmaps_loaded, k->lightmaps_loaded);
}
static void add_block(void *p, size_t size)
{
    if (num_blocks == cap_blocks) {
        cap_blocks = cap_blocks ? cap_blocks * 2 : 64;
        blocks = (ll_block *)realloc(blocks, cap_blocks * sizeof *blocks);
    }
    ll_block &b = blocks[num_blocks++];
    b.p = p;
    b.size = size;
    b.copy = (unsigned char *)malloc(size + 1);
    memcpy(b.copy, p, size);
    memset(p, 0xcd, size);
}
// Where in the level pool the first difference is.
static const char *pool_region(const s3d_level *l, const char *p, char *buf, size_t n)
{
    struct { const char *name; const void *base; long long count; size_t size; } r[] = {
        { "texture_names", l->texture_names, l->texture_names_size, 1 },
        { "geometry", l->geometry, l->num_geometry, sizeof(s3d_geometry) },
        { "meshes", l->meshes, l->num_meshes, sizeof(lobj) },
        { "navpoints", l->navpoints, l->num_navpoints, sizeof(s3d_navpoint) },
        { "vertex_sets", l->vertex_sets, l->num_vertex_sets, sizeof(s3d_vertex_set) },
        { "named_paths", l->named_paths, l->num_named_paths, sizeof(s3d_named_path) },
        { "lights", l->lights, l->num_lights, sizeof(s3d_light) },
        { "vis_sets", l->vis_sets, l->num_vis_sets, sizeof(s3d_vis_set) },
        { "color_records", l->color_records, l->num_color_records, sizeof(s3d_color_record) },
        { "textured", l->textured, l->num_textured, sizeof(s3d_textured_record) },
        { "doors", l->door_records, l->num_door_records, sizeof(door_info) },
        { "door_names", l->door_names, l->num_door_records, sizeof(s3d_door_name) },
        { "face_pool", l->face_pool, l->num_pool_faces, sizeof(s3d_face) },
        { "mesh_face_pool", l->mesh_face_pool, l->num_pool_mesh_faces, sizeof(lobj_face) },
        { "vertex_pool", l->vertex_pool, l->num_pool_vertices, sizeof(vector3) },
        { "normal_pool", l->normal_pool, l->num_pool_normals, sizeof(vector3) },
        { "uv_pool", l->uv_pool, l->num_pool_normals, sizeof(vector2) },
        { "short_pool", l->short_pool, l->num_pool_normals, sizeof(short) },
        { "byte_pool", l->byte_pool, l->num_pool_bytes, 1 },
        { "int_pool", l->int_pool, l->num_pool_ints, sizeof(int) },
    };
    for (size_t i = 0; i < sizeof r / sizeof r[0]; i++) {
        const char *b = (const char *)r[i].base;
        if (b && r[i].count > 0 && p >= b && p < b + r[i].count * (long long)r[i].size) {
            _snprintf(buf, n, "%s[%lld] +0x%llx", r[i].name, (long long)((p - b) / (long long)r[i].size),
                      (unsigned long long)((p - b) % (long long)r[i].size));
            buf[n - 1] = 0;
            return buf;
        }
    }
    _snprintf(buf, n, "pool +0x%llx", (unsigned long long)(p - level_mempool.destination));
    buf[n - 1] = 0;
    return buf;
}

int level_load_s3d(const char *filename, s3d_level *level, int names_size)
{
    RG_NESTED(&M, LL_F_LEVEL_LOAD, cpp_level_load_s3d(filename, level, names_size));
    static unsigned char *before, *after;      // the level pool before, and as the C++ left it
    const size_t cap = level_mempool.size;
    char *pool = level_mempool.destination;
    if (!before) {
        before = (unsigned char *)malloc(cap);
        after = (unsigned char *)malloc(cap);
    }
    static ll_level_state s0, sk, sr;
    rg_check c;
    rg_begin(&c, &M, LL_F_LEVEL_LOAD);
    level_state_get(&s0, level);
    memcpy(before, pool, cap);

    rec_start(&c);
    M.cpp[LL_F_LEVEL_LOAD]++;
    int k = cpp_level_load_s3d(filename, level, names_size);
    rec_mode = RM_OFF;

    level_state_get(&sk, level);
    const size_t used = level_mempool.offset;
    memcpy(after, pool, used);
    bool complete = (level->flags & 1) != 0;   // the loader's last store
    memcpy((void *)&replay_names, (const void *)&level->names, sizeof replay_names);
    char *names_copy = NULL;
    int names_len = level->names.pool ? level->names.length : 0;
    if (level->names.pool) {
        names_copy = (char *)malloc(names_len + 1);
        memcpy(names_copy, level->names.pool, names_len);
    }
    // The C++'s heap blocks, in the order it asked for them: the weights, then the $vis_base list.
    if (level->textured)
        for (int i = 0; i < level->num_textured; i++)
            if (level->textured[i].weights)
                add_block(level->textured[i].weights, level->textured[i].num_weights * sizeof(float));
    if (complete && level_vis_base.count)
        add_block(level_vis_base.indices, level_vis_base.count * sizeof(int));

    // The Rust from the same state, the stale bytes of the pool included.
    memcpy(pool, before, used);
    if (names_copy)
        memset(level->names.pool, 0xcd, names_len);
    level_state_set(&s0, level);
    rec_mode = RM_REPLAY;
    int r;
    {
        File f;
        r = rs_level_load_level_load_s3d(&f, filename, level, names_size);
    }
    rec_stop();

    rg_ck_i(&c, "result", r, k);
    level_state_get(&sr, level);
    level_state_compare(&c, &sr, &sk);
    // A door without a path: its name is each side's "" literal.
    if (complete && level->door_names && !c.n) {
        s3d_door_name *a = level->door_names;
        const s3d_door_name *b = (const s3d_door_name *)(after + ((char *)a - pool));
        for (int i = 0; i < level->num_door_records; i++)
            if (a[i].name != b[i].name && a[i].name && b[i].name && !a[i].name[0] && !b[i].name[0])
                a[i].name = b[i].name;
    }
    if (memcmp(pool, after, used)) {
        size_t o = 0;
        while ((unsigned char)pool[o] == after[o])
            o++;
        char where[96];
        rg_note(&c, " %s rs %02x cpp %02x;", pool_region(level, pool + o, where, sizeof where), (unsigned char)pool[o], after[o]);
    }
    if (names_copy)
        note_bytes(&c, "names", level->names.pool ? level->names.pool : replay_names.pool, names_copy, names_len);
    for (int i = 0; i < num_blocks; i++)
        note_bytes(&c, i == num_blocks - 1 && complete && sk.built ? "the last heap block" : "weights", blocks[i].p, blocks[i].copy,
                   blocks[i].size);
    if (next_block < num_blocks)
        rg_note(&c, " allocations: rs %d cpp %d;", next_block, num_blocks);
    s3d_vis_set old;
    memcpy((void *)&old, s0.vis_base, sizeof old);
    void *want = old.indices;
    check_deletes(&c, &want, complete && s0.built && old.indices ? 1 : 0);

    // The C++'s result stays.
    memcpy(pool, after, used);
    level_state_set(&sk, level);
    if (names_copy) {
        memcpy(level->names.pool, names_copy, names_len);
        free(names_copy);
    }
    for (int i = 0; i < num_blocks; i++) {
        memcpy(blocks[i].p, blocks[i].copy, blocks[i].size);
        free(blocks[i].copy);
    }
    num_blocks = 0;
    levels_compared++;
    pool_bytes_compared += used;
    if (rg_end(&c))
        rg_log_diff(&c, "levels): %s:%s", filename, c.why);
    return k;
}

void level_free_s3d(s3d_level *level)
{
    RG_NESTED(&M, LL_F_LEVEL_FREE, cpp_level_free_s3d(level));
    static ll_level_state s0, sk, sr;
    rg_check c;
    rg_begin(&c, &M, LL_F_LEVEL_FREE);
    level_state_get(&s0, level);
    int n = level->num_lightmaps > 0 && level->lightmap_bms ? level->num_lightmaps : 0;
    int *bms = level->lightmap_bms;
    int *b0 = (int *)malloc((2 * (size_t)n + 1) * sizeof(int)), *bk = b0 + n;
    memcpy(b0, bms, n * sizeof(int));
    rec_start(&c);
    M.cpp[LL_F_LEVEL_FREE]++;
    cpp_level_free_s3d(level);
    rec_mode = RM_OFF;
    level_state_get(&sk, level);
    memcpy((void *)&replay_names, (const void *)&level->names, sizeof replay_names);
    memcpy(bk, bms, n * sizeof(int));
    memcpy(bms, b0, n * sizeof(int));
    level_state_set(&s0, level);
    rec_mode = RM_REPLAY;
    rs_level_load_level_free_s3d(level);
    rec_stop();
    level_state_get(&sr, level);
    level_state_compare(&c, &sr, &sk);
    note_bytes(&c, "lightmap_bms", bms, bk, n * sizeof(int));
    s3d_vis_set old;
    memcpy((void *)&old, s0.vis_base, sizeof old);
    void *want = old.indices;
    check_deletes(&c, &want, s0.built && old.count ? 1 : 0);
    level_state_set(&sk, level);
    memcpy(bms, bk, n * sizeof(int));
    free(b0);
    LL_END();
}

// ---- The alternate textures ---------------------------------------------------------------------------------------------------
static char alt_bases_k[256][0x21];
static int alt_counts_k[256];
static alt_texture_set *alt_lists_k[256];

void alt_textures_parse_table()
{
    RG_NESTED(&M, LL_F_ALT_PARSE, cpp_alt_textures_parse_table());
    static char bases0[256][0x21];
    static int counts0[256];
    static alt_texture_set *lists0[256];
    rg_check c;
    rg_begin(&c, &M, LL_F_ALT_PARSE);
    int num0 = num_alt_texture_bases;
    memcpy(bases0, alt_texture_bases, sizeof bases0);
    memcpy(counts0, alt_texture_counts, sizeof counts0);
    memcpy(lists0, alt_texture_lists, sizeof lists0);
    M.cpp[LL_F_ALT_PARSE]++;
    cpp_alt_textures_parse_table();
    int num_k = num_alt_texture_bases;
    memcpy(alt_bases_k, alt_texture_bases, sizeof alt_bases_k);
    memcpy(alt_counts_k, alt_texture_counts, sizeof alt_counts_k);
    memcpy(alt_lists_k, alt_texture_lists, sizeof alt_lists_k);

    num_alt_texture_bases = num0;
    memcpy(alt_texture_bases, bases0, sizeof bases0);
    memcpy(alt_texture_counts, counts0, sizeof counts0);
    memcpy(alt_texture_lists, lists0, sizeof lists0);
    {
        TextFile tf;
        rs_level_load_alt_textures_parse_table(&tf);
    }
    rg_ck_i(&c, "num_alt_texture_bases", num_alt_texture_bases, num_k);
    note_bytes(&c, "alt_texture_bases", alt_texture_bases, alt_bases_k, sizeof alt_bases_k);
    note_bytes(&c, "alt_texture_counts", alt_texture_counts, alt_counts_k, sizeof alt_counts_k);
    for (int i = 0; i < 256 && !c.n; i++) {
        const alt_texture_set *a = alt_texture_lists[i], *b = alt_lists_k[i];
        if (!a || !b) {
            if (a != b)
                rg_note(&c, " list %d rs %p cpp %p;", i, a, b);
            continue;
        }
        // The bytes the parser never writes (+0x28, the ends of the strings, the unused entries) are the heap's.
        for (int j = 0; j < alt_counts_k[i] && !c.n; j++) {
            if (strcmp(a[j].name, b[j].name) || a[j].count != b[j].count)
                rg_note(&c, " base %d set %d: rs \"%s\" %d cpp \"%s\" %d;", i, j, a[j].name, a[j].count, b[j].name, b[j].count);
            for (int t = 0; t < b[j].count && t < 15 && !c.n; t++)
                if (a[j].bitmaps[t] != b[j].bitmaps[t] || strcmp(a[j].names[t], b[j].names[t]))
                    rg_note(&c, " base %d set %d texture %d: rs \"%s\" cpp \"%s\";", i, j, t, a[j].names[t], b[j].names[t]);
        }
    }
    for (int i = 0; i < 256; i++)
        if (alt_texture_lists[i] && alt_texture_lists[i] != alt_lists_k[i] && alt_texture_lists[i] != lists0[i])
            ::operator delete(alt_texture_lists[i]);
    num_alt_texture_bases = num_k;
    memcpy(alt_texture_bases, alt_bases_k, sizeof alt_bases_k);
    memcpy(alt_texture_counts, alt_counts_k, sizeof alt_counts_k);
    memcpy(alt_texture_lists, alt_lists_k, sizeof alt_lists_k);
    tables_compared++;
    LL_END();
}

void alt_textures_free()
{
    RG_NESTED(&M, LL_F_ALT_FREE, cpp_alt_textures_free());
    rg_check c;
    rg_begin(&c, &M, LL_F_ALT_FREE);
    static alt_texture_set *lists0[256];
    static void *want[256];
    int n = 0;
    memcpy(lists0, alt_texture_lists, sizeof lists0);
    rec_start(&c);
    M.cpp[LL_F_ALT_FREE]++;
    cpp_alt_textures_free();
    memcpy(alt_lists_k, alt_texture_lists, sizeof alt_lists_k);
    for (int i = 0; i < 256; i++)
        if (lists0[i] && !alt_lists_k[i])
            want[n++] = lists0[i];
    memcpy(alt_texture_lists, lists0, sizeof lists0);
    rec_mode = RM_REPLAY;
    rs_level_load_alt_textures_free();
    rec_stop();
    note_bytes(&c, "alt_texture_lists", alt_texture_lists, alt_lists_k, sizeof alt_lists_k);
    check_deletes(&c, want, n);
    memcpy(alt_texture_lists, alt_lists_k, sizeof alt_lists_k);
    LL_END();
}
void *alt_textures_find(const char *base, int *count)
{
    RG_NESTED(&M, LL_F_ALT_FIND, cpp_alt_textures_find(base, count));
    rg_check c;
    rg_begin(&c, &M, LL_F_ALT_FIND);
    int n = -1;
    void *r = rs_level_load_alt_textures_find(base, &n);
    M.cpp[LL_F_ALT_FIND]++;
    void *k = cpp_alt_textures_find(base, count);
    rg_ck_p(&c, "result", r, k);
    rg_ck_i(&c, "count", n, *count);
    LL_END();
    return k;
}
void *alt_textures_find_entry(const char *base, const char *name)
{
    RG_NESTED(&M, LL_F_ALT_FIND_ENTRY, cpp_alt_textures_find_entry(base, name));
    rg_check c;
    rg_begin(&c, &M, LL_F_ALT_FIND_ENTRY);
    void *r = rs_level_load_alt_textures_find_entry(base, name);
    M.cpp[LL_F_ALT_FIND_ENTRY]++;
    void *k = cpp_alt_textures_find_entry(base, name);
    rg_ck_p(&c, "result", r, k);
    LL_END();
    return k;
}
#endif // RUST_LEVEL_LOAD_CHECK

#endif // RUST_LEVEL_LOAD_RETIRED
#endif // RUST_LEVEL_LOAD
