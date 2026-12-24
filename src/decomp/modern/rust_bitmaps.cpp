// The Rust port, round 11 (docs/future/rust-port.md, 2026-12-19): the glue of the module bitmaps (the bitmap table, the
// picture files and the JPEG writer: vsdk/bmpman.cpp, vsdk/targautils.cpp, vsdk/unnamed_jpeg_write_0x5565e0.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_BITMAPS. Not original code.
// Notes: src/rust/notes/bitmaps.md.
//
// - The public names over the Rust (--rust) or over both (--rust-check). A File on the stack (destructor) is a local of a
//   frame here (bitmaps_fr_*); the body is the Rust's.
// - --rust-check, the C++ first and for real. Its outside calls (File, new, delete, the renderer, the console, HiResInterface)
//   go through the shims, which record them: the arguments' hash, the answer, the bytes a read gave. The units' state is
//   written back, the blocks the C++ allocated get back the bytes they had when they were new, and the Rust runs in replay:
//   each of its calls is compared with the C++'s next one, gets the recorded answer, and is not made. So no file is read
//   twice, no texture is freed or made twice, and the memory pools see the C++'s allocations only. Then the state and the
//   blocks are compared, and the C++'s stay.
// - gr_page_in (bm_load under bm_set_preload_on_load) locks and unlocks bitmaps itself: the state before it is compared, the
//   state after it is given to the Rust.
// - The getters are compared without a snapshot (they write their out-parameters only), the hot ones one call in 61.
// - bm_handle_to_index, bm_get_current_frame, bm_get_num_frames and bm_get_dimensions have no counter in --rust (millions of
//   calls a run); the report says so.
#if defined(RUST_BITMAPS) && !defined(RUST_BITMAPS_RETIRED)

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/gr/gr.h"
#include "experimental/experimental.h"
#include "engine/rust/bitmaps_rust.h"
#define RG_SNAP_BYTES 64
#include "engine/rust/rust_glue.h"

extern StringPool bm_name_string_pool;

static const char *const fn_names[BMF_COUNT] = {
#define BM_NAME(id, name) #name,
    BITMAPS_FUNCTIONS(BM_NAME)
#undef BM_NAME
};
RG_COUNTERS(BMF_COUNT);
RG_MODULE(M, "bitmaps", BMF_COUNT, fn_names, rs_bitmaps_counters, NULL);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_BITMAPS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static unsigned long long blocks_compared, block_bytes_compared, calls_replayed;

static void report(const char *when)
{
    char extra[320];
    int n = _snprintf(extra, sizeof extra, "; names cut %llu, JPEGs above 1024 rows %llu", rs_bitmaps_counters[BMF_EV_NAME_CUT],
                      rs_bitmaps_counters[BMF_EV_JPEG_TALL]);
    if (check)
        _snprintf(extra + n, sizeof extra - n, "; %llu blocks compared (%llu MB), %llu outside calls replayed", blocks_compared,
                  block_bytes_compared >> 20, calls_replayed);
    else
        _snprintf(extra + n, sizeof extra - n, "; not counted: bm_handle_to_index, bm_get_current_frame, bm_get_num_frames, bm_get_dimensions");
    extra[sizeof extra - 1] = 0;
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_bitmaps_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        exp_log("rust bitmaps: %s", check ? "check mode (--rust-check)" : "--rust");
        if (rs_bitmaps_fault)
            exp_log("rust bitmaps: PLANTED FAULT %d ([Debug] RustBitmapsFault): a test run, not a game", rs_bitmaps_fault);
    }
    if (r == 2)
        report("5 s");
}
void rust_bitmaps_level_loaded() {}
static void read_fault() { rs_bitmaps_fault = exp_ini_int("Debug", "RustBitmapsFault", 0); }
// The difftest's view of the comparisons.
extern "C" void bitmaps_test_totals(unsigned long long *checks, unsigned long long *diffs)
{
    *checks = *diffs = 0;
    for (int f = 0; f < BMF_COUNT; f++) {
        *checks += fn_checks[f];
        *diffs += fn_diffs[f];
    }
}

// ---- The recorder --------------------------------------------------------------------------------------------------------
enum bm_kind {
    K_open, K_close, K_error, K_seek, K_size, K_tell, K_read, K_read_int, K_read_int16, K_read_int8, K_read_uint8, K_path_id,
    K_exists, K_new, K_delete, K_mark_dirty, K_tcache_free, K_page_in, K_exp_allocated, K_exp_loaded, K_command, K_print
};
static const char *const k_names[] = {
    "File::open", "File::close", "File::error", "File::seek", "File::size", "File::tell", "File::read", "File::read_int",
    "File::read_int16", "File::read_int8", "File::read_uint8", "File::path_id", "File::find", "new", "delete",
    "gr_mark_texture_dirty", "gr_tcache_free", "gr_page_in", "exp_bm_entries_allocated", "exp_bm_loaded", "process_command",
    "print_to_console"
};
struct bm_entry {
    int kind;
    int aux;                       // open: the file's path id; process_command: arg_type
    unsigned long long h;          // the arguments
    long long res;
    size_t data, bytes;            // read: the bytes it gave, in rec_bytes
};
struct bm_block {                  // an allocation of the C++'s
    ubyte *p;
    size_t size;
    size_t stale, end;             // in rec_bytes: the content when it was new, and at the end
    bool freed;
    ubyte *scratch;                // replay: a freed block's stand-in
};
enum { RM_OFF, RM_RECORD, RM_REPLAY };
static int rec_mode = RM_OFF;
static DWORD rec_thread;
static rg_check *rec_check;
static bool rec_bad;               // the replay left the C++'s sequence: the first difference is noted, no more
static bm_entry *rec;
static size_t rec_n, rec_cap, rec_pos;
static bm_block *blocks;
static size_t num_blocks, cap_blocks, next_block;
static ubyte *rec_bytes;           // malloc'ed, kept for the run (the game's pools are never asked)
static size_t bytes_n, bytes_cap;

template <class T> static T *grow(T *&p, size_t n, size_t &cap)
{
    if (n > cap) {
        cap = n * 2 < 256 ? 256 : n * 2;
        p = (T *)realloc(p, cap * sizeof(T));
        if (!p)
            abort();
    }
    return p;
}
static size_t keep_bytes(const void *p, size_t n)
{
    size_t at = bytes_n;
    grow(rec_bytes, bytes_n + n, bytes_cap);
    memcpy(rec_bytes + at, p, n);
    bytes_n += n;
    return at;
}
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

static bool recording() { return check && rec_mode != RM_OFF && GetCurrentThreadId() == rec_thread; }

