// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module goals_doors (game/unnamed_goals_doors_0x475180.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_GOALS_DOORS. Not original code.
// Slot created by the lead; the module's agent fills it in (shared helpers: src/rust/notes/README.md).
#ifdef RUST_GOALS_DOORS

#include "experimental/experimental.h"

void rust_goals_doors_frame() {}
void rust_goals_doors_level_loaded() {}

#endif // RUST_GOALS_DOORS
