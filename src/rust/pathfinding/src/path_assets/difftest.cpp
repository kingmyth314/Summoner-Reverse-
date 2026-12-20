// The differential test of the Rust port's path_assets module (2026-12-20, round 12; src/rust/notes/path_assets.md): the
// ported functions of game/pathfinding.cpp (the path graph loader and its readers), the asset readers (fonts, icam tables,
// effect bases, the preload index, skeletons, vim, cutscene camera files and scripts) and vfx_face_uv_anim::relocate: the
// C++ reference body (cpp_<name>, the units compiled with RUST_PATH_ASSETS) against the Rust export, on every such file of
// the game's archives (mapped read-only from a test folder) and on made-up broken ones. Stand-ins for what they call: File
// over the archives, FileReader, the pools and new (an arena both sides get back), DebugError (a longjmp, round 10's
// wrapper), the frame-object device, the parsers' callees (read_track, the script parsers, the lookups, skeleton::read,
// vim_read). Every stand-in logs its call. After each side: the log, the result, the world (the units' globals, the case's
// out-records) and a hash of every byte allocated; the state before is written back for the other side. Built and run by
// tools/rust-path_assets-difftest.mjs. Not original code; no game files.
//
//   path_assets-difftest.exe SEED ONLY ARCHIVE...   ONLY: -1, or a function's number (a mutant's run: that function's
//                                                   cases only, ending at its first difference: "caught: NAME after N calls")
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <ctype.h>
#include <math.h>
#include <initializer_list>
#include "engine/rust/path_assets_rust.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/debug.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/geom/vfx.h"
#include "summoner/level_info.h"
#include "levelscripts/level_scripts.h"
#include "engine/camera/camera_sequence.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/os/timestamp.h"
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)

// ---- Other units' data ------------------------------------------------------------------------------------------------------
char string_buffer[0x200];
int path_internal_copy = 3, path_scripts = 4, path_tables = 6;
int game_flags;
extern int pf_cur_size, pf_cur_layer;
extern int pf_mem_size;
extern short *pf_word_pool;
extern pf_cell *pf_cell_pool;
extern pf_vis_node *pf_vis_node_pool;
extern pf_vis_node **pf_link_pool;
extern void *pf_pool_9c0;
extern pf_bsp *pf_bsp_pool;
extern pf_grid_row *pf_grid_row_pool;
extern pf_grid_cell *pf_grid_cell_pool;
extern pf_edge **pf_edge_ref_pool;
extern int *pf_dword_pool;
extern ai_path ai_path_nodes[AI_PATH_MAX_NODES];
extern StringPool effects_string_pool;
extern StringPool cutscene_script_stringpool;
extern navpoint cutscene_navpoints[];
extern int cutscene_navpoint_count;
extern char cutscene_script_name[0x24];
extern int effects_stream_slots[], effects_stream_slots_b[];
extern ubyte effect_base_stream_users[];
// the two pathfinding globals of another unit (pfgeom), and the stand-ins' own
int pf_cur_size, pf_cur_layer;
pf_graph *pf_cur_graph;
pf_layer_list pf_layer_lists[PF_MAX_LAYERS];
pf_graph pf_graphs[PF_NUM_SIZES][PF_MAX_LAYERS];
int pf_cell_pool_remaining, pf_vis_node_pool_remaining, pf_dword_pool_remaining, pf_row_pool_remaining, pf_link_pool_remaining,
    pf_bsp_pool_remaining, pf_region_pool_remaining, pf_word_pool_remaining, pf_edge_ref_pool_remaining, pf_unused_count_c90,
    pf_node_count, pf_edge_count, pf_border_edge_count, pf_wall_count;
vector2 *pf_nodes;
void *pf_unk_cac;
pf_edge *pf_edges, *pf_border_edges;
pf_wall *pf_walls;
ai_path *pf_debug_path;
level_info_block level_info;

// ---- The random numbers, the log ----------------------------------------------------------------------------------------------
static uint64_t rng = 1;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t rnd() { rng += 0x9e3779b97f4a7c15ull; return mix(rng); }
static int rndi(int n) { return (int)(rnd() % (unsigned)n); }

#define LOG_MAX 8192
struct log_t { int n; uint64_t h; uint64_t v[LOG_MAX]; };
static log_t log_c, log_r, *cur_log = &log_c;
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
static void call(int id) { lg(0x1000 + id); }

// A generated stub was reached (tools/rust-path_assets-difftest.mjs): a callee the test has no stand-in for.
extern "C" void difftest_stub_hit(const char *name)
{
    printf("stub reached: %s\n", name);
    fflush(stdout);
    _exit(4);
}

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

// ---- The memory: the heap arena and the pools; both sides get them back -------------------------------------------------------
#define ARENA (96u << 20)
#define POOLSZ (48u << 20)
static ubyte *arena, *level_buf, *summon_buf;
static size_t arena_at;
Mempool level_mempool, summon_mempool;
static Mempool *Pool;
void set_current_mempool(Mempool *p) { call(2); lg(p == &level_mempool ? 1 : p == &summon_mempool ? 2 : p ? 3 : 0); Pool = p; }
Mempool *get_current_mempool() { return Pool; }
void *Mempool::allocate_in_mempool(unsigned int size)
{
    unsigned int n = (size + 15) & ~15u;
    if (offset + n > this->size)
        return NULL;
    void *p = destination + offset;
    offset += n;
    memset(p, 0xcd, n);                   // fresh memory is not zero
    return p;
}
static void *arena_new(size_t n)
{
    lg(0x2000); lg(n);
    if (n > (64u << 20))
        fatal("a huge allocation");
    if (Pool)
        return Pool->allocate_in_mempool((unsigned)n);
    ubyte *p = arena + arena_at;
    arena_at += (n + 15) & ~(size_t)15;
    if (arena_at > ARENA) { printf("arena full\n"); _exit(2); }
    memset(p, 0xcd, n);
    return p;
}
void *operator new(size_t n) { return arena_new(n); }
void *operator new[](size_t n) { lg(0x2002); return arena_new(n); }
void operator delete(void *p) noexcept { lg(0x2001); lg((uint64_t)p); }
void operator delete[](void *p) noexcept { lg(0x2001); lg((uint64_t)p); }

