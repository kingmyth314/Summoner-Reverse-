// The Rust port, round 12 (docs/future/rust-port.md, 2026-12-20): the glue of the module allocators (the allocators: vsdk/memory.cpp and vsdk/norlsallocpool.cpp (step 0, helper_a)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_ALLOCATORS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_ALLOCATORS

#include "experimental/experimental.h"

void rust_allocators_frame() {}
void rust_allocators_level_loaded() {}

#endif // RUST_ALLOCATORS
