// The differential test of the Rust port's bitmaps module (2026-12-19, round 11; src/rust/notes/bitmaps.md): the 60 ported
// functions of vsdk/bmpman.cpp, vsdk/targautils.cpp and the JPEG writer, the C++ reference body (cpp_<name>, the units
// compiled with RUST_BITMAPS) against the Rust export, with stand-ins for what they call: File over the game's archives
// (mapped read-only) and made-up files, StringPool, the renderer, the console, HiResInterface, new and delete. Every
// stand-in logs its call. After each side the log, the result, the units' whole state, the out-parameters and every byte
// allocated are kept; the state before is written back for the other side. The C++'s state goes on to the next call, so the
// table fills, is marked, released and reused as in the game. Built and run by tools/rust-bitmaps-difftest.mjs. Not original
// code; no game files.
//
//   bitmaps-difftest.exe CASES SEED ONLY ARCHIVE...    ONLY: -1, or a function's number (a mutant's run: that function most of
//                                                      the time, and the end at its first difference)
//   bitmaps-difftest-check.exe CASES SEED F ARCHIVE... BITMAPS_TEST_CHECK: the same calls through the public names of the
//                                                      check build's glue, with planted fault F (0 none); exit code 0
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "engine/rust/bitmaps_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/console.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/stringpool.h"
#include "experimental/experimental.h"

extern StringPool bm_name_string_pool;

// ---- Other units' data ---------------------------------------------------------------------------------------------------
int milliseconds_unpaused;
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
char string_buffer[0x200];

// ---- The random numbers, the log --------------------------------------------------------------------------------------------
static uint64_t rng = 1;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t rnd() { rng += 0x9e3779b97f4a7c15ull; return mix(rng); }
static int rndi(int n) { return (int)(rnd() % (unsigned)n); }
static int rndr(int a, int b) { return a + rndi(b - a + 1); }

