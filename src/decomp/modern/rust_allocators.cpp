// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module allocators (vsdk/memory.cpp,
// vsdk/norlsallocpool.cpp; step 0 device 4, helper_a; src/rust/notes/allocators.md) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_ALLOCATORS. Not original code.
//
// - The public names (the global operators new / delete, Mempool, the common block, NoRlsAllocPool) forward to the Rust.
//   The C++ references are the units' bodies in rename windows (allocators_rust.h; the operators are static members of
//   allocators_cpp there).
// - [Debug] FillAlloc / AllocTrace: the Rust calls modern_alloc_note itself (modern/repro.cpp), where the C++ does.
// - --rust-check: what only writes its object or the current pool is compared (Rust, restore, C++, compare, keep the
//   C++): Mempool::Copy, set / get / is_mempool_active, the pool's constructor, Init, Reset, Align, and Alloc when the
//   block has room. The rest hands out or frees heap memory (one side only can), so it is trace-only; the difftest
//   (tools/rust-allocators-difftest.mjs) and the allocation log (AllocTrace, settled against --rust) cover it.
#if defined(RUST_ALLOCATORS) && !defined(RUST_ALLOCATORS_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <stdio.h>
#include <string.h>
#include "vsdk/os/memory.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/debug.h"
#include "experimental/experimental.h"
#include "engine/rust/file_objects_rust.h"   // FO_REF_SKIP, FO_CPP_CONSTRUCT (device 1)
#include "engine/rust/allocators_rust.h"
#define RG_SNAP_BYTES 1024
#include "engine/rust/rust_glue.h"

extern Mempool *Pool;                       // memory.cpp's data
extern "C" {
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
void rs_allocators_NoRlsAllocPool_ctor(NoRlsAllocPool *);
void rs_allocators_NoRlsAllocPool_dtor(NoRlsAllocPool *);
void rs_allocators_NoRlsAllocPool_Release(NoRlsAllocPool *);
int rs_allocators_NoRlsAllocPool_AddBlock(NoRlsAllocPool *);
int rs_allocators_NoRlsAllocPool_InitBlocks(NoRlsAllocPool *, int, bool);
void rs_allocators_NoRlsAllocPool_Init(NoRlsAllocPool *, void *, int);
void rs_allocators_NoRlsAllocPool_Reset(NoRlsAllocPool *);
void *rs_allocators_NoRlsAllocPool_Alloc(NoRlsAllocPool *, int);
void rs_allocators_NoRlsAllocPool_Align(NoRlsAllocPool *);
extern unsigned long long rs_allocators_counters[AL_COUNT];

// The shims the Rust calls.
#ifndef RUST_ALLOCATORS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void allocators_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
#endif
void allocators_cb_sprintf_size(char *buf, size_t size) { sprintf(buf, "Failed to allocate %d bytes\n", size); }
}

