// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module harness (modern/agent.cpp and modern/repro.cpp (the test harness)) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_HARNESS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_HARNESS

#include "experimental/experimental.h"

void rust_harness_frame() {}
void rust_harness_level_loaded() {}

#endif // RUST_HARNESS