#define LOG_MAX 4096
struct log_t { int n; uint64_t h; uint64_t v[LOG_MAX]; };
static log_t log_c, log_r, *cur_log = &log_c;
static uint64_t case_seed;
static void lg(uint64_t x)
{
    cur_log->h = mix(cur_log->h ^ (x + 0x1234567ull * (uint64_t)(cur_log->n + 1)));
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n] = x;
    cur_log->n++;
}
static uint64_t hb(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static uint64_t sh(const char *s) { return s ? hb(s, strlen(s)) : 0x5a5a; }
static uint64_t ans(uint64_t k) { return mix(case_seed * 0x9e3779b97f4a7c15ull + k * 1000003u); }
static void call(int id) { lg(0x1000 + id); }

static void *error_jump[5];
static bool can_jump;
static void fatal(const char *why)
{
    if (!can_jump) {
        printf("fatal error outside a guarded call: %s\n", why);
        fflush(stdout);
        _exit(3);
    }
    __builtin_longjmp(error_jump, 1);
}
void DebugError(const char *file, int line, const char *msg)
{
    call(1); lg(sh(file)); lg(line); lg(sh(msg));
    fatal(msg);
}

// ---- The memory: new[] from an arena both sides get back ----------------------------------------------------------------------
#define ARENA (320u << 20)
#define PAD 2048
static ubyte *arena;
static size_t arena_at;
static void *arena_new(size_t n)
{
    lg(0x2000); lg(n);
    if (n > (64u << 20))
        fatal("a huge allocation");
    ubyte *p = arena + arena_at;
    arena_at += (n + PAD + 15) & ~(size_t)15;
    if (arena_at > ARENA) { printf("arena full\n"); _exit(2); }
    memset(p, 0xcd, n + PAD);             // fresh memory is not zero
    return p;
}
void *operator new(size_t n) { return arena_new(n); }
void *operator new[](size_t n) { return arena_new(n); }
void operator delete(void *p) noexcept { lg(0x2001); lg((uint64_t)p); }
void operator delete[](void *p) noexcept { lg(0x2001); lg((uint64_t)p); }

// ---- The files ------------------------------------------------------------------------------------------------------------------
struct entry { char name[64]; const ubyte *p; int size; int archive; int next; };
static entry *files;
static int num_files, cap_files, cur_archive;
#define BUCKETS 65536
static int bucket[BUCKETS];
static unsigned name_hash(const char *s)
{
    unsigned h = 0;
    for (; *s; s++)
        h = h * 31 + (unsigned char)tolower((unsigned char)*s);
    return h % BUCKETS;
}
static void add_file(const char *name, const ubyte *p, int size, int archive)
{
    if (num_files == cap_files) {
        cap_files = cap_files ? cap_files * 2 : 4096;
        files = (entry *)realloc(files, cap_files * sizeof *files);
    }
    entry &e = files[num_files];
    memset(&e, 0, sizeof e);
    strncpy(e.name, name, 63);
    e.p = p; e.size = size; e.archive = archive;
    unsigned h = name_hash(e.name);
    e.next = bucket[h];
    bucket[h] = ++num_files;
}
// The current archive's file first, then the last one added.
static const entry *find_file(const char *name, int path_id)
{
    if (!name || !*name || path_id == 5)          // path 5 holds nothing
        return NULL;
    const entry *other = NULL;
    for (int i = bucket[name_hash(name)]; i; i = files[i - 1].next)
        if (_stricmp(files[i - 1].name, name) == 0) {
            if (files[i - 1].archive == cur_archive)
                return &files[i - 1];
            if (!other)
                other = &files[i - 1];
        }
    return other;
}
static struct { const entry *e; int pos, error; } slots[64];
static int num_slots;
static int get_bytes(File *f, void *buf, int len)
{
    if (f->slot < 0 || slots[f->slot].error || len < 0)
        return 0;
    auto &s = slots[f->slot];
    int got = s.e->size - s.pos < len ? s.e->size - s.pos : len;
    if (got < 0) got = 0;
    memcpy(buf, s.e->p + s.pos, got);
    s.pos += got;
    if (got < len)
        s.error = -1;
    return got;
}
File::File() { slot = -1; path_id = -7; found = false; packentry = NULL; full_path[0] = 0; }
File::~File() { if (slot >= 0) close(); }
int File::open(const char *name, int mode, int path)
{
    call(10); lg(sh(name)); lg(mode); lg(path);
    slot = -1;
    const entry *e = find_file(name, path);
    if (!e)
        return -4;
    path_id = 40 + e->archive;
    slot = num_slots++ % 64;
    slots[slot].e = e; slots[slot].pos = 0; slots[slot].error = 0;
    return 0;
}
int File::close() { call(11); lg(slot >= 0 ? slots[slot].pos : -1); slot = -1; return 0; }
int File::error() { call(12); return slot < 0 ? -6 : slots[slot].error; }
int File::seek(int pos, int origin)
{
    call(13); lg(pos); lg(origin);
    if (slot < 0)
        return -1;
    auto &s = slots[slot];
    int at = origin == 1 ? s.pos + pos : pos;
    if (at < 0 || at > s.e->size) { s.error = -99999; return -99999; }
    s.pos = at;
    return 0;
}
int File::size(const char *name, int path) { call(14); lg(sh(name)); lg(path); return slot < 0 ? 0 : slots[slot].e->size; }
int File::tell() { call(15); return slot < 0 ? 0 : slots[slot].pos; }
int File::read(void *buf, int len, int a, int b) { call(16); lg(len); lg(a); lg(b); return get_bytes(this, buf, len); }
int File::read_int(int, int def) { call(17); int v = def; get_bytes(this, &v, 4); return v; }
short File::read_int16(int, short def) { call(18); short v = def; get_bytes(this, &v, 2); return v; }
char File::read_int8(int, char def) { call(19); char v = def; get_bytes(this, &v, 1); return v; }
ubyte File::read_uint8(int, ubyte def) { call(20); ubyte v = def; get_bytes(this, &v, 1); return v; }
bool File::find(const char *name, int path) { call(21); lg(sh(name)); lg(path); return find_file(name, path) != NULL; }
void file_change_ext(char *out, const char *name, const char *ext)
{
    strcpy(out, name);
    char *dot = strrchr(out, '.');
    strcpy(dot ? dot : out + strlen(out), ext);
}

// ---- The string pool ----------------------------------------------------------------------------------------------------------------
StringPool::StringPool(char *p, int n, bool a) { pool = p; max_length = n; allocated = a; length = count = 0; }
StringPool::~StringPool() {}
int StringPool::GetLength() { call(30); return length; }
void StringPool::SetLength(unsigned int n) { call(31); if (n <= (unsigned)max_length) length = n; }
void StringPool::Reset() { call(32); length = count = 0; }
char *StringPool::Add(const char *s)
{
    call(33); lg(sh(s));
    int n = (int)strlen(s) + 1;
    if (length + n > max_length)
        fatal("the name pool is full");
    char *d = pool + length;
    memcpy(d, s, n);
    length += n;
    count++;
    return d;
}

// ---- The renderer, the console, HiResInterface ----------------------------------------------------------------------------------------
void gr_mark_texture_dirty(int bm) { call(40); lg(bm); }
void gr_tcache_free(int bm) { call(41); lg(bm); }
// As the back end does: locks the pixels, unlocks them.
void gr_page_in(int bm, int flags)
{
    call(42); lg(bm); lg(flags);
    ubyte *d = NULL, *p = NULL;
    lg(bm_lock(bm, &d, &p));
    bm_unlock(bm);
}
void exp_bm_entries_allocated(int index, int count) { call(43); lg(index); lg(count); }
void exp_bm_loaded(int index, int count, const char *s, int w, int h, bool r) { call(44); lg(index); lg(count); lg(sh(s)); lg(w); lg(h); lg(r); }
bool exp_bm_nominal_size(int index, int *w, int *h)
{
    if (index % 8 != 3)
        return false;
    *w = 77; *h = 55;
    return true;
}
console_command::console_command(const char *, const char *, void (*)()) {}
void process_command(int types)
{
    static const unsigned a[4] = { ARG_TRUE, ARG_FALSE, ARG_NONE, 0 };
    call(45); lg(types);
    arg_type = a[ans(45) % 4];
}
void print_to_console(const char *s, int flags) { call(46); lg(sh(s)); lg(flags); }

// ---- The made-up files: every type and fault the readers know --------------------------------------------------------------------------------
static ubyte *made;
static int made_at, made_start;
static void put(int c) { made[made_at++] = (ubyte)c; }
static void put16(int v) { put(v); put(v >> 8); }
static void put32(int v) { put16(v); put16(v >> 16); }
static void put_random(int n) { while (n-- > 0) put((int)rnd()); }
static void end_file(const char *name, bool cut)
{
    int size = made_at - made_start;
    if (cut)
        size = rndi(size + 1);
    add_file(name, made + made_start, size, -1);
    made_start = made_at;
}
static void make_tga(const char *name, int w, int h, int bits, bool errors)
{
    static const int types8[4] = { 1, 9, 3, 11 }, types[2] = { 2, 10 };
    int type = bits == 8 ? types8[rndi(6) % (rndi(3) ? 2 : 4)] : types[rndi(2)];
    int bad = errors && rndi(5) == 0 ? rndr(1, 4) : 0;
    int colours = bits == 8 ? (rndi(3) ? 256 : rndr(1, 300)) : 0;
    put(rndi(6) == 0 ? rndr(1, 30) : 0);                // image id: the reader seeks to this absolute offset
    put(bits == 8 ? 1 : 0); put(bad == 1 ? 7 : type);
    put16(0); put16(colours); put(24); put16(0); put16(0); put16(w); put16(h);
    put(bad == 2 ? 15 : bits);
    put((rndi(2) ? 0x20 : 0) | (bad == 3 ? 4 : rndi(3) == 0 ? 8 : rndi(4) == 0 ? 1 : 0));
    put_random(colours * 3);
    int px = bits / 8;
    if (type < 9) {
        put_random(w * h * px);
    } else if (rndi(4)) {                                 // packets that end with the row
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w;) {
                int n = rndr(1, w - x > 128 ? 128 : w - x);
                bool run = rndi(2);
                put(run ? 0x80 | (n - 1) : n - 1);
                put_random(run ? px : n * px);
                x += n;
            }
    } else {                                              // packets across rows
        for (int i = 0; i < w * h * 2 + 128 * h;) {      // each row drops its last packet's rest
            int n = rndr(1, 128);
            bool run = rndi(2);
            put(run ? 0x80 | (n - 1) : n - 1);
            put_random(run ? px : n * px);
            i += n;
        }
    }
    put_random(64 + (type >= 9 ? h * 520 : 0));           // an id length moves the data: other packets, up to 513 bytes a row more
    end_file(name, bad == 4);
}
static void make_files(bool errors)
{
    made = (ubyte *)malloc(96 << 20);
    char name[64];
    static const int bits[4] = { 8, 16, 24, 32 };
    for (int i = 0; i < 60; i++) {
        int b = bits[rndi(4)], w = 4 << rndi(6), h = 4 << rndi(6);
        if (rndi(6) == 0) { w = rndr(1, 90); h = rndr(1, 90); }
        sprintf(name, "m%02d.tga", i);
        make_tga(name, w, h, b, errors);
        for (int k = 1; rndi(5) && (w >> k) && (h >> k) && i % 3; k++) {
            sprintf(name, i % 20 == 7 ? "m%02d-mip%d.tga" : "m%02d-mip%d.tga", i, k);
            bool odd = rndi(8) == 0;                      // a level of another size or depth ends the chain
            make_tga(name, (w >> k) + (odd && k & 1), h >> k, odd && !(k & 1) ? 48 - bits[rndi(2) + 1] : b, false);
        }
    }
    make_tga("a-name-far-too-long-for-a-level-of-its-own.tga", 64, 64, 24, false);
    make_tga("noext.tga", 8, 8, 24, false);
    make_tga("two.tga", 32, 32, 24, false);               // at half size it has the size and the one level of one.tga
    make_tga("two-mip1.tga", 16, 16, 24, false);
    make_tga("one.tga", 16, 16, 24, false);
    for (int i = 0; i < 50; i++) {                        // some beside a .tga of the same name
        int frames = rndi(2) ? 1 : rndr(2, 40), w = 4 << rndi(6), h = 4 << rndi(6), levels = rndi(2) ? rndi(4) : 0;
        put('V'); put('B'); put('M'); put(' '); put32(1); put32(w); put32(h); put32(rndi(4)); put32(rndi(5) ? rndr(1, 30) : 0);
        put32(frames); put32(levels);
        put_random(frames * bm_calc_num_pixels(w, h, levels + 1) * 2);
        sprintf(name, "%c%02d.vbm", i % 3 ? 'b' : 'm', i);
        end_file(name, false);
    }
    for (int i = 0; i < 20; i++) {
        int w = rndr(1, 150), h = rndr(1, 60), line = w + (rndi(3) ? 0 : rndi(5)), bad = errors && rndi(4) == 0 ? rndr(1, 6) : 0;
        put(bad == 1 ? 11 : 10); put(bad == 2 ? 3 : 5); put(bad == 3 ? 0 : 1); put(bad == 4 ? 1 : 8);
        int x0 = rndi(2) * rndi(50), y0 = rndi(2) * rndi(50);
        put16(x0); put16(y0); put16(x0 + w - 1); put16(y0 + h - 1);
        put_random(0x41 - 12); put(bad == 5 ? 3 : 1); put16(line); put_random(0x80 - 0x44);
        for (int n = 0; n < line * h;) {                  // runs may cross lines
            int r = rndr(0, 63);
            if (rndi(2)) { put(0xc0 | r); put((int)rnd()); n += r ? r : 1; } else { put(rndi(0xc0)); n++; }
        }
        put_random(1200);
        sprintf(name, "p%02d.pcx", i);
        end_file(name, bad == 6);
    }
    for (int i = 0; i < 10; i++) {
        put32(0xb3010000);
        put_random(rndr(4, 3000));
        sprintf(name, "v%02d.m2v", i);
        end_file(name, errors && i < 3);
    }
}

