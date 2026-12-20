// repro_alloc.h - [Debug] FillAlloc and [Debug] AllocTrace (round 12, helper_a, 2026-12-20; modern/repro.cpp,
// src/rust/notes/allocators.md). Not original source.
//
// The game's allocator (vsdk/memory.cpp, or the Rust of the module allocators) calls modern_alloc_note for every
// block it hands out, when modern_alloc_hooks is nonzero (-1 = the keys are not read yet: the first call reads them).
//   kind 0: a heap block (operator new's malloc), pool NULL, offset 0;
//   kind 1: a Mempool block (Mempool::allocate_in_mempool), pool = the Mempool, offset = its offset in the pool.
// FillAlloc=<byte> (decimal or 0x..; repeatable runs only: FixedSeed or FixedFrameTime set) fills the block's size
// bytes with it on every thread. AllocTrace=1 writes one line per block of the main thread to agent\alloctrace.txt
// (or [Debug] AllocTraceFile): "<ordinal> h <size>" or "<ordinal> m <size> <pool name> <offset>"; "E <n>" when the
// epoch changes; "#" lines are comments (other threads' counts). Heap addresses are never written (they differ in
// every run). tools/alloc-trace-diff.mjs compares two traces.
#ifndef MODERN_REPRO_ALLOC_H
#define MODERN_REPRO_ALLOC_H

#if defined(MODERN_BUILD) && defined(FIXED_BUILD)
extern "C" int modern_alloc_hooks;
extern "C" void modern_alloc_note(int kind, unsigned long long size, const void *pool, unsigned int offset, void *p);
#define MODERN_ALLOC_NOTE(kind, size, pool, offset, p) \
    do { if (modern_alloc_hooks) modern_alloc_note(kind, size, pool, offset, p); } while (0)
#else
#define MODERN_ALLOC_NOTE(kind, size, pool, offset, p) ((void)0)
#endif

#endif
