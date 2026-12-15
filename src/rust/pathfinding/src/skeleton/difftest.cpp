// The skeleton module's differential test (Rust port round 4, 2026-12-15; src/rust/notes/skeleton.md). Built by
// tools/rust-skeleton-difftest.mjs with the 64-bit build's clang flags: the units vsdk/skeleton.cpp and
// vsdk/character.cpp with RUST_SKELETON (their bodies the cpp_* reference functions), the glue in check mode
// (modern/rust_skeleton.cpp with RUST_SKELETON_CHECK), the real matrix, vector, quaternion and floatmath units the shims
// reach, and the module's Rust alone (difftest_root.rs). No game files.
//
//   rust-skeleton-difftest.exe [rounds (300)] [seed (1)]
//
// Each round builds random .vim meshes and .mvf skeletons (every version 0 to 9, truncated files, names without a NUL,
// texture counts past the array) as in-memory files, random base characters through character_load, their skeletons
// through the C++ add_skeleton (the preload index or the files), and drives every public function of the two units:
// - the 28 functions compared in check mode run through the check-mode glue (the Rust on the real state, the state
//   written back, the C++, then results and snapshot compared);
// - the 20 trace-only ones are compared here directly: the whole world (a bump arena below 4 GB that every new of both
//   sides allocates from, the units' globals, the string pool, the mempools, the log of the stand-ins below) is saved,
//   the Rust export runs, its world is kept, the saved world is written back, the C++ reference body runs, and the two
//   worlds and results are compared byte for byte. The arena makes both sides' allocations land on the same addresses.
// One row per function: "<name> <N> cases <D> differences". Exit code 0 only when there is no difference.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <math.h>
#include <stddef.h>
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character.h"
#include "vsdk/vfile/file.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/console.h"
#include "vsdk/os/stringpool.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rust/skeleton_rust.h"
#include "experimental/experimental.h"
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)   // as engine/rust/rust_glue.h
#define CPP_SK_READ(s, r, nm) RG_CPP_REF(skeleton_sk_cpp, s)->read(r, nm, PATH_ANY)

void ui_stub_ret_543030();   // skeleton.cpp (no header declares it)
extern int vim_saved_bitmaps[20];
extern int vim_saved_bitmap_count;
extern int ca_num_characters_limit, ca_mem_used, ca_mem_peak, ca_mem_limit;

// ---- The arena: every new of both sides, below 4 GB (the PTR32 fields) --------------------------------------------------

static unsigned char *low_base, *low_cur, *low_end;
#define POOL_STORE_SIZE (1 << 16)
static char *pool_store;   // the string pool's buffer (below)
static void low_init()
{
    for (uintptr_t a = 0x10000000; a < 0xe0000000 && !low_base; a += 0x01000000)
        low_base = (unsigned char *)VirtualAlloc((void *)a, 96 << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low_base) {
        fprintf(stderr, "no memory below 4 GB\n");
        exit(2);
    }
    low_cur = low_base;
    low_end = low_base + (96 << 20);
    for (uintptr_t a = 0x08000000; a < 0x10000000 && !pool_store; a += 0x00100000)
        pool_store = (char *)VirtualAlloc((void *)a, POOL_STORE_SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!pool_store) {
        fprintf(stderr, "no memory below 4 GB for the string pool\n");
        exit(2);
    }
}
static void *low_alloc(size_t n)
{
    n = (n + 15) & ~(size_t)15;
    if (n > (size_t)(low_end - low_cur)) {
        fprintf(stderr, "low memory full (%zu)\n", n);
        if (getenv("SKELETON_DT_TRAP"))
            __builtin_trap();
        exit(2);
    }
    void *p = low_cur;
    low_cur += n;
    memset(p, 0, n);
    return p;
}

// ---- Stand-ins: what the linked units need, and a log of their effects ---------------------------------------------------

static char effect_log[1 << 15];
static int effect_len;
static void logf_(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int k = vsnprintf(effect_log + effect_len, sizeof effect_log - effect_len, fmt, ap);
    va_end(ap);
    if (k > 0 && effect_len + k < (int)sizeof effect_log)
        effect_len += k;
    if (effect_len > (int)sizeof effect_log - 512)
        effect_len = 0;   // keep it bounded (both sides wrap at the same point)
}
static unsigned arena_off(const void *p) { return p ? (unsigned)((const unsigned char *)p - low_base) : 0xffffffffu; }

__attribute__((noinline)) void *operator new(size_t n)
{
    if (n > (64u << 20))
        fprintf(stderr, "huge new %zu from %p (base %p)\n", n, __builtin_return_address(0), (void *)GetModuleHandleA(NULL));
    return low_alloc(n);
}
__attribute__((noinline)) void *operator new[](size_t n)
{
    if (n > (64u << 20))
        fprintf(stderr, "huge new[] %zu from %p (base %p)\n", n, __builtin_return_address(0), (void *)GetModuleHandleA(NULL));
    return low_alloc(n);
}
void operator delete(void *p) noexcept
{
    if (p)
        logf_("del %x;", arena_off(p));
}
void operator delete[](void *p) noexcept
{
    if (p)
        logf_("del[] %x;", arena_off(p));
}

static int exp_log_lines;
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    if (exp_log_lines++ < 60) {
        vfprintf(stderr, fmt, ap);
        fprintf(stderr, "\n");
    }
    va_end(ap);
}
int exp_ini_int(const char *, const char *key, int def)
{
    if (!strcmp(key, "RustSkeletonRootVelocityEvery"))
        return 1;   // the test compares every call
    return def;
}
char string_buffer[1024];
int calling_a_command_function, doing_help_for_comand, checking_status_for_command;
unsigned int arg_type;
void process_command(int) {}
void print_to_console(const char *, int) {}
console_command::console_command(const char *, const char *, void (*)()) {}
void DebugError(const char *file, int line, const char *msg)
{
    fprintf(stderr, "DebugError %s:%d %s\n", file, line, msg);
    exit(3);
}
bool progress_update(int flags)
{
    logf_("progress %d;", flags);
    return false;
}
void mem_report_indent() { logf_("indent;"); }
void mem_report_unindent() { logf_("unindent;"); }
void mem_report_line(const char *label, const char *fmt, ...)
{
    char buf[200];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    logf_("line [%s] [%s];", label, buf);
}
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
void anim_track::init_tangents(bool loop) { logf_("tangents %x %d %d %d;", arena_off(this), loop, num_rot_keys, num_pos_keys); }

// Mempools: the current one (is_mempool_active / set_current_mempool) and two pool objects.
static Mempool *cur_pool;
static Mempool pools[2];
void set_current_mempool(Mempool *p)
{
    cur_pool = p;
    logf_("pool %d;", p == &pools[0] ? 0 : p == &pools[1] ? 1 : p ? 9 : -1);
}
bool is_mempool_active() { return cur_pool != NULL; }

