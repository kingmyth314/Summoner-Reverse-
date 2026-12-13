// The Rust port, round 1 (docs/future/rust-port.md, 2026-12-13): the glue of the module combat (game/combat.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_COMBAT. Not original code.
// Slot created by the lead; the module's agent fills it in.
#ifdef RUST_COMBAT

#include "experimental/experimental.h"

void rust_combat_frame() {}
void rust_combat_level_loaded() {}

#endif // RUST_COMBAT
