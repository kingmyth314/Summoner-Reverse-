// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module boss_ai (game/boss_ai.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_BOSS_AI. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_BOSS_AI

#include "experimental/experimental.h"

void rust_boss_ai_frame() {}
void rust_boss_ai_level_loaded() {}

#endif // RUST_BOSS_AI