// ---- The files ------------------------------------------------------------------------------------------------------------------
struct entry { char name[64]; const ubyte *p; int size; int archive; int next; };
static entry *files;
static int num_files, cap_files;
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
static const entry *find_file(const char *name, int path_id)
{
    if (!name || !*name || path_id == 5)          // path 5 holds nothing
        return NULL;
    for (int i = bucket[name_hash(name)]; i; i = files[i - 1].next)
        if (_stricmp(files[i - 1].name, name) == 0)
            return &files[i - 1];
    return NULL;
}
static struct { const entry *e; int pos, error, version; } slots[64];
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
File::File() { call(50); slot = -1; path_id = -7; found = false; packentry = NULL; full_path[0] = 0; }
File::~File() { call(51); if (slot >= 0) close(); }
int File::open(const char *name, int mode, int path)
{
    call(10); lg(sh(name)); lg(mode); lg(path);
    slot = -1;
    const entry *e = find_file(name, path);
    if (!e)
        return -4;
    path_id = 40;
    slot = num_slots++ % 64;
    slots[slot].e = e; slots[slot].pos = 0; slots[slot].error = 0; slots[slot].version = 0;
    return 0;
}
int File::close() { call(11); lg(slot >= 0 ? slots[slot].pos : -1); int r = slot >= 0 ? slots[slot].error : -6; slot = -1; return r; }
int File::error() { call(12); return slot < 0 ? -6 : slots[slot].error; }
int File::seek(int pos, int origin)
{
    call(13); lg(pos); lg(origin);
    if (slot < 0)
        return -1;
    auto &s = slots[slot];
    int at = origin == 1 ? s.pos + pos : origin == 2 ? s.e->size + pos : pos;
    if (at < 0 || at > s.e->size) { s.error = -99999; return -99999; }
    s.pos = at;
    s.error = 0;
    return 0;
}
int File::size(const char *name, int path)
{
    call(14); lg(sh(name)); lg(path);
    if (name) { const entry *e = find_file(name, path); return e ? e->size : -1; }
    return slot < 0 ? 0 : slots[slot].e->size;
}
int File::tell() { call(15); return slot < 0 ? 0 : slots[slot].pos; }
bool File::eof() { call(22); return slot < 0 || slots[slot].pos >= slots[slot].e->size; }
void File::set_version(int v) { call(23); lg(v); if (slot >= 0) slots[slot].version = v; }
int File::get_version() { call(24); return slot >= 0 ? slots[slot].version : 0; }
int File::read(void *buf, int len, int a, int b) { call(16); lg(len); lg(a); lg(b); return get_bytes(this, buf, len); }
int File::read_int(int, int def) { call(17); int v = def; get_bytes(this, &v, 4); lg(v); return v; }
unsigned int File::read_uint(int, unsigned int def) { call(25); unsigned v = def; get_bytes(this, &v, 4); lg(v); return v; }
short File::read_int16(int, short def) { call(18); short v = def; get_bytes(this, &v, 2); return v; }
ushort File::read_uint16(int, ushort def) { call(26); ushort v = def; get_bytes(this, &v, 2); return v; }
char File::read_int8(int, char def) { call(19); char v = def; get_bytes(this, &v, 1); return v; }
ubyte File::read_uint8(int, ubyte def) { call(20); ubyte v = def; get_bytes(this, &v, 1); return v; }
bool File::read_bool(int, bool def) { call(27); ubyte v = def; get_bytes(this, &v, 1); return v != 0; }
float File::read_float(int, float def) { call(28); float v = def; get_bytes(this, &v, 4); return v; }
bool File::find(const char *name, int path) { call(21); lg(sh(name)); lg(path); return find_file(name, path) != NULL; }
void file_change_ext(char *out, const char *name, const char *ext)
{
    call(29); lg(sh(name)); lg(sh(ext));
    strcpy(out, name);
    char *dot = strrchr(out, '.');
    if (*ext == '.')
        strcpy(dot ? dot : out + strlen(out), ext);
    else {
        if (dot) dot[1] = 0; else strcat(out, ".");
        strcat(out, ext);
    }
}
void file_strip_ext(char *out, const char *name)
{
    call(30); lg(sh(name));
    strcpy(out, name);
    char *dot = strrchr(out, '.');
    if (dot) *dot = 0;
}

// FileReader over a File or memory (logged).
FileReader::FileReader() { call(55); mode = -1; file = NULL; buffer = NULL; pos = size = 0; }
void FileReader::attach_memory(void *buf, int n) { call(40); lg(n); mode = 1; buffer = (ubyte *)buf; pos = 0; size = n; }
void FileReader::attach_file(File *f) { call(41); mode = 0; file = f; }
int FileReader::read(void *buf, int len)
{
    call(42); lg(len);
    if (mode == 0)
        return file->read(buf, len, 0, 0);
    int got = size - pos < len ? size - pos : len;
    if (got < 0) got = 0;
    memcpy(buf, buffer + pos, got);
    pos += got;
    return got;
}
int FileReader::read_int() { int v = 0; read(&v, 4); lg(v); return v; }

// ---- The frame objects (helper_a's device: placement new of the classes) ----------------------------------------------------------
#include <new>
extern "C" {
void file_objects_File_ctor(void *p) { new (p) File(); }
void file_objects_File_dtor(void *p) { ((File *)p)->~File(); }
void file_objects_TextFile_ctor(void *p) { new (p) TextFile(); }
void file_objects_TextFile_dtor(void *p) { ((TextFile *)p)->~TextFile(); }
int file_objects_TextFile_Open(void *p, const char *name, int path_id) { return ((TextFile *)p)->Open(name, path_id); }
void file_objects_FileReader_ctor(void *p) { new (p) FileReader(); }
}