// The string pool (stringpool.cpp's algorithm). Its buffer is below 4 GB too: the names it hands out go into PTR32
// fields (skeleton names, trigger names, extra bone names); the exe's own statics lie above 4 GB.
StringPool::StringPool() { pool = NULL; allocated = false; max_length = length = count = 0; }
StringPool::~StringPool() {}
void StringPool::Allocate(int max)
{
    pool = pool_store;
    allocated = true;
    max_length = max < POOL_STORE_SIZE ? max : POOL_STORE_SIZE;
    length = 0;
    count = 0;
    logf_("pool allocate %d;", max);
}
void StringPool::Release()
{
    logf_("pool release;");
    pool = NULL;
    length = count = 0;
}
char *StringPool::Add(const char *s)
{
    int n = (int)strlen(s) + 1;
    if (length + n > max_length)
        DebugError("stringpool", 0, "Length of string pool exceeded.");
    char *p = pool + length;
    memcpy(p, s, n);
    length += n;
    count++;
    return p;
}
const char *StringPool::AddUnique(const char *s)
{
    if (s == NULL)
        return NULL;
    char *p = pool;
    int i;
    for (i = 0; i < count; i++) {
        if (_stricmp(p, s) == 0)
            break;
        p += strlen(p) + 1;
    }
    if (i != count)
        return p;
    return Add(s);
}

// Bitmaps.
static char bm_names[64][32];
int bm_load(const char *name, int path_id, int arg)
{
    logf_("bm_load %s %d %d;", name, path_id, arg);
    // A failed load (-1) for 'x' names and for "" (a truncated file's names past its end): a texture index past the
    // array writes over num_textures (textures[6]) first, and -1 there ends vim_read's loop as in a real failure.
    if (name[0] == 'x' || name[0] == 0)
        return -1;
    unsigned h = 5381;
    for (const char *c = name; *c; c++)
        h = h * 33 + (unsigned char)*c;
    int bm = (int)(h % 40) + 1;
    snprintf(bm_names[bm], sizeof bm_names[bm], "%s", name);
    return bm;
}
const char *bm_get_filename(int bm) { return bm > 0 && bm < 64 && bm_names[bm][0] ? bm_names[bm] : NULL; }
int bm_replace_file(int bm, const char *name, int path_id)
{
    logf_("bm_replace %d %s %d;", bm, name, path_id);
    return 0;
}

// characterinfo: a name's index from its hash (a quarter not found), the flags random per round.
char_info char_infos[256];
int charinfo_find_by_name(const char *name)
{
    unsigned h = 7;
    for (const char *c = name; *c; c++)
        h = h * 31 + (unsigned char)(*c | 0x20);
    return h % 4 == 0 ? -1 : (int)(h % 256);
}

// File names (the vfile unit's bodies).
void file_strip_ext(char *out, const char *name)
{
    const char *dot = strrchr(name, '.');
    if (dot == NULL) {
        strcpy(out, name);
        return;
    }
    memcpy(out, name, dot - name);
    out[dot - name] = '\0';
}
void file_change_ext(char *out, const char *name, const char *ext)
{
    file_strip_ext(out, name);
    if (*ext != '.')
        strcat(out, ".");
    strcat(out, ext);
}

// The in-memory files and the File / FileReader stand-ins. A FileReader attached to a File reads its bytes in
// memory mode (the real memory-mode bodies below).
struct vfile {
    char name[48];
    unsigned char *data;
    int size;
};
static vfile vfiles[64];
static int num_vfiles;
static unsigned char vfs_store[8 << 20];
static int vfs_used;
struct open_file {
    const File *f;
    vfile *v;
    int pos;
};
static open_file opened[16];
static open_file *find_open(const File *f)
{
    for (int i = 0; i < 16; i++)
        if (opened[i].f == f)
            return &opened[i];
    return NULL;
}
File::File() {}
File::~File()
{
    open_file *o = find_open(this);
    if (o)
        o->f = NULL;
}
int File::open(const char *name, int mode, int path_id)
{
    logf_("open %s %d;", name, mode);
    if (mode != 1)
        return -1;
    for (int i = 0; i < num_vfiles; i++)
        if (_stricmp(vfiles[i].name, name) == 0) {
            open_file *o = find_open(NULL);
            if (!o)
                return -6;
            o->f = this;
            o->v = &vfiles[i];
            o->pos = 0;
            return 0;
        }
    return -4;
}
int File::close()
{
    open_file *o = find_open(this);
    if (o)
        o->f = NULL;
    return 0;
}
int File::read(void *buf, int len, int, int)
{
    open_file *o = find_open(this);
    if (!o)
        return 0;
    int n = len < o->v->size - o->pos ? len : o->v->size - o->pos;
    if (n < 0)
        n = 0;
    memcpy(buf, o->v->data + o->pos, n);
    o->pos += n;
    return n;
}
int File::read_int(int, int def)
{
    int v = def;
    if (read(&v, 4, 0, 0) != 4)
        return def;
    return v;
}
int File::seek(int pos, int origin)
{
    open_file *o = find_open(this);
    if (o)
        o->pos = origin == 0 ? pos : origin == 1 ? o->pos + pos : o->v->size + pos;
    return 0;
}
void File::write_int(int v) { logf_("w_int %d;", v); }
void File::write_uint16(ushort v) { logf_("w_u16 %u;", v); }
void File::write_vector(const vector3 *v) { logf_("w_vec %08x %08x %08x;", *(unsigned *)&v->x, *(unsigned *)&v->y, *(unsigned *)&v->z); }
void File::write_float(float v) { logf_("w_f %08x;", *(unsigned *)&v); }
void File::write_string_z(const char *s) { logf_("w_s %s;", s); }
void File::write(const void *buf, int len)
{
    unsigned h = 0;
    for (int i = 0; i < len; i++)
        h = h * 131 + ((const unsigned char *)buf)[i];
    logf_("w %d %08x;", len, h);
}

FileReader::FileReader() { mode = -1; file = NULL; buffer = NULL; pos = 0; size = 0; }
void FileReader::attach_memory(void *buf, int n)
{
    mode = 1;
    buffer = (ubyte *)buf;
    pos = 0;
    size = n;
}
void FileReader::attach_file(File *f)
{
    open_file *o = find_open(f);
    file = f;
    mode = 1;
    buffer = o ? o->v->data : NULL;
    pos = 0;
    size = o ? o->v->size : 0;
}
int FileReader::tell() { return pos; }
int FileReader::seek(int offset, int origin)
{
    if (origin == 0)
        pos = offset;
    else if (origin == 1)
        pos += offset;
    else
        pos = size + offset;
    return 0;
}
int FileReader::eof() { return pos >= size; }
int FileReader::error() { return 0; }
int FileReader::read(void *buf, int len)
{
    if (pos + len >= size)
        return 0;
    memcpy(buf, buffer + pos, len);
    pos += len;
    return len;
}
#define RD(T, n)                                                                                                       \
    if (pos + n >= size)                                                                                               \
        return 0;                                                                                                      \
    T v;                                                                                                               \
    memcpy(&v, buffer + pos, n);                                                                                       \
    pos += n;                                                                                                          \
    return v
