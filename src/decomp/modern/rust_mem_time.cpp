// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module mem_time (timer, timestamp, frametime, debug, debug_stubs (memory and norlsallocpool only if measured clean)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MEM_TIME. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_MEM_TIME

#include "experimental/experimental.h"

void rust_mem_time_frame() {}
void rust_mem_time_level_loaded() {}

#endif // RUST_MEM_TIME
