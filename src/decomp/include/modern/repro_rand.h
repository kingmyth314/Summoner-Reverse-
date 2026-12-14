// modern/repro_rand.h - the 64-bit build's rand state, readable and writable (2026-12-13). Not original source.
//
// The 64-bit build has its own rand / srand (modern/repro.cpp): the C runtime's algorithm, one state per thread, so
// the game plays exactly as with the CRT's, but the state can be read for the trace. The Rust port's check mode
// (engine/rust/rust_glue.h) uses this accessor to run a function that draws random numbers twice: it saves the state
// before the first side, writes it back before the second, and compares the two sides' end states.
//
// A saved state is three numbers, all restored together:
//   - holdrand, the generator's state;
//   - calls, the number of rand() calls so far: the trace's "r <state> <calls>" field. Restoring it means that the
//     side that ran first leaves no trace: after a compared call the count is what the C++ alone would have made, so
//     a check-build trace reads like a plain build's;
//   - log_n, the number of rand calls logged for this frame ([Debug] StateTraceRand=1, the "R" line), for the same
//     reason (without it the R line would list the first side's draws too).
// Only the calling thread's state is read or written (the check mode runs on the game thread).
//
// The 32-bit clang build keeps the CRT's rand, whose state cannot be read; nothing there declares or uses this
// (the Rust modules are 64-bit only).
//
// Stand-in for the out-of-game tests: a harness that links a glue file using the accessor but not repro.cpp defines
// REPRO_RAND_STANDIN in exactly one of its files before including this header; that file then defines rand, srand and
// the accessor with the same algorithm (no trace log: log_n stays 0).
#ifndef MODERN_REPRO_RAND_H
#define MODERN_REPRO_RAND_H

#ifdef _WIN64

struct repro_rand_state {
    unsigned int holdrand;   // the generator's state
    unsigned int calls;      // rand() calls on this thread so far
    int log_n;               // rand calls logged this frame (StateTraceRand)
};

extern "C" void repro_rand_get(repro_rand_state *s);
extern "C" void repro_rand_set(const repro_rand_state *s);

#ifdef REPRO_RAND_STANDIN
static thread_local unsigned int repro_standin_holdrand = 1;
static thread_local unsigned int repro_standin_calls;
extern "C" void __cdecl srand(unsigned int seed) { repro_standin_holdrand = seed; }
extern "C" int __cdecl rand(void)
{
    repro_standin_calls++;
    repro_standin_holdrand = repro_standin_holdrand * 214013u + 2531011u;
    return (int)((repro_standin_holdrand >> 16) & 0x7fff);
}
extern "C" void repro_rand_get(repro_rand_state *s)
{
    s->holdrand = repro_standin_holdrand;
    s->calls = repro_standin_calls;
    s->log_n = 0;
}
extern "C" void repro_rand_set(const repro_rand_state *s)
{
    repro_standin_holdrand = s->holdrand;
    repro_standin_calls = s->calls;
}
#endif // REPRO_RAND_STANDIN

#endif // _WIN64

#endif // MODERN_REPRO_RAND_H