int FileReader::read_int() { RD(int, 4); }
float FileReader::read_float() { RD(float, 4); }
short FileReader::read_int16() { RD(short, 2); }
ushort FileReader::read_uint16() { RD(ushort, 2); }
char FileReader::read_int8() { RD(char, 1); }
ubyte FileReader::read_uint8() { RD(ubyte, 1); }
void FileReader::read_vector(vector3 *out)
{
    if (pos + 12 >= size)
        return;
    memcpy(out, buffer + pos, 12);
    pos += 12;
}
void FileReader::read_quaternion(quaternion *out)
{
    if (pos + 16 >= size)
        return;
    memcpy(out, buffer + pos, 16);
    pos += 16;
}
void FileReader::read_string(char *buf, int max)
{
    int i = 0;
    while (1) {
        if (pos >= size)
            break;
        int c = buffer[pos++];
        if (c == 0)
            break;
        if (i < max)
            buf[i++] = c;
    }
    buf[i] = '\0';
}

// ---- Random numbers -----------------------------------------------------------------------------------------------------

static uint64_t rng_state = 1;
static uint32_t rnd()
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)(rng_state >> 11);
}
static int ri(int lo, int hi) { return lo + (int)(rnd() % (uint32_t)(hi - lo + 1)); }
static float uni(float lo, float hi) { return lo + (hi - lo) * ((float)(rnd() & 0xffffff) / 16777216.0f); }
static bool chance(int pct) { return (int)(rnd() % 100) < pct; }
static float rfloat(float spread)
{
    int k = ri(0, 99);
    if (k < 3)
        return 0.0f;
    if (k < 6)
        return uni(-0.00015f, 0.00015f);   // around the root epsilon
    if (k < 7) {
        unsigned u = 0x7fc00000u;
        float f;
        memcpy(&f, &u, 4);
        return f;
    }
    return uni(-spread, spread);
}

// ---- File builders --------------------------------------------------------------------------------------------------------

struct wbuf {
    unsigned char *p;
    int n;
};
static wbuf wb_begin() { return { vfs_store + vfs_used, 0 }; }
static void put(wbuf &b, const void *v, int n)
{
    if (vfs_used + b.n + n > (int)sizeof vfs_store) {
        fprintf(stderr, "vfs full\n");
        exit(2);
    }
    memcpy(b.p + b.n, v, n);
    b.n += n;
}
static void put_i32(wbuf &b, int v) { put(b, &v, 4); }
static void put_i16(wbuf &b, short v) { put(b, &v, 2); }
static void put_u16(wbuf &b, ushort v) { put(b, &v, 2); }
static void put_u8(wbuf &b, unsigned char v) { put(b, &v, 1); }
static void put_f(wbuf &b, float v) { put(b, &v, 4); }
static void put_str(wbuf &b, const char *s) { put(b, s, (int)strlen(s) + 1); }
// Closes a file: padding (memory reads need pos + len < size), sometimes truncated.
static vfile *wb_end(wbuf &b, const char *name, int trunc_pct)
{
    for (int i = 0; i < 8; i++)
        put_u8(b, 0);
    int size = b.n;
    if (chance(trunc_pct))
        size = ri(1, b.n);
    vfs_used += b.n;
    vfs_used = (vfs_used + 15) & ~15;
    if (num_vfiles >= 64) {
        fprintf(stderr, "too many files\n");
        exit(2);
    }
    vfile *v = &vfiles[num_vfiles++];
    snprintf(v->name, sizeof v->name, "%s", name);
    v->data = b.p;
    v->size = size;
    return v;
}

static const char *const trig_names[] = { "left-foot", "right-foot", "hit", "fire", "sound", "Hit" };

// An .mvf: any version 0 to 9 (0 without the signature).
static vfile *make_mvf(const char *name, int trunc_pct)
{
    wbuf b = wb_begin();
    int version = ri(0, 9);
    int start = ri(0, 3000);
    if (version > 0 || chance(20)) {
        put_i32(b, 0x46564d56);
        put_i32(b, version);
    }
    put_i32(b, start);
    put_i32(b, start + (chance(5) ? ri(-50, 0) : ri(1, 20000)));
    for (int i = 0; i < 4; i++)
        put_f(b, rfloat(1.0f));
    for (int i = 0; i < 3; i++)
        put_f(b, rfloat(50.0f));
    int nb = chance(3) ? -1 : ri(0, 5);
    put_i32(b, nb);
    int nrot[8], npos[8], trot = 0, tpos = 0;
    for (int i = 0; i < (nb > 0 ? nb : 0); i++) {
        nrot[i] = ri(0, 4);
        npos[i] = ri(0, 3);
        trot += nrot[i];
        tpos += npos[i];
    }
    if (version >= 5) {
        put_i32(b, trot + (chance(20) ? ri(1, 3) : 0));
        put_i32(b, tpos + (chance(20) ? ri(1, 3) : 0));
    }
    for (int i = 0; i < nb; i++) {
        put_u8(b, (unsigned char)ri(0, 10));
        put_i32(b, nrot[i]);
        for (int k = 0; k < nrot[i]; k++) {
            put_i32(b, ri(start, start + 20000));
            if (version >= 2) {
                for (int c = 0; c < 4; c++)
                    put_i16(b, (short)ri(-16383, 16383));
                for (int c = 0; c < 8; c++)
                    put_i16(b, (short)ri(-500, 500));
                if (version >= 5) {
                    put_u8(b, (unsigned char)ri(0, 255));
                    put_u8(b, (unsigned char)ri(0, 255));
                } else {
                    put_f(b, rfloat(60.0f));
                    put_f(b, rfloat(60.0f));
                }
            } else {
                for (int c = 0; c < 4; c++)
                    put_f(b, chance(5) ? 0.0f : rfloat(1.0f));
                for (int c = 0; c < 3; c++)
                    put_f(b, rfloat(1.2f));
                put_f(b, rfloat(60.0f));
                put_f(b, rfloat(60.0f));
            }
        }
        put_i32(b, npos[i]);
        for (int k = 0; k < npos[i]; k++) {
            put_i32(b, ri(start, start + 20000));
            for (int c = 0; c < 9; c++)
                put_f(b, rfloat(30.0f));
        }
    }
    int tracks_end = b.n, trig_end = -1;
    if (!chance(15)) {
        put_i32(b, ri(0, 20));
        put_i32(b, ri(0, 20));
        for (int t = 0; t < 5; t++) {
            char nm[255];
            memset(nm, 0, sizeof nm);
            if (chance(3))
                memset(nm, 'q', sizeof nm);   // no NUL in the 255 bytes
            else if (chance(60))
                strcpy(nm, trig_names[ri(0, 5)]);
            put(b, nm, 255);
            put_i32(b, ri(start, start + 20000));
        }
        trig_end = b.n;
        if (version >= 4) {
            int nm = chance(50) ? 0 : ri(1, 3), nf = ri(0, 4);
            put_i32(b, nm);
            put_i32(b, nf);
            if (nm && nf)
                for (int m = 0; m < nm; m++) {
                    if (version < 8) {
                        put_i32(b, ri(0, 30));
                        for (int k = 0; k < nf; k++)
                            for (int c = 0; c < 3; c++)
                                put_f(b, rfloat(2.0f));
                    } else {
                        put_i16(b, (short)ri(0, 30));
                        int nk = ri(0, 4);
                        put_i16(b, (short)nk);
                        for (int k = 0; k < nk; k++) {
                            put_i16(b, (short)ri(0, 40));
                            for (int c = 0; c < 3; c++)
                                put_f(b, rfloat(2.0f));
                        }
                    }
                }
        }
    }
    // Truncated only at the end of the bone tracks (the eof branch) or inside the morph data: a cut elsewhere makes the
    // reads after a failed one misaligned, the counts garbage and the allocations huge (in the original as here; the
    // game's files are whole).
    bool cut = chance(trunc_pct);
    vfile *v = wb_end(b, name, 0);
    if (cut)
        v->size = trig_end < 0 || trig_end + 9 >= v->size || chance(50) ? tracks_end : ri(trig_end + 9, v->size);
    return v;
}

