// The driver of tools/rust-file_objects-difftest.mjs (round 12, step 0, helper_a: the modules file_objects and
// allocators, and the tests of devices 1 to 3; src/rust/notes/file_objects.md, allocators.md, devices.md). Not
// original code.
//
// Linked with the eight units (vsdk/parse.cpp, stringpool.cpp, timestamp.cpp, unnamed_linefile_0x558340.cpp,
// unnamed_string_0x5566e0.cpp, unnamed_vfile_0x5128b0.cpp, memory.cpp, norlsallocpool.cpp), the two glue files (all
// with RUST_FILE_OBJECTS(_CHECK) and RUST_ALLOCATORS(_CHECK)) and the Rust (file_objects.rs and allocators.rs alone).
// Every case runs the Rust export directly and the C++ reference (the units' bodies: cpp_* members, the derived
// reference classes through FO_CPP_CONSTRUCT / FO_CPP_DESTRUCT, allocators_cpp's operators) from the same world, and
// compares the objects, the results, the world (the heap, a test Mempool, the common block, the TextBuffer statics)
// and the allocation notes. The heap is a bump arena of this driver (malloc / free below replace the C runtime's for
// the units and the Rust), so both sides get the same addresses. The glue's own check mode runs too (its report at
// exit). Prints one "row <name> <calls> <differences>" line per function.
//
//   file_objects-difftest.exe <cases> <seed>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <new>
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/linefile.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/norlsallocpool.h"
#include "engine/rust/file_objects_rust.h"
#include "engine/rust/allocators_rust.h"

// ---- The heap: a bump arena (both sides get the same addresses when the world is restored) -----------------------
static unsigned char arena[64 << 20];
static size_t arena_top, arena_base;
extern "C" void *malloc(size_t n)
{
    size_t at = (arena_top + 15) & ~(size_t)15;
    if (at + n > sizeof arena)
        return NULL;
    arena_top = at + n;
    return arena + at;
}
static unsigned long long free_hash;   // free is a no-op here; what was freed is part of the world
extern "C" void free(void *p) { free_hash = (free_hash ^ (unsigned long long)((unsigned char *)p - arena)) * 1099511628211ull + 1; }
extern "C" void *calloc(size_t a, size_t b) { void *p = malloc(a * b); if (p) memset(p, 0, a * b); return p; }
extern "C" void *realloc(void *p, size_t n) { void *q = malloc(n); if (q && p) memcpy(q, p, n); return q; }
extern "C" { void *(*__imp_malloc)(size_t) = malloc; void (*__imp_free)(void *) = free;
             void *(*__imp_calloc)(size_t, size_t) = calloc; void *(*__imp_realloc)(void *, size_t) = realloc; }

// ---- Stand-ins for the rest of the game ----------------------------------------------------------------------------
void exp_log(const char *f, ...)
{
    va_list ap;
    va_start(ap, f);
    vprintf(f, ap);
    va_end(ap);
    printf("\n");
    fflush(stdout);
}
static void *error_jump[5];
static int errors_armed;
static char error_text[400];
void DebugError(const char *file, int line, const char *msg)
{
    _snprintf(error_text, sizeof error_text, "%s:%d %s", file, line, msg);
    error_text[sizeof error_text - 1] = 0;
    if (!errors_armed) {
        printf("DebugError (unexpected) %s\n", error_text);
        exit(3);
    }
    __builtin_longjmp(error_jump, 1);
}
// The packfile in memory (TextFile::Open's blast path).
static char blast[4096];
static int blast_found, blast_size, blast_offset;
int packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset)
{
    if (!blast_found)
        return 0;
    *size = blast_size;
    *offset = blast_offset;
    return 1;
}
static char last_table[64];
static int last_table_size;
void modern_ft_table_open(const char *name, const char *buf, int size)
{
    strncpy(last_table, name, 63);
    last_table_size = size;
}
// Crc32 (vsdk/unnamed_crc32_0x5520d0.cpp is not linked): the same reflected 0xedb88320 CRC.
#include "vsdk/os/crc32.h"
void Crc32::init() { value = 0; }
unsigned int Crc32::update(const void *buf, int len)
{
    const unsigned char *p = (const unsigned char *)buf;
    unsigned int c = ~value;
    for (int i = 0; i < len; i++) {
        c ^= p[i];
        for (int k = 0; k < 8; k++) c = (c >> 1) ^ (0xedb88320u & (0u - (c & 1)));
    }
    value = ~c;
    return value;
}
// [Debug] FillAlloc / AllocTrace: the notes are recorded (and the fill made) here.
extern "C" int modern_alloc_hooks = 1;
static unsigned long long note_hash;
static int note_fill = -1;
extern "C" void modern_alloc_note(int kind, unsigned long long size, const void *pool, unsigned int offset, void *p)
{
    unsigned long long v[4] = { (unsigned long long)kind, size, (unsigned long long)offset, (unsigned long long)((unsigned char *)p - arena) };
    for (int i = 0; i < 4; i++)
        note_hash = (note_hash ^ v[i]) * 1099511628211ull;
    if (note_fill >= 0 && p && size < (1u << 20))   // the wrapped sizes near 4 GB (the overflow case) are noted, not filled
        memset(p, note_fill, (size_t)size);
}
void rust_file_objects_frame();
void rust_allocators_frame();
extern char *file_blast_buffer;
extern Mempool *Pool;
extern int Common_block_index;
extern void *Common_block_allocations[2];