// One outside call. `live`: make it. While a recorded call runs the recorder is off, so what the game does inside it (the
// renderer's own calls back into this module) is not recorded.
struct bm_call {
    long long index;               // record: the entry (the array can move)
    bm_entry *e;                   // replay: the C++'s entry, NULL when the sequences differ
    bool live;
    bm_call(int kind, unsigned long long h) : index(-1), e(NULL), live(true)
    {
        if (!recording())
            return;
        if (rec_mode == RM_RECORD) {
            grow(rec, rec_n + 1, rec_cap);
            index = (long long)rec_n++;
            memset(&rec[index], 0, sizeof *rec);
            rec[index].kind = kind;
            rec[index].h = h;
            rec_mode = RM_OFF;
            return;
        }
        live = false;
        if (rec_bad)
            return;
        if (rec_pos >= rec_n || rec[rec_pos].kind != kind || rec[rec_pos].h != h) {
            rec_bad = true;
            if (rec_pos >= rec_n)
                rg_note(rec_check, " outside call %d: rs %s, cpp none;", (int)rec_pos, k_names[kind]);
            else
                rg_note(rec_check, " outside call %d: rs %s(%016llx) cpp %s(%016llx);", (int)rec_pos, k_names[kind], h,
                        k_names[rec[rec_pos].kind], rec[rec_pos].h);
            return;
        }
        e = &rec[rec_pos++];
        calls_replayed++;
    }
    ~bm_call()
    {
        if (index >= 0)
            rec_mode = RM_RECORD;
    }
    long long result(long long r)
    {
        if (index >= 0)
            rec[index].res = r;
        else if (!live)
            return e ? e->res : 0;
        return r;
    }
};
#define SHIM(kind, hash, call)                                                                                           \
    bm_call c(kind, hash);                                                                                               \
    long long r = c.live ? (long long)(call) : 0;                                                                        \
    return c.result(r)
#define SHIM_VOID(kind, hash, call)                                                                                      \
    bm_call c(kind, hash);                                                                                               \
    if (c.live)                                                                                                          \
        call

static int file_exists(const char *name, int path_id)
{
    File f;
    return f.find(name, path_id);
}
static void state_page_in(int bm, int flags);
static void state_page_in_replayed();

extern "C" {
// ---- File ------------------------------------------------------------------------------------------------------------------
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int bitmaps_f_open(File *f, const char *name, int mode, int path_id)
{
    bm_call c(K_open, hi(hi(hs(FNV0, name), mode), path_id));
    int r = c.live ? f->open(name, mode, path_id) : 0;
    if (c.index >= 0)
        rec[c.index].aux = f->path_id;
    else if (c.e)
        f->path_id = c.e->aux;
    return (int)c.result(r);
}
int bitmaps_f_close(File *f) { SHIM(K_close, FNV0, f->close()); }
int bitmaps_f_error(File *f) { SHIM(K_error, FNV0, f->error()); }
int bitmaps_f_seek(File *f, int pos, int origin) { SHIM(K_seek, hi(hi(FNV0, pos), origin), f->seek(pos, origin)); }
int bitmaps_f_size(File *f) { SHIM(K_size, FNV0, f->size(NULL, PATH_ANY)); }
int bitmaps_f_tell(File *f) { SHIM(K_tell, FNV0, f->tell()); }
#endif
int bitmaps_f_read(File *f, void *buf, int len)
{
    bm_call c(K_read, hi(FNV0, len));
    int r = c.live ? f->read(buf, len, 0, 0) : 0;
    if (c.index >= 0 && r > 0) {
        size_t at = keep_bytes(buf, r);
        rec[c.index].data = at;
        rec[c.index].bytes = r;
    } else if (c.e && c.e->bytes)
        memcpy(buf, rec_bytes + c.e->data, c.e->bytes);
    return (int)c.result(r);
}
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int bitmaps_f_read_int(File *f) { SHIM(K_read_int, FNV0, f->read_int(0, 0)); }
short bitmaps_f_read_int16(File *f) { SHIM(K_read_int16, FNV0, f->read_int16(0, 0)); }
signed char bitmaps_f_read_int8(File *f) { SHIM(K_read_int8, FNV0, f->read_int8(0, 0)); }
ubyte bitmaps_f_read_uint8(File *f) { SHIM(K_read_uint8, FNV0, f->read_uint8(0, 0)); }
#endif
int bitmaps_f_path_id(File *f) { return f->path_id; }      // a replayed open sets it
int bitmaps_f_exists(const char *name, int path_id) { SHIM(K_exists, hi(hs(FNV0, name), path_id), file_exists(name, path_id)); }

// ---- The heap: the game's operators, from whichever pool is current ------------------------------------------------------------
void *bitmaps_h_new(size_t size)
{
    bm_call c(K_new, hi(FNV0, (long long)size));
    if (c.index >= 0) {
        void *p = ::operator new[](size);
        rec[c.index].res = (long long)(size_t)p;
        grow(blocks, num_blocks + 1, cap_blocks);
        bm_block b = { (ubyte *)p, size, p ? keep_bytes(p, size) : 0, 0, false, NULL };
        blocks[num_blocks++] = b;
        return p;
    }
    if (c.live)
        return ::operator new[](size);
    if (!c.e) {                    // a difference already: memory of its own, lost
        void *p = calloc(1, size + 1);
        return p ? p : calloc(1, 1 << 20);
    }
    bm_block *b = &blocks[next_block++];
    if (!b->freed)
        return b->p;
    b->scratch = (ubyte *)malloc(size ? size : 1);
    memcpy(b->scratch, rec_bytes + b->stale, size);
    return b->scratch;
}
static void note_delete(void *p)
{
    for (size_t i = num_blocks; i-- > 0;)
        if (blocks[i].p == p && !blocks[i].freed) {
            blocks[i].freed = true;
            break;
        }
}
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void bitmaps_h_delete(void *p)
{
    if (recording() && rec_mode == RM_REPLAY)
        for (size_t i = 0; i < next_block; i++)
            if (blocks[i].scratch && blocks[i].scratch == p) {
                p = blocks[i].p;
                break;
            }
    bm_call c(K_delete, hi(FNV0, (long long)(size_t)p));
    if (c.index >= 0)
        note_delete(p);
    if (c.live)
        ::operator delete[](p);
}
#endif
// The units' `delete[] x` of tga_read_bitmap and m2v_read_bitmap: always the last block allocated. The word itself follows.
void bitmaps_h_note_delete()
{
    if (!recording() || rec_mode != RM_RECORD)
        return;
    void *p = num_blocks ? blocks[num_blocks - 1].p : NULL;
    bm_call c(K_delete, hi(FNV0, (long long)(size_t)p));
    note_delete(p);
}

// ---- The world ---------------------------------------------------------------------------------------------------------------------
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void bitmaps_w_gr_mark_texture_dirty(int bm) { SHIM_VOID(K_mark_dirty, hi(FNV0, bm), gr_mark_texture_dirty(bm)); }
void bitmaps_w_gr_tcache_free(int bm) { SHIM_VOID(K_tcache_free, hi(FNV0, bm), gr_tcache_free(bm)); }
void bitmaps_w_gr_page_in(int bm, int flags)
{
    bm_call c(K_page_in, hi(hi(FNV0, bm), flags));
    if (c.index >= 0)
        state_page_in(bm, flags);
    else if (c.live)
        gr_page_in(bm, flags);
    else if (c.e)
        state_page_in_replayed();
}
void bitmaps_w_exp_bm_entries_allocated(int index, int count)
{
    SHIM_VOID(K_exp_allocated, hi(hi(FNV0, index), count), exp_bm_entries_allocated(index, count));
}
#endif
void bitmaps_w_exp_bm_loaded(int index, int count, const char *filename, int w, int h, int reduced)
{
    SHIM_VOID(K_exp_loaded, hi(hi(hi(hi(hs(hi(FNV0, index), filename), count), w), h), reduced != 0),
              exp_bm_loaded(index, count, filename, w, h, reduced != 0));
}
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void bitmaps_w_process_command(int types)
{
    bm_call c(K_command, hi(FNV0, types));
    if (c.live)
        process_command(types);
    if (c.index >= 0)
        rec[c.index].aux = (int)arg_type;
    else if (c.e)
        arg_type = (unsigned)c.e->aux;
}
void bitmaps_w_print_to_console(const char *s, int flags) { SHIM_VOID(K_print, hi(hs(FNV0, s), flags), print_to_console(s, flags)); }
#endif

// ---- Made live in every mode -----------------------------------------------------------------------------------------------------------
int bitmaps_r_exp_bm_nominal_size(int index, int *w, int *h) { return exp_bm_nominal_size(index, w, h); }
#ifndef RUST_BITMAPS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *bitmaps_r_names_add(const char *s) { return bm_name_string_pool.Add(s); }
int bitmaps_r_names_get_length() { return bm_name_string_pool.GetLength(); }
void bitmaps_r_names_set_length(unsigned int n) { bm_name_string_pool.SetLength(n); }
void bitmaps_r_names_reset() { bm_name_string_pool.Reset(); }
void bitmaps_r_file_change_ext(char *out, const char *name, const char *ext) { file_change_ext(out, name, ext); }
#endif
void bitmaps_r_error(int unit, int line, const char *msg)
{
    VSDK_ERROR(unit ? "D:\\projects\\Summoner\\pccode\\vsdk\\bmpman\\targautils.cpp"
                    : "D:\\projects\\Summoner\\pccode\\vsdk\\bmpman\\bmpman.cpp", line, msg);
}

// ---- The frames with a File ----------------------------------------------------------------------------------------------------------------
void bitmaps_fr_read_vbm_header(const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id)
{
    File f;
    rs_bitmaps_read_vbm_header(&f, name, w, h, format, num_frames, num_levels, fps, path_id);
}
void bitmaps_fr_lock_vbm(int index)
{
    File f;
    rs_bitmaps_lock_vbm(&f, index);
}
int bitmaps_fr_tga_read_header(const char *name, int *w, int *h, int *bpp, int path_id)
{
    File f;
    return rs_bitmaps_tga_read_header(&f, name, w, h, bpp, path_id);
}
int bitmaps_fr_tga_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id)
{
    File f;
    return rs_bitmaps_tga_read_bitmap(&f, name, data, palette, path_id);
}
int bitmaps_fr_pcx_read_header(const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id)
{
    File f;
    return rs_bitmaps_pcx_read_header(&f, name, w, h, bpp, palette, path_id);
}
int bitmaps_fr_pcx_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id)
{
    File f;
    return rs_bitmaps_pcx_read_bitmap(&f, name, data, palette, path_id);
}
int bitmaps_fr_m2v_read_header(const char *name, int *w, int *h)
{
    File f;
    return rs_bitmaps_m2v_read_header(&f, name, w, h);
}
int bitmaps_fr_m2v_read_bitmap(const char *name, ubyte **data)
{
    File f;
    return rs_bitmaps_m2v_read_bitmap(&f, name, data);
}
} // extern "C"