// ---- The callees' stand-ins ------------------------------------------------------------------------------------------------------
void avoid_reset() { call(60); }
void avoid_seglists_clear_refs() { call(61); }
void pf_select_graph(int size, int layer)
{
    call(62); lg(size); lg(layer);
    pf_cur_size = size;
    pf_cur_layer = layer;
    pf_cur_graph = &pf_graphs[size][layer];
}
bool progress_update(int flags) { call(63); lg(flags); return false; }
int timer_get(int scale) { call(64); lg(scale); return 0; }
bool vector2::nearly_equal(const vector2 *a, const vector2 *b) { call(66); return fabsf(a->x - b->x) < 0.001f && fabsf(a->y - b->y) < 0.001f; }
void cutscene_camera_tracks_clear() { call(67); }
// A camera shot: a count (0..7) and that many floats; the shot ends at start + their sum.
void cutscene_camera_sequence::read_track(File *f, float start_)
{
    call(68);
    int n = f->read_int(0, 0) & 7;
    float t = start_;
    for (int i = 0; i < n; i++)
        t += f->read_float(0, 0);
    start = start_;
    end = t;
    lg(*(uint32_t *)&t);
}
void cutscene_script_unload() { call(69); }
static int script_lines;
void script_parse_navpoint(navpoint *nav, TextFile *tf)
{
    call(70); lg((uint64_t)(nav - cutscene_navpoints));
    if (nav - cutscene_navpoints >= MAX_CUTSCENE_NAVPOINTS)
        fatal("navpoint table full");
    char b[256];
    do {
        tf->ReadLine(b, sizeof b);
        lg(sh(b));
        if (++script_lines > 20000)
            fatal("script loop");
    } while (!tf->Peek("$Name:") && !tf->Peek("#Objects") && !tf->Peek("#end"));
    memset(nav, 0x11, 16);
}
void script_parse_objects(TextFile *tf, bool level)
{
    call(71); lg(level);
    char b[256];
    do {
        tf->ReadLine(b, sizeof b);
        lg(sh(b));
        if (++script_lines > 20000)
            fatal("script loop");
    } while (!tf->Peek("$Name:") && !tf->Peek("#end"));
}
int item_type_find(const char *name) { call(72); uint64_t h = sh(name); return h % 3 == 0 ? -1 : (int)(h % 400); }
int charinfo_find_by_name(const char *name) { call(73); uint64_t h = sh(name); return h % 4 == 0 ? -1 : (int)(h % 300); }
bool skeleton::read(FileReader *r, const char *name_, int path_id)
{
    call(74); lg(sh(name_)); lg(path_id);
    int v[4];
    for (int i = 0; i < 4; i++)
        v[i] = r->read_int();
    start = v[1];
    end = v[2];
    return true;
}
vim *vim_load_file(FileReader *r, int bm_arg)
{
    call(75); lg(bm_arg);
    int v = r->read_int();
    lg(v);
    return v & 1 ? NULL : (vim *)(arena + 64 + (v & 0xff0));
}
void vim_read_header(FileReader *r, vim_header *hdr)
{
    call(76);
    lg(hb(hdr, sizeof *hdr));                      // what the caller left in it (settled to zeros on both sides)
    hdr->version = r->read_int();
}
int vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr)
{
    call(77); lg((uint64_t)mesh); lg(reload); lg(bm_arg); lg(hb(hdr, sizeof *hdr));
    return r->read_int() != 0;
}

// Static initialisers and the parsers machinery the units reach.
void Mempool::Copy(char *d, int s, const char *n) { destination = d; size = s; offset = 0; strncpy(name, n ? n : "", 15); name[15] = 0; }
bool is_mempool_active() { return Pool != NULL; }
console_command::console_command(const char *, const char *, void (*)()) {}
NoRlsAllocPool::NoRlsAllocPool() {}
NoRlsAllocPool::~NoRlsAllocPool() {}
camera_sequence::camera_sequence(int) {}
camera_sequence::~camera_sequence() {}
cutscene_camera_sequence::cutscene_camera_sequence() : camera_sequence(0) {}
cutscene_camera_sequence::~cutscene_camera_sequence() {}
GameTimer::GameTimer() { memset((void *)this, 0xff, sizeof *this); }
void exp_log(const char *, ...) {}
void modern_ft_table_open(const char *, const char *, int) { call(80); }
void *allocate_in_commonblock(int n) { call(81); lg(n); return arena_new(n); }
void deallocate_from_commonblock(void *p) { call(82); }
int File::read_line(char *buf, int size, int min_ver)
{
    call(83);
    buf[0] = 0;
    int n = 0;
    char c = read_int8(0, 0);
    while (c && c != 13 && c != 10) {
        buf[n] = c;
        c = read_int8(0, 0);
        n++;
    }
    buf[n] = 0;
    while (c == 13 || c == 10)
        c = read_int8(0, 0);
    if (c)
        seek(-1, 1);
    return n;
}
extern ca_character *ca_current_character;
extern int skeleton_count, skeleton_count_limit;
extern StringPool ca_string_pool;

// ---- The public names: the C++ bodies (they call each other by them) ----------------------------------------------------------------
int pathfinding_load_graph(const char *n) { return cpp_pathfinding_load_graph(n); }
void pf_read_region(File *f, pf_grid *g) { cpp_pf_read_region(f, g); }
void pf_read_typed_refs(File *f, int c, pf_bsp *n) { cpp_pf_read_typed_refs(f, c, n); }
void pathfinding_free_graph() { cpp_pathfinding_free_graph(); }
void pf_compute_graph_bounds() { cpp_pf_compute_graph_bounds(); }
pf_edge *pf_read_edges(int *c, File *f, int m) { return cpp_pf_read_edges(c, f, m); }
void pf_read_edge_list(File *f, pf_grid_cell *c) { cpp_pf_read_edge_list(f, c); }
void pathfinding_init() { cpp_pathfinding_init(); }
void ai_path_pool_init() { cpp_ai_path_pool_init(); }
void pf_skip_node_floats(File *f) { cpp_pf_skip_node_floats(f); }
void pathfinding_atexit_free() { cpp_pathfinding_atexit_free(); }
bool cutscene::load_files(cutscene_entry *e) { return RG_CPP_REF(cutscene_pa_cpp, this)->cpp_load_files(e); }
bool cutscene_script_load(const char *n) { return cpp_cutscene_script_load(n); }
void new_icam_load(void *t, const char *n) { cpp_new_icam_load(t, n); }
int ca_character::add_skeleton(const char *f, const char *n, bool s, int u, bool d, bool r)
{
    return RG_CPP_REF(ca_character_pa_cpp, this)->cpp_add_skeleton(f, n, s, u, d, r);
}
void ca_load_preload_index(const char *n) { cpp_ca_load_preload_index(n); }
int effects_load_bases() { return cpp_effects_load_bases(); }
void effect_base_read(unsigned i, int *a, int *b, int *c, int *d) { cpp_effect_base_read(i, a, b, c, d); }
bool gr_font_read_file(const char *n, Font *f) { return cpp_gr_font_read_file(n, f); }
vim *vim_load(const char *n, int b) { return cpp_vim_load(n, b); }
void vim_reload_bitmaps(const char *n, vim *m) { cpp_vim_reload_bitmaps(n, m); }
#ifndef PA_MUTATE_RELOCATE
static void cpp_relocate(void *c, char *b) { ((vfx_face_uv_anim *)c)->relocate(b); }
#else
// The relocate's mutant (an inline of vfx.h: no unit to change): the reference without the last v channel.
static void cpp_relocate(void *c, char *b)
{
    vfx_face_uv_anim *a = (vfx_face_uv_anim *)c;
    for (int i = 0; i < 3; i++) { a->u[i].relocate(b); if (i < 2) a->v[i].relocate(b); }
}
#endif