// ---- The archives (file_packfile.cpp's layout; tools/vpp.mjs) ------------------------------------------------------------------------------------
static int num_archives;
static bool map_archive(const char *path)
{
    HANDLE f = CreateFileA(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE)
        return false;
    HANDLE m = CreateFileMappingA(f, NULL, PAGE_READONLY, 0, 0, NULL);
    const ubyte *p = m ? (const ubyte *)MapViewOfFile(m, FILE_MAP_READ, 0, 0, 0) : NULL;
    if (!p || *(const unsigned *)p != 0x51890ace)
        return false;
    int n = *(const int *)(p + 8);
    size_t sector = 1 + (n + 31) / 32;
    for (int i = 0; i < n; i++) {
        const ubyte *e = p + 0x800 + i * 0x40;
        char name[0x3d];
        memcpy(name, e, 0x3c);
        name[0x3c] = 0;
        int size = *(const int *)(e + 0x3c);
        if (bm_get_type_from_ext(name) != BM_TYPE_NONE)
            add_file(name, p + sector * 0x800, size, num_archives);
        sector += ((size_t)size + 0x7ff) >> 11;
    }
    num_archives++;
    return true;
}

#ifndef BITMAPS_TEST_CHECK
// ---- The public names: the C++ bodies (they call each other by them) -----------------------------------------------------------------------------------
void cmd_load_mipmaps() { cpp_cmd_load_mipmaps(); }
void cmd_change_texture_res() { cpp_cmd_change_texture_res(); }
int bm_calc_num_pixels(int w, int h, int n) { return cpp_bm_calc_num_pixels(w, h, n); }
void bm_read_vbm_header(const char *n, int *w, int *h, int *f, int *nf, int *nl, int *fps, int p) { cpp_bm_read_vbm_header(n, w, h, f, nf, nl, fps, p); }
void bm_set_mark() { cpp_bm_set_mark(); }
void bm_release_from_mark() { cpp_bm_release_from_mark(); }
void bm_hash_insert(bitmap_entry *e) { cpp_bm_hash_insert(e); }
void bm_close() { cpp_bm_close(); }
void bm_free_data(int bm, bool f) { cpp_bm_free_data(bm, f); }
int bm_handle_to_index(int bm) { return cpp_bm_handle_to_index(bm); }
void bm_set_reduce_textures(bool r) { cpp_bm_set_reduce_textures(r); }
void bm_set_reduced(int bm, bool r) { cpp_bm_set_reduced(bm, r); }
void bm_init() { cpp_bm_init(); }
void bm_free_entry(int i) { cpp_bm_free_entry(i); }
int bm_bytes_per_pixel(int f) { return cpp_bm_bytes_per_pixel(f); }
int bm_bits_per_pixel(int f) { return cpp_bm_bits_per_pixel(f); }
int bm_get_num_frames(int bm, float *s) { return cpp_bm_get_num_frames(bm, s); }
int bm_get_current_frame(int bm) { return cpp_bm_get_current_frame(bm); }
int bm_find(const char *n) { return cpp_bm_find(n); }
int bm_hash_name(const char *n) { return cpp_bm_hash_name(n); }
int bm_load(const char *n, int p, int u) { return cpp_bm_load(n, p, u); }
int bm_load_internal(const char *n, int p, int f) { return cpp_bm_load_internal(n, p, f); }
int bm_read_header(const char *n, int *w, int *h, int *f, int *nl, int *nf, int *fps, int *s, int p) { return cpp_bm_read_header(n, w, h, f, nl, nf, fps, s, p); }
int bm_get_type_from_ext(const char *n) { return cpp_bm_get_type_from_ext(n); }
bitmap_entry *bm_alloc_entry() { return cpp_bm_alloc_entry(); }
bitmap_entry *bm_alloc_entries(int n) { return cpp_bm_alloc_entries(n); }
void bm_prefer_vbm(char *n, int *h, int p) { cpp_bm_prefer_vbm(n, h, p); }
int bm_create_missing(const char *n) { return cpp_bm_create_missing(n); }
int bm_reload(int bm) { return cpp_bm_reload(bm); }
int bm_replace_file(int bm, const char *n, int p) { return cpp_bm_replace_file(bm, n, p); }
bool bm_is_valid_size(int w, int h) { return cpp_bm_is_valid_size(w, h); }
void bm_get_dimensions(int bm, int *w, int *h) { cpp_bm_get_dimensions(bm, w, h); }
void bm_get_mipmap_info(int bm, int *w, int *h, int *p, int *l) { cpp_bm_get_mipmap_info(bm, w, h, p, l); }
int bm_get_format(int bm) { return cpp_bm_get_format(bm); }
bool bm_has_alpha(int bm) { return cpp_bm_has_alpha(bm); }
int bm_get_data(int bm, void **d, void **p) { return cpp_bm_get_data(bm, d, p); }
int bm_lock(int bm, ubyte **d, ubyte **p) { return cpp_bm_lock(bm, d, p); }
bool bm_lock_tga(int i) { return cpp_bm_lock_tga(i); }
void bm_lock_vbm(int i) { cpp_bm_lock_vbm(i); }
bool bm_lock_pcx(int i) { return cpp_bm_lock_pcx(i); }
bool bm_lock_m2v(int i) { return cpp_bm_lock_m2v(i); }
void bm_unlock(int bm) { cpp_bm_unlock(bm); }
const char *bm_get_filename(int bm) { return cpp_bm_get_filename(bm); }
void bm_release(int bm) { cpp_bm_release(bm); }
int bm_create(int f, int w, int h, void *d, void *p, int a) { return cpp_bm_create(f, w, h, d, p, a); }
void bm_set_preload_on_load(int on) { cpp_bm_set_preload_on_load(on); }
int imin(int a, int b) { return cpp_imin(a, b); }
int tga_rle_encode_row(ubyte *d, ubyte *s, int db, int sb, int n) { return cpp_tga_rle_encode_row(d, s, db, sb, n); }
int tga_convert_pixels(ubyte *d, ubyte *s, int n, int sb, int db) { return cpp_tga_convert_pixels(d, s, n, sb, db); }
int bytes_equal(ubyte *a, ubyte *b, int n) { return cpp_bytes_equal(a, b, n); }
int tga_read_header(const char *n, int *w, int *h, int *b, void *x, void *y, int p) { return cpp_tga_read_header(n, w, h, b, x, y, p); }
int tga_rle_decode(ubyte *d, ubyte *s, int n, int ps) { return cpp_tga_rle_decode(d, s, n, ps); }
void copy_pixels_advance(int n, ubyte **d, ubyte **s, int size) { cpp_copy_pixels_advance(n, d, s, size); }
int tga_read_bitmap(const char *n, ubyte *d, ubyte *pal, int u, int p) { return cpp_tga_read_bitmap(n, d, pal, u, p); }
int pcx_read_header(const char *n, int *w, int *h, int *b, ubyte *pal, int p) { return cpp_pcx_read_header(n, w, h, b, pal, p); }
int pcx_read_bitmap(const char *n, ubyte *d, ubyte *pal, int p) { return cpp_pcx_read_bitmap(n, d, pal, p); }
int m2v_read_header(const char *n, int *w, int *h, int u) { return cpp_m2v_read_header(n, w, h, u); }
int m2v_read_bitmap(const char *n, ubyte **d, int u) { return cpp_m2v_read_bitmap(n, d, u); }
const char *bm_image_error_string(int n) { return cpp_bm_image_error_string(n); }
void jpeg_write_file(const char *n, ubyte *rgb, int w, int h) { cpp_jpeg_write_file(n, rgb, w, h); }
#endif