#ifndef RUST_BITMAPS_CHECK
// ---- --rust: the public names over the Rust --------------------------------------------------------------------------------------------------
static void state_page_in(int, int) {}
static void state_page_in_replayed() {}

void cmd_load_mipmaps() { rs_bitmaps_cmd_load_mipmaps(); }
void cmd_change_texture_res() { rs_bitmaps_cmd_change_texture_res(); }
int bm_calc_num_pixels(int w, int h, int num_levels) { return rs_bitmaps_calc_num_pixels(w, h, num_levels); }
void bm_read_vbm_header(const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id)
{
    bitmaps_fr_read_vbm_header(name, w, h, format, num_frames, num_levels, fps, path_id);
}
void bm_set_mark() { rs_bitmaps_set_mark(); }
void bm_release_from_mark() { rs_bitmaps_release_from_mark(); }
void bm_hash_insert(bitmap_entry *e) { rs_bitmaps_hash_insert(e); }
void bm_close() { rs_bitmaps_close(); }
void bm_free_data(int bm, bool force) { rs_bitmaps_free_data(bm, force); }
int bm_handle_to_index(int bm) { return rs_bitmaps_handle_to_index(bm); }
void bm_set_reduce_textures(bool reduce) { rs_bitmaps_set_reduce_textures(reduce); }
void bm_set_reduced(int bm, bool reduce) { rs_bitmaps_set_reduced(bm, reduce); }
void bm_init()
{
    read_fault();
    rs_bitmaps_init();
}
void bm_free_entry(int index) { rs_bitmaps_free_entry(index); }
int bm_bytes_per_pixel(int format) { return rs_bitmaps_bytes_per_pixel(format); }
int bm_bits_per_pixel(int format) { return rs_bitmaps_bits_per_pixel(format); }
int bm_get_num_frames(int bm, float *anim_secs) { return rs_bitmaps_get_num_frames(bm, anim_secs); }
int bm_get_current_frame(int bm) { return rs_bitmaps_get_current_frame(bm); }
int bm_find(const char *name) { return rs_bitmaps_find(name); }
int bm_hash_name(const char *name) { return rs_bitmaps_hash_name(name); }
int bm_load(const char *name, int path_id, int unk) { return rs_bitmaps_load(name, path_id, unk); }
int bm_load_internal(const char *name, int path_id, int force_new) { return rs_bitmaps_load_internal(name, path_id, force_new); }
int bm_read_header(const char *name, int *w, int *h, int *format, int *num_levels, int *num_frames, int *fps, int *size, int path_id)
{
    return rs_bitmaps_read_header(name, w, h, format, num_levels, num_frames, fps, size, path_id);
}
int bm_get_type_from_ext(const char *name) { return rs_bitmaps_get_type_from_ext(name); }
bitmap_entry *bm_alloc_entry() { return rs_bitmaps_alloc_entry(); }
bitmap_entry *bm_alloc_entries(int count) { return rs_bitmaps_alloc_entries(count); }
void bm_prefer_vbm(char *name, int *handle, int path_id) { rs_bitmaps_prefer_vbm(name, handle, path_id); }
int bm_create_missing(const char *name) { return rs_bitmaps_create_missing(name); }
int bm_reload(int bm) { return rs_bitmaps_reload(bm); }
int bm_replace_file(int bm, const char *name, int path_id) { return rs_bitmaps_replace_file(bm, name, path_id); }
bool bm_is_valid_size(int w, int h) { return rs_bitmaps_is_valid_size(w, h); }
void bm_get_dimensions(int bm, int *w, int *h) { rs_bitmaps_get_dimensions(bm, w, h); }
void bm_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels) { rs_bitmaps_get_mipmap_info(bm, w, h, num_pixels, num_levels); }
int bm_get_format(int bm) { return rs_bitmaps_get_format(bm); }
bool bm_has_alpha(int bm) { return rs_bitmaps_has_alpha(bm); }
int bm_get_data(int bm, void **data, void **palette) { return rs_bitmaps_get_data(bm, data, palette); }
int bm_lock(int bm, ubyte **data, ubyte **palette) { return rs_bitmaps_lock(bm, data, palette); }
bool bm_lock_tga(int index) { return rs_bitmaps_lock_tga(index); }
void bm_lock_vbm(int index) { bitmaps_fr_lock_vbm(index); }
bool bm_lock_pcx(int index) { return rs_bitmaps_lock_pcx(index); }
bool bm_lock_m2v(int index) { return rs_bitmaps_lock_m2v(index); }
void bm_unlock(int bm) { rs_bitmaps_unlock(bm); }
const char *bm_get_filename(int bm) { return rs_bitmaps_get_filename(bm); }
void bm_release(int bm) { rs_bitmaps_release(bm); }
int bm_create(int format, int w, int h, void *data, void *palette, int a6) { return rs_bitmaps_create(format, w, h, data, palette, a6); }
void bm_set_preload_on_load(int on) { rs_bitmaps_set_preload_on_load(on); }
int imin(int a, int b) { return rs_bitmaps_imin(a, b); }
int tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes)
{
    return rs_bitmaps_tga_rle_encode_row(dst, src, dst_bpp, src_bpp, row_bytes);
}
int tga_convert_pixels(ubyte *dst, ubyte *src, int count, int src_bpp, int dst_bpp)
{
    return rs_bitmaps_tga_convert_pixels(dst, src, count, src_bpp, dst_bpp);
}
int bytes_equal(ubyte *a, ubyte *b, int n) { return rs_bitmaps_bytes_equal(a, b, n); }
int tga_read_header(const char *name, int *w, int *h, int *bpp, void *, void *, int path_id)
{
    return bitmaps_fr_tga_read_header(name, w, h, bpp, path_id);
}
int tga_rle_decode(ubyte *dst, ubyte *src, int num_pixels, int pixel_size) { return rs_bitmaps_tga_rle_decode(dst, src, num_pixels, pixel_size); }
void copy_pixels_advance(int n, ubyte **dst, ubyte **src, int size) { rs_bitmaps_copy_pixels_advance(n, dst, src, size); }
int tga_read_bitmap(const char *name, ubyte *data, ubyte *palette, int, int path_id) { return bitmaps_fr_tga_read_bitmap(name, data, palette, path_id); }
int pcx_read_header(const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id)
{
    return bitmaps_fr_pcx_read_header(name, w, h, bpp, palette, path_id);
}
int pcx_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id) { return bitmaps_fr_pcx_read_bitmap(name, data, palette, path_id); }
int m2v_read_header(const char *name, int *w, int *h, int) { return bitmaps_fr_m2v_read_header(name, w, h); }
int m2v_read_bitmap(const char *name, ubyte **data, int) { return bitmaps_fr_m2v_read_bitmap(name, data); }
const char *bm_image_error_string(int n) { return rs_bitmaps_image_error_string(n); }
void jpeg_write_file(const char *name, ubyte *rgb, int w, int h) { rs_bitmaps_jpeg_write_file(name, rgb, w, h); }

