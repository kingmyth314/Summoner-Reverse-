// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module gameplay (game/gameplay.cpp and game/unnamed_experience_0x489930.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GAMEPLAY. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GAMEPLAY

#include "experimental/experimental.h"

void rust_gameplay_frame() {}
void rust_gameplay_level_loaded() {}

#endif // RUST_GAMEPLAY