// ---- The world --------------------------------------------------------------------------------------------------------------------------------------------
static int oi[8];                 // out-parameters
static float of;
static ubyte *op[2];
static char text[300];
static ubyte *buf_a, *buf_b;      // this case's buffers, in the arena
struct range { const char *name; void *p; size_t n; };
static const range ranges[] = {
#define R(v) { #v, (void *)&v, sizeof v },
    R(oi) R(of) R(op) R(text) R(arg_type) R(string_buffer) R(Load_mipmaps) R(bm_mark_name_pool_length) R(bm_missing_created)
    R(bm_reduce_textures) R(bm_inited) R(bm_mark_active) R(bm_preload_on_load) R(tga_last_path_id) R(bm_name_string_pool)
    // the pointer before the table: bm_hash_insert of an entry with checksum -1 goes there first (notes, "Traps")
    { "bm_hash_table[-1]", (void *)((ubyte *)bm_hash_table - sizeof(void *)), sizeof(void *) },
    R(bm_used_list) R(bm_free_list) R(bm_bitmaps) R(bm_hash_table) R(bm_name_pool) R(bm_hash_table_mark) R(bm_missing_bitmap_pixels)
#undef R
};
enum { NUM_RANGES = sizeof ranges / sizeof ranges[0] };
static size_t world_size() { size_t n = 0; for (auto &r : ranges) n += r.n; return n; }
static const char *const user_name = "USERBMAP";
// bm_create's name is each side's own literal: one pointer for both.
static void same_user_names()
{
    for (bitmap_entry &e : bm_bitmaps)
        if (e.name && (e.name < bm_name_pool || e.name >= bm_name_pool + BM_NAME_POOL_SIZE) && !strcmp(e.name, "USERBMAP"))
            e.name = user_name;
}
static void world_get(ubyte *b) { for (auto &r : ranges) { memcpy(b, r.p, r.n); b += r.n; } }
static void world_set(const ubyte *b) { for (auto &r : ranges) { memcpy(r.p, b, r.n); b += r.n; } }

static const char *const fn_names[BMF_COUNT] = {
#define N(id, name) #name,
    BITMAPS_FUNCTIONS(N)
#undef N
};

