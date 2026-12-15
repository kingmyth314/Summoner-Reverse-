// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module avoidance (game/unnamed_avoidance_0x4a6710.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AVOIDANCE. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AVOIDANCE

#include "experimental/experimental.h"

void rust_avoidance_frame() {}
void rust_avoidance_level_loaded() {}

#endif // RUST_AVOIDANCE