#else
// ---- --rust-check: the state -------------------------------------------------------------------------------------------------------------------
static const struct {
    const char *name;
    void *p;
    size_t n;
} state[] = {
#define ST(v) { #v, (void *)&v, sizeof v },
    ST(bm_bitmaps) ST(bm_hash_table) ST(bm_hash_table_mark) ST(bm_name_pool) ST(bm_name_string_pool) ST(bm_used_list)
    ST(bm_free_list) ST(bm_missing_bitmap_pixels) ST(Load_mipmaps) ST(bm_mark_name_pool_length) ST(bm_missing_created)
    ST(bm_reduce_textures) ST(bm_inited) ST(bm_mark_active) ST(bm_preload_on_load) ST(tga_last_path_id) ST(arg_type)
#undef ST
    { "string_buffer", string_buffer, 0x200 },
#ifdef BITMAPS_TEST_CHECK          // the difftest hashes entries with checksum -1, whose first slot lies before the table
    { "bm_hash_table[-1]", (ubyte *)bm_hash_table - sizeof(void *), sizeof(void *) },
#endif
};
enum { STATE_N = sizeof state / sizeof state[0] };
struct state_copy {
    ubyte *b;
    size_t total;
    void save()
    {
        if (!b) {
            for (int i = 0; i < STATE_N; i++)
                total += state[i].n;
            b = (ubyte *)malloc(total);
        }
        size_t at = 0;
        for (int i = 0; i < STATE_N; at += state[i++].n)
            memcpy(b + at, state[i].p, state[i].n);
    }
    void restore()
    {
        size_t at = 0;
        for (int i = 0; i < STATE_N; at += state[i++].n)
            memcpy(state[i].p, b + at, state[i].n);
    }
};
static state_copy st0, st_cpp, st_before_page, st_after_page;