// ---- One call ------------------------------------------------------------------------------------------------------------------------------------------------------
struct args_t { int f; int i[7]; bool b; const char *name; };
#ifdef BITMAPS_TEST_CHECK
#define CALL(c, r, pub) pub
#else
#define CALL(c, r, pub) (rust ? r : c)
#endif
// V: no result. X: an int, bool or pointer result.
#define V(id, name, rs, a) case BMF_##id: CALL(cpp_##name a, rs_bitmaps_##rs a, name a); return 0;
#define X(id, name, rs, a) case BMF_##id: return (long long)CALL(cpp_##name a, rs_bitmaps_##rs a, name a);
#define XF(id, name, a, rs, ra) case BMF_##id: return (long long)CALL(cpp_##name a, rs ra, name a);
static long long file_sum(const char *name)
{
    FILE *f = fopen(name, "rb");
    if (!f)
        return -1;
    static ubyte b[1 << 20];
    size_t n = fread(b, 1, sizeof b, f);
    fclose(f);
    remove(name);
    return (long long)(hb(b, n) ^ n);
}
static long long call_fn(const args_t &a, bool rust)
{
    const int *i = a.i;
    const char *name = a.name;
    switch (a.f) {
    V(CMD_LOAD_MIPMAPS, cmd_load_mipmaps, cmd_load_mipmaps, ())
    V(CMD_CHANGE_TEXTURE_RES, cmd_change_texture_res, cmd_change_texture_res, ())
    X(CALC_NUM_PIXELS, bm_calc_num_pixels, calc_num_pixels, (i[0], i[1], i[2]))
    case BMF_READ_VBM_HEADER:
        CALL(cpp_bm_read_vbm_header(name, oi, oi + 1, oi + 2, oi + 3, oi + 4, oi + 5, i[0]),
             bitmaps_fr_read_vbm_header(name, oi, oi + 1, oi + 2, oi + 3, oi + 4, oi + 5, i[0]),
             bm_read_vbm_header(name, oi, oi + 1, oi + 2, oi + 3, oi + 4, oi + 5, i[0]));
        return 0;
    V(SET_MARK, bm_set_mark, set_mark, ())
    V(RELEASE_FROM_MARK, bm_release_from_mark, release_from_mark, ())
    V(HASH_INSERT, bm_hash_insert, hash_insert, (&bm_bitmaps[i[0]]))
    V(CLOSE, bm_close, close, ())
    V(FREE_DATA, bm_free_data, free_data, (i[0], a.b))
    X(HANDLE_TO_INDEX, bm_handle_to_index, handle_to_index, (i[0]))
    V(SET_REDUCE_TEXTURES, bm_set_reduce_textures, set_reduce_textures, (a.b))
    V(SET_REDUCED, bm_set_reduced, set_reduced, (i[0], a.b))
    V(INIT, bm_init, init, ())
    V(FREE_ENTRY, bm_free_entry, free_entry, (i[0]))
    X(BYTES_PER_PIXEL, bm_bytes_per_pixel, bytes_per_pixel, (i[0]))
    X(BITS_PER_PIXEL, bm_bits_per_pixel, bits_per_pixel, (i[0]))
    X(GET_NUM_FRAMES, bm_get_num_frames, get_num_frames, (i[0], a.b ? &of : NULL))
    X(GET_CURRENT_FRAME, bm_get_current_frame, get_current_frame, (i[0]))
    X(FIND, bm_find, find, (name))
    X(HASH_NAME, bm_hash_name, hash_name, (i[0] ? name : NULL))
    X(LOAD, bm_load, load, (name, i[0], -1))
    X(LOAD_INTERNAL, bm_load_internal, load_internal, (name, i[0], i[1]))
    X(READ_HEADER, bm_read_header, read_header, (name, oi, oi + 1, oi + 2, oi + 3, oi + 4, oi + 5, oi + 6, i[0]))
    X(GET_TYPE_FROM_EXT, bm_get_type_from_ext, get_type_from_ext, (name))
    X(ALLOC_ENTRY, bm_alloc_entry, alloc_entry, ())
    X(ALLOC_ENTRIES, bm_alloc_entries, alloc_entries, (i[0]))
    V(PREFER_VBM, bm_prefer_vbm, prefer_vbm, (text, oi, i[0]))
    X(CREATE_MISSING, bm_create_missing, create_missing, (name))
    X(RELOAD, bm_reload, reload, (i[0]))
    X(REPLACE_FILE, bm_replace_file, replace_file, (i[0], name, i[1]))
    X(IS_VALID_SIZE, bm_is_valid_size, is_valid_size, (i[0], i[1]))
    V(GET_DIMENSIONS, bm_get_dimensions, get_dimensions, (i[0], oi, oi + 1))
    V(GET_MIPMAP_INFO, bm_get_mipmap_info, get_mipmap_info, (i[0], oi, oi + 1, oi + 2, oi + 3))
    X(GET_FORMAT, bm_get_format, get_format, (i[0]))
    X(HAS_ALPHA, bm_has_alpha, has_alpha, (i[0]))
    X(GET_DATA, bm_get_data, get_data, (i[0], (void **)&op[0], (void **)&op[1]))
    X(LOCK, bm_lock, lock, (i[0], &op[0], &op[1]))
    X(LOCK_TGA, bm_lock_tga, lock_tga, (i[0]))
    case BMF_LOCK_VBM: CALL(cpp_bm_lock_vbm(i[0]), bitmaps_fr_lock_vbm(i[0]), bm_lock_vbm(i[0])); return 0;
    X(LOCK_PCX, bm_lock_pcx, lock_pcx, (i[0]))
    X(LOCK_M2V, bm_lock_m2v, lock_m2v, (i[0]))
    V(UNLOCK, bm_unlock, unlock, (i[0]))
    case BMF_GET_FILENAME: return (long long)sh(CALL(cpp_bm_get_filename(i[0]), rs_bitmaps_get_filename(i[0]), bm_get_filename(i[0])));
    V(RELEASE, bm_release, release, (i[0]))
    X(CREATE, bm_create, create, (i[0], i[1], i[2], buf_a, a.b ? buf_b : NULL, -1))
    V(SET_PRELOAD_ON_LOAD, bm_set_preload_on_load, set_preload_on_load, (i[0]))
    X(IMIN, imin, imin, (i[0], i[1]))
    X(TGA_RLE_ENCODE_ROW, tga_rle_encode_row, tga_rle_encode_row, (buf_a, buf_b, i[0], i[1], i[2]))
    X(TGA_CONVERT_PIXELS, tga_convert_pixels, tga_convert_pixels, (buf_a, buf_b, i[2], i[1], i[0]))
    X(BYTES_EQUAL, bytes_equal, bytes_equal, (buf_a, buf_b, i[0]))
    XF(TGA_READ_HEADER, tga_read_header, (name, oi, oi + 1, oi + 2, NULL, NULL, i[0]), bitmaps_fr_tga_read_header, (name, oi, oi + 1, oi + 2, i[0]))
    X(TGA_RLE_DECODE, tga_rle_decode, tga_rle_decode, (buf_a, buf_b, i[0], i[1]))
    V(COPY_PIXELS_ADVANCE, copy_pixels_advance, copy_pixels_advance, (i[0], &op[0], &op[1], i[1]))
    XF(TGA_READ_BITMAP, tga_read_bitmap, (name, buf_a, buf_b, 0, i[0]), bitmaps_fr_tga_read_bitmap, (name, buf_a, buf_b, i[0]))
    XF(PCX_READ_HEADER, pcx_read_header, (name, oi, a.b ? oi + 1 : NULL, oi + 2, a.b ? buf_b : NULL, i[0]), bitmaps_fr_pcx_read_header,
       (name, oi, a.b ? oi + 1 : NULL, oi + 2, a.b ? buf_b : NULL, i[0]))
    XF(PCX_READ_BITMAP, pcx_read_bitmap, (name, buf_a, buf_b, i[0]), bitmaps_fr_pcx_read_bitmap, (name, buf_a, buf_b, i[0]))
    XF(M2V_READ_HEADER, m2v_read_header, (name, oi, oi + 1, 0), bitmaps_fr_m2v_read_header, (name, oi, oi + 1))
    XF(M2V_READ_BITMAP, m2v_read_bitmap, (name, &op[0], 0), bitmaps_fr_m2v_read_bitmap, (name, &op[0]))
    case BMF_IMAGE_ERROR_STRING:
        return (long long)sh(CALL(cpp_bm_image_error_string(i[0]), rs_bitmaps_image_error_string(i[0]), bm_image_error_string(i[0])));
    case BMF_JPEG_WRITE_FILE: {
        const char *out = rust ? "bitmaps-difftest-r.jpg" : "bitmaps-difftest-c.jpg";
        CALL(cpp_jpeg_write_file(out, buf_b, i[0], i[1]), rs_bitmaps_jpeg_write_file(out, buf_b, i[0], i[1]), jpeg_write_file(out, buf_b, i[0], i[1]));
        return file_sum(out);
    }
    }
    printf("function %d not called\n", a.f);
    _exit(2);
}
static __attribute__((noinline)) long long run_jump(const args_t &a, bool rust)
{
    if (__builtin_setjmp(error_jump)) {
        can_jump = false;
        return 0xdead;                 // left by a fatal error
    }
    can_jump = true;
    long long v = call_fn(a, rust);
    can_jump = false;
    return v;
}
// __builtin_longjmp does not bring back xmm6 to xmm15 (gr2d/difftest.cpp): saved and restored here.
static __attribute__((noinline)) long long run(const args_t &a, bool rust)
{
    alignas(16) unsigned char keep[160];
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    num_slots = 0;
    long long v = run_jump(a, rust);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    return v;
}

// ---- The comparison --------------------------------------------------------------------------------------------------------------------------------------------------
static long calls[BMF_COUNT], diffs[BMF_COUNT], fatals[BMF_COUNT];
static long total;
static unsigned long long bytes_compared;
static int only = -1;
static void one(const args_t &a, size_t setup0)
{
    calls[a.f]++;
    case_seed = rnd();
    cur_log = &log_c; log_c.n = 0; log_c.h = 0;
#ifdef BITMAPS_TEST_CHECK
    (void)setup0;
    run(a, false);
#else
    static ubyte *w0, *wc, *wr, *mem;
    static size_t ws, mem_cap;
    if (!w0) {
        ws = world_size();
        w0 = (ubyte *)malloc(ws); wc = (ubyte *)malloc(ws); wr = (ubyte *)malloc(ws);
    }
    size_t at0 = arena_at;
    world_get(w0);
    if ((at0 - setup0) * 2 + (64u << 20) > mem_cap) {
        mem_cap = (at0 - setup0) * 2 + (72u << 20);
        free(mem);
        mem = (ubyte *)malloc(mem_cap);
    }
    memcpy(mem, arena + setup0, at0 - setup0);          // the case's buffers as they were
    long long vc = run(a, false);
    same_user_names();
    world_get(wc);
    size_t at1 = arena_at, used = at1 - setup0;
    ubyte *end_c = mem + (at0 - setup0);
    if (used + (at0 - setup0) > mem_cap) { printf("a case allocates too much\n"); _exit(2); }
    memcpy(end_c, arena + setup0, used);

    world_set(w0);
    memcpy(arena + setup0, mem, at0 - setup0);
    arena_at = at0;
    cur_log = &log_r; log_r.n = 0; log_r.h = 0;
    long long vr = run(a, true);
    same_user_names();
    world_get(wr);

    if (vc == 0xdead)
        fatals[a.f]++;
    bool same_log = log_c.n == log_r.n && log_c.h == log_r.h;
    bool same_world = !memcmp(wc, wr, ws);
    bool same_mem = arena_at == at1 && !memcmp(end_c, arena + setup0, used);
    bytes_compared += used;
    if (vc != vr || !same_log || !same_world || !same_mem) {
        if (diffs[a.f] < 3) {
            int at = 0;
            while (at < log_c.n && at < log_r.n && at < LOG_MAX - 1 && log_c.v[at] == log_r.v[at])
                at++;
            printf("  differs: %s(%s, %d, %d, %d, %d): result %llx / %llx, log %d / %d (first at %d: %llx / %llx), world %s, memory %s\n",
                   fn_names[a.f], a.name ? a.name : "", a.i[0], a.i[1], a.i[2], a.b, vc, vr, log_c.n, log_r.n, at,
                   (unsigned long long)log_c.v[at], (unsigned long long)log_r.v[at], same_world ? "same" : "differs", same_mem ? "same" : "differs");
            size_t o = 0, base = 0;
            while (o < ws && wc[o] == wr[o])
                o++;
            for (auto &r : ranges) {
                if (o < base + r.n) {
                    printf("    %s +0x%x: %02x / %02x\n", r.name, (unsigned)(o - base), wc[o], wr[o]);
                    break;
                }
                base += r.n;
            }
            fflush(stdout);
        }
        diffs[a.f]++;
        total++;
        if (only == a.f) {
            printf("caught: %s after %ld calls of it\n", fn_names[a.f], calls[a.f]);
            fflush(stdout);
            _exit(1);
        }
        world_set(wc);                                  // go on with the C++'s
        memcpy(arena + setup0, end_c, used);
        arena_at = at1;
    }
#endif
}