// ---- Device 2: a class with a vtable, built by Rust -------------------------------------------------------------
struct VtProbe {
    virtual int get();
    virtual ~VtProbe() {}
    int value;
    VtProbe() : value(0) {}
};
int VtProbe::get() { return value * 3 + 1; }
FO_VTABLE_ACCESSOR(fo_test_vt_VtProbe, "_ZTV7VtProbe")
extern "C" void rs_fo_test_VtProbe_ctor(void *p, int value);

// ---- Device 3 ------------------------------------------------------------------------------------------------------
extern "C" int rs_fo_test_wvsprintf(char *buf, const char *fmt, ...);
static int c_wvsprintf(char *buf, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = wvsprintfA(buf, fmt, ap);
    va_end(ap);
    return n;
}

// ---- The Rust exports ------------------------------------------------------------------------------------------------
extern "C" {
void rs_file_objects_TextFile_ctor(void *);
void rs_file_objects_TextFile_dtor(void *);
int rs_file_objects_TextFile_Open(void *, const char *, int);
unsigned int rs_file_objects_TextFile_Checksum(void *);
void rs_file_objects_StringPool_ctor(void *);
void rs_file_objects_StringPool_ctor_buf(void *, char *, int, bool);
void rs_file_objects_StringPool_ctor_size(void *, int);
void rs_file_objects_StringPool_dtor(void *);
void rs_file_objects_GameTimer_ctor(void *);
void rs_file_objects_RealtimeTimer_ctor(void *);
void rs_file_objects_LineFile_ctor(void *);
void rs_file_objects_LineFile_dtor(void *);
void rs_file_objects_TextBuffer_ctor(void *, char *, int, int);
void rs_file_objects_TextBuffer_dtor(void *);
void rs_file_objects_File_ctor(void *);
void rs_file_objects_File_dtor(void *);
void rs_file_objects_FileReader_ctor(void *);
void rs_file_objects_TextBuffer_printf(void *, const char *, ...);
void *rs_allocators_new_dbg(size_t, const char *, int);
void *rs_allocators_new_array_dbg(size_t, const char *, int);
void *rs_allocators_new(size_t);
void rs_allocators_delete(void *);
void rs_allocators_delete_array(void *);
void rs_allocators_atexit_nop_512590();
void rs_allocators_Mempool_Copy(Mempool *, char *, int, const char *);
void *rs_allocators_Mempool_allocate_in_mempool(Mempool *, unsigned int);
void rs_allocators_set_current_mempool(Mempool *);
Mempool *rs_allocators_get_current_mempool();
bool rs_allocators_is_mempool_active();
void *rs_allocators_allocate_in_commonblock(int);
void rs_allocators_deallocate_from_commonblock(void *);
void rs_allocators_NoRlsAllocPool_ctor(void *);
void rs_allocators_NoRlsAllocPool_dtor(void *);
void rs_allocators_NoRlsAllocPool_Release(void *);
int rs_allocators_NoRlsAllocPool_AddBlock(void *);
int rs_allocators_NoRlsAllocPool_InitBlocks(void *, int, bool);
void rs_allocators_NoRlsAllocPool_Init(void *, void *, int);
void rs_allocators_NoRlsAllocPool_Reset(void *);
void *rs_allocators_NoRlsAllocPool_Alloc(void *, int);
void rs_allocators_NoRlsAllocPool_Align(void *);
}

// ---- The world, saved and restored around each side ------------------------------------------------------------------
static Mempool test_pool;
static char pool_mem[1 << 16];
struct World {
    size_t arena_top;
    Mempool pool;
    Mempool *cur;
    int cb_index;
    void *cb[2];
    int tb_min;
    unsigned long long notes;
    unsigned long long frees;
    char *blast_buf;
};
static World w0, wr;
static unsigned char pool_r[sizeof pool_mem];
static size_t arena_mark;
static unsigned char *arena_r;
static size_t arena_r_len;