static int align16(int n) { return n + ((n % 16 == 0) ? 0 : 16 - n % 16); }
static const char *const tag_names[] = { "head", "hand_l", "hand_r", "Head", "weapon", "foot" };
// A .vim (version 6, sometimes 5): bones and tags with names inside the data block.
static vfile *make_vim(const char *name, int trunc_pct)
{
    wbuf b = wb_begin();
    int version = chance(4) ? 5 : 6;
    int flags = ri(0, 3) == 0 ? 1 : 0;
    if (chance(15))
        flags |= 8;
    int nv = ri(0, 40), nsm = ri(0, 3);
    int sizes[4][7];
    int off = align16(nsm * 0x30);
    for (int i = 0; i < nsm; i++) {
        for (int k = 0; k < 7; k++)
            sizes[i][k] = ri(0, 48);
        if (chance(30))
            sizes[i][5] = 0;
        int s2 = sizes[i][2], s3 = sizes[i][3], s4 = sizes[i][4], s5 = sizes[i][5], s6 = sizes[i][6];
        off = align16(off + s2);
        off = align16(off + s2);
        off = align16(off + s4);
        off = align16(off + s3);
        off = align16(off + s6);
        if (s5 > 0)
            off = align16(off + s5);
        if (flags & 1)
            off = align16(off + nv * 2);
    }
    int nb = chance(3) ? -1 : ri(0, 4), ne = ri(0, 3), nt = ri(0, 3);
    int bones_off = off;
    if (nb > 0)
        off += nb * 0xa0;
    int ext_off = off;
    if (ne > 0)
        off += ne * 0x38;
    int tags_off = off;
    off += nt * 0x60;
    int data_size = off + ri(0, 64);
    put_i32(b, version);
    put_i32(b, flags);
    put_i32(b, nv);
    put_u16(b, (ushort)nsm);
    for (int i = 0; i < 4; i++)
        put_f(b, rfloat(10.0f));
    put_i32(b, data_size);
    if (version >= 6) {
        unsigned char *data = b.p + b.n;
        for (int i = 0; i < data_size; i++)
            put_u8(b, (unsigned char)rnd());
        for (int i = 0; i < nb; i++) {
            char *nm = (char *)data + bones_off + i * 0xa0;
            snprintf(nm, 0x50, "%s", tag_names[ri(0, 5)]);
        }
        for (int i = 0; i < nt; i++) {
            unsigned char *t = data + tags_off + i * 0x60;
            snprintf((char *)t, 0x44, "%s", tag_names[ri(0, 5)]);
            for (int c = 0; c < 4; c++) {
                float f = uni(-1, 1);
                memcpy(t + 0x44 + 4 * c, &f, 4);
            }
            for (int c = 0; c < 3; c++) {
                float f = rfloat(5.0f);
                memcpy(t + 0x54 + 4 * c, &f, 4);
            }
        }
        (void)ext_off;
        put_i32(b, ri(-5, 5));
        for (int i = 0; i < nsm; i++) {
            static const int order[7] = { 0, 1, 2, 3, 6, 5, 4 };
            for (int k = 0; k < 7; k++)
                put_u16(b, (ushort)sizes[i][order[k]]);
        }
        put_i32(b, nb);
        put_i32(b, ri(-1, 3));
        put_i32(b, ne);
        for (int i = 0; i < ne; i++)
            put_str(b, tag_names[ri(0, 5)]);
        put_i32(b, nt);
        int ntex = chance(3) ? ri(7, 8) : ri(0, 6);
        if (ntex > 6)
            trunc_pct = 0;
        put_i32(b, ntex);
        for (int i = 0; i < ntex; i++) {
            char tn[32];
            // index 6 is num_textures itself: a failed load (-1) there ends the loop (past the array, as the C++).
            snprintf(tn, sizeof tn, "%stex%d.tga", (i == 6 || chance(10)) ? "x" : "", ri(0, 9));
            put_str(b, tn);
        }
    }
    // Truncated only inside the header: a .vim cut inside its data block fails the block read without moving the
    // reader, so the counts after it come from the block's bytes and the layout writes far past the block (in the
    // original as here); the game's files are whole.
    bool cut = chance(trunc_pct);
    vfile *v = wb_end(b, name, 0);
    if (cut)
        v->size = ri(1, 22);   // before the center ends: a later cut fails the center and reads data_size misaligned
    return v;
}

// ---- The world: what a trace-only function can change ----------------------------------------------------------------------

