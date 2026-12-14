// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module ai (game/ai.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AI

#include "experimental/experimental.h"

void rust_ai_frame() {}
void rust_ai_level_loaded() {}

#endif // RUST_AI