static void world_get(World *w)
{
    memset(w, 0, sizeof *w);   // the padding too: the worlds are compared with memcmp
    w->arena_top = arena_top; w->pool = test_pool; w->cur = Pool; w->cb_index = Common_block_index;
    w->cb[0] = Common_block_allocations[0]; w->cb[1] = Common_block_allocations[1];
    w->tb_min = *file_objects_textbuffer_min_size(); w->notes = note_hash; w->frees = free_hash; w->blast_buf = file_blast_buffer;
}
static void world_set(const World *w)
{
    arena_top = w->arena_top; test_pool = w->pool; Pool = w->cur; Common_block_index = w->cb_index;
    Common_block_allocations[0] = w->cb[0]; Common_block_allocations[1] = w->cb[1];
    *file_objects_textbuffer_min_size() = w->tb_min; note_hash = w->notes; free_hash = w->frees; file_blast_buffer = w->blast_buf;
}

// ---- Rows --------------------------------------------------------------------------------------------------------
enum { R_TF_CTOR, R_TF_DTOR, R_TF_OPEN, R_TF_CHECKSUM, R_SP_CTOR, R_SP_CTOR_BUF, R_SP_CTOR_SIZE, R_SP_DTOR, R_GT_CTOR,
       R_RT_CTOR, R_LF_DTOR, R_LF_CTOR, R_TB_CTOR, R_TB_DTOR, R_FILE_CTOR, R_FR_CTOR, R_FILE_DTOR, R_TB_PRINTF,
       R_NEW_DBG, R_NEW_ARRAY_DBG, R_NEW, R_DELETE, R_DELETE_ARRAY, R_ATEXIT, R_MP_COPY, R_MP_ALLOC, R_SET_POOL,
       R_GET_POOL, R_IS_POOL, R_CB_ALLOC, R_CB_FREE, R_NRP_CTOR, R_NRP_DTOR, R_NRP_RELEASE, R_NRP_ADDBLOCK,
       R_NRP_INITBLOCKS, R_NRP_INIT, R_NRP_RESET, R_NRP_ALLOC, R_NRP_ALIGN, R_VTABLE, R_WVSPRINTF, R_COUNT };
static const char *const row_names[R_COUNT] = {
    "TextFile::TextFile", "TextFile::~TextFile", "TextFile::Open", "TextFile::Checksum", "StringPool::StringPool()",
    "StringPool::StringPool(buf)", "StringPool::StringPool(int)", "StringPool::~StringPool", "GameTimer::GameTimer",
    "RealtimeTimer::RealtimeTimer", "LineFile::~LineFile", "LineFile::LineFile", "TextBuffer::TextBuffer",
    "TextBuffer::~TextBuffer", "File::File", "FileReader::FileReader", "File::~File", "TextBuffer_printf",
    "operator_new(dbg)", "operator_new[](dbg)", "operator_new", "operator_delete", "operator_delete[]",
    "atexit_nop_512590", "Mempool::Copy", "Mempool::allocate_in_mempool", "set_current_mempool", "get_current_mempool",
    "is_mempool_active", "allocate_in_commonblock", "deallocate_from_commonblock", "NoRlsAllocPool::NoRlsAllocPool",
    "NoRlsAllocPool::~NoRlsAllocPool", "NoRlsAllocPool::Release", "NoRlsAllocPool::AddBlock", "NoRlsAllocPool::InitBlocks",
    "NoRlsAllocPool::Init", "NoRlsAllocPool::Reset", "NoRlsAllocPool::Alloc", "NoRlsAllocPool::Align",
    "device2_vtable", "device3_wvsprintfA",
};
static unsigned long long calls[R_COUNT], diffs[R_COUNT];
static int verbose;
// TextBuffer_printf: strcat copies whole words, so the bytes after the terminator in the buffer come from the stack
// garbage after the formatted text (the C++'s 1 KB buffer is not initialised): compared as text, not as raw heap.
static int heap_as_text;
static char text_r[1200], text_c[1200];
static char first_diff[R_COUNT][200];
static void differ(int row, const char *fmt, ...)
{
    diffs[row]++;
    if (first_diff[row][0])
        return;
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(first_diff[row], sizeof first_diff[row], fmt, ap);
    va_end(ap);
    first_diff[row][sizeof first_diff[row] - 1] = 0;
}

static unsigned int rng = 1;
static unsigned int rnd() { rng = rng * 1103515245u + 12345u; return (rng >> 8) & 0xffffff; }
static int rint_(int n) { return n > 0 ? (int)(rnd() % (unsigned)n) : 0; }

