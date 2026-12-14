// The Rust port, round 2 (docs/future/rust-port.md, 2026-12-13): the glue of the module ai_think (game/unnamed_ai_think_0x4b5140.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI_THINK. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AI_THINK

#include "experimental/experimental.h"

void rust_ai_think_frame() {}
void rust_ai_think_level_loaded() {}

#endif // RUST_AI_THINK