// ---- The random calls ----------------------------------------------------------------------------------------------------------------------------------------------------
static bool errors;               // calls that end in a fatal error, damaged files: not in the check build's test
static int pick_entry(int type)   // an entry in use, of one type (0: any)
{
    int start = rndi(MAX_BITMAPS);
    for (int k = 0; k < MAX_BITMAPS; k++) {
        int i = (start + k) % MAX_BITMAPS;
        if (bm_bitmaps[i].type != BM_TYPE_NONE && (!type || bm_bitmaps[i].type == type))
            return i;
    }
    return -1;
}
static const char *pick_name(const char *ext)
{
    static char name[300];
    for (int tries = 0; tries < 10000; tries++) {
        const entry &e = files[rndi(num_files)];
        if (num_archives && rndi(4) == 0 && e.archive < 0)
            continue;
        strcpy(name, e.name);
        if (!ext || !_stricmp(strrchr(name, '.') + 1, ext))
            break;
    }
    if (rndi(8) == 0)
        for (char *p = name; *p; p++)
            *p = (char)toupper(*p);
    return name;
}
static const char *pick_any_name(bool real_only)
{
    static char name[300];
    strcpy(name, pick_name(rndi(3) ? "tga" : NULL));
    int k = rndi(20);
    if (k < 3 && !strchr(name, '-') && strlen(name) > 4)
        strcpy(name + strlen(name) - 3, "tga");          // .vbm beside it, or a missing file
    else if (k == 3)
        sprintf(name, "missing%d.tga", rndi(30));
    else if (k == 4 && errors && !real_only)
        strcpy(name, rndi(2) ? "noext" : "odd.bmp");
    else if (k == 5 && errors && !real_only)
        strcpy(name, rndi(2) ? "missing.pcx" : "missing.vbm");
    else if (k == 6)
        strcpy(name, "missing.m2v");
    return name;
}
static void reset_world()
{
    calling_a_command_function = doing_help_for_comand = checking_status_for_command = 0;
    bm_close();
    bm_mark_active = 0;
    arena_at = 0;
    bm_init();
}
static bool world_full()
{
    int used = 0, hashed = 0;
    for (int i = 0; i < MAX_BITMAPS; i++)
        used += bm_bitmaps[i].type != BM_TYPE_NONE;
    for (int i = 0; i < BM_HASH_SIZE; i++)
        hashed += bm_hash_table[i] != NULL;
    return used > 1900 || hashed > 2300 || arena_at > (128u << 20) || bm_name_string_pool.length > 50000;
}
static int rnd_path() { static const int p[4] = { PATH_ANY, -1, 3, 5 }; return p[rndi(4)]; }
static void random_case()
{
    args_t a;
    memset(&a, 0, sizeof a);
    a.f = only >= 0 && rndi(10) < 7 ? only : rndi(BMF_COUNT);
    if (only < 0 && rndi(2)) {
        static const int busy[8] = { BMF_LOAD, BMF_LOAD, BMF_LOCK, BMF_LOCK, BMF_UNLOCK, BMF_UNLOCK, BMF_RELEASE, BMF_REPLACE_FILE };
        a.f = busy[rndi(8)];
    }
    a.b = rndi(2);
    for (int &v : oi) v = (int)rnd();
    of = 3.5f;
    op[0] = op[1] = NULL;
    milliseconds_unpaused = rndi(6) ? rndi(1000000) : (int)rnd();
    size_t setup0 = arena_at;
    buf_a = buf_b = NULL;
    cur_log = &log_c; log_c.n = 0;
    int any = pick_entry(0);
    switch (a.f) {
    case BMF_CMD_LOAD_MIPMAPS:
        calling_a_command_function = rndi(2); doing_help_for_comand = rndi(2); checking_status_for_command = rndi(2);
        break;
    case BMF_CMD_CHANGE_TEXTURE_RES: case BMF_SET_REDUCE_TEXTURES: case BMF_INIT: case BMF_ALLOC_ENTRY: break;
    case BMF_CALC_NUM_PIXELS: a.i[0] = rndr(-3, 600); a.i[1] = rndr(-3, 600); a.i[2] = rndr(-1, 10); break;
    case BMF_READ_VBM_HEADER: a.name = errors && rndi(20) == 0 ? "missing.vbm" : pick_name("vbm"); a.i[0] = rndi(2) ? PATH_ANY : 3; break;
    case BMF_SET_MARK: if (bm_mark_active && !(errors && rndi(10) == 0)) return; break;
    case BMF_RELEASE_FROM_MARK: if (!bm_mark_active && !(errors && rndi(10) == 0)) return; break;
    case BMF_HASH_INSERT:
        a.i[0] = any;
        if (any < 0 || bm_bitmaps[any].name_checksum < 0) return;
        break;
    case BMF_CLOSE: if (rndi(only == a.f ? 4 : 60)) return; break;
    case BMF_FREE_DATA: case BMF_SET_REDUCED: case BMF_GET_NUM_FRAMES: case BMF_GET_CURRENT_FRAME: case BMF_GET_FORMAT:
    case BMF_GET_DATA: case BMF_GET_MIPMAP_INFO: case BMF_GET_FILENAME: case BMF_HAS_ALPHA: case BMF_GET_DIMENSIONS:
    case BMF_UNLOCK: case BMF_RELEASE: case BMF_FREE_ENTRY: case BMF_LOCK:
        a.i[0] = any;
        if (any < 0) return;
        if (rndi(3) == 0) {                              // an animation
            int s = rndi(MAX_BITMAPS);
            for (int k = 0; k < MAX_BITMAPS; k++)
                if (bm_bitmaps[(s + k) % MAX_BITMAPS].anim_type != BM_ANIM_NONE && bm_bitmaps[(s + k) % MAX_BITMAPS].type != BM_TYPE_NONE) {
                    a.i[0] = (s + k) % MAX_BITMAPS;
                    break;
                }
        }
        if (a.f == BMF_HAS_ALPHA && rndi(8) == 0) a.i[0] = -1;
        if (a.f == BMF_GET_MIPMAP_INFO && rndi(4) == 0) a.i[0] = rndi(MAX_BITMAPS);
        if (a.f == BMF_LOCK && errors && rndi(40) == 0) a.i[0] = rndi(MAX_BITMAPS);
        if (a.f == BMF_FREE_ENTRY && rndi(3)) a.i[0] = rndi(MAX_BITMAPS);
        if (bm_bitmaps[a.i[0]].anim_type == BM_ANIM_HEADER && !bm_bitmaps[a.i[0]].num_frames) return;
        // A frame whose header was released: the header's own name is gone, and its block's bounds with it.
        if (a.f == BMF_LOCK) {
            bitmap_entry *e = &bm_bitmaps[a.i[0]];
            if (e->anim_type == BM_ANIM_FRAME && ((e - e->num_frames)->type != BM_TYPE_VBM || (e - e->num_frames)->anim_type != BM_ANIM_HEADER)) return;
            if (e->anim_type == BM_ANIM_HEADER)
                for (int k = 1; k <= e->num_frames; k++)
                    if (e[k].type != BM_TYPE_VBM || e[k].num_frames != k) return;
        }
        break;
    case BMF_HANDLE_TO_INDEX: a.i[0] = rndr(-5, 5000); break;
    case BMF_BYTES_PER_PIXEL: case BMF_BITS_PER_PIXEL: a.i[0] = rndr(-1, 10); break;
    case BMF_FIND: a.name = rndi(2) && any >= 0 && bm_bitmaps[any].name ? bm_bitmaps[any].name : pick_any_name(false); break;
    case BMF_HASH_NAME: case BMF_GET_TYPE_FROM_EXT:
        a.i[0] = rndi(20);
        a.name = text;
        strcpy(text, pick_any_name(false));
        if (rndi(6) == 0) text[rndi((int)strlen(text))] = (char)rndr(128, 255);
        if (rndi(10) == 0) strcpy(text, "noext");
        break;
    case BMF_LOAD: a.name = pick_any_name(false); a.i[0] = rnd_path(); break;
    case BMF_LOAD_INTERNAL: a.name = pick_any_name(false); a.i[0] = rnd_path(); a.i[1] = rndi(2); break;
    case BMF_READ_HEADER: a.name = pick_any_name(false); a.i[0] = rndi(4) ? PATH_ANY : 3; break;
    case BMF_ALLOC_ENTRIES: a.i[0] = rndi(30) ? rndr(0, 40) : 2801; break;
    case BMF_PREFER_VBM: strcpy(text, pick_any_name(false)); a.i[0] = rndi(4) ? PATH_ANY : 5; break;
    case BMF_CREATE_MISSING: a.name = pick_any_name(false); break;
    case BMF_RELOAD:
        a.i[0] = pick_entry(rndi(2) ? BM_TYPE_TGA : BM_TYPE_VBM);
        if (a.i[0] < 0 || !bm_bitmaps[a.i[0]].name || bm_bitmaps[a.i[0]].anim_type != BM_ANIM_NONE) return;
        if (!find_file(bm_bitmaps[a.i[0]].name, PATH_ANY)) return;
        break;
    case BMF_REPLACE_FILE:
        if (rndi(8) == 0) {                              // a half-size bitmap gets a file without levels: no longer reduced
            bm_set_reduce_textures(true);
            a.i[0] = bm_load_internal("two.tga", PATH_ANY, 1);
            a.i[1] = PATH_ANY;
            a.name = "one.tga";
            break;
        }
        a.i[0] = pick_entry(rndi(2) ? BM_TYPE_TGA : BM_TYPE_VBM);
        if (a.i[0] < 0) return;
        a.i[1] = rnd_path();
        a.name = pick_any_name(true);
        for (int k = 0; k < 300 && rndi(50); k++) {      // a file of the same size, to get past the tests
            const entry &e = files[rndi(num_files)];
            const ubyte *p = e.p;
            const bitmap_entry &b = bm_bitmaps[a.i[0]];
            if (e.size < 64 || _stricmp(strrchr(e.name, '.'), ".tga")) continue;
            if ((p[12] | p[13] << 8) == b.width << b.reduced && (p[14] | p[15] << 8) == b.height << b.reduced) { a.name = e.name; break; }
        }
        break;
    case BMF_IS_VALID_SIZE: a.i[0] = rndi(3) ? 2 << rndi(9) : rndr(-2, 300); a.i[1] = rndi(3) ? 2 << rndi(9) : rndr(-2, 300); break;
    case BMF_LOCK_TGA: case BMF_LOCK_VBM: case BMF_LOCK_PCX: case BMF_LOCK_M2V: {
        int type = a.f == BMF_LOCK_TGA ? BM_TYPE_TGA : a.f == BMF_LOCK_VBM ? BM_TYPE_VBM : a.f == BMF_LOCK_PCX ? BM_TYPE_PCX : BM_TYPE_M2V;
        a.i[0] = pick_entry(type);
        if (a.i[0] < 0) {                                // none yet: load one next
            a.name = pick_name(type == BM_TYPE_TGA ? "tga" : type == BM_TYPE_VBM ? "vbm" : type == BM_TYPE_PCX ? "pcx" : "m2v");
            a.f = BMF_LOAD_INTERNAL; a.i[0] = PATH_ANY; a.i[1] = 1;
            break;
        }
        bitmap_entry *e = &bm_bitmaps[a.i[0]];
        if (e->anim_type == BM_ANIM_HEADER) e = &bm_bitmaps[++a.i[0]];
        if (e->anim_type == BM_ANIM_FRAME && ((e - e->num_frames)->type != BM_TYPE_VBM || (e - e->num_frames)->anim_type != BM_ANIM_HEADER)) return;
        if (e->type != type || (e->anim_type == BM_ANIM_NONE && !e->name)) return;
        break;
    }
    case BMF_CREATE:
        a.i[0] = rndr(0, 9); a.i[1] = rndr(0, 300); a.i[2] = rndr(0, 300);
        buf_a = (ubyte *)arena_new(64); buf_b = (ubyte *)arena_new(64);
        break;
    case BMF_SET_PRELOAD_ON_LOAD: a.i[0] = rndi(2); break;
    case BMF_IMIN: a.i[0] = (int)rnd(); a.i[1] = rndi(8) ? (int)rnd() : a.i[0]; break;
    case BMF_TGA_RLE_ENCODE_ROW: {
        int w = rndi(3) ? rndr(1, 60) : rndr(1, 500);
        a.i[0] = rndi(3) ? 3 : rndr(1, 4); a.i[1] = rndr(1, 4); a.i[2] = w * a.i[1];
        buf_a = (ubyte *)arena_new(w * 10 + 64); buf_b = (ubyte *)arena_new(w * 4 + 64);
        int how = rndr(1, 4);
        for (int k = 0; k < w * a.i[1]; k++)             // runs of pixels, of every length
            buf_b[k] = k >= a.i[1] && (rndi(4) || k % a.i[1]) && (k / a.i[1]) % (how * 40) ? buf_b[k - a.i[1]] : (ubyte)rndi(how == 1 ? 2 : 256);
        break;
    }
    case BMF_TGA_CONVERT_PIXELS:
        a.i[0] = rndr(1, 4); a.i[1] = rndi(2) ? 2 : rndr(1, 4); a.i[2] = rndr(0, 200);
        buf_a = (ubyte *)arena_new(1024); buf_b = (ubyte *)arena_new(1024);
        for (int k = 0; k < 1024; k++) buf_b[k] = (ubyte)rnd();
        break;
    case BMF_BYTES_EQUAL:
        buf_a = (ubyte *)arena_new(16); buf_b = (ubyte *)arena_new(16);
        a.i[0] = rndr(-1, 8);
        if (rndi(2)) buf_b[rndi(9)] ^= 1;
        break;
    case BMF_TGA_READ_HEADER: a.name = rndi(10) == 0 ? "noext" : rndi(10) == 0 ? "missing" : pick_any_name(false); a.i[0] = rndi(4) ? PATH_ANY : 5; break;
    case BMF_TGA_RLE_DECODE: case BMF_COPY_PIXELS_ADVANCE:
        a.i[0] = rndr(0, 600); a.i[1] = rndr(1, 4);
        buf_a = (ubyte *)arena_new(4096); buf_b = (ubyte *)arena_new(8192);
        for (int k = 0; k < 8192; k++) buf_b[k] = (ubyte)rnd();
        op[0] = buf_a; op[1] = buf_b;
        break;
    case BMF_TGA_READ_BITMAP:
        a.name = errors && rndi(20) == 0 ? "missing.tga" : rndi(10) == 0 ? "noext" : pick_name("tga");
        a.i[0] = rndi(4) ? PATH_ANY : 5;
        if (const entry *e = find_file(a.name, PATH_ANY))
            if (e->size > 18 && (size_t)(e->p[12] | e->p[13] << 8) * (e->p[14] | e->p[15] << 8) * (e->p[16] >> 3) > 1200000) return;
        buf_a = (ubyte *)arena_new(1200000); buf_b = (ubyte *)arena_new(0x300);
        break;
    case BMF_PCX_READ_HEADER: case BMF_PCX_READ_BITMAP:
        a.name = rndi(10) == 0 ? "missing.pcx" : pick_name("pcx"); a.i[0] = rndi(8) ? PATH_ANY : 5;
        buf_a = (ubyte *)arena_new(20000); buf_b = (ubyte *)arena_new(0x300);
        break;
    case BMF_M2V_READ_HEADER: case BMF_M2V_READ_BITMAP: a.name = rndi(6) == 0 ? "missing.m2v" : rndi(6) == 0 ? "v04.xyz" : pick_name("m2v"); break;
    case BMF_IMAGE_ERROR_STRING: a.i[0] = rndi(7); break;
    case BMF_JPEG_WRITE_FILE:
        if (rndi(only == a.f ? 1 : 10)) return;
        a.i[0] = rndr(1, 120); a.i[1] = rndr(1, 90);
        buf_b = (ubyte *)arena_new(120 * 90 * 3);
        for (int k = 0; k < 120 * 90 * 3; k++) buf_b[k] = (ubyte)(k * 7 ^ (k >> 5)) + rndi(9);
        break;
    }
    // The entry at hand could hold a name the archives do not: only the fatal test may meet a file that is not there.
    if (!errors && (a.f == BMF_LOAD || a.f == BMF_LOAD_INTERNAL || a.f == BMF_READ_HEADER || a.f == BMF_REPLACE_FILE)) {
        int t = bm_get_type_from_ext(a.name);
        if (t == BM_TYPE_NONE || ((t == BM_TYPE_PCX || t == BM_TYPE_VBM) && !find_file(a.name, a.f == BMF_READ_HEADER ? a.i[0] : PATH_ANY))) return;
    }
    one(a, setup0);
    if (a.f == BMF_CLOSE)
        bm_init();
    if (a.f == BMF_INIT || rndi(64) == 0)
        if (world_full())
            reset_world();
}