// One case: `prep` builds the object state on both buffers (the same way), the Rust runs on A, the world is kept
// and restored, the C++ runs on B; the results, objects and worlds are compared.
#define OBJ 0x400
static unsigned char objA[OBJ] __attribute__((aligned(16)));
static unsigned char side_buf[0x800] __attribute__((aligned(16)));   // a caller's buffer (Init, StringPool(buf))
static long long resA, resB;
static void compare_world(int row)
{
    World wc;
    world_get(&wc);
    if (memcmp(&wc, &wr, sizeof wc) != 0) {
        differ(row, "world (arena %zu/%zu pool off %u/%u cb %d/%d notes %llx/%llx tbmin %d/%d)", wr.arena_top, wc.arena_top,
               wr.pool.offset, wc.pool.offset, wr.cb_index, wc.cb_index, wr.notes, wc.notes, wr.tb_min, wc.tb_min);
        return;
    }
    if (memcmp(pool_r, pool_mem, sizeof pool_mem) != 0)
        differ(row, "pool memory");
    else if (arena_r_len && memcmp(arena_r, arena + arena_mark, arena_r_len) != 0)
        differ(row, "heap memory");
}
// A side that may end in DebugError (a longjmp back here). __builtin_longjmp does not bring back the callee-saved xmm6
// to xmm15 (Win64; round 10, gr2d's difftest): saved and restored around the call.
template <class F> static __attribute__((noinline)) long long jump_call(F &f, unsigned char *o, char *err)
{
    // nothing of this frame is used after the jump (its registers are not restored): the caller reads error_text
    if (__builtin_setjmp(error_jump))
        return -12345;
    return f(o);
}
template <class F> static __attribute__((noinline)) long long guarded(F &f, unsigned char *o, char *err)
{
    alignas(16) unsigned char keep[160];
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    error_text[0] = 0;
    long long v = jump_call(f, o, err);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    strcpy(err, error_text);
    return v;
}
template <class P, class R, class C>
static void run_case(int row, size_t n, P prep, R rs, C cpp)
{
    calls[row]++;
    if (verbose) { printf("case %s\n", row_names[row]); fflush(stdout); }
    // One object, one saved world: prep, save (object, world, pool, the heap in use, the side buffer), the Rust, keep
    // what it left, restore, the C++, compare.
    memset(objA, 0xAA, OBJ);
    prep(objA);
    world_get(&w0);
    static unsigned char obj0[OBJ], objR[OBJ], pool0[sizeof pool_mem], side0[sizeof side_buf], sideR[sizeof side_buf];
    static unsigned char heap0[4 << 20], heapR[4 << 20];
    memcpy(obj0, objA, OBJ);
    memcpy(pool0, pool_mem, sizeof pool_mem);
    memcpy(side0, side_buf, sizeof side_buf);
    size_t used0 = arena_top - arena_base;
    memcpy(heap0, arena + arena_base, used0);
    char err_r[400] = "", err_c[400] = "";
    errors_armed = 1;
    if (verbose) { printf(" rust\n"); fflush(stdout); }
    resA = guarded(rs, objA, err_r);
    world_get(&wr);
    memcpy(objR, objA, OBJ);
    memcpy(pool_r, pool_mem, sizeof pool_mem);
    memcpy(sideR, side_buf, sizeof side_buf);
    size_t usedR = arena_top - arena_base;
    memcpy(heapR, arena + arena_base, usedR);
    world_set(&w0);
    memcpy(objA, obj0, OBJ);
    memcpy(pool_mem, pool0, sizeof pool_mem);
    memcpy(side_buf, side0, sizeof side_buf);
    memcpy(arena + arena_base, heap0, used0);
    if (verbose) { printf(" c++\n"); fflush(stdout); }
    resB = guarded(cpp, objA, err_c);
    errors_armed = 0;
    size_t usedC = arena_top - arena_base;
    if (resA != resB)
        differ(row, "result %llx / %llx", resA, resB);
    else if (strcmp(err_r, err_c) != 0)
        differ(row, "DebugError [%s] / [%s]", err_r, err_c);
    else if (memcmp(objR, objA, n) != 0) {
        size_t at = 0;
        while (objR[at] == objA[at]) at++;
        differ(row, "object byte 0x%zx: %02x / %02x", at, objR[at], objA[at]);
    } else if (memcmp(sideR, side_buf, sizeof side_buf) != 0)
        differ(row, "side buffer");
    else if (heap_as_text && strcmp(text_r, text_c) != 0)
        differ(row, "text (%zu / %zu chars) [%.80s] / [%.80s]", strlen(text_r), strlen(text_c), text_r + (strlen(text_r) > 80 ? strlen(text_r) - 80 : 0), text_c + (strlen(text_c) > 80 ? strlen(text_c) - 80 : 0));
    else if (!heap_as_text && (usedR != usedC || memcmp(heapR, arena + arena_base, usedR) != 0))
    {
        size_t at = 0;
        while (at < usedR && heapR[at] == arena[arena_base + at]) at++;
        differ(row, "heap (%zu / %zu bytes in use) first at +%zu: [%.60s] / [%.60s]", usedR, usedC, at,
               (const char *)heapR + (at > 20 ? at - 20 : 0), (const char *)arena + arena_base + (at > 20 ? at - 20 : 0));
    }
    else {
        World wc;
        world_get(&wc);
        if (memcmp(&wc, &wr, sizeof wc) != 0)
            differ(row, "world (pool off %u/%u cb %d/%d notes %llx/%llx tbmin %d/%d)", wr.pool.offset, wc.pool.offset,
                   wr.cb_index, wc.cb_index, wr.notes, wc.notes, wr.tb_min, wc.tb_min);
        else if (memcmp(pool_r, pool_mem, sizeof pool_mem) != 0)
            differ(row, "pool memory");
    }
}
static void noprep(unsigned char *) {}
#define RS(expr) [&](unsigned char *o) -> long long { expr; }
#define CP(expr) [&](unsigned char *o) -> long long { expr; }