struct world {
    unsigned char *arena;
    size_t arena_n, cap;
    unsigned char *glob;
    size_t glob_n;
};
struct gref {
    void *p;
    size_t n;
};
#define G(v) { (void *)&(v), sizeof(v) }
static gref globals[] = {
    G(ca_characters), G(ca_preload_slots), G(ca_preload_tbl), G(ca_preload_loaded), G(ca_preload_count),
    G(ca_preload_size), G(ca_num_characters), G(ca_num_characters_limit), G(ca_mem_used), G(ca_mem_peak),
    G(ca_mem_limit), G(ca_current_character), G(skeleton_count), G(skeleton_count_limit), G(skeleton_mem_used),
    G(skeleton_mem_peak), G(skeleton_mem_limit), G(vim_saved_bitmaps), G(vim_saved_bitmap_count), G(ca_string_pool),
    { NULL, POOL_STORE_SIZE }, G(cur_pool), G(pools), G(effect_len), G(effect_log), G(bm_names), G(opened),
};
static size_t globals_size()
{
    for (auto &g : globals)
        if (!g.p)
            g.p = pool_store;
    size_t n = 0;
    for (auto &g : globals)
        n += g.n;
    return n;
}
static void world_init(world *w)
{
    w->cap = 96 << 20;
    w->arena = (unsigned char *)malloc(w->cap);
    w->glob_n = globals_size();
    w->glob = (unsigned char *)malloc(w->glob_n);
}
static void world_save(world *w)
{
    w->arena_n = low_cur - low_base;
    memcpy(w->arena, low_base, w->arena_n);
    size_t o = 0;
    for (auto &g : globals) {
        memcpy(w->glob + o, g.p, g.n);
        o += g.n;
    }
}
static void world_restore(const world *w)
{
    memcpy(low_base, w->arena, w->arena_n);
    low_cur = low_base + w->arena_n;
    size_t o = 0;
    for (auto &g : globals) {
        memcpy(g.p, w->glob + o, g.n);
        o += g.n;
    }
}
// The first difference of two worlds, or NULL.
static const char *world_diff(const world *a, const world *b, char *why, size_t cap)
{
    if (a->arena_n != b->arena_n) {
        snprintf(why, cap, "arena used %zu / %zu", a->arena_n, b->arena_n);
        return why;
    }
    for (size_t i = 0; i < a->arena_n; i++)
        if (a->arena[i] != b->arena[i]) {
            snprintf(why, cap, "arena +0x%zx: %02x / %02x", i, a->arena[i], b->arena[i]);
            return why;
        }
    size_t o = 0;
    int gi = 0;
    for (auto &g : globals) {
        if (memcmp(a->glob + o, b->glob + o, g.n)) {
            for (size_t i = 0; i < g.n; i++)
                if (a->glob[o + i] != b->glob[o + i]) {
                    snprintf(why, cap, "global #%d +0x%zx: %02x / %02x", gi, i, a->glob[o + i], b->glob[o + i]);
                    return why;
                }
        }
        o += g.n;
        gi++;
    }
    return NULL;
}

// ---- The rows ----------------------------------------------------------------------------------------------------------------

enum { N_FN = RS_SKELETON_FN_COUNT };
static unsigned long long direct_cases[N_FN], direct_diffs[N_FN];
static world w0, w1, w2;
static bool trace;   // SKELETON_DT_TRACE=1: each step to stderr (crash hunting)
static int shown;
// One direct comparison: RS and CPP are statements that set the results r1 / r2 (long long).
#define DIRECT(F, RS, CPP)                                                                                             \
    do {                                                                                                               \
        long long r1 = 0, r2 = 0;                                                                                      \
        if (trace)                                                                                                     \
            fprintf(stderr, "direct %s\n", rust_skeleton_function_name(F));                                            \
        world_save(&w0);                                                                                               \
        RS;                                                                                                            \
        world_save(&w1);                                                                                               \
        world_restore(&w0);                                                                                            \
        CPP;                                                                                                           \
        world_save(&w2);                                                                                               \
        direct_cases[F]++;                                                                                             \
        char why[160];                                                                                                 \
        const char *d = world_diff(&w1, &w2, why, sizeof why);                                                         \
        if (!d && r1 != r2) {                                                                                          \
            snprintf(why, sizeof why, "result %llx / %llx", (unsigned long long)r1, (unsigned long long)r2);         \
            d = why;                                                                                                   \
        }                                                                                                              \
        if (d) {                                                                                                       \
            direct_diffs[F]++;                                                                                         \
            if (shown++ < 20)                                                                                          \
                fprintf(stderr, "differs: %s: %s\n", rust_skeleton_function_name(F), d);                               \
        }                                                                                                              \
    } while (0)
#define PV(p) ((long long)(intptr_t)(p))

enum {
    F_UI_STUB, F_VIM_ALLOC, F_VIM_FREE, F_VIM_WRITE_HEADER, F_VIM_READ_HEADER, F_VIM_READ, F_VIM_LOAD_FILE,
    F_VIM_COPY_BITMAPS, F_VIM_SAVE_BITMAPS, F_VIM_RESTORE_BITMAPS, F_VIM_FIND_TAG, F_VIM_GET_TAG_TRANSFORM,
    F_VIM_BITMAPS_LOADED, F_GET_ROOT_VELOCITY, F_GET_ROOT_ROTATION, F_READ, F_INIT_GLOBALS, F_CLOSE_GLOBALS,
    F_READ_TAG_RECORD, F_READ_TAG_RECORDS, F_VW_ADD, F_VW_CLEAR_B, F_FREE_SKELETONS, F_FREE_SKELETON, F_LOCK, F_UNLOCK,
    F_ADD_TRIGGER, F_ENSURE_TRIGGER, F_SET_TRIGGER_TIME, F_LOAD_SHADOW, F_FIND_STATE, F_FIND_ACTION, F_FIND_MESH_TAG,
    F_REPORT_MEMORY, F_RELOAD_MESH, F_REPLACE_TEXTURE, F_GET_LOD_INDEX, F_CA_INIT, F_CHARACTER_CLEAR, F_CA_CLOSE,
    F_CHARACTER_UNLOAD, F_FIND_CHARACTER, F_CHARACTER_LOAD, F_CREATE_BASE, F_ALLOC_SLOT, F_CHARACTER_RELEASE,
    F_RELEASE_ALL, F_PRELOAD_FIND
};

// ---- One round ---------------------------------------------------------------------------------------------------------------

static const char *const mesh_names[] = { "m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7" };   // m7: no file
static char anim_files[12][16];
static const char *names_store[8][3];

static vim *loaded_mesh()
{
    for (int tries = 0; tries < 20; tries++) {
        ca_character *c = &ca_characters[ri(0, 11)];
        if ((c->flags & CA_LOADED) && c->mesh && c->mesh->vim)
            return c->mesh->vim;
    }
    return NULL;
}
static ca_character *loaded_character(bool need_vim)
{
    for (int tries = 0; tries < 30; tries++) {
        ca_character *c = &ca_characters[ri(0, 11)];
        if ((c->flags & CA_LOADED) && (!need_vim || (c->mesh && c->mesh->vim)))
            return c;
    }
    return NULL;
}
static bool has_vim(const ca_mesh *m)
{
    char fn[64];
    snprintf(fn, sizeof fn, "%s.vim", m->filename);
    for (int i = 0; i < num_vfiles; i++)
        if (!_stricmp(vfiles[i].name, fn) && vfiles[i].size > 8 && *(int *)vfiles[i].data == VIM_VERSION)
            return true;
    return false;
}
// free_skeleton leaves a NULL slot inside 0..num_anims (unless it frees the last), and the finders and trigger
// functions read through every slot: in the original too. The test skips them on such a character.
static bool skels_ok(const ca_character *c)
{
    for (int i = 0; i < c->num_anims; i++)
        if (!c->skeletons[i])
            return false;
    return true;
}
static FileReader *memory_reader_over(vfile *v)
{
    FileReader *r = (FileReader *)low_alloc(sizeof(FileReader));
    r->mode = 1;
    r->buffer = v->data;
    r->pos = 0;
    r->size = v->size;
    return r;
}