// ---- The archives (file_packfile.cpp's layout; tools/vpp.mjs) --------------------------------------------------------------------
static bool wanted(const char *n)
{
    const char *dot = strrchr(n, '.');
    if (!dot)
        return false;
    static const char *const ext[] = { ".pfg", ".vf", ".csc", ".arr", ".rfx", ".mvf", ".vim", ".svf" };
    for (const char *e : ext)
        if (!_stricmp(dot, e))
            return true;
    return strstr(n, "_cscript.tbl") || !_stricmp(n, "bs_cameras.tbl") || !_stricmp(n, "inv_cameras.tbl") ||
           !_stricmp(n, "status_cameras.tbl");
}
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
        if (wanted(name))
            add_file(name, p + sector * 0x800, size, num_archives);
        sector += ((size_t)size + 0x7ff) >> 11;
    }
    num_archives++;
    return true;
}

// ---- Made-up files ----------------------------------------------------------------------------------------------------------------
static ubyte *made;
static size_t made_at;
static const char *add_made(const char *name, const void *p, int size)
{
    ubyte *d = made + made_at;
    memcpy(d, p, size);
    made_at += (size + 15) & ~15;
    add_file(name, d, size, 99);
    return files[num_files - 1].name;
}
static const entry *first_with(const char *ext, int k)
{
    for (int i = 0; i < num_files; i++)
        if (files[i].archive != 99) {
            const char *dot = strrchr(files[i].name, '.');
            if (dot && !_stricmp(dot, ext) && k-- == 0)
                return &files[i];
        }
    return NULL;
}

// ---- The world ---------------------------------------------------------------------------------------------------------------------
static int oi[8];
static Font font;
static ubyte icam_table[0x3628];
static ubyte ca_buf[sizeof(ca_character)];
static ubyte uv_anim[sizeof(vfx_face_uv_anim)];
static cutscene_entry centry;
struct range { const char *name; void *p; size_t n; };
#define R(v) { #v, (void *)&v, sizeof v },
static const range ranges[] = {
    R(oi) R(font) R(icam_table) R(ca_buf) R(uv_anim) R(string_buffer) R(pf_layer_links) R(ai_path_free_list) R(ai_path_used)
    R(ai_path_peak_used) R(ai_path_nodes) R(pf_bounds) R(pf_mem_size) R(pf_word_pool) R(pf_cell_pool) R(pf_vis_node_pool)
    R(pf_link_pool) R(pf_pool_9c0) R(pf_bsp_pool) R(pf_grid_row_pool) R(pf_grid_cell_pool) R(pf_edge_ref_pool) R(pf_dword_pool)
    R(pf_cell_pool_remaining) R(pf_vis_node_pool_remaining) R(pf_layer_lists) R(pf_graphs) R(pf_dword_pool_remaining)
    R(pf_cur_graph) R(pf_cur_size) R(pf_cur_layer) R(pf_row_pool_remaining) R(pf_link_pool_remaining) R(pf_bsp_pool_remaining)
    R(pf_region_pool_remaining) R(pf_word_pool_remaining) R(pf_edge_ref_pool_remaining) R(pf_unused_count_c90) R(pf_node_count)
    R(pf_edge_count) R(pf_border_edge_count) R(pf_wall_count) R(pf_nodes) R(pf_unk_cac) R(pf_edges) R(pf_border_edges)
    R(pf_walls) R(pf_debug_path) R(level_mempool) R(summon_mempool) R(Pool) R(the_cutscene) R(centry) R(cutscene_navpoint_count)
    R(cutscene_script_name) R(ca_current_character) R(ca_preload_loaded) R(ca_preload_count) R(ca_preload_size) R(ca_preload_tbl)
    R(effects_num_bases) R(effects_num_names) R(effect_bases) R(effect_base_names) R(effect_base_record_index) R(effect_base_slot)
    R(effects_string_pool) R(skeleton_count) R(ca_string_pool) R(level_info)
    { "cutscene_navpoints", (void *)cutscene_navpoints, sizeof(navpoint) * MAX_CUTSCENE_NAVPOINTS },
    { "effects_stream_slots", (void *)effects_stream_slots, sizeof(int) * NUM_STREAM_SLOTS },
    { "effects_stream_slots_b", (void *)effects_stream_slots_b, sizeof(int) * NUM_BIG_SLOTS },
    { "effect_base_stream_users", (void *)effect_base_stream_users, MAX_EFFECT_BASES },
};
#undef R
enum { NUM_RANGES = sizeof ranges / sizeof ranges[0] };
static size_t world_size() { size_t n = 0; for (auto &r : ranges) n += r.n; return n; }
static void world_get(ubyte *b) { for (auto &r : ranges) { memcpy(b, r.p, r.n); b += r.n; } }
static void world_set(const ubyte *b) { for (auto &r : ranges) { memcpy(r.p, b, r.n); b += r.n; } }
// The bytes allocated so far (from where the case started) and the preload buffer, as hashes; the string pools' text.
struct extra_t { uint64_t heap, level, summon, preload, effpool, capool; };
static size_t arena0;
static unsigned level0, summon0;
static extra_t extra_get()
{
    extra_t e;
    e.heap = hb(arena + arena0, arena_at - arena0) ^ arena_at;
    e.level = hb(level_buf + level0, level_mempool.offset - level0) ^ level_mempool.offset;
    e.summon = hb(summon_buf + summon0, summon_mempool.offset - summon0) ^ summon_mempool.offset;
    e.preload = hb(ca_preload_data, CA_PRELOAD_DATA_SIZE);
    e.effpool = effects_string_pool.pool ? hb(effects_string_pool.pool, effects_string_pool.length) : 0;
    e.capool = ca_string_pool.pool ? hb(ca_string_pool.pool, ca_string_pool.length) : 0;
    return e;
}