static const char *const fn_names[AL_COUNT] = {
    "operator new(dbg)", "operator new[](dbg)", "operator new", "operator delete", "operator delete[]", "atexit_nop_512590",
    "Mempool::Copy", "Mempool::allocate_in_mempool", "set_current_mempool", "get_current_mempool", "is_mempool_active",
    "allocate_in_commonblock", "deallocate_from_commonblock",
    "NoRlsAllocPool::NoRlsAllocPool", "NoRlsAllocPool::~NoRlsAllocPool", "NoRlsAllocPool::Release", "NoRlsAllocPool::AddBlock",
    "NoRlsAllocPool::InitBlocks", "NoRlsAllocPool::Init", "NoRlsAllocPool::Reset", "NoRlsAllocPool::Alloc", "NoRlsAllocPool::Align",
};
static const unsigned char fn_checked[AL_COUNT] = { 0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1 };
RG_COUNTERS(AL_COUNT);
RG_MODULE(M, "allocators", AL_COUNT, fn_names, rs_allocators_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_ALLOCATORS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_allocators_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust allocators: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_allocators_level_loaded() {}

// ---- The global operators and the common block: trace-only (heap memory) --------------------------------------------
void *operator new(size_t size, const char *file, int line) { return rs_allocators_new_dbg(size, file, line); }
void *operator new[](size_t size, const char *file, int line) { return rs_allocators_new_array_dbg(size, file, line); }
void *operator new(size_t size) { return rs_allocators_new(size); }
void operator delete(void *p) throw() { rs_allocators_delete(p); }
void operator delete[](void *p) throw() { rs_allocators_delete_array(p); }
void atexit_nop_512590() { rs_allocators_atexit_nop_512590(); }
void *Mempool::allocate_in_mempool(unsigned int size) { return rs_allocators_Mempool_allocate_in_mempool(this, size); }
void *allocate_in_commonblock(int size) { return rs_allocators_allocate_in_commonblock(size); }
void deallocate_from_commonblock(void *p) { rs_allocators_deallocate_from_commonblock(p); }
void NoRlsAllocPool::Release() { rs_allocators_NoRlsAllocPool_Release(this); }
int NoRlsAllocPool::AddBlock() { return rs_allocators_NoRlsAllocPool_AddBlock(this); }
int NoRlsAllocPool::InitBlocks(int block_size, bool can_grow) { return rs_allocators_NoRlsAllocPool_InitBlocks(this, block_size, can_grow); }
NoRlsAllocPool::~NoRlsAllocPool()
{
    FO_REF_SKIP(this, NoRlsAllocPool);
    rs_allocators_NoRlsAllocPool_dtor(this);
}

// ---- Compared in --rust-check: the object (and Pool) before, Rust, restore, C++, compare -----------------------------
#ifdef RUST_ALLOCATORS_CHECK
// obj: the bytes the function may write (its object), plus Pool for the three pool functions.
#define AL_CHECK(F, obj, n, rs_expr, cpp_expr, T, cmp)                                                                \
    do {                                                                                                              \
        if (rg_nested(&M, F)) { result = cpp_expr; break; }                                                           \
        rg_check k;                                                                                                   \
        rg_begin(&k, &M, F);                                                                                          \
        unsigned char before[0x40], rs[0x40];                                                                         \
        Mempool *pool_before = Pool, *pool_rs;                                                                        \
        memcpy(before, (void *)(obj), n);                                                                             \
        T r = rs_expr;                                                                                                \
        memcpy(rs, (void *)(obj), n);                                                                                 \
        pool_rs = Pool;                                                                                               \
        memcpy((void *)(obj), before, n);                                                                             \
        Pool = pool_before;                                                                                           \
        __atomic_fetch_add(&M.cpp[F], 1, __ATOMIC_RELAXED);                                                           \
        T c = cpp_expr;                                                                                               \
        cmp;                                                                                                          \
        if (memcmp(rs, (void *)(obj), n) != 0) {                                                                      \
            int at = 0;                                                                                               \
            while (rs[at] == ((unsigned char *)(obj))[at]) at++;                                                      \
            rg_note(&k, " byte 0x%x: rust %02x c++ %02x", at, rs[at], ((unsigned char *)(obj))[at]);              \
        }                                                                                                             \
        rg_ck_p(&k, "Pool", pool_rs, Pool);                                                                           \
        if (rg_end(&k))                                                                                               \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                             \
        result = c;                                                                                                   \
    } while (0)
#endif

static int al_dummy;   // the object of the three pool functions (they write only Pool)

#ifndef RUST_ALLOCATORS_CHECK
void Mempool::Copy(char *dest, int size, const char *name) { rs_allocators_Mempool_Copy(this, dest, size, name); }
void set_current_mempool(Mempool *pool) { rs_allocators_set_current_mempool(pool); }
Mempool *get_current_mempool() { return rs_allocators_get_current_mempool(); }
bool is_mempool_active() { return rs_allocators_is_mempool_active(); }
void NoRlsAllocPool::Init(void *buffer, int size) { rs_allocators_NoRlsAllocPool_Init(this, buffer, size); }
void NoRlsAllocPool::Reset() { rs_allocators_NoRlsAllocPool_Reset(this); }
void *NoRlsAllocPool::Alloc(int size) { return rs_allocators_NoRlsAllocPool_Alloc(this, size); }
void NoRlsAllocPool::Align() { rs_allocators_NoRlsAllocPool_Align(this); }
NoRlsAllocPool::NoRlsAllocPool()
{
    FO_REF_SKIP(this, NoRlsAllocPool);
    rs_allocators_NoRlsAllocPool_ctor(this);
}
#else
void Mempool::Copy(char *dest, int size, const char *name)
{
    int result;
    AL_CHECK(AL_MEMPOOL_COPY, this, sizeof(Mempool), (rs_allocators_Mempool_Copy(this, dest, size, name), 0),
             (RG_CPP_REF(Mempool_al_cpp, this)->cpp_Copy(dest, size, name), 0), int, (void)0);
    (void)result;
}
void set_current_mempool(Mempool *pool)
{
    int result;
    AL_CHECK(AL_SET_CURRENT_MEMPOOL, &al_dummy, 1, (rs_allocators_set_current_mempool(pool), 0),
             (cpp_set_current_mempool(pool), 0), int, (void)0);
    (void)result;
}
Mempool *get_current_mempool()
{
    Mempool *result = NULL;
    AL_CHECK(AL_GET_CURRENT_MEMPOOL, &al_dummy, 1, rs_allocators_get_current_mempool(), cpp_get_current_mempool(),
             Mempool *, rg_ck_p(&k, "result", r, c));
    return result;
}
bool is_mempool_active()
{
    bool result = false;
    AL_CHECK(AL_IS_MEMPOOL_ACTIVE, &al_dummy, 1, rs_allocators_is_mempool_active(), cpp_is_mempool_active(), bool,
             rg_ck_i(&k, "result", r, c));
    return result;
}
void NoRlsAllocPool::Init(void *buffer, int size)
{
    int result;
    AL_CHECK(AL_NRP_INIT, this, sizeof(NoRlsAllocPool), (rs_allocators_NoRlsAllocPool_Init(this, buffer, size), 0),
             (RG_CPP_REF(NoRlsAllocPool_al_cpp, this)->cpp_Init(buffer, size), 0), int, (void)0);
    (void)result;
}
void NoRlsAllocPool::Reset()
{
    int result;
    AL_CHECK(AL_NRP_RESET, this, sizeof(NoRlsAllocPool), (rs_allocators_NoRlsAllocPool_Reset(this), 0),
             (RG_CPP_REF(NoRlsAllocPool_al_cpp, this)->cpp_Reset(), 0), int, (void)0);
    (void)result;
}
void NoRlsAllocPool::Align()
{
    int result;
    AL_CHECK(AL_NRP_ALIGN, this, sizeof(NoRlsAllocPool), (rs_allocators_NoRlsAllocPool_Align(this), 0),
             (RG_CPP_REF(NoRlsAllocPool_al_cpp, this)->cpp_Align(), 0), int, (void)0);
    (void)result;
}
// Compared only when the block has room (no AddBlock: no heap block); otherwise the Rust alone, counted as trace.
void *NoRlsAllocPool::Alloc(int size)
{
    if (remaining < (unsigned int)size)
        return rs_allocators_NoRlsAllocPool_Alloc(this, size);
    void *result = NULL;
    AL_CHECK(AL_NRP_ALLOC, this, sizeof(NoRlsAllocPool), rs_allocators_NoRlsAllocPool_Alloc(this, size),
             RG_CPP_REF(NoRlsAllocPool_al_cpp, this)->cpp_Alloc(size), void *, rg_ck_p(&k, "result", r, c));
    return result;
}
NoRlsAllocPool::NoRlsAllocPool()
{
    FO_REF_SKIP(this, NoRlsAllocPool);
    int result;
    AL_CHECK(AL_NRP_CTOR, this, sizeof(NoRlsAllocPool), (rs_allocators_NoRlsAllocPool_ctor(this), 0),
             (FO_CPP_CONSTRUCT_EXPR(NoRlsAllocPool, NoRlsAllocPool_al_cpp, this), 0), int, (void)0);
    (void)result;
}
#endif

// ---- The C names (devices.md) -------------------------------------------------------------------------------------
extern "C" {
void allocators_NoRlsAllocPool_ctor(void *p) { new (p) NoRlsAllocPool(); }
void allocators_NoRlsAllocPool_dtor(void *p) { ((NoRlsAllocPool *)p)->~NoRlsAllocPool(); }
int allocators_NoRlsAllocPool_InitBlocks(void *p, int block_size, bool can_grow) { return ((NoRlsAllocPool *)p)->InitBlocks(block_size, can_grow); }
void allocators_NoRlsAllocPool_Init(void *p, void *buffer, int size) { ((NoRlsAllocPool *)p)->Init(buffer, size); }
void *allocators_NoRlsAllocPool_Alloc(void *p, int size) { return ((NoRlsAllocPool *)p)->Alloc(size); }
void allocators_NoRlsAllocPool_Reset(void *p) { ((NoRlsAllocPool *)p)->Reset(); }
void allocators_NoRlsAllocPool_Release(void *p) { ((NoRlsAllocPool *)p)->Release(); }
void *allocators_operator_new(size_t size) { return ::operator new(size); }
void allocators_operator_delete(void *p) { ::operator delete(p); }
}

#endif // RUST_ALLOCATORS