// bm_create's name is a literal of each side's: the same text is the same name.
static bool same_entry(const bitmap_entry *r, const bitmap_entry *c)
{
    if (!memcmp(r, c, sizeof *r))
        return true;
    if (r->type != BM_TYPE_USER || !r->name || !c->name || strcmp(r->name, "USERBMAP") || strcmp(c->name, "USERBMAP"))
        return false;
    bitmap_entry t = *r;
    t.name = c->name;
    return !memcmp(&t, c, sizeof t);
}
// The live state (the Rust's) against a copy of the C++'s.
static void state_compare(rg_check *k, const state_copy *cpp, const char *when)
{
    size_t at = 0;
    for (int i = 0; i < STATE_N; at += state[i++].n) {
        const ubyte *c = cpp->b + at, *r = (const ubyte *)state[i].p;
        if (!memcmp(r, c, state[i].n))
            continue;
        if (i == 0) {
            for (int j = 0; j < MAX_BITMAPS; j++) {
                const bitmap_entry *x = &bm_bitmaps[j], *y = (const bitmap_entry *)c + j;
                if (same_entry(x, y))
                    continue;
                size_t o = 0;
                while (((const ubyte *)x)[o] == ((const ubyte *)y)[o])
                    o++;
                rg_note(k, "%s bm_bitmaps[%d] +%d rs %02x cpp %02x;", when, j, (int)o, ((const ubyte *)x)[o], ((const ubyte *)y)[o]);
                break;
            }
            continue;
        }
        size_t o = 0;
        while (r[o] == c[o])
            o++;
        rg_note(k, "%s %s +0x%x rs %02x cpp %02x;", when, state[i].name, (unsigned)o, r[o], c[o]);
    }
}
static void state_page_in(int bm, int flags)
{
    st_before_page.save();
    gr_page_in(bm, flags);
    st_after_page.save();
}
static void state_page_in_replayed()
{
    state_compare(rec_check, &st_before_page, " before gr_page_in:");
    st_after_page.restore();
}

// ---- One comparison over the whole state ---------------------------------------------------------------------------------------------------------
struct cmp {
    rg_check k;
    struct { void *p; size_t n; ubyte v0[256], vc[256]; } outs[9];
    int num_outs;
    cmp(int f) : num_outs(0)
    {
        rg_begin(&k, &M, f);
        rec_check = &k;
        rec_thread = GetCurrentThreadId();
        st0.save();
        rec_n = num_blocks = bytes_n = 0;
    }
    // An out-parameter (or a buffer changed in place, up to 256 bytes).
    cmp &out(void *p, size_t n)
    {
        outs[num_outs].p = p;
        outs[num_outs].n = n;
        memcpy(outs[num_outs++].v0, p, n);
        return *this;
    }
    void cpp()
    {
        M.cpp[k.f]++;
        rec_mode = RM_RECORD;
    }
    void rust()
    {
        rec_mode = RM_OFF;
        st_cpp.save();
        for (int i = 0; i < num_outs; i++) {
            memcpy(outs[i].vc, outs[i].p, outs[i].n);
            memcpy(outs[i].p, outs[i].v0, outs[i].n);
        }
        for (size_t i = 0; i < num_blocks; i++)
            if (!blocks[i].freed && blocks[i].p) {
                size_t at = keep_bytes(blocks[i].p, blocks[i].size);
                blocks[i].end = at;
                memcpy(blocks[i].p, rec_bytes + blocks[i].stale, blocks[i].size);
            }
        st0.restore();
        rec_pos = next_block = 0;
        rec_bad = false;
        rec_mode = RM_REPLAY;
    }
    void done()
    {
        rec_mode = RM_OFF;
        if (!rec_bad && rec_pos != rec_n)
            rg_note(&k, " outside calls: rs %d cpp %d, the next %s;", (int)rec_pos, (int)rec_n, k_names[rec[rec_pos].kind]);
        state_compare(&k, &st_cpp, "");
        st_cpp.restore();
        for (int i = 0; i < num_outs; i++) {
            if (memcmp(outs[i].p, outs[i].vc, outs[i].n))
                rg_note(&k, " out-parameter %d rs %08x cpp %08x;", i, *(unsigned *)outs[i].p, *(unsigned *)outs[i].vc);
            memcpy(outs[i].p, outs[i].vc, outs[i].n);
        }
        for (size_t i = 0; i < num_blocks; i++) {
            bm_block *b = &blocks[i];
            free(b->scratch);
            b->scratch = NULL;
            if (b->freed || !b->p)
                continue;
            const ubyte *c = rec_bytes + b->end;
            blocks_compared++;
            block_bytes_compared += b->size;
            if (!memcmp(b->p, c, b->size))
                continue;
            size_t o = 0;
            while (b->p[o] == c[o])
                o++;
            rg_note(&k, " block %d (%u bytes) +0x%x rs %02x cpp %02x;", (int)i, (unsigned)b->size, (unsigned)o, b->p[o], c[o]);
            memcpy(b->p, c, b->size);
        }
        if (rg_end(&k))
            rg_log_diff(&k, "compared calls):%s", k.why);
    }
};
#define NO_OUTS
#define COMPARE_VOID(id, cpp_call, rs_call, ...)                                                                         \
    RG_NESTED(&M, id, cpp_call);                                                                                         \
    cmp x(id);                                                                                                           \
    __VA_ARGS__;                                                                                                         \
    x.cpp();                                                                                                             \
    cpp_call;                                                                                                            \
    x.rust();                                                                                                            \
    rs_call;                                                                                                             \
    x.done()
#define COMPARE_RET(T, ck, id, cpp_call, rs_call, ...)                                                                   \
    RG_NESTED(&M, id, cpp_call);                                                                                         \
    cmp x(id);                                                                                                           \
    __VA_ARGS__;                                                                                                         \
    x.cpp();                                                                                                             \
    T cv = cpp_call;                                                                                                     \
    x.rust();                                                                                                            \
    T rv = rs_call;                                                                                                      \
    ck(&x.k, "result", rv, cv);                                                                                          \
    x.done();                                                                                                            \
    return cv

// Functions that write nothing but their result.
#define PURE(T, ck, id, cpp_call, rs_call)                                                                               \
    RG_NESTED(&M, id, cpp_call);                                                                                         \
    rg_check k;                                                                                                          \
    rg_begin(&k, &M, id);                                                                                                \
    M.cpp[id]++;                                                                                                         \
    T cv = cpp_call;                                                                                                     \
    T rv = rs_call;                                                                                                      \
    ck(&k, "result", rv, cv);                                                                                            \
    if (rg_end(&k))                                                                                                      \
        rg_log_diff(&k, "compared calls):%s", k.why);                                                                    \
    return cv