// ---- Every picture of the archives ------------------------------------------------------------------------------------------------------------------------------------------
static long pictures;
static void step(int f, const char *name, int i0, int i1, bool b)
{
    args_t a;
    memset(&a, 0, sizeof a);
    a.f = f; a.name = name; a.i[0] = i0; a.i[1] = i1; a.b = b;
    one(a, arena_at);
}
static void every_picture(int every)
{
    for (int k = 0; k < num_files; k++) {
        const entry e = files[k];
        if (e.archive < 0 || k % every)
            continue;
        cur_archive = e.archive;
        pictures++;
        int type = bm_get_type_from_ext(e.name);
        bool reduce = pictures % 5 == 4;                  // every fifth one at half size, where it has levels
        if (reduce != bm_reduce_textures)
            step(BMF_SET_REDUCE_TEXTURES, NULL, 0, 0, reduce);
        step(BMF_READ_HEADER, e.name, PATH_ANY, 0, false);
        step(BMF_LOAD, e.name, PATH_ANY, 0, false);
        step(BMF_LOAD_INTERNAL, e.name, PATH_ANY, 1, false);   // this very file, not the .vbm beside it
        int bm = bm_find(e.name);
        for (bitmap_entry *b = bm_used_list.next; b != &bm_used_list; b = b->next)
            if (b->name && !_stricmp(b->name, e.name)) { bm = b - bm_bitmaps; break; }
        if (bm >= 0) {
            step(BMF_GET_MIPMAP_INFO, NULL, bm, 0, false);
            step(BMF_GET_NUM_FRAMES, NULL, bm, 0, true);
            step(BMF_LOCK, NULL, bm, 0, false);
            step(BMF_GET_DATA, NULL, bm, 0, false);
            step(BMF_FREE_DATA, NULL, bm, 0, true);
        }
        (void)type;
        if (pictures % 16 == 0 && world_full())
            reset_world();
    }
}