static void round_once()
{
    // A fresh world.
    low_cur = low_base;
    memset(low_base, 0, 4 << 20);
    num_vfiles = 0;
    vfs_used = 0;
    memset(opened, 0, sizeof opened);
    effect_len = 0;
    cur_pool = NULL;
    memset(bm_names, 0, sizeof bm_names);
    for (int i = 0; i < 256; i++)
        char_infos[i].flags = chance(30) ? 1 : 0;
    skeleton_count_limit = skeleton_mem_limit = -1;
    skeleton_mem_used = skeleton_mem_peak = skeleton_count = 0;

    // The files: meshes m0..m6 (and some shadows), skeletons a0..a11 (some only in the preload index).
    for (int i = 0; i < 7; i++) {
        char fn[32];
        snprintf(fn, sizeof fn, "%s.vim", mesh_names[i]);
        make_vim(fn, 3);
        if (chance(50)) {
            snprintf(fn, sizeof fn, "%s_shadow.vim", mesh_names[i]);
            make_vim(fn, 3);
        }
    }
    // The preload index: a header, 0x48-byte entries, then the skeletons' bytes.
    int npre = ri(0, 8);
    unsigned char *pd = ca_preload_data;
    memset(pd, 0, 0x10 + 12 * 0x48);
    int at = 0x10 + 12 * 0x48;
    for (int i = 0; i < 12; i++) {
        snprintf(anim_files[i], sizeof anim_files[i], "a%d.mvf", i);
        vfile *v = make_mvf(anim_files[i], 8);
        if (i < npre && at + v->size < 0x100000) {
            memcpy(pd + at, v->data, v->size);
            ca_preload_entry *e = &((ca_preload_header *)pd)->entries[i];
            snprintf(e->name, sizeof e->name, "%s", anim_files[i]);
            ca_preload_offsets[i] = at;
            ca_preload_sizes[i] = chance(5) ? 0x100000 : v->size;
            at += v->size;
            if (chance(30))
                num_vfiles--;   // only in the preload index
        }
    }
    ca_preload_count = chance(3) ? ri(71, 75) : npre;
    if (ca_preload_count > 12) {
        for (int i = npre; i < 12; i++)
            snprintf(((ca_preload_header *)pd)->entries[i].name, 0x40, "zz%d", i);
    }
    ca_preload_loaded = chance(80);
    ca_preload_size = at;

    // ca_init (direct), then characters.
    int psz = chance(20) ? -1 : 0x4000;
    DIRECT(F_CA_INIT, rs_skeleton_ca_init(psz), cpp_ca_init(psz));
    DIRECT(F_INIT_GLOBALS, rs_skeleton_ca_init_globals(), cpp_ca_init_globals_2ee4598());
    ca_init_globals_2ee4598();   // compared through the glue too
    int nchar = ri(1, 8);
    for (int i = 0; i < nchar; i++) {
        int k = ri(0, 7);
        names_store[i][0] = mesh_names[k];
        names_store[i][1] = chance(70) ? mesh_names[ri(0, 7)] : NULL;
        names_store[i][2] = mesh_names[ri(0, 7)];
        int nn = chance(10) ? 3 : chance(50) ? 2 : 1;
        bool keep = chance(30);
        Mempool *mp = chance(50) ? &pools[ri(0, 1)] : NULL, *cp = chance(50) ? &pools[ri(0, 1)] : NULL;
        ca_character *old = cpp_ca_find_character(names_store[i][0]);
        bool reload_ok = !old || (old->mesh && old->mesh->vim && old->mesh == old->lods[0]);
        if (chance(50) && reload_ok)
            DIRECT(F_CHARACTER_LOAD, r1 = PV(rs_skeleton_character_load(names_store[i], nn, keep, 0, mp, cp)),
                   r2 = PV(cpp_character_load(names_store[i], nn, keep, 0, mp, cp)));
        else
            DIRECT(F_CREATE_BASE, r1 = PV(rs_skeleton_character_create_base(names_store[i], nn, mp, cp)),
                   r2 = PV(cpp_character_create_base(names_store[i], nn, mp, cp)));
        set_current_mempool(NULL);
    }
    // Skeletons through the C++ add_skeleton (the preload index or the files); self-links for ~skeleton's list_remove.
    for (int i = 0; i < 12; i++) {
        ca_character *c = loaded_character(false);
        if (!c || c->num_anims >= CA_MAX_SKELETONS - 1)
            continue;
        const char *f = anim_files[ri(0, 11)];
        bool exists = false;
        int o, s;
        for (int v = 0; v < num_vfiles; v++)
            exists |= _stricmp(vfiles[v].name, f) == 0;
        if (!exists && !(ca_preload_loaded && cpp_ca_preload_find(f, &o, &s) && s < CA_PRELOAD_DATA_SIZE))
            continue;   // add_skeleton's open failure is fatal
        int n = c->add_skeleton(f, trig_names[ri(0, 5)], chance(50), 0, chance(50), chance(30));
        skeleton *sk = c->skeletons[n];
        sk->next = sk->prev = sk;
    }

    // Random calls.
    int ncalls = ri(60, 200);
    for (int call = 0; call < ncalls; call++) {
        ca_character *c = loaded_character(false);
        int which = ri(0, 44);
        if (c && !skels_ok(c) && (which == 13 || which == 14 || (which >= 26 && which <= 31) || which == 33))
            continue;
        if (trace) {
            fprintf(stderr, "call %d\n", which);
            for (int i = 0; i < 12; i++) {
                ca_character *q = &ca_characters[i];
                if ((q->flags & CA_LOADED) && q->mesh && q->mesh->vim)
                    fprintf(stderr, "  char %d %s vim %x ntex %d next %d ext %x saved %d\n", i, q->name,
                            arena_off(q->mesh->vim), q->mesh->vim->num_textures, q->mesh->vim->skin.num_ext,
                            (unsigned)(uintptr_t)q->mesh->vim->skin.ext, vim_saved_bitmap_count);
            }
        }
        switch (which) {
        case 0:
            ui_stub_ret_543030();
            break;
        case 1: {
            DIRECT(F_VIM_ALLOC, r1 = PV(rs_skeleton_vim_alloc()), r2 = PV(cpp_vim_alloc()));
            break;
        }
        case 2: {
            vim *m = (vim *)low_alloc(sizeof(vim));
            m->data = (ubyte *)low_alloc(16);
            m->flags = chance(30) ? VIM_IN_MEMPOOL : 0;
            if (chance(10))
                m->data = NULL;
            if (chance(10))
                m = NULL;
            DIRECT(F_VIM_FREE, rs_skeleton_vim_free(m), cpp_vim_free(m));
            break;
        }
        case 3: {
            vim *m = loaded_mesh();
            if (!m)
                break;
            File *f = (File *)low_alloc(sizeof(File));
            DIRECT(F_VIM_WRITE_HEADER, r1 = rs_skeleton_vim_write_header(m, f), r2 = cpp_vim_write_header(m, f));
            break;
        }
        case 4: {
            vfile *v = &vfiles[ri(0, num_vfiles - 1)];
            FileReader *r = memory_reader_over(v);
            vim_header *h = (vim_header *)low_alloc(sizeof(vim_header));
            vim_read_header(r, h);
            break;
        }
        case 5: {
            // reload: an existing mesh read again from its file, after the header.
            ca_character *cc = loaded_character(true);
            if (!cc)
                break;
            char fn[64];
            snprintf(fn, sizeof fn, "%s.vim", cc->mesh->filename);
            vfile *v = NULL;
            for (int i = 0; i < num_vfiles; i++)
                if (!_stricmp(vfiles[i].name, fn))
                    v = &vfiles[i];
            if (!v)
                break;
            FileReader *r = memory_reader_over(v);
            vim_header *h = (vim_header *)low_alloc(sizeof(vim_header));
            cpp_vim_read_header(r, h);
            if (h->version < VIM_VERSION)
                break;
            int arg = ri(-1, 2);
            if (trace) {
                vim *m = cc->mesh->vim;
                fprintf(stderr, "  reload %s size %d: mesh nsm %d next %d ntex %d data_size %d; hdr nsm %d data_size %d\n", fn,
                        v->size, m->num_submeshes, m->skin.num_ext, m->num_textures, m->data_size, h->num_submeshes,
                        h->data_size);
            }
            DIRECT(F_VIM_READ, r1 = rs_skeleton_vim_read(r, cc->mesh->vim, 1, arg, h),
                   r2 = cpp_vim_read(r, cc->mesh->vim, 1, arg, h));
            break;
        }
        case 6: {
            vfile *v = &vfiles[ri(0, num_vfiles - 1)];
            if (!strstr(v->name, ".vim"))
                v = make_vim("fresh.vim", 10);
            if (trace)
                fprintf(stderr, "  vim_load_file %s size %d\n", v->name, v->size);
            FileReader *r = memory_reader_over(v);
            int arg = ri(-1, 2);
            DIRECT(F_VIM_LOAD_FILE, r1 = PV(rs_skeleton_vim_load_file(r, arg)), r2 = PV(cpp_vim_load_file(r, arg)));
            break;
        }
        case 7: {
            vim *a = loaded_mesh(), *b2 = loaded_mesh();
            if (a && b2)
                vim_copy_bitmaps(a, b2);
            break;
        }
        case 8: {
            vim *a = loaded_mesh();
            if (a)
                vim_save_bitmaps(a);
            break;
        }
        case 9: {
            vim *a = loaded_mesh();
            if (a)
                vim_restore_bitmaps(a);
            break;
        }
        case 10: {
            vim *a = chance(5) ? NULL : loaded_mesh();
            vim_find_tag(a, tag_names[ri(0, 5)]);
            break;
        }
        case 11: {
            vim *a = chance(5) ? NULL : loaded_mesh();
            vector3 *p = (vector3 *)low_alloc(sizeof(vector3));
            matrix *m = (matrix *)low_alloc(sizeof(matrix));
            vim_get_tag_transform(a, ri(-1, 3), p, m);
            break;
        }
        case 12:
            vim_bitmaps_loaded(chance(5) ? NULL : loaded_mesh());
            break;
        case 13:
        case 14: {
            if (!c || c->num_anims == 0)
                break;
            skeleton *s = c->skeletons[ri(0, c->num_anims - 1)];
            if (!s)
                break;
            if (which == 13)
                s->get_root_velocity();
            else if (s->end - s->start >= 16 || s->end - s->start <= -16)
                // quaternion_slerp's wrap loop (while t < 0: t += 1) never ends for an infinite or huge parameter
                // (end == start); get_root_rotation has no caller in the game.
                s->get_root_rotation(uni(-2.0f, 2.0f));
            break;
        }
        case 15: {
            // skeleton::read on a fresh skeleton (the C++ constructor), from a random .mvf.
            skeleton *s = new skeleton(anim_files[0], trig_names[ri(0, 5)], chance(50), 0, chance(50));
            s->next = s->prev = s;
            vfile *v = make_mvf("fresh.mvf", 15);
            num_vfiles--;
            FileReader *r = memory_reader_over(v);
            const char *nm = chance(80) ? "fresh.mvf" : NULL;
            DIRECT(F_READ, r1 = rs_skeleton_read(s, r, nm, PATH_ANY), r2 = CPP_SK_READ(s, r, nm));
            break;
        }
        case 16:
            ca_init_globals_2ee4598();
            break;
        case 17:
            ca_close_globals_544a40();
            break;
        case 18:
        case 19: {
            vfile *v = &vfiles[ri(0, num_vfiles - 1)];
            FileReader *r = memory_reader_over(v);
            r->pos = ri(0, v->size);
            int n = ri(0, 5);
            anim_pos_key *keys = (anim_pos_key *)low_alloc((n + 1) * sizeof(anim_pos_key));
            if (which == 18)
                skeleton_read_tag_record(r, keys);
            else
                skeleton_read_tag_records(r, keys, n);
            break;
        }
        case 20:
        case 21: {
            ca_vertex_weights *w = (ca_vertex_weights *)low_alloc(sizeof(ca_vertex_weights));
            for (int i = 0; i < 4; i++) {
                w->bones[i] = chance(50) ? 0 : (ubyte)ri(1, 30);
                w->weights[i] = (ubyte)ri(0, 255);
            }
            if (which == 20)
                w->add((ubyte)ri(0, 30), (ubyte)ri(0, 255));
            else
                w->clear_b(ri(0, 9), ri(0, 9));
            break;
        }
        case 22:
            if (c && !(c->flags & CA_SKELETONS_LOCKED))   // unlock would bring the freed pointers back (num_anims = saved)
                DIRECT(F_FREE_SKELETONS, rs_skeleton_free_skeletons(c), RG_CPP_REF(ca_character_sk_cpp, c)->cpp_free_skeletons());
            break;
        case 23:
            if (c && c->num_anims > 0 && !(c->flags & CA_SKELETONS_LOCKED)) {
                int i = ri(0, c->num_anims - 1);
                DIRECT(F_FREE_SKELETON, rs_skeleton_free_skeleton(c, i),
                       RG_CPP_REF(ca_character_sk_cpp, c)->cpp_free_skeleton(i));
            }
            break;
        case 24:
            if (c)
                c->lock_skeleton_count();
            break;
        case 25:
            if (c)
                DIRECT(F_UNLOCK, rs_skeleton_unlock_skeleton_count(c),
                       RG_CPP_REF(ca_character_sk_cpp, c)->cpp_unlock_skeleton_count());
            break;
        case 26:
        case 27:
        case 28: {
            if (!c || c->num_anims == 0)
                break;
            int a = ri(0, c->num_anims - 1);
            if (!c->skeletons[a])
                break;
            const char *nm = trig_names[ri(0, 5)];
            float fr = chance(10) ? (float)ri(-3, 3) : uni(-10.0f, 200.0f);
            if (which == 26)
                c->add_skeleton_trigger(a, nm, fr);
            else if (which == 27)
                c->ensure_skeleton_trigger(a, nm, fr);
            else
                c->set_skeleton_trigger_time(a, nm, fr);
            break;
        }
        case 29: {
            if (!c)
                break;
            ca_mesh *m = cpp_ca_preload_alloc_slot();
            if (!m)
                break;
            const char *nm = mesh_names[ri(0, 7)];
            DIRECT(F_LOAD_SHADOW, r1 = rs_skeleton_load_shadow(c, nm, m),
                   r2 = RG_CPP_REF(ca_character_sk_cpp, c)->cpp_load_shadow(nm, m));
            m->owner = c;
            break;
        }
        case 30:
            if (c)
                c->find_state_skeleton(trig_names[ri(0, 5)]);
            break;
        case 31:
            if (c)
                c->find_action_skeleton(trig_names[ri(0, 5)]);
            break;
        case 32: {
            ca_character *cc = loaded_character(true);
            if (cc)
                cc->find_mesh_tag(tag_names[ri(0, 5)]);
            break;
        }
        case 33: {
            ca_character *cc = loaded_character(true);
            if (cc)
                DIRECT(F_REPORT_MEMORY, r1 = rs_skeleton_report_memory(cc),
                       r2 = RG_CPP_REF(ca_character_sk_cpp, cc)->cpp_report_memory());
            break;
        }
        case 34: {
            ca_character *cc = loaded_character(true);
            if (!cc)
                break;
            int lod = ri(-1, 2);
            if (chance(30))
                cc->pool = &pools[ri(0, 1)];
            if (!has_vim(cc->lods[0]) || (cc->lods[1] && !has_vim(cc->lods[1])))
                break;   // load_shadow would leave a NULL vim, and vim_restore_bitmaps writes through it
            // No current LOD: lods[-1] is the mesh field, already set to lods[lod], whose vim must be loaded.
            if (lod >= 0 && lod < 2 && cc->lods[lod] && cc->lods[lod]->vim && chance(10))
                cc->mesh = &ca_preload_slots[CA_MAX_MESHES - 1];
            DIRECT(F_RELOAD_MESH, rs_skeleton_reload_mesh(cc, lod),
                   RG_CPP_REF(ca_character_sk_cpp, cc)->cpp_reload_mesh(lod));
            if (cc->mesh == &ca_preload_slots[CA_MAX_MESHES - 1])
                cc->mesh = cc->lods[0];
            set_current_mempool(NULL);
            break;
        }
        case 35: {
            ca_character *cc = loaded_character(true);
            if (!cc)
                break;
            int i = ri(0, 5);
            DIRECT(F_REPLACE_TEXTURE, rs_skeleton_replace_texture(cc, i, "new.tga"),
                   RG_CPP_REF(ca_character_sk_cpp, cc)->cpp_replace_texture(i, "new.tga"));
            break;
        }
        case 36:
            if (c)
                c->get_lod_index();
            break;
        case 37: {
            ca_character *s = (ca_character *)low_alloc(sizeof(ca_character));
            memset(s, 0x5a, sizeof *s);
            character_clear(chance(50) ? s : &ca_characters[ri(150, 199)]);
            break;
        }
        case 38:
            if (c && chance(20))
                DIRECT(F_CHARACTER_UNLOAD, rs_skeleton_character_unload(c), cpp_character_unload(c));
            break;
        case 39:
            ca_find_character(chance(70) ? mesh_names[ri(0, 7)] : "M1");
            break;
        case 40: {
            ca_mesh *m = ca_preload_alloc_slot();
            if (m && chance(70))
                m->owner = &ca_characters[199];
            break;
        }
        case 41:
            if (c && chance(20))
                DIRECT(F_CHARACTER_RELEASE, rs_skeleton_character_release(c), cpp_character_release(c));
            break;
        case 42:
            if (chance(5))
                DIRECT(F_RELEASE_ALL, rs_skeleton_character_release_all(), cpp_character_release_all());
            break;
        case 43: {
            int *o = (int *)low_alloc(8);
            ca_preload_find(chance(80) ? anim_files[ri(0, 11)] : "A1.MVF", o, o + 1);
            break;
        }
        case 44: {
            // character_load of a name that may exist (the RE-LOADING path when its bitmaps are not loaded).
            int k = ri(0, 7);
            ca_character *cc = cpp_ca_find_character(mesh_names[k]);
            if (cc && cc->mesh && cc->mesh->vim && chance(50))
                cc->mesh->vim->textures[0] = 0;
            // character_load's RE-LOADING path reads names[0]'s file (LOD 0) into the current LOD's mesh: after reload_mesh
            // switched LOD that is another file's layout (the original's; see the notes). The test keeps LOD 0 current.
            if (cc && (!cc->mesh || !cc->mesh->vim || cc->mesh != cc->lods[0]))
                break;
            names_store[0][0] = mesh_names[k];
            bool keep = chance(50);
            DIRECT(F_CHARACTER_LOAD, r1 = PV(rs_skeleton_character_load(names_store[0], 1, keep, 0, NULL, NULL)),
                   r2 = PV(cpp_character_load(names_store[0], 1, keep, 0, NULL, NULL)));
            break;
        }
        }
    }
    DIRECT(F_CLOSE_GLOBALS, rs_skeleton_ca_close_globals(), cpp_ca_close_globals_544a40());
    DIRECT(F_UI_STUB, rs_skeleton_ui_stub_ret_543030(), cpp_ui_stub_ret_543030());
    DIRECT(F_CA_CLOSE, rs_skeleton_ca_close(), cpp_ca_close());
}