// The hottest: one outermost call in 61 goes on to the comparison.
#define SAMPLED(id, cpp_call)                                                                                            \
    static unsigned sample_n;                                                                                            \
    if (M.depth || ++sample_n % 61) {                                                                                    \
        M.cpp[id]++;                                                                                                     \
        return cpp_call;                                                                                                 \
    }
#define COUNT_RUST(id) (rs_bitmaps_counters[id]++)

void cmd_load_mipmaps() { COMPARE_VOID(BMF_CMD_LOAD_MIPMAPS, cpp_cmd_load_mipmaps(), rs_bitmaps_cmd_load_mipmaps()); }
void cmd_change_texture_res() { COMPARE_VOID(BMF_CMD_CHANGE_TEXTURE_RES, cpp_cmd_change_texture_res(), rs_bitmaps_cmd_change_texture_res()); }
int bm_calc_num_pixels(int w, int h, int n) { PURE(int, rg_ck_i, BMF_CALC_NUM_PIXELS, cpp_bm_calc_num_pixels(w, h, n), rs_bitmaps_calc_num_pixels(w, h, n)); }
void bm_read_vbm_header(const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id)
{
    COMPARE_VOID(BMF_READ_VBM_HEADER, cpp_bm_read_vbm_header(name, w, h, format, num_frames, num_levels, fps, path_id),
                 bitmaps_fr_read_vbm_header(name, w, h, format, num_frames, num_levels, fps, path_id),
                 x.out(w, 4).out(h, 4).out(format, 4).out(num_frames, 4).out(num_levels, 4).out(fps, 4));
}
void bm_set_mark() { COMPARE_VOID(BMF_SET_MARK, cpp_bm_set_mark(), rs_bitmaps_set_mark()); }
void bm_release_from_mark() { COMPARE_VOID(BMF_RELEASE_FROM_MARK, cpp_bm_release_from_mark(), rs_bitmaps_release_from_mark()); }
void bm_hash_insert(bitmap_entry *e) { COMPARE_VOID(BMF_HASH_INSERT, cpp_bm_hash_insert(e), rs_bitmaps_hash_insert(e)); }
void bm_close() { COMPARE_VOID(BMF_CLOSE, cpp_bm_close(), rs_bitmaps_close()); }
void bm_free_data(int bm, bool force) { COMPARE_VOID(BMF_FREE_DATA, cpp_bm_free_data(bm, force), rs_bitmaps_free_data(bm, force)); }
int bm_handle_to_index(int bm)
{
    SAMPLED(BMF_HANDLE_TO_INDEX, cpp_bm_handle_to_index(bm));
    PURE(int, rg_ck_i, BMF_HANDLE_TO_INDEX, cpp_bm_handle_to_index(bm), (COUNT_RUST(BMF_HANDLE_TO_INDEX), rs_bitmaps_handle_to_index(bm)));
}
void bm_set_reduce_textures(bool reduce) { COMPARE_VOID(BMF_SET_REDUCE_TEXTURES, cpp_bm_set_reduce_textures(reduce), rs_bitmaps_set_reduce_textures(reduce)); }
void bm_set_reduced(int bm, bool reduce) { COMPARE_VOID(BMF_SET_REDUCED, cpp_bm_set_reduced(bm, reduce), rs_bitmaps_set_reduced(bm, reduce)); }
void bm_init()
{
    read_fault();
    COMPARE_VOID(BMF_INIT, cpp_bm_init(), rs_bitmaps_init());
}
void bm_free_entry(int index) { COMPARE_VOID(BMF_FREE_ENTRY, cpp_bm_free_entry(index), rs_bitmaps_free_entry(index)); }
int bm_bytes_per_pixel(int format) { PURE(int, rg_ck_i, BMF_BYTES_PER_PIXEL, cpp_bm_bytes_per_pixel(format), rs_bitmaps_bytes_per_pixel(format)); }
int bm_bits_per_pixel(int format) { PURE(int, rg_ck_i, BMF_BITS_PER_PIXEL, cpp_bm_bits_per_pixel(format), rs_bitmaps_bits_per_pixel(format)); }
static int cmp_num_frames(int bm, float *secs)
{
    PURE(int, rg_ck_i, BMF_GET_NUM_FRAMES, cpp_bm_get_num_frames(bm, secs), ([&] {
        float s = 0.0f;
        COUNT_RUST(BMF_GET_NUM_FRAMES);
        int n = rs_bitmaps_get_num_frames(bm, secs ? &s : NULL);
        if (secs)
            rg_ck_f(&k, "anim_secs", s, *secs);
        return n;
    }()));
}
int bm_get_num_frames(int bm, float *anim_secs)
{
    SAMPLED(BMF_GET_NUM_FRAMES, cpp_bm_get_num_frames(bm, anim_secs));
    return cmp_num_frames(bm, anim_secs);
}
int bm_get_current_frame(int bm)
{
    SAMPLED(BMF_GET_CURRENT_FRAME, cpp_bm_get_current_frame(bm));
    PURE(int, rg_ck_i, BMF_GET_CURRENT_FRAME, cpp_bm_get_current_frame(bm), (COUNT_RUST(BMF_GET_CURRENT_FRAME), rs_bitmaps_get_current_frame(bm)));
}
int bm_find(const char *name) { PURE(int, rg_ck_i, BMF_FIND, cpp_bm_find(name), rs_bitmaps_find(name)); }
int bm_hash_name(const char *name) { PURE(int, rg_ck_i, BMF_HASH_NAME, cpp_bm_hash_name(name), rs_bitmaps_hash_name(name)); }
int bm_load(const char *name, int path_id, int unk)
{
    COMPARE_RET(int, rg_ck_i, BMF_LOAD, cpp_bm_load(name, path_id, unk), rs_bitmaps_load(name, path_id, unk));
}
int bm_load_internal(const char *name, int path_id, int force_new)
{
    COMPARE_RET(int, rg_ck_i, BMF_LOAD_INTERNAL, cpp_bm_load_internal(name, path_id, force_new), rs_bitmaps_load_internal(name, path_id, force_new));
}
int bm_read_header(const char *name, int *w, int *h, int *format, int *num_levels, int *num_frames, int *fps, int *size, int path_id)
{
    COMPARE_RET(int, rg_ck_i, BMF_READ_HEADER, cpp_bm_read_header(name, w, h, format, num_levels, num_frames, fps, size, path_id),
                rs_bitmaps_read_header(name, w, h, format, num_levels, num_frames, fps, size, path_id),
                x.out(w, 4).out(h, 4).out(format, 4).out(num_levels, 4).out(num_frames, 4).out(fps, 4).out(size, 4));
}
int bm_get_type_from_ext(const char *name) { PURE(int, rg_ck_i, BMF_GET_TYPE_FROM_EXT, cpp_bm_get_type_from_ext(name), rs_bitmaps_get_type_from_ext(name)); }
bitmap_entry *bm_alloc_entry() { COMPARE_RET(bitmap_entry *, rg_ck_p, BMF_ALLOC_ENTRY, cpp_bm_alloc_entry(), rs_bitmaps_alloc_entry()); }
bitmap_entry *bm_alloc_entries(int count) { COMPARE_RET(bitmap_entry *, rg_ck_p, BMF_ALLOC_ENTRIES, cpp_bm_alloc_entries(count), rs_bitmaps_alloc_entries(count)); }
void bm_prefer_vbm(char *name, int *handle, int path_id)
{
    // the name grows by at most its own extension's length
    COMPARE_VOID(BMF_PREFER_VBM, cpp_bm_prefer_vbm(name, handle, path_id), rs_bitmaps_prefer_vbm(name, handle, path_id),
                 x.out(name, strlen(name) + 1 > 256 ? 256 : strlen(name) + 1).out(handle, 4));
}
int bm_create_missing(const char *name) { COMPARE_RET(int, rg_ck_i, BMF_CREATE_MISSING, cpp_bm_create_missing(name), rs_bitmaps_create_missing(name)); }
int bm_reload(int bm) { COMPARE_RET(int, rg_ck_i, BMF_RELOAD, cpp_bm_reload(bm), rs_bitmaps_reload(bm)); }
int bm_replace_file(int bm, const char *name, int path_id)
{
    COMPARE_RET(int, rg_ck_i, BMF_REPLACE_FILE, cpp_bm_replace_file(bm, name, path_id), rs_bitmaps_replace_file(bm, name, path_id));
}
bool bm_is_valid_size(int w, int h) { PURE(bool, rg_ck_i, BMF_IS_VALID_SIZE, cpp_bm_is_valid_size(w, h), rs_bitmaps_is_valid_size(w, h)); }
static int cmp_dimensions(int bm, int *w, int *h)
{
    PURE(int, rg_ck_i, BMF_GET_DIMENSIONS, (cpp_bm_get_dimensions(bm, w, h), *w), ([&] {
        int rw = 0, rh = 0;
        COUNT_RUST(BMF_GET_DIMENSIONS);
        rs_bitmaps_get_dimensions(bm, &rw, &rh);
        rg_ck_i(&k, "h", rh, *h);
        return rw;
    }()));
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    SAMPLED(BMF_GET_DIMENSIONS, cpp_bm_get_dimensions(bm, w, h));
    cmp_dimensions(bm, w, h);
}
static int cmp_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels)
{
    int rw = *w, rh = *h, rp = *num_pixels, rl = *num_levels;      // the last two are not written for an empty entry
    PURE(int, rg_ck_i, BMF_GET_MIPMAP_INFO, (cpp_bm_get_mipmap_info(bm, w, h, num_pixels, num_levels), *w), ([&] {
        rs_bitmaps_get_mipmap_info(bm, &rw, &rh, &rp, &rl);
        rg_ck_i(&k, "h", rh, *h);
        rg_ck_i(&k, "num_pixels", rp, *num_pixels);
        rg_ck_i(&k, "num_levels", rl, *num_levels);
        return rw;
    }()));
}
void bm_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels) { cmp_mipmap_info(bm, w, h, num_pixels, num_levels); }
int bm_get_format(int bm)
{
    SAMPLED(BMF_GET_FORMAT, cpp_bm_get_format(bm));
    PURE(int, rg_ck_i, BMF_GET_FORMAT, cpp_bm_get_format(bm), rs_bitmaps_get_format(bm));
}
bool bm_has_alpha(int bm)
{
    SAMPLED(BMF_HAS_ALPHA, cpp_bm_has_alpha(bm));
    PURE(bool, rg_ck_i, BMF_HAS_ALPHA, cpp_bm_has_alpha(bm), rs_bitmaps_has_alpha(bm));
}
int bm_get_data(int bm, void **data, void **palette)
{
    PURE(int, rg_ck_i, BMF_GET_DATA, cpp_bm_get_data(bm, data, palette), ([&] {
        void *rd = NULL, *rp = NULL;
        int f = rs_bitmaps_get_data(bm, &rd, &rp);
        rg_ck_p(&k, "data", rd, *data);
        rg_ck_p(&k, "palette", rp, *palette);
        return f;
    }()));
}
int bm_lock(int bm, ubyte **data, ubyte **palette)
{
    COMPARE_RET(int, rg_ck_i, BMF_LOCK, cpp_bm_lock(bm, data, palette), rs_bitmaps_lock(bm, data, palette), x.out(data, 8).out(palette, 8));
}
bool bm_lock_tga(int index) { COMPARE_RET(bool, rg_ck_i, BMF_LOCK_TGA, cpp_bm_lock_tga(index), rs_bitmaps_lock_tga(index)); }
void bm_lock_vbm(int index) { COMPARE_VOID(BMF_LOCK_VBM, cpp_bm_lock_vbm(index), bitmaps_fr_lock_vbm(index)); }
bool bm_lock_pcx(int index) { COMPARE_RET(bool, rg_ck_i, BMF_LOCK_PCX, cpp_bm_lock_pcx(index), rs_bitmaps_lock_pcx(index)); }
bool bm_lock_m2v(int index) { COMPARE_RET(bool, rg_ck_i, BMF_LOCK_M2V, cpp_bm_lock_m2v(index), rs_bitmaps_lock_m2v(index)); }
void bm_unlock(int bm) { COMPARE_VOID(BMF_UNLOCK, cpp_bm_unlock(bm), rs_bitmaps_unlock(bm)); }
const char *bm_get_filename(int bm) { PURE(const char *, rg_ck_p, BMF_GET_FILENAME, cpp_bm_get_filename(bm), rs_bitmaps_get_filename(bm)); }
void bm_release(int bm) { COMPARE_VOID(BMF_RELEASE, cpp_bm_release(bm), rs_bitmaps_release(bm)); }
int bm_create(int format, int w, int h, void *data, void *palette, int a6)
{
    COMPARE_RET(int, rg_ck_i, BMF_CREATE, cpp_bm_create(format, w, h, data, palette, a6), rs_bitmaps_create(format, w, h, data, palette, a6));
}
void bm_set_preload_on_load(int on) { COMPARE_VOID(BMF_SET_PRELOAD_ON_LOAD, cpp_bm_set_preload_on_load(on), rs_bitmaps_set_preload_on_load(on)); }
int imin(int a, int b)
{
    SAMPLED(BMF_IMIN, cpp_imin(a, b));
    PURE(int, rg_ck_i, BMF_IMIN, cpp_imin(a, b), rs_bitmaps_imin(a, b));
}