static int fault;
int exp_ini_int(const char *, const char *, int) { return fault; }
void exp_log(const char *fmt, ...)
{
    static int logged;
    char line[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line, sizeof line, fmt, ap);
    va_end(ap);
    if (strstr(line, " differs ") && ++logged > 12)
        return;
    printf("%s\n", line);
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    arena = (ubyte *)VirtualAlloc(NULL, ARENA + (1 << 20), MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
#ifdef BITMAPS_TEST_CHECK
    fault = argc > 3 ? atoi(argv[3]) : 0;
    errors = false;
#else
    only = argc > 3 ? atoi(argv[3]) : -1;
    errors = true;
#endif
    make_files(errors);
    for (int k = 4; k < argc; k++)
        if (!map_archive(argv[k])) {
            printf("cannot read the archive %s\n", argv[k]);
            return 2;
        }
    bm_init();
    if (num_archives) {
#ifdef BITMAPS_TEST_CHECK
        every_picture(7);
#else
        every_picture(1);
#endif
        reset_world();
        cur_archive = 0;
    }
    for (long c = 0; c < cases; c++)
        random_case();
#ifdef BITMAPS_TEST_CHECK
    printf("%ld pictures\n", pictures);
    rust_bitmaps_frame();          // its banner; the report follows at exit
    return 0;
#else
    printf("bitmaps difftest: %ld pictures of %d archives, %ld random calls, seed %s, %llu MB of pixels and buffers compared\n", pictures,
           num_archives, cases, argc > 2 ? argv[2] : "1", bytes_compared >> 20);
    for (int f = 0; f < BMF_COUNT; f++)
        printf("  %-28s %8ld calls %8ld differences %6ld fatal errors\n", fn_names[f], calls[f], diffs[f], fatals[f]);
    printf("bitmaps difftest total: %ld differences\n", total);
    return total ? 1 : 0;
#endif
}