// A TextFile with a buffer: from the common block (Close frees it) or from the blast buffer.
static void textfile_with_buffer(unsigned char *o, int from_blast)
{
    TextFile *t = (TextFile *)o;
    t->cursor = NULL;
    t->filename[0] = 0;
    t->line = 0;
    t->size = 0;
    t->buffer = from_blast ? blast : (char *)allocate_in_commonblock(32);
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 1000;
    rng = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    verbose = argc > 3;
    test_pool.Copy(pool_mem, sizeof pool_mem, "difftest pool");
    rust_file_objects_frame();   // registers the glue reports at exit
    rust_allocators_frame();
    for (int i = 0; i < (int)sizeof blast; i++)
        blast[i] = (char)("abc def\n#End\r\n"[i % 15]);
    arena_base = arena_top + 4096;   // what the runtime took before stays
    arena_top = arena_base;

    for (int it = 0; it < cases; it++) {
        // ---- file_objects: constructors that only write the object -------------------------------------------
        run_case(R_TF_CTOR, sizeof(TextFile), noprep, RS(rs_file_objects_TextFile_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(TextFile, TextFile_fo_cpp, o); return 0));
        run_case(R_FILE_CTOR, sizeof(File), noprep, RS(rs_file_objects_File_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(File, File_fo_cpp, o); return 0));
        run_case(R_FR_CTOR, sizeof(FileReader), noprep, RS(rs_file_objects_FileReader_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(FileReader, FileReader_fo_cpp, o); return 0));
        run_case(R_LF_CTOR, sizeof(LineFile), noprep, RS(rs_file_objects_LineFile_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(LineFile, LineFile_fo_cpp, o); return 0));
        run_case(R_SP_CTOR, sizeof(StringPool), noprep, RS(rs_file_objects_StringPool_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(StringPool, StringPool_fo_cpp, o); return 0));
        run_case(R_GT_CTOR, sizeof(GameTimer), noprep, RS(rs_file_objects_GameTimer_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(GameTimer, GameTimer_fo_cpp, o); return 0));
        run_case(R_RT_CTOR, sizeof(RealtimeTimer), noprep, RS(rs_file_objects_RealtimeTimer_ctor(o); return 0),
                 CP(FO_CPP_CONSTRUCT(RealtimeTimer, RealtimeTimer_fo_cpp, o); return 0));
        {
            int max = rint_(300) - 20;
            bool al = rnd() & 1;
            char *ext = (char *)side_buf + 0x200;   // any address: Init only stores it
            run_case(R_SP_CTOR_BUF, sizeof(StringPool), noprep, RS(rs_file_objects_StringPool_ctor_buf(o, ext, max, al); return 0),
                     CP(FO_CPP_CONSTRUCT(StringPool, StringPool_fo_cpp, o, ext, max, al); return 0));
            int sz = rint_(400);
            Pool = (rnd() & 1) ? &test_pool : NULL;
            run_case(R_SP_CTOR_SIZE, sizeof(StringPool), noprep, RS(rs_file_objects_StringPool_ctor_size(o, sz); return 0),
                     CP(FO_CPP_CONSTRUCT(StringPool, StringPool_fo_cpp, o, sz); return 0));
            run_case(R_SP_DTOR, sizeof(StringPool), [&](unsigned char *o) { new (o) StringPool(sz); },
                     RS(rs_file_objects_StringPool_dtor(o); return 0), CP(FO_CPP_DESTRUCT(StringPool, StringPool_fo_cpp, o); return 0));
            Pool = NULL;
        }
        {
            int sz = rint_(64) - 8, lines = rint_(6) - 1;
            char *ext = (rnd() & 1) ? (char *)pool_mem + 0x8000 : NULL;
            if ((rnd() & 7) == 0) *file_objects_textbuffer_min_size() = -1;
            run_case(R_TB_CTOR, sizeof(TextBuffer), noprep, RS(rs_file_objects_TextBuffer_ctor(o, ext, sz, lines); return 0),
                     CP(FO_CPP_CONSTRUCT(TextBuffer, TextBuffer_fo_cpp, o, ext, sz, lines); return 0));
            run_case(R_TB_DTOR, sizeof(TextBuffer), [&](unsigned char *o) { new (o) TextBuffer(ext, sz, lines); },
                     RS(rs_file_objects_TextBuffer_dtor(o); return 0), CP(FO_CPP_DESTRUCT(TextBuffer, TextBuffer_fo_cpp, o); return 0));
            // device 3: TextBuffer_printf (the public name jumps to the Rust) against the C++ reference, same literal arguments
            int k = rint_(1000);
            double d = (double)rint_(100000) / 7.0;
            const char *s = (rnd() & 1) ? "text" : "a longer piece of text\nwith a line break";
            // max_lines 0: append's line drop (parse_strings' C++) copies with an overlapping strcpy, which with the
            // word-wise copy of the UCRT depends on the never-written bytes after the text: not this function's test.
            heap_as_text = 1;
            run_case(R_TB_PRINTF, sizeof(TextBuffer), [&](unsigned char *o) { new (o) TextBuffer(NULL, 200, 0); TextBuffer_printf((TextBuffer *)o, "%s", "x\ny\n"); },
                     RS(TextBuffer_printf((TextBuffer *)o, "%d %.3f %s %c %x %%|%5.1e|%-6s|\n", k, d, s, 'q', k * 7, d, s); strncpy(text_r, ((TextBuffer *)o)->buf, 1199); return 0),
                     CP(cpp_TextBuffer_printf((TextBuffer *)o, "%d %.3f %s %c %x %%|%5.1e|%-6s|\n", k, d, s, 'q', k * 7, d, s); strncpy(text_c, ((TextBuffer *)o)->buf, 1199); return 0));
            heap_as_text = 0;
        }
        // destructors
        {
            int b = rnd() & 1;
            run_case(R_TF_DTOR, sizeof(TextFile), [&](unsigned char *o) { textfile_with_buffer(o, b); file_blast_buffer = b ? blast : NULL; },
                     RS(rs_file_objects_TextFile_dtor(o); return 0), CP(FO_CPP_DESTRUCT(TextFile, TextFile_fo_cpp, o); return 0));
            // the two prep calls each took a common block slot: release the second, as the game would never lock twice
            file_blast_buffer = NULL;
            Common_block_index = 0; Common_block_allocations[0] = Common_block_allocations[1] = NULL;
            run_case(R_LF_DTOR, sizeof(LineFile), [&](unsigned char *o) { new (o) LineFile(); if (b) ((LineFile *)o)->buffer = (char *)allocate_in_commonblock(16); },
                     RS(rs_file_objects_LineFile_dtor(o); return 0), CP(FO_CPP_DESTRUCT(LineFile, LineFile_fo_cpp, o); return 0));
            Common_block_index = 0; Common_block_allocations[0] = Common_block_allocations[1] = NULL;
            run_case(R_FILE_DTOR, sizeof(File), [&](unsigned char *o) { new (o) File(); },
                     RS(rs_file_objects_File_dtor(o); return 0), CP(FO_CPP_DESTRUCT(File, File_fo_cpp, o); return 0));
        }
        // TextFile::Open on the blast path (found, not found) and Checksum
        {
            blast_found = rnd() & 3;
            blast_size = rint_(2000);
            blast_offset = rint_(2000);
            char name[80];
            int len = rint_(70);
            for (int i = 0; i < len; i++) name[i] = 'a' + rint_(26);
            name[len] = 0;
            file_blast_buffer = blast;
            run_case(R_TF_OPEN, sizeof(TextFile), [&](unsigned char *o) { new (o) TextFile(); },
                     RS(return rs_file_objects_TextFile_Open(o, name, 3)),
                     CP(return ((TextFile_fo_cpp *)o)->cpp_Open(name, 3)));
            if (strncmp(last_table, name, 63) != 0 && blast_found) differ(R_TF_OPEN, "file trace name");
            run_case(R_TF_CHECKSUM, sizeof(TextFile), [&](unsigned char *o) { TextFile *t = new (o) TextFile(); t->buffer = blast + blast_offset; t->size = blast_size; },
                     RS(return rs_file_objects_TextFile_Checksum(o)), CP(return ((TextFile_fo_cpp *)o)->cpp_Checksum()));
            file_blast_buffer = NULL;
        }
        // ---- allocators ---------------------------------------------------------------------------------------
        {
            size_t sz = rint_(3000);
            note_fill = (rnd() & 1) ? 0xCD : -1;
            for (int pass = 0; pass < 2; pass++) {
                Pool = pass ? &test_pool : NULL;
                if (pass && (rnd() & 3) == 0) test_pool.offset = sizeof pool_mem - rint_(64);   // full pool: NULL
                run_case(R_NEW_DBG, 0, noprep, RS(return (long long)(size_t)rs_allocators_new_dbg(sz, "f", 3)),
                         CP(return (long long)(size_t)allocators_cpp::operator new(sz, "f", 3)));
                run_case(R_NEW_ARRAY_DBG, 0, noprep, RS(return (long long)(size_t)rs_allocators_new_array_dbg(sz, "f", 3)),
                         CP(return (long long)(size_t)allocators_cpp::operator new[](sz, "f", 3)));
                run_case(R_NEW, 0, noprep, RS(return (long long)(size_t)rs_allocators_new(sz)),
                         CP(return (long long)(size_t)allocators_cpp::operator new(sz)));
                test_pool.offset = 0;
            }
            Pool = NULL;
            note_fill = -1;
            run_case(R_DELETE, 0, noprep, RS(rs_allocators_delete(arena + 64); return 0), CP(allocators_cpp::operator delete(arena + 64); return 0));
            run_case(R_DELETE_ARRAY, 0, noprep, RS(rs_allocators_delete_array(arena + 64); return 0), CP(allocators_cpp::operator delete[](arena + 64); return 0));
            run_case(R_ATEXIT, 0, noprep, RS(rs_allocators_atexit_nop_512590(); return 0), CP(cpp_atexit_nop_512590(); return 0));
            char nm[20];
            int nl = rint_(15);
            for (int i = 0; i < nl; i++) nm[i] = 'A' + rint_(26);
            nm[nl] = 0;
            int msz = rint_(5000) - 100;
            run_case(R_MP_COPY, sizeof(Mempool), noprep, RS(rs_allocators_Mempool_Copy((Mempool *)o, (char *)0x1000, msz, nm); return 0),
                     CP(((Mempool_al_cpp *)o)->cpp_Copy((char *)0x1000, msz, nm); return 0));
            test_pool.offset = (unsigned)rint_(sizeof pool_mem / 16) * 16;
            unsigned asz = (rnd() & 7) == 0 ? 0xfffffff0u + rint_(16) : (unsigned)rint_(5000);
            if ((rnd() & 3) == 0 && asz < 5000)   // an exact fit: offset + the rounded size == the pool's size
                test_pool.offset = (unsigned)sizeof pool_mem - ((asz + 15) & ~15u) - 16 * (unsigned)rint_(2);
            note_fill = (rnd() & 1) ? 0x5A : -1;
            run_case(R_MP_ALLOC, 0, noprep, RS(return (long long)(size_t)rs_allocators_Mempool_allocate_in_mempool(&test_pool, asz)),
                     CP(return (long long)(size_t)((Mempool_al_cpp *)&test_pool)->cpp_allocate_in_mempool(asz)));
            note_fill = -1;
            test_pool.offset = 0;
            Mempool *pp = (rnd() & 1) ? &test_pool : NULL;
            run_case(R_SET_POOL, 0, noprep, RS(rs_allocators_set_current_mempool(pp); return 0), CP(cpp_set_current_mempool(pp); return 0));
            Pool = pp;
            run_case(R_GET_POOL, 0, noprep, RS(return (long long)(size_t)rs_allocators_get_current_mempool()), CP(return (long long)(size_t)cpp_get_current_mempool()));
            run_case(R_IS_POOL, 0, noprep, RS(return rs_allocators_is_mempool_active()), CP(return cpp_is_mempool_active()));
            Pool = NULL;
            // the common block: free, one slot taken, or locked (DebugError, line 598)
            int state = rint_(3);
            Common_block_index = state == 2 ? 0 : state;
            Common_block_allocations[0] = state ? (void *)arena : NULL;
            Common_block_allocations[1] = NULL;
            int csz = rint_(900);
            run_case(R_CB_ALLOC, 0, noprep, RS(return (long long)(size_t)rs_allocators_allocate_in_commonblock(csz)),
                     CP(return (long long)(size_t)cpp_allocate_in_commonblock(csz)));
            Common_block_index = 1 + (rnd() & 1);
            Common_block_allocations[0] = Common_block_allocations[1] = (void *)arena;
            run_case(R_CB_FREE, 0, noprep, RS(rs_allocators_deallocate_from_commonblock(arena + 32); return 0),
                     CP(cpp_deallocate_from_commonblock(arena + 32); return 0));
            Common_block_index = 0; Common_block_allocations[0] = Common_block_allocations[1] = NULL;
        }
        // NoRlsAllocPool: a random history built the same on both, then one operation compared
        {
            int bs = 16 + rint_(300), grow = rnd() & 1, mode = rint_(3), steps = rint_(6);
            int ibs = rint_(200);
            Pool = (rnd() & 1) ? &test_pool : NULL;
            auto prep = [&](unsigned char *o) {
                NoRlsAllocPool *p = new (o) NoRlsAllocPool();
                if (mode == 1) p->InitBlocks(bs, grow);
                else if (mode == 2) p->Init(side_buf + 0x300, ibs);
                for (int s = 0; s < steps; s++) p->Alloc(1 + (s * 37) % 50);
            };
            unsigned seed_ops = rnd();
            int asz = rint_(120);
            int op = seed_ops % 10;
            int ibs2 = rint_(500), grow2 = (seed_ops >> 4) & 1;
            size_t n = sizeof(NoRlsAllocPool);
            switch (op) {
            case 0: run_case(R_NRP_CTOR, n, noprep, RS(rs_allocators_NoRlsAllocPool_ctor(o); return 0), CP(FO_CPP_CONSTRUCT(NoRlsAllocPool, NoRlsAllocPool_al_cpp, o); return 0)); break;
            case 1: run_case(R_NRP_DTOR, n, prep, RS(rs_allocators_NoRlsAllocPool_dtor(o); return 0), CP(FO_CPP_DESTRUCT(NoRlsAllocPool, NoRlsAllocPool_al_cpp, o); return 0)); break;
            case 2: run_case(R_NRP_RELEASE, n, prep, RS(rs_allocators_NoRlsAllocPool_Release(o); return 0), CP(((NoRlsAllocPool_al_cpp *)o)->cpp_Release(); return 0)); break;
            case 3: run_case(R_NRP_ADDBLOCK, n, prep, RS(return rs_allocators_NoRlsAllocPool_AddBlock(o)), CP(return ((NoRlsAllocPool_al_cpp *)o)->cpp_AddBlock())); break;
            case 4: run_case(R_NRP_INITBLOCKS, n, prep, RS(return rs_allocators_NoRlsAllocPool_InitBlocks(o, ibs2, grow2)), CP(return ((NoRlsAllocPool_al_cpp *)o)->cpp_InitBlocks(ibs2, grow2))); break;
            case 5: run_case(R_NRP_INIT, n, prep, RS(rs_allocators_NoRlsAllocPool_Init(o, side_buf + 0x320, ibs2); return 0), CP(((NoRlsAllocPool_al_cpp *)o)->cpp_Init(side_buf + 0x320, ibs2); return 0)); break;
            case 6: run_case(R_NRP_RESET, n, prep, RS(rs_allocators_NoRlsAllocPool_Reset(o); return 0), CP(((NoRlsAllocPool_al_cpp *)o)->cpp_Reset(); return 0)); break;
            case 7: case 8: run_case(R_NRP_ALLOC, n, prep, RS(return (long long)(size_t)rs_allocators_NoRlsAllocPool_Alloc(o, asz)), CP(return (long long)(size_t)((NoRlsAllocPool_al_cpp *)o)->cpp_Alloc(asz))); break;
            case 9: run_case(R_NRP_ALIGN, n, [&](unsigned char *o) { prep(o); ((NoRlsAllocPool *)o)->current += asz & 3; },
                             RS(rs_allocators_NoRlsAllocPool_Align(o); return 0), CP(((NoRlsAllocPool_al_cpp *)o)->cpp_Align(); return 0)); break;
            }
            Pool = NULL;
            test_pool.offset = 0;
            Common_block_index = 0; Common_block_allocations[0] = Common_block_allocations[1] = NULL;
        }
        // ---- device 2: a VtProbe built by Rust, called virtually from C++ ---------------------------------------
        {
            calls[R_VTABLE]++;
            int v = rint_(1000);
            unsigned char buf[sizeof(VtProbe)] __attribute__((aligned(16)));
            rs_fo_test_VtProbe_ctor(buf, v);
            VtProbe *p = (VtProbe *)buf;
            VtProbe ref;
            if (p->get() != v * 3 + 1 || !fo_vt_verify(&ref, fo_test_vt_VtProbe()))
                differ(R_VTABLE, "virtual call %d, vptr %p / %p", p->get(), *(void **)buf, *(void **)&ref);
        }
        // ---- device 3, hprintf's form: wvsprintfA through a Rust variadic -----------------------------------------
        {
            calls[R_WVSPRINTF]++;
            char a[1100], b[1100];
            int k = rint_(100000) - 50000;
            const char *s = (rnd() & 1) ? "Access violation" : "x";
            unsigned long long q = 0x401000ull + rint_(1 << 20);
            int na = rs_fo_test_wvsprintf(a, "%s at %08x, code %d %lu %c %%", s, (unsigned)q, k, (unsigned long)k, 'Z');
            int nb = c_wvsprintf(b, "%s at %08x, code %d %lu %c %%", s, (unsigned)q, k, (unsigned long)k, 'Z');
            if (na != nb || strcmp(a, b) != 0)
                differ(R_WVSPRINTF, "[%s] / [%s]", a, b);
        }
        arena_top = arena_base;
    }
    for (int r = 0; r < R_COUNT; r++)
        printf("row %s %llu %llu%s%s\n", row_names[r], calls[r], diffs[r], first_diff[r][0] ? " first: " : "", first_diff[r]);
    printf("file_objects difftest: done\n");
    fflush(stdout);
    return 0;
}