int main(int argc, char **argv)
{
    int rounds = argc > 1 ? atoi(argv[1]) : 300;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoi(argv[2]) : 1);
    freopen("NUL", "w", stdout);   // the units' printf
    trace = getenv("SKELETON_DT_TRACE") != NULL;
    low_init();
    world_init(&w0);
    world_init(&w1);
    world_init(&w2);
    for (int r = 0; r < rounds; r++)
        round_once();
    unsigned long long total = 0;
    for (int f = 0; f < N_FN; f++) {
        unsigned long long rs, cpp, checks, diffs;
        rust_skeleton_function_counts(f, &rs, &cpp, &checks, &diffs);
        unsigned long long n = checks + direct_cases[f], d = diffs + direct_diffs[f];
        total += d;
        fprintf(stderr, "%-28s %llu cases %llu differences (Rust %llu, C++ %llu)\n", rust_skeleton_function_name(f), n, d,
                rs, cpp);
    }
    unsigned long long ev[RS_SKELETON_EVENTS];
    for (int e = 0; e < RS_SKELETON_EVENTS; e++)
        ev[e] = rs_skeleton_counters[RS_SKELETON_FN_COUNT + e];
    fprintf(stderr, "events: root rotation %llu, trigger short %llu, old quat short %llu, textures range %llu, slot full "
                    "%llu, lod range %llu, preload range %llu, read failed %llu, short vim header %llu\n",
            ev[0], ev[1], ev[2], ev[3], ev[4], ev[5], ev[6], ev[7], ev[8]);
    fprintf(stderr, "total differences: %llu\n", total);
    return total ? 1 : 0;
}
