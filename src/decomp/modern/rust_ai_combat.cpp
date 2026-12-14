// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module ai_combat (game/unnamed_ai_combat_0x4bce60.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_AI_COMBAT. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_AI_COMBAT

#include "experimental/experimental.h"

void rust_ai_combat_frame() {}
void rust_ai_combat_level_loaded() {}

#endif // RUST_AI_COMBAT