static const char *const fn_names[PA_F_COUNT] = {
#define X(E, n) #n,
    PATH_ASSETS_FUNCTIONS
#undef X
};

// ---- One case ---------------------------------------------------------------------------------------------------------------------------
struct args_t { int f; const char *name; int i[6]; };
static long long call_fn(const args_t &a, bool rust)
{
    const char *n = a.name;
    const int *i = a.i;
    switch (a.f) {
    case PA_F_PATHFINDING_LOAD_GRAPH: return rust ? rs_path_assets_pathfinding_load_graph(n) : cpp_pathfinding_load_graph(n);
    case PA_F_PATHFINDING_FREE_GRAPH: rust ? rs_path_assets_pathfinding_free_graph() : cpp_pathfinding_free_graph(); return 0;
    case PA_F_PF_COMPUTE_GRAPH_BOUNDS: rust ? rs_path_assets_pf_compute_graph_bounds() : cpp_pf_compute_graph_bounds(); return 0;
    case PA_F_PATHFINDING_INIT: rust ? rs_path_assets_pathfinding_init() : cpp_pathfinding_init(); return 0;
    case PA_F_AI_PATH_POOL_INIT: rust ? rs_path_assets_ai_path_pool_init() : cpp_ai_path_pool_init(); return 0;
    case PA_F_PATHFINDING_ATEXIT_FREE: rust ? rs_path_assets_pathfinding_atexit_free() : cpp_pathfinding_atexit_free(); return 0;
    case PA_F_CUTSCENE_LOAD_FILES:
        return rust ? rs_path_assets_cutscene_load_files(&the_cutscene, &centry) : RG_CPP_REF(cutscene_pa_cpp, &the_cutscene)->cpp_load_files(&centry);
    case PA_F_CUTSCENE_SCRIPT_LOAD: return rust ? rs_path_assets_cutscene_script_load(n) : cpp_cutscene_script_load(n);
    case PA_F_NEW_ICAM_LOAD: rust ? rs_path_assets_new_icam_load(icam_table, n) : cpp_new_icam_load(icam_table, n); return 0;
    case PA_F_ADD_SKELETON:
        return rust ? rs_path_assets_add_skeleton(ca_buf, n, "anim", i[0], i[1], i[2], i[3])
                    : RG_CPP_REF(ca_character_pa_cpp, (ca_character *)ca_buf)->cpp_add_skeleton(n, "anim", i[0], i[1], i[2], i[3]);
    case PA_F_CA_LOAD_PRELOAD_INDEX: rust ? rs_path_assets_ca_load_preload_index(n) : cpp_ca_load_preload_index(n); return 0;
    case PA_F_EFFECTS_LOAD_BASES: return rust ? rs_path_assets_effects_load_bases() : cpp_effects_load_bases();
    case PA_F_EFFECT_BASE_READ:
        rust ? rs_path_assets_effect_base_read(i[0], oi, oi + 1, oi + 2, oi + 3) : cpp_effect_base_read(i[0], oi, oi + 1, oi + 2, oi + 3);
        return 0;
    case PA_F_GR_FONT_READ_FILE: return rust ? rs_path_assets_gr_font_read_file(n, &font) : cpp_gr_font_read_file(n, &font);
    case PA_F_VIM_LOAD: return (long long)(rust ? rs_path_assets_vim_load(n, i[0]) : (void *)cpp_vim_load(n, i[0]));
    case PA_F_VIM_RELOAD_BITMAPS:
        rust ? rs_path_assets_vim_reload_bitmaps(n, arena + 128) : cpp_vim_reload_bitmaps(n, (vim *)(arena + 128));
        return 0;
    case PA_F_FACE_UV_ANIM_RELOCATE:
        rust ? rs_path_assets_face_uv_anim_relocate(uv_anim, (char *)(uintptr_t)(unsigned)i[0])
             : cpp_relocate(uv_anim, (char *)(uintptr_t)(unsigned)i[0]);
        return 0;
    }
    return 0;
}