// A screenshot's rows: the Rust writes into memory of its own, from the row as it was (16-bit pixels are changed in place, and
// then back). Where the original leaves bytes of a packet unwritten (a source pixel smaller than the target's, 16-bit to 16-bit;
// gr_screenshot asks for neither) only the length is compared.
int tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes)
{
    RG_NESTED(&M, BMF_TGA_RLE_ENCODE_ROW, cpp_tga_rle_encode_row(dst, src, dst_bpp, src_bpp, row_bytes));
    rg_check k;
    rg_begin(&k, &M, BMF_TGA_RLE_ENCODE_ROW);
    ubyte *row = (ubyte *)malloc(row_bytes + 1), *out = (ubyte *)malloc((size_t)row_bytes * 5 + 1024);
    memcpy(row, src, row_bytes);
    M.cpp[BMF_TGA_RLE_ENCODE_ROW]++;
    int n = cpp_tga_rle_encode_row(dst, src, dst_bpp, src_bpp, row_bytes);
    ubyte *after = (ubyte *)malloc(row_bytes + 1);
    memcpy(after, src, row_bytes);
    memcpy(src, row, row_bytes);
    int r = rs_bitmaps_tga_rle_encode_row(out, src, dst_bpp, src_bpp, row_bytes);
    rg_ck_i(&k, "result", r, n);
    bool whole = src_bpp == 2 ? dst_bpp == 3 || dst_bpp == 1 : src_bpp >= dst_bpp;
    if (r == n && whole && memcmp(out, dst, n))
        rg_note(&k, " the packets differ;");
    if (memcmp(after, src, row_bytes))
        rg_note(&k, " the source row differs;");
    memcpy(src, after, row_bytes);
    free(after);
    free(row);
    free(out);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return n;
}

