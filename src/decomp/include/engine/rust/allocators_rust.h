// allocators_rust.h - round 12, step 0 device 4 (helper_a, 2026-12-20): the module allocators (vsdk/memory.cpp,
// vsdk/norlsallocpool.cpp; src/rust/notes/allocators.md). The C++ reference bodies (rename windows in the two units)
// and the function slots. Not original code.
#ifndef ENGINE_RUST_ALLOCATORS_RUST_H
#define ENGINE_RUST_ALLOCATORS_RUST_H

#include <stddef.h>
#include "vsdk/os/memory.h"
#include "vsdk/os/norlsallocpool.h"

#ifdef _WIN64
static_assert(sizeof(Mempool) == 0x20 && offsetof(Mempool, size) == 0x8 && offsetof(Mempool, offset) == 0xc &&
              offsetof(Mempool, name) == 0x10, "Mempool layout");
static_assert(sizeof(NoRlsAllocPool) == 0x30 && offsetof(NoRlsAllocPool, start) == 0x8 &&
              offsetof(NoRlsAllocPool, current) == 0x10 && offsetof(NoRlsAllocPool, block_size) == 0x18 &&
              offsetof(NoRlsAllocPool, remaining) == 0x1c && offsetof(NoRlsAllocPool, last_allocation) == 0x20,
              "NoRlsAllocPool layout (the two bit-fields: bits 0 and 1 of the word at 0x28)");
#endif

// The public placement forms (defined in modern/rust_allocators.cpp; memory.cpp's own definitions are the reference).
void *operator new(size_t size, const char *file, int line);
void *operator new[](size_t size, const char *file, int line);
// The global operators' reference: static members (memory.cpp's window #defines `operator` to allocators_cpp::operator).
struct allocators_cpp {
    static void *operator new(size_t size, const char *file, int line);
    static void *operator new[](size_t size, const char *file, int line);
    static void *operator new(size_t size);
    static void operator delete(void *p) throw();
    static void operator delete[](void *p) throw();
};
struct Mempool_al_cpp : Mempool {
    void cpp_Copy(char *dest, int size, const char *name);
    void *cpp_allocate_in_mempool(unsigned int size);
};
struct NoRlsAllocPool_al_cpp : NoRlsAllocPool {
    NoRlsAllocPool_al_cpp();
    ~NoRlsAllocPool_al_cpp();
    void cpp_Release();
    int cpp_AddBlock();
    int cpp_InitBlocks(int block_size, bool can_grow);
    void cpp_Init(void *buffer, int size);
    void cpp_Reset();
    void *cpp_Alloc(int size);
    void cpp_Align();
};
void cpp_atexit_nop_512590();
void cpp_set_current_mempool(Mempool *pool);
Mempool *cpp_get_current_mempool();
bool cpp_is_mempool_active();
void *cpp_allocate_in_commonblock(int size);
void cpp_deallocate_from_commonblock(void *p);

// Function slots: the order of allocators.rs's C_* constants.
enum {
    AL_NEW_DBG, AL_NEW_ARRAY_DBG, AL_NEW, AL_DELETE, AL_DELETE_ARRAY, AL_ATEXIT_NOP,
    AL_MEMPOOL_COPY, AL_ALLOCATE_IN_MEMPOOL, AL_SET_CURRENT_MEMPOOL, AL_GET_CURRENT_MEMPOOL, AL_IS_MEMPOOL_ACTIVE,
    AL_ALLOCATE_IN_COMMONBLOCK, AL_DEALLOCATE_FROM_COMMONBLOCK,
    AL_NRP_CTOR, AL_NRP_DTOR, AL_NRP_RELEASE, AL_NRP_ADDBLOCK, AL_NRP_INITBLOCKS, AL_NRP_INIT, AL_NRP_RESET,
    AL_NRP_ALLOC, AL_NRP_ALIGN,
    AL_COUNT
};

// The C names other modules' Rust calls (device 1 for NoRlsAllocPool; devices.md).
extern "C" {
void allocators_NoRlsAllocPool_ctor(void *p);
void allocators_NoRlsAllocPool_dtor(void *p);
int allocators_NoRlsAllocPool_InitBlocks(void *p, int block_size, bool can_grow);
void allocators_NoRlsAllocPool_Init(void *p, void *buffer, int size);
void *allocators_NoRlsAllocPool_Alloc(void *p, int size);
void allocators_NoRlsAllocPool_Reset(void *p);
void allocators_NoRlsAllocPool_Release(void *p);
void *allocators_operator_new(size_t size);
void allocators_operator_delete(void *p);
}

#endif