static ubyte *w_start, *w_c, *w_r;
static long long calls[PA_F_COUNT], diffs[PA_F_COUNT], fatals[PA_F_COUNT];
static int only = -1;
static bool caught;
static volatile int jumped_flag;
static __attribute__((noinline)) long long run_jump(const args_t &a, bool rust)
{
    if (__builtin_setjmp(error_jump)) {
        jumped_flag = 1;
        return -12345;      // left by the fatal error
    }
    return call_fn(a, rust);
}
// __builtin_longjmp does not bring back the callee-saved xmm6 to xmm15 (Win64): saved and restored here (round 10's
// wrapper, gr2d/difftest.cpp).
static __attribute__((noinline)) int run_side(const args_t &a, bool rust, long long *res)
{
    cur_log = rust ? &log_r : &log_c;
    memset(cur_log, 0, sizeof *cur_log);
    script_lines = 0;
    jumped_flag = 0;
    can_jump = true;
    alignas(16) unsigned char keep[160];
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    long long v = run_jump(a, rust);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    can_jump = false;
    *res = v;
    return jumped_flag;
}
static void one(const args_t &a)
{
    if (caught)
        return;
    if (only >= 0 && a.f != only) {
        long long r;
        run_side(a, false, &r);
        return;
    }
    calls[a.f]++;
    world_get(w_start);
    arena0 = arena_at;
    level0 = level_mempool.offset;
    summon0 = summon_mempool.offset;
    ubyte *pre_preload = (ubyte *)malloc(CA_PRELOAD_DATA_SIZE);
    memcpy(pre_preload, ca_preload_data, CA_PRELOAD_DATA_SIZE);
    char ef_pool[0x3000], ca_pool_save[0x4000];
    int ef_len = effects_string_pool.pool ? effects_string_pool.max_length : 0;
    int ca_len = ca_string_pool.pool ? ca_string_pool.max_length : 0;
    if (ef_len > (int)sizeof ef_pool) ef_len = sizeof ef_pool;
    if (ca_len > (int)sizeof ca_pool_save) ca_len = sizeof ca_pool_save;
    if (ef_len) memcpy(ef_pool, effects_string_pool.pool, ef_len);
    if (ca_len) memcpy(ca_pool_save, ca_string_pool.pool, ca_len);
    int slots0 = num_slots;

    long long rc, rr;
    int jc = run_side(a, false, &rc);
    fatals[a.f] += jc;
    world_get(w_c);
    extra_t ec = extra_get();
    // back to the start for the Rust
    world_set(w_start);
    arena_at = arena0;
    level_mempool.offset = level0;
    summon_mempool.offset = summon0;
    memcpy(ca_preload_data, pre_preload, CA_PRELOAD_DATA_SIZE);
    if (ef_len) memcpy(effects_string_pool.pool, ef_pool, ef_len);
    if (ca_len) memcpy(ca_string_pool.pool, ca_pool_save, ca_len);
    num_slots = slots0;
    int jr = run_side(a, true, &rr);
    world_get(w_r);
    extra_t er = extra_get();
    free(pre_preload);

    char why[400];
    why[0] = 0;
    if (jc != jr || rc != rr)
        sprintf(why, "result rs %lld cpp %lld (DebugError rs %d cpp %d)", rr, rc, jr, jc);
    else if (log_c.h != log_r.h || log_c.n != log_r.n) {
        int k = 0;
        while (k < log_c.n && k < log_r.n && k < LOG_MAX && log_c.v[k] == log_r.v[k])
            k++;
        sprintf(why, "calls out differ at entry %d of %d/%d: rs %llx cpp %llx", k, log_r.n, log_c.n,
                (unsigned long long)(k < LOG_MAX ? log_r.v[k] : 0), (unsigned long long)(k < LOG_MAX ? log_c.v[k] : 0));
    } else if (memcmp(w_c, w_r, world_size())) {
        size_t o = 0;
        while (w_c[o] == w_r[o])
            o++;
        size_t at = 0;
        for (auto &r : ranges) {
            if (o < at + r.n) { sprintf(why, "world: %s +0x%zx rs %02x cpp %02x", r.name, o - at, w_r[o], w_c[o]); break; }
            at += r.n;
        }
    } else if (memcmp(&ec, &er, sizeof ec))
        sprintf(why, "allocated bytes or pools: heap %d level %d summon %d preload %d strings %d/%d", ec.heap != er.heap,
                ec.level != er.level, ec.summon != er.summon, ec.preload != er.preload, ec.effpool != er.effpool, ec.capool != er.capool);
    if (why[0]) {
        diffs[a.f]++;
        if (diffs[a.f] <= 5)
            printf("differs: %s (%s): %s\n", fn_names[a.f], a.name ? a.name : "-", why);
        if (only >= 0) {
            printf("caught: %s after %lld calls\n", fn_names[a.f], calls[a.f]);
            caught = true;
        }
    }
    // the C++'s state goes on (the Rust's equals it unless a difference was reported)
}

static args_t A(int f, const char *n = NULL, int a = 0, int b = 0, int c = 0, int d = 0)
{
    args_t r;
    memset(&r, 0, sizeof r);
    r.f = f; r.name = n; r.i[0] = a; r.i[1] = b; r.i[2] = c; r.i[3] = d;
    return r;
}