// Called from inside the module only, so these are compared as parts of bm_lock, bm_load and tga_rle_encode_row; a call from
// outside would run the C++ alone (the sizes of its buffers are not known here).
int tga_convert_pixels(ubyte *dst, ubyte *src, int count, int src_bpp, int dst_bpp)
{
    RG_TRACE_ONLY(&M, BMF_TGA_CONVERT_PIXELS, cpp_tga_convert_pixels(dst, src, count, src_bpp, dst_bpp));
}
int tga_rle_decode(ubyte *dst, ubyte *src, int n, int pixel_size) { RG_TRACE_ONLY(&M, BMF_TGA_RLE_DECODE, cpp_tga_rle_decode(dst, src, n, pixel_size)); }
void copy_pixels_advance(int n, ubyte **dst, ubyte **src, int size) { RG_TRACE_ONLY(&M, BMF_COPY_PIXELS_ADVANCE, cpp_copy_pixels_advance(n, dst, src, size)); }
int tga_read_bitmap(const char *name, ubyte *data, ubyte *palette, int unused, int path_id)
{
    RG_TRACE_ONLY(&M, BMF_TGA_READ_BITMAP, cpp_tga_read_bitmap(name, data, palette, unused, path_id));
}
int pcx_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id)
{
    RG_TRACE_ONLY(&M, BMF_PCX_READ_BITMAP, cpp_pcx_read_bitmap(name, data, palette, path_id));
}
int bytes_equal(ubyte *a, ubyte *b, int n) { PURE(int, rg_ck_i, BMF_BYTES_EQUAL, cpp_bytes_equal(a, b, n), rs_bitmaps_bytes_equal(a, b, n)); }
int tga_read_header(const char *name, int *w, int *h, int *bpp, void *unused1, void *unused2, int path_id)
{
    COMPARE_RET(int, rg_ck_i, BMF_TGA_READ_HEADER, cpp_tga_read_header(name, w, h, bpp, unused1, unused2, path_id),
                bitmaps_fr_tga_read_header(name, w, h, bpp, path_id), x.out(w, 4).out(h, 4).out(bpp, 4));
}
int pcx_read_header(const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id)
{
    RG_TRACE_ONLY(&M, BMF_PCX_READ_HEADER, cpp_pcx_read_header(name, w, h, bpp, palette, path_id));
}
int m2v_read_header(const char *name, int *w, int *h, int unused)
{
    COMPARE_RET(int, rg_ck_i, BMF_M2V_READ_HEADER, cpp_m2v_read_header(name, w, h, unused), bitmaps_fr_m2v_read_header(name, w, h),
                x.out(w, 4).out(h, 4));
}
int m2v_read_bitmap(const char *name, ubyte **data, int unused)
{
    COMPARE_RET(int, rg_ck_i, BMF_M2V_READ_BITMAP, cpp_m2v_read_bitmap(name, data, unused), bitmaps_fr_m2v_read_bitmap(name, data), x.out(data, 8));
}
const char *bm_image_error_string(int n)
{
    PURE(const char *, [](rg_check *k, const char *, const char *r, const char *c) {
        if (strcmp(r, c))
            rg_note(k, " rs \"%s\" cpp \"%s\";", r, c);
    }, BMF_IMAGE_ERROR_STRING, cpp_bm_image_error_string(n), rs_bitmaps_image_error_string(n));
}

// The Rust writes a second file beside the C++'s; the two are compared and the second one removed.
static bool same_files(const char *a, const char *b)
{
    FILE *x = fopen(a, "rb"), *y = fopen(b, "rb");
    bool same = (x != NULL) == (y != NULL);
    while (same && x) {
        char p[4096], q[4096];
        size_t n = fread(p, 1, sizeof p, x), m = fread(q, 1, sizeof q, y);
        same = n == m && !memcmp(p, q, n);
        if (n < sizeof p)
            break;
    }
    if (x) fclose(x);
    if (y) fclose(y);
    return same;
}
void jpeg_write_file(const char *name, ubyte *rgb, int w, int h)
{
    RG_NESTED(&M, BMF_JPEG_WRITE_FILE, cpp_jpeg_write_file(name, rgb, w, h));
    rg_check k;
    rg_begin(&k, &M, BMF_JPEG_WRITE_FILE);
    char second[600];
    _snprintf(second, sizeof second, "%s.rust-check", name);
    second[sizeof second - 1] = 0;
    M.cpp[BMF_JPEG_WRITE_FILE]++;
    cpp_jpeg_write_file(name, rgb, w, h);
    rs_bitmaps_jpeg_write_file(second, rgb, w, h);
    if (!same_files(second, name))
        rg_note(&k, " the files differ (%dx%d);", w, h);
    remove(second);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#endif // RUST_BITMAPS_CHECK
#endif // RUST_BITMAPS