static void level_reset()
{
    level_mempool.offset = 0;
    summon_mempool.offset = 0;
    arena_at = 4096;
}

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc < 3) { printf("usage: path_assets-difftest SEED ONLY ARCHIVE...\n"); return 2; }
    rng = strtoull(argv[1], NULL, 10);
    only = atoi(argv[2]);
    arena = (ubyte *)VirtualAlloc(NULL, ARENA, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    level_buf = (ubyte *)VirtualAlloc(NULL, POOLSZ, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    summon_buf = (ubyte *)VirtualAlloc(NULL, 1u << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    made = (ubyte *)VirtualAlloc(NULL, 64u << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    level_mempool.destination = (char *)level_buf; level_mempool.size = POOLSZ; strcpy(level_mempool.name, "level");
    summon_mempool.destination = (char *)summon_buf; summon_mempool.size = 1u << 20; strcpy(summon_mempool.name, "summon");
    arena_at = 4096;
    size_t ws = world_size();
    w_start = (ubyte *)malloc(ws); w_c = (ubyte *)malloc(ws); w_r = (ubyte *)malloc(ws);
    int mapped = 0;
    for (int k = 3; k < argc; k++)
        mapped += map_archive(argv[k]);
    int real_files = num_files;
    printf("%d archives, %d files of the module's types\n", mapped, real_files);
    skeleton_count_limit = -1;          // as ca_init_globals_2ee4598 sets it (0 would make every skeleton fatal)
    static char ca_pool_buf[0x4000];
    ca_string_pool.Init(ca_pool_buf, sizeof ca_pool_buf, false);

    // ---- made-up files ----
    static ubyte tmp[1 << 20];
    {   // pfg: wrong versions, truncated copies of the first graphs
        int v = 0x6c; add_made("mu_old.pfg", &v, 4);
        v = 0x6e; add_made("mu_new.pfg", &v, 4);
        for (int k = 0; k < 6; k++) {
            const entry *e = first_with(".pfg", k);
            if (!e) break;
            int cut = 4 + rndi(e->size - 4);
            char nm[32]; sprintf(nm, "mu_cut%d.pfg", k);
            add_made(nm, e->p, cut);
        }
        // fonts: version 0 (two extra ints), version 2 (fatal), PAL8, truncated
        const entry *f0 = first_with(".vf", 0);
        if (f0 && f0->size < (int)sizeof tmp) {
            memcpy(tmp, f0->p, f0->size);
            ((int *)tmp)[1] = 2; add_made("mu_v2.vf", tmp, f0->size);
            memcpy(tmp, f0->p, f0->size);
            ((int *)tmp)[1] = 1; ((int *)tmp)[2] = FONT_FORMAT_PAL8; add_made("mu_pal8.vf", tmp, f0->size);
            memcpy(tmp, f0->p, f0->size);
            ((int *)tmp)[1] = 0; add_made("mu_v0.vf", tmp, f0->size);
            add_made("mu_cut.vf", f0->p, f0->size / 3);
        }
        // camera files: bad magic, old version, no shots
        int c1[] = { 0x12345678, 0x20000, 0, 0, 1, 2, 0 }; add_made("mu_magic.csc", c1, sizeof c1);
        int c2[] = { 0x52435343, 0x1ffff, 0, 0, 1, 2, 0 }; add_made("mu_old.csc", c2, sizeof c2);
        int c3[] = { 0x52435343, 0x20000, 0, 0, 0 }; add_made("mu_none.csc", c3, sizeof c3);
        int c4[] = { 0x52435343, 0x20001, 0, 0, 3, 2, 0x3f800000, 0x40000000, 1, 0x3f000000, 0 }; add_made("mu_ok.csc", c4, sizeof c4);
        // icam tables: found and missing names, a long name, more than 0x200 entries
        size_t t = 0;
        char *s = (char *)tmp;
        for (int k = 0; k < 600; k++)
            t += sprintf(s + t, "$Name: \"item%d%s\"\n$Offset: %d.5 %d -%d.25\n$PBH: %d %d.125 %d\n", k,
                         k == 7 ? "_with_a_rather_long_name_beyond_nineteen" : "", k, k * 3, k % 7, k * 11, k % 5, -k);
        t += sprintf(s + t, "#End\n");
        for (int k = 0; k < 40; k++)
            t += sprintf(s + t, "$Name: \"char%d%s\"\n$Offset: 1 2 3\n$PBH: 4 5 %d\n", k, k == 3 ? "_long_character_name_over_twenty_chars" : "", k);
        t += sprintf(s + t, "#End\n");
        add_made("mu_icam.tbl", s, (int)t);
        t = sprintf(s, "$Name: \"a\"\n$Offset: 1 2 3\n$PBH: 4 5 6\n#End\n#End\n");
        add_made("mu_icam2.tbl", s, (int)t);
        // cutscene scripts: another level, a good one (the fake parsers read lines)
        t = sprintf(s, "$Level: \"otherlevel\"\n#Navpoints\n#Objects\n#end\n");
        add_made("mu_other_cscript.tbl", s, (int)t);
        t = sprintf(s, "$Level: \"mulevel\"\n#Navpoints\n$Num navpoints: 3\nnav a\nnav b\n#Objects\n$Name: x\n$Name: y\nzz\n#end\n");
        add_made("mu_good_cscript.tbl", s, (int)t);
        // preload index: two entries, then a truncated one
        memset(tmp, 0, 0x200);
        int *h = (int *)tmp; h[0] = 1; h[1] = 2; h[2] = 2; h[3] = 0x180;
        strcpy((char *)tmp + 16, "a.mvf"); ((int *)(tmp + 16 + 0x40))[0] = 0x100; ((int *)(tmp + 16 + 0x40))[1] = 0x20;
        strcpy((char *)tmp + 16 + 0x48, "b.mvf"); ((int *)(tmp + 16 + 0x88))[0] = 0x120; ((int *)(tmp + 16 + 0x88))[1] = 0x60;
        for (int k = 0x100; k < 0x180; k++) tmp[k] = (ubyte)(k * 7);
        add_made("mu_pre.svf", tmp, 0x180);
        add_made("mu_precut.svf", tmp, 0x30);
        // vim: a short header (4 bytes)
        int vv[] = { 2 }; add_made("mu_short.vim", vv, 4);
    }

    // ---- the cases ----
    // pathfinding: init, then every graph (and the made-up ones), each followed by the bounds, a free and the pool init
    one(A(PA_F_PATHFINDING_INIT));
    one(A(PA_F_AI_PATH_POOL_INIT));
    for (int k = 0; k < num_files; k++) {
        const char *dot = strrchr(files[k].name, '.');
        if (!dot || _stricmp(dot, ".pfg"))
            continue;
        level_reset();
        char lvl[64];
        strcpy(lvl, files[k].name);
        *strrchr(lvl, '.') = 0;
        strcat(lvl, ".lvl");
        one(A(PA_F_PATHFINDING_LOAD_GRAPH, files[k].name));
        one(A(PA_F_PF_COMPUTE_GRAPH_BOUNDS));
        if (k % 7 == 3)
            one(A(PA_F_PATHFINDING_INIT));
        one(A(PA_F_PATHFINDING_LOAD_GRAPH, lvl));        // the same graph through file_change_ext
        if (k % 3 == 0) {
            ai_path *p = ai_path_free_list;    // a debug path of one node, as ai_path_alloc_node leaves it
            if (p) { ai_path_free_list = p->next; p->next = NULL; ai_path_used++; pf_debug_path = p; }
            one(A(PA_F_PATHFINDING_ATEXIT_FREE));
        }
        else
            one(A(PA_F_PATHFINDING_FREE_GRAPH));
        one(A(PA_F_AI_PATH_POOL_INIT));
    }
    one(A(PA_F_PATHFINDING_LOAD_GRAPH, "nosuchlevel"));
    one(A(PA_F_PATHFINDING_INIT));

    // fonts
    for (int k = 0; k < num_files; k++) {
        const char *dot = strrchr(files[k].name, '.');
        if (dot && !_stricmp(dot, ".vf")) {
            level_reset();
            memset(&font, 0, sizeof font);
            one(A(PA_F_GR_FONT_READ_FILE, files[k].name));
        }
    }
    one(A(PA_F_GR_FONT_READ_FILE, "nosuchfont.vf"));

    // icam tables
    for (const char *n : { "bs_cameras.tbl", "inv_cameras.tbl", "status_cameras.tbl", "mu_icam.tbl", "mu_icam2.tbl" })
        if (find_file(n, 0))
            one(A(PA_F_NEW_ICAM_LOAD, n));

    // effects: the list, then every base's header (and indices past the end)
    level_reset();
    one(A(PA_F_EFFECTS_LOAD_BASES));
    for (int k = 0; k < effects_num_bases + 3; k++)
        one(A(PA_F_EFFECT_BASE_READ, NULL, k));

    // the preload indices
    for (int k = 0; k < num_files; k++) {
        const char *dot = strrchr(files[k].name, '.');
        if (dot && !_stricmp(dot, ".svf"))
            one(A(PA_F_CA_LOAD_PRELOAD_INDEX, files[k].name));
    }
    one(A(PA_F_CA_LOAD_PRELOAD_INDEX, "nosuch.svf"));

    // skeletons: every .mvf into a character with 0..99 anims (from the preload buffer when the last index names it),
    // duplicates, and the full character (fatal)
    {
        ca_character *ca = (ca_character *)ca_buf;
        memset(ca_buf, 0, sizeof ca_buf);
        strcpy(ca->name, "testchar");
        int added = 0;
        one(A(PA_F_CA_LOAD_PRELOAD_INDEX, "mu_pre.svf"));
        for (int k = 0; k < num_files && added < 400; k++) {
            const char *dot = strrchr(files[k].name, '.');
            if (!dot || _stricmp(dot, ".mvf"))
                continue;
            if (ca->num_anims >= CA_MAX_SKELETONS)
                ca->num_anims = rndi(10);
            one(A(PA_F_ADD_SKELETON, files[k].name, rndi(2), 7, rndi(2), rndi(2)));
            if (added % 17 == 0 && ca->num_anims > 0)   // a duplicate of an earlier one
                one(A(PA_F_ADD_SKELETON, ca->skeletons[rndi(ca->num_anims)]->filename, 1, 7, 1, 0));
            added++;
        }
        one(A(PA_F_ADD_SKELETON, "a.mvf", 0, 0, 1, 0));   // from the preload buffer
        one(A(PA_F_ADD_SKELETON, "nosuch.mvf", 0, 0, 0, 0));   // fatal: no file
        ca->num_anims = CA_MAX_SKELETONS;
        one(A(PA_F_ADD_SKELETON, "b.mvf", 0, 0, 1, 0));   // fatal: full
        ca->num_anims = 0;
    }

    // vim
    {
        int added = 0;
        for (int k = 0; k < num_files && added < 900; k++) {
            const char *dot = strrchr(files[k].name, '.');
            if (!dot || _stricmp(dot, ".vim"))
                continue;
            char nm[80];
            strcpy(nm, files[k].name);
            if (added % 2) { *strrchr(nm, '.') = 0; strcat(nm, ".v3d"); }
            one(A(PA_F_VIM_LOAD, nm, rndi(3) - 1));
            one(A(PA_F_VIM_RELOAD_BITMAPS, nm));
            added++;
        }
        one(A(PA_F_VIM_LOAD, "nosuch.vim", 0));
        one(A(PA_F_VIM_RELOAD_BITMAPS, "nosuch"));
        one(A(PA_F_VIM_LOAD, "mu_short.vim", 0));
        one(A(PA_F_VIM_RELOAD_BITMAPS, "mu_short.vim"));
    }

    // camera files: one to four per entry, from the game's and the made-up ones
    {
        static char *cams[4];
        int ncsc = 0;
        const entry *list[512];
        for (int k = 0; k < num_files && ncsc < 512; k++) {
            const char *dot = strrchr(files[k].name, '.');
            if (dot && !_stricmp(dot, ".csc"))
                list[ncsc++] = &files[k];
        }
        for (int c = 0; c < ncsc + 10; c++) {
            memset(&centry, 0, sizeof centry);
            int n = 1 + rndi(4);
            centry.num_cameras = n;
            for (int j = 0; j < n; j++) {
                cams[j] = (char *)list[(c + j * 7) % ncsc]->name;
                centry.cameras[j] = cams[j];
            }
            if (c == ncsc + 1) centry.cameras[0] = (char *)"nosuch.csc";
            the_cutscene.path_id = c == ncsc + 2 ? -1 : 0;
            if (the_cutscene.num_sequences + 4 * 8 > MAX_CUTSCENE_SEQUENCES) the_cutscene.num_sequences = 0;
            one(A(PA_F_CUTSCENE_LOAD_FILES, list[c % ncsc]->name));
        }
    }

    // cutscene scripts: every game script (its own level), with and without the suffix; another level; none
    {
        the_cutscene.path_id = 0;
        for (int k = 0; k < num_files; k++) {
            const char *e = strstr(files[k].name, "_cscript.tbl");
            if (!e)
                continue;
            // the level its $Level names
            const char *lv = (const char *)files[k].p;
            const char *q = files[k].size > 12 ? (const char *)memchr(lv, '"', files[k].size < 200 ? files[k].size : 200) : NULL;
            memset(level_info.filename, 0, sizeof level_info.filename);
            if (q) {
                int m = 0;
                for (q++; m < 31 && q < lv + files[k].size && *q != '"'; q++)
                    level_info.filename[m++] = *q;
            }
            char nm[80];
            memcpy(nm, files[k].name, e - files[k].name);
            nm[e - files[k].name] = 0;
            one(A(PA_F_CUTSCENE_SCRIPT_LOAD, (k % 2) ? files[k].name : nm));
        }
        strcpy(level_info.filename, "mulevel");
        one(A(PA_F_CUTSCENE_SCRIPT_LOAD, "mu_other"));
        one(A(PA_F_CUTSCENE_SCRIPT_LOAD, "mu_good"));
        one(A(PA_F_CUTSCENE_SCRIPT_LOAD, "mu_none_such"));
        one(A(PA_F_CUTSCENE_SCRIPT_LOAD, NULL));
        the_cutscene.path_id = -1;
        one(A(PA_F_CUTSCENE_SCRIPT_LOAD, "mu_good"));
    }

    // relocate: random channels
    for (int k = 0; k < 2000; k++) {
        for (size_t j = 0; j < sizeof uv_anim; j++)
            uv_anim[j] = (ubyte)rnd();
        if (k % 3 == 0)
            for (int c = 0; c < 6; c++)
                memset(uv_anim + c * 12, 0, 4);        // NULL data stays NULL
        one(A(PA_F_FACE_UV_ANIM_RELOCATE, NULL, (int)rnd()));
    }

    long long total = 0, nd = 0;
    for (int f = 0; f < PA_F_COUNT; f++) {
        total += calls[f];
        nd += diffs[f];
        if (only < 0)
            printf("  %-28s %6lld calls (%lld ending in DebugError), %lld differ\n", fn_names[f], calls[f], fatals[f], diffs[f]);
    }
    printf("%lld differences in %lld calls\n", nd, total);
    fflush(stdout);
    _exit(nd ? 1 : 0);
}
